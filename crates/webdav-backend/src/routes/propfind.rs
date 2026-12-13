use std::fmt;

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use bindings::{Bindings, Bucket, BucketListOptionsBuilder};
use time::Timestamp;
use time::format_description::StaticFormatDescription;

use crate::config;
use crate::error::WebdavError;
use crate::webdav::{ResourceKind, WebdavPath};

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
    _req: Request,
) -> Result<Response<Body>, WebdavError>
where
    B: Bindings,
{
    let bucket = bindings
        .bucket(config::BUCKET_NAME)
        .expect("bucket binding must be configured");

    let body = match path
        .kind(&bucket)
        .await
        .inspect_err(|e| tracing::error!(error = ?e, "webdav internal error"))?
    {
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
                return Ok(Response::builder()
                    .status(StatusCode::MOVED_PERMANENTLY)
                    .header("Location", format!("{}/", path.as_str()))
                    .body(Body::empty())
                    .unwrap());
            } else {
                let list = bucket
                    .list()
                    .prefix(&prefix)
                    .delimiter("/")
                    .execute()
                    .await
                    .inspect_err(|e| tracing::error!(error = ?e, "webdav internal error"))?;

                let responses = list
                    .iter()
                    .map(|object| {
                        let resourcetype = if object.key.ends_with('/') {
                            ResourceTypeElement::Collection
                        } else {
                            ResourceTypeElement::File
                        };

                        ResponseElement {
                            href: format!("/{}", object.key),
                            resourcetype,
                            getcontentlength: object.size,
                            getlastmodified: object.modified,
                        }
                        .to_string()
                    })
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
        ResourceKind::NotFound => return Ok(StatusCode::NOT_FOUND.into_response()),
    };

    Ok(Response::builder()
        .status(StatusCode::MULTI_STATUS)
        .header("Content-Type", "application/xml; charset=utf-8")
        .body(Body::from(body))
        .unwrap())
}
