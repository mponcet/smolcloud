use bindings::{
    Bucket, BucketError, BucketGetOptionsBuilder, BucketListOptionsBuilder, BucketObject,
    BucketPutOptionsBuilder, BucketRange,
};

use std::collections::HashMap;

use worker::Include;
use worker::send::IntoSendFuture;

struct CloudflareGetOptionsBuilder<'bucket> {
    bucket: &'bucket CloudflareBucket,
    key: String,
    range: Option<worker::Range>,
}

pub struct CloudflareBucket(pub worker::Bucket);

impl<'bucket> BucketGetOptionsBuilder for CloudflareGetOptionsBuilder<'bucket> {
    fn range(mut self, range: BucketRange) -> Self {
        self.range = match range {
            BucketRange::Start { start } => Some(worker::Range::OffsetToEnd { offset: start }),
            // length would overflow
            BucketRange::RangeInclusive { start, end }
                if end.checked_sub(start).unwrap_or(u64::MAX) == u64::MAX =>
            {
                None
            }
            BucketRange::RangeInclusive { start, end } => Some(worker::Range::OffsetWithLength {
                offset: start,
                length: end - start + 1,
            }),
            BucketRange::Suffix { suffix } => Some(worker::Range::Suffix { suffix }),
        };
        self
    }

    async fn execute(self) -> Result<Option<BucketObject>, BucketError> {
        let mut options = self.bucket.0.get(self.key);
        if let Some(range) = self.range {
            options = options.range(range);
        }

        async move {
            match options.execute().await {
                Ok(Some(object)) => {
                    let key = object.key();
                    let body = if let Some(body) = object.body() {
                        body.bytes().await.ok()
                    } else {
                        None
                    };
                    let custom_metadata = object.custom_metadata().ok();

                    Ok(Some(BucketObject {
                        key,
                        body,
                        custom_metadata,
                    }))
                }
                Ok(None) => Ok(None),
                Err(e) => Err(BucketError {
                    message: "bucket get object failed".into(),
                    source: e.into(),
                }),
            }
        }
        .into_send()
        .await
    }
}

struct CloudflarePutOptionsBuilder<'bucket> {
    bucket: &'bucket CloudflareBucket,
    key: String,
    data: Vec<u8>,
    custom_metadata: Option<HashMap<String, String>>,
}

impl<'bucket> BucketPutOptionsBuilder for CloudflarePutOptionsBuilder<'bucket> {
    fn custom_metadata(mut self, metadata: HashMap<String, String>) -> Self {
        self.custom_metadata = Some(metadata);
        self
    }

    async fn execute(self) -> Result<Option<BucketObject>, BucketError> {
        async move {
            let mut options = self.bucket.0.put(self.key, self.data);
            if let Some(custom_metadata) = self.custom_metadata {
                options = options.custom_metadata(custom_metadata);
            }

            match options.execute().await {
                Ok(Some(object)) => Ok(Some(BucketObject {
                    key: object.key(),
                    body: None,
                    custom_metadata: object.custom_metadata().ok(),
                })),
                Ok(None) => Ok(None),
                Err(e) => Err(BucketError {
                    message: "bucket put objet failed".into(),
                    source: e.into(),
                }),
            }
        }
        .into_send()
        .await
    }
}

struct CloudflareListOptionsBuilder<'bucket> {
    bucket: &'bucket CloudflareBucket,
    limit: Option<u32>,
    prefix: Option<String>,
    delimiter: Option<String>,
    custom_metadata: bool,
}

impl<'bucket> BucketListOptionsBuilder for CloudflareListOptionsBuilder<'bucket> {
    fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    fn prefix(mut self, prefix: &str) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    fn delimiter(mut self, delimiter: &str) -> Self {
        self.delimiter = Some(delimiter.into());
        self
    }

    fn include_custom_metadata(mut self) -> Self {
        self.custom_metadata = true;
        self
    }

    async fn execute(self) -> Result<Vec<BucketObject>, BucketError> {
        async move {
            let mut options = self.bucket.0.list();
            if let Some(limit) = self.limit {
                options = options.limit(limit);
            }
            if let Some(prefix) = self.prefix {
                options = options.prefix(prefix);
            }
            if let Some(delimiter) = self.delimiter {
                options = options.delimiter(delimiter)
            }
            if self.custom_metadata {
                options = options.include(vec![Include::CustomMetadata]);
            }

            match options.execute().await {
                Ok(objects) => {
                    let objects = objects
                        .objects()
                        .iter()
                        .map(|object| BucketObject {
                            key: object.key(),
                            body: None,
                            custom_metadata: object.custom_metadata().ok(),
                        })
                        .chain(objects.delimited_prefixes().into_iter().map(|prefix| {
                            BucketObject {
                                key: prefix,
                                body: None,
                                custom_metadata: None,
                            }
                        }))
                        .collect::<Vec<_>>();
                    Ok(objects)
                }
                Err(e) => Err(BucketError {
                    message: "bucket list objects failed".into(),
                    source: e.into(),
                }),
            }
        }
        .into_send()
        .await
    }
}

impl Bucket for CloudflareBucket {
    async fn head(&self, key: &str) -> Result<Option<BucketObject>, BucketError> {
        async move {
            match self.0.head(key).await {
                Ok(Some(object)) => Ok(Some(BucketObject {
                    key: object.key(),
                    body: None,
                    custom_metadata: object.custom_metadata().ok(),
                })),
                Ok(None) => Ok(None),
                Err(e) => Err(BucketError {
                    message: "bucket head object failed".into(),
                    source: e.into(),
                }),
            }
        }
        .into_send()
        .await
    }

    fn get(&self, key: &str) -> impl BucketGetOptionsBuilder {
        CloudflareGetOptionsBuilder {
            bucket: self,
            key: key.into(),
            range: None,
        }
    }

    fn put(&self, key: &str, data: &[u8]) -> impl BucketPutOptionsBuilder {
        CloudflarePutOptionsBuilder {
            bucket: self,
            key: key.into(),
            data: data.into(),
            custom_metadata: None,
        }
    }

    async fn delete(&self, key: &str) -> Result<(), BucketError> {
        async move {
            let result = self.0.delete(key).await;
            result.map_err(|e| BucketError {
                message: "bucket delete object failed".into(),
                source: e.into(),
            })
        }
        .into_send()
        .await
    }

    fn list(&self) -> impl BucketListOptionsBuilder {
        CloudflareListOptionsBuilder {
            bucket: self,
            limit: None,
            prefix: None,
            delimiter: None,
            custom_metadata: false,
        }
    }
}
