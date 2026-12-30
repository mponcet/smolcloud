use std::fmt;

use axum::body::{Body, to_bytes};
use axum::extract::{FromRequest, Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use bindings::{Bindings, Bucket, BucketListOptionsBuilder, BucketObject, BucketObjects};
use quick_xml::de::from_str;
use serde::Deserialize;
use time::Timestamp;
use time::format_description::StaticFormatDescription;

use crate::config;
use crate::webdav::{ResourceKind, WebdavPath};

#[derive(Debug, Deserialize)]
pub struct PropfindRequest {
    prop: Prop,
}

#[derive(Debug, Deserialize)]
pub struct Prop {
    #[serde(rename = "$value", default)]
    properties: Vec<DavProperty>,
}

#[derive(Debug, Deserialize, PartialEq)]
pub enum DavProperty {
    #[serde(rename = "displayname")]
    DisplayName,
    #[serde(rename = "creationdate")]
    CreationDate,
    #[serde(rename = "getcontenttype")]
    GetContentType,
    #[serde(rename = "getcontentlength")]
    GetContentLenth,
    #[serde(rename = "getetag")]
    GetEtag,
    #[serde(rename = "getlastmodified")]
    GetLastModified,
    #[serde(rename = "resourcetype")]
    ResourceType,
    #[serde(other)]
    Other,
}

impl PropfindRequest {
    pub fn properties(&self) -> &[DavProperty] {
        self.prop.properties.as_slice()
    }
}

impl<B> FromRequest<B> for PropfindRequest
where
    B: Bindings,
{
    type Rejection = StatusCode;

    async fn from_request(req: Request, _bindings: &B) -> Result<Self, Self::Rejection> {
        let Ok(body) = to_bytes(req.into_body(), usize::MAX).await else {
            return Err(StatusCode::BAD_REQUEST);
        };
        let Ok(body) = str::from_utf8(body.as_ref()) else {
            return Err(StatusCode::BAD_REQUEST);
        };

        from_str(body).map_err(|_| StatusCode::BAD_REQUEST)
    }
}

const FORMAT_RFC9110: StaticFormatDescription = time::macros::format_description!(
    "[weekday repr:short], [day padding:zero] [month repr:short] [year] [hour]:[minute]:[second] GMT"
);

enum ResourceTypeElement {
    Collection,
    File,
}

impl fmt::Display for ResourceTypeElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResourceTypeElement::Collection => write!(f, "<D:collection/>"),
            ResourceTypeElement::File => write!(f, ""),
        }
    }
}

struct ResponseElement {
    href: String,
    resourcetype: ResourceTypeElement,
    getcontentlength: Option<u64>,
    getlastmodified: Option<Timestamp>,
}

impl fmt::Display for ResponseElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let getcontentlength = match self.getcontentlength {
            Some(ref len) => format!("\n<D:getcontentlength>{}</D:getcontentlength>", len),
            None => String::new(),
        };
        let getlastmodified = match self.getlastmodified {
            Some(ref date) => format!(
                "\n<D:getlastmodified>{}</D:getlastmodified>",
                date.to_utc().format(&FORMAT_RFC9110).unwrap()
            ),
            None => String::new(),
        };

        let response = format!(
            r#"<D:response>
                 <D:href>{}</D:href>
                 <D:propstat>
                   <D:prop>
                     <D:resourcetype>{}</D:resourcetype>{}{}
                   </D:prop>
                   <D:status>HTTP/1.1 200 OK</D:status>
                 </D:propstat>
               </D:response>"#,
            self.href, self.resourcetype, getcontentlength, getlastmodified
        );

        write!(f, "{}", response)
    }
}

pub async fn propfind<B>(
    bindings: State<B>,
    path: WebdavPath,
    request: PropfindRequest,
) -> impl IntoResponse
where
    B: Bindings,
{
    tracing::debug!(request = ?request);

    let bucket = bindings
        .bucket(config::BUCKET_NAME)
        .expect("bucket binding must be configured");

    let kind = match path.kind(&bucket).await {
        Ok(kind) => kind,
        Err(e) => {
            tracing::error!(error = ?e, "webdav internal error");
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    let body = match kind {
        ResourceKind::File {
            getcontentlength,
            getlastmodified,
            ..
        } => {
            let response = ResponseElement {
                href: path.to_string(),
                resourcetype: ResourceTypeElement::File,
                getcontentlength,
                getlastmodified,
            };
            format!(
                r#"<?xml version="1.0" encoding="utf-8"?><D:multistatus xmlns:D="DAV:">{}</D:multistatus>"#,
                response
            )
        }
        ResourceKind::Collection { prefix } => {
            if !path.as_str().ends_with('/') {
                return Response::builder()
                    .status(StatusCode::MOVED_PERMANENTLY)
                    .header("Location", format!("{}/", path.as_str()))
                    .body(Body::empty())
                    .unwrap()
                    .into_response();
            } else {
                let list = match bucket.list().prefix(&prefix).delimiter("/").execute().await {
                    Ok(list) => list,
                    Err(e) => {
                        tracing::error!(error = ?e, "webdav internal error");
                        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
                    }
                };

                let responses = list
                    .objects()
                    .iter()
                    .map(|object| {
                        ResponseElement {
                            href: format!("/{}", object.key()),
                            resourcetype: ResourceTypeElement::File,
                            getcontentlength: object.size(),
                            getlastmodified: object.modified(),
                        }
                        .to_string()
                    })
                    .chain(list.common_prefixes().into_iter().map(|prefix| {
                        ResponseElement {
                            href: format!("/{}", prefix),
                            resourcetype: ResourceTypeElement::Collection,
                            getcontentlength: None,
                            getlastmodified: None,
                        }
                        .to_string()
                    }))
                    .collect::<String>();

                let root_response = ResponseElement {
                    href: path.to_string(),
                    resourcetype: ResourceTypeElement::Collection,
                    getcontentlength: None,
                    getlastmodified: None,
                };

                format!(
                    r#"<?xml version="1.0" encoding="utf-8"?><D:multistatus xmlns:D="DAV:">{root_response}{responses}</D:multistatus>"#
                )
            }
        }
        ResourceKind::NotFound => return StatusCode::NOT_FOUND.into_response(),
    };

    Response::builder()
        .status(StatusCode::MULTI_STATUS)
        .header("Content-Type", "application/xml; charset=utf-8")
        .body(Body::from(body))
        .unwrap()
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use quick_xml::de::from_str;

    #[test]
    fn parse_propfind_request() {
        let s = r#"
             <?xml version="1.0" encoding="utf-8" ?>
             <D:propfind xmlns:D='DAV:'>
               <D:prop xmlns:D="DAV:" xmlns:x="urn:example">
                   <D:getcontenttype/>
                   <x:custom>value</x:custom>
               </D:prop>
             </D:propfind>"#;

        let req: PropfindRequest = from_str(s).unwrap();

        assert_eq!(
            req.properties(),
            &[DavProperty::GetContentType, DavProperty::Other]
        );
    }

    #[test]
    fn parse_propfind_empty_request() {
        let s = r#"
             <?xml version="1.0" encoding="utf-8" ?>
             <D:propfind xmlns:D='DAV:'>
               <D:prop xmlns:D="DAV:" xmlns:x="urn:example"/>
             </D:propfind>"#;

        let req: PropfindRequest = from_str(s).unwrap();

        assert!(req.properties().is_empty());
    }
}
