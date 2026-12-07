use std::borrow::Cow;

use bindings::{Bucket, BucketError, BucketListOptionsBuilder};

#[derive(Debug)]
pub struct WebdavPath(Cow<'static, str>);

pub enum ResourceKind {
    File { key: String },
    Collection { prefix: String },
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

    pub async fn kind(&self, bucket: &impl Bucket) -> Result<ResourceKind, BucketError> {
        let prefix = self.prefix();
        let is_collection = !bucket
            .list()
            .prefix(&prefix)
            .limit(1)
            .execute()
            .await?
            .is_empty();
        if is_collection {
            Ok(ResourceKind::Collection { prefix })
        } else if bucket.head(self.key()).await?.is_some() {
            Ok(ResourceKind::File {
                key: self.key().to_string(),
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
