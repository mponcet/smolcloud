use std::collections::HashMap;

use bindings::{
    Bucket, BucketError, BucketGetOptionsBuilder, BucketListOptionsBuilder, BucketObject,
    BucketPutOptionsBuilder, BucketRange,
};
use time::Timestamp;
use worker::send::{IntoSendFuture, SendWrapper};
use worker::{Date, GetOptionsBuilder, Include, ListOptionsBuilder, PutOptionsBuilder};

struct CloudflareGetOptionsBuilder<'bucket> {
    builder: GetOptionsBuilder<'bucket>,
}

pub struct CloudflareBucket {
    bucket: worker::Bucket,
}

impl From<worker::Bucket> for CloudflareBucket {
    fn from(bucket: worker::Bucket) -> CloudflareBucket {
        Self { bucket }
    }
}

fn timestamp_from_date(date: Date) -> Option<Timestamp> {
    i64::try_from(date.as_millis())
        .ok()
        .and_then(|ts| Timestamp::from_milliseconds(ts).ok())
}

impl<'bucket> BucketGetOptionsBuilder for CloudflareGetOptionsBuilder<'bucket> {
    fn range(mut self, range: BucketRange) -> Self {
        let range = match range {
            BucketRange::Start { start } => Some(worker::Range::OffsetToEnd { offset: start }),
            BucketRange::RangeInclusive { start, end } => {
                let range = match end.checked_sub(start).and_then(|d| d.checked_add(1)) {
                    Some(length) => worker::Range::OffsetWithLength {
                        offset: start,
                        length,
                    },
                    None => worker::Range::OffsetToEnd { offset: start },
                };
                Some(range)
            }
            BucketRange::Suffix { suffix } => Some(worker::Range::Suffix { suffix }),
        };

        if let Some(range) = range {
            self.builder = self.builder.range(range)
        }

        self
    }

    async fn execute(self) -> Result<Option<BucketObject>, BucketError> {
        async move {
            match self.builder.execute().await {
                Ok(Some(object)) => {
                    let body = match object.body() {
                        Some(body) => body.bytes().await.ok(),
                        None => None,
                    };
                    Ok(Some(BucketObject {
                        key: object.key(),
                        size: Some(object.size()),
                        modified: timestamp_from_date(object.uploaded()),
                        body,
                        custom_metadata: object.custom_metadata().ok(),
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
    builder: SendWrapper<PutOptionsBuilder<'bucket>>,
}

impl<'bucket> BucketPutOptionsBuilder for CloudflarePutOptionsBuilder<'bucket> {
    fn custom_metadata(mut self, metadata: HashMap<String, String>) -> Self {
        self.builder.0 = self.builder.0.custom_metadata(metadata);
        self
    }

    async fn execute(self) -> Result<Option<BucketObject>, BucketError> {
        async move {
            match self.builder.0.execute().await {
                Ok(Some(object)) => Ok(Some(BucketObject {
                    key: object.key(),
                    size: Some(object.size()),
                    modified: timestamp_from_date(object.uploaded()),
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
    builder: ListOptionsBuilder<'bucket>,
}

impl<'bucket> BucketListOptionsBuilder for CloudflareListOptionsBuilder<'bucket> {
    fn limit(mut self, limit: u32) -> Self {
        self.builder = self.builder.limit(limit);
        self
    }

    fn prefix(mut self, prefix: &str) -> Self {
        self.builder = self.builder.prefix(prefix);
        self
    }

    fn delimiter(mut self, delimiter: &str) -> Self {
        self.builder = self.builder.delimiter(delimiter);
        self
    }

    fn include_custom_metadata(mut self) -> Self {
        self.builder = self.builder.include(vec![Include::CustomMetadata]);
        self
    }

    async fn execute(self) -> Result<Vec<BucketObject>, BucketError> {
        async move {
            match self.builder.execute().await {
                Ok(objects) => {
                    let objects = objects
                        .objects()
                        .iter()
                        .map(|object| BucketObject {
                            key: object.key(),
                            size: Some(object.size()),
                            modified: timestamp_from_date(object.uploaded()),
                            body: None,
                            custom_metadata: object.custom_metadata().ok(),
                        })
                        .chain(objects.delimited_prefixes().into_iter().map(|prefix| {
                            BucketObject {
                                key: prefix,
                                size: None,
                                modified: None,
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
            match self.bucket.head(key).await {
                Ok(Some(object)) => Ok(Some(BucketObject {
                    key: object.key(),
                    size: Some(object.size()),
                    modified: timestamp_from_date(object.uploaded()),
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
            builder: self.bucket.get(key),
        }
    }

    fn put(&self, key: &str, data: &[u8]) -> impl BucketPutOptionsBuilder {
        CloudflarePutOptionsBuilder {
            builder: SendWrapper::new(self.bucket.put(key, data.to_vec())),
        }
    }

    async fn delete(&self, key: &str) -> Result<(), BucketError> {
        async move {
            let result = self.bucket.delete(key).await;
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
            builder: self.bucket.list(),
        }
    }
}
