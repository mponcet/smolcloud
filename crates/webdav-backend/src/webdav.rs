use std::borrow::Cow;

use bindings::{Bucket, BucketError, BucketListOptionsBuilder, BucketObject, BucketObjects};
use serde::{Deserialize, Serialize};
use time::Timestamp;

#[derive(Debug)]
pub struct WebdavPath(Cow<'static, str>);

pub enum ResourceKind {
    File {
        key: String,
        getcontentlength: Option<u64>,
        getlastmodified: Option<Timestamp>,
    },
    Collection {
        prefix: String,
    },
    NotFound,
}

impl WebdavPath {
    pub fn new(path: Cow<'static, str>) -> Self {
        Self(path)
    }

    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }

    pub fn key(&self) -> &str {
        self.as_str().trim_start_matches('/')
    }

    pub fn prefix(&self) -> String {
        let prefix = self.as_str().trim_start_matches('/').trim_end_matches('/');
        if prefix.is_empty() {
            String::new()
        } else {
            format!("{prefix}/")
        }
    }

    pub fn is_file(&self) -> bool {
        !self.as_str().ends_with('/')
    }

    pub fn is_collection(&self) -> bool {
        self.as_str().ends_with('/')
    }

    pub fn is_root(&self) -> bool {
        self.as_str() == "/"
    }

    pub fn collection(&self) -> WebdavPath {
        let pos = self
            .as_str()
            .rfind('/')
            .expect("uri path always contains '/'");
        WebdavPath(Cow::Owned(self.as_str()[..pos + 1].to_string()))
    }

    pub fn parent_collection(&self) -> WebdavPath {
        if self.is_root() {
            WebdavPath::new("/".into())
        } else if self.is_file() {
            self.collection()
        } else {
            let pos = self
                .as_str()
                .trim_suffix('/')
                .rfind('/')
                .expect("uri path always contains '/'");
            WebdavPath(Cow::Owned(self.as_str()[..pos + 1].to_string()))
        }
    }

    pub async fn kind(&self, bucket: &impl Bucket) -> Result<ResourceKind, BucketError> {
        let prefix = self.prefix();
        let is_collection = !bucket
            .list()
            .prefix(&prefix)
            .limit(1)
            .execute()
            .await?
            .objects()
            .is_empty();
        if is_collection {
            Ok(ResourceKind::Collection { prefix })
        } else if let Some(object) = bucket.head(self.key()).await? {
            Ok(ResourceKind::File {
                key: self.key().to_string(),
                getcontentlength: object.size(),
                getlastmodified: object.modified(),
            })
        } else {
            Ok(ResourceKind::NotFound)
        }
    }
}

impl std::fmt::Display for WebdavPath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
