use std::collections::HashMap;

use bindings::{
    Bucket, BucketError, BucketGetOptionsBuilder, BucketListOptionsBuilder, BucketObject,
    BucketObjectBody, BucketObjects, BucketPutOptionsBuilder, BucketRange,
};
use time::Timestamp;
use worker::send::{IntoSendFuture, SendWrapper};
use worker::{
    Date, GetOptionsBuilder, Include, ListOptionsBuilder, ObjectBody, PutOptionsBuilder, Range,
};

fn timestamp_from_date(date: Date) -> Option<Timestamp> {
    i64::try_from(date.as_millis())
        .ok()
        .and_then(|ts| Timestamp::from_milliseconds(ts).ok())
}

pub struct CloudflareBucket {
    bucket: worker::Bucket,
}

impl From<worker::Bucket> for CloudflareBucket {
    fn from(bucket: worker::Bucket) -> CloudflareBucket {
        Self { bucket }
    }
}

impl Bucket for CloudflareBucket {
    type Object = CloudflareBucketObject;

    async fn head(&self, key: &str) -> Result<Option<Self::Object>, BucketError> {
        async move {
            match self.bucket.head(key).await {
                Ok(Some(object)) => Ok(Some(CloudflareBucketObject { object })),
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

struct CloudflareGetOptionsBuilder<'bucket> {
    builder: GetOptionsBuilder<'bucket>,
}

impl<'bucket> BucketGetOptionsBuilder for CloudflareGetOptionsBuilder<'bucket> {
    type Object = CloudflareBucketObject;

    fn range(mut self, range: BucketRange) -> Self {
        let range = match range {
            BucketRange::Start { start } => Some(Range::OffsetToEnd { offset: start }),
            BucketRange::RangeInclusive { start, end } => {
                match end.checked_sub(start).and_then(|d| d.checked_add(1)) {
                    Some(length) => Some(Range::OffsetWithLength {
                        offset: start,
                        length,
                    }),
                    None => Some(Range::OffsetToEnd { offset: start }),
                }
            }
            BucketRange::Suffix { suffix } => Some(Range::Suffix { suffix }),
        };

        if let Some(range) = range {
            self.builder = self.builder.range(range)
        }

        self
    }

    async fn execute(self) -> Result<Option<Self::Object>, BucketError> {
        async move {
            match self.builder.execute().await {
                Ok(Some(object)) => Ok(Some(CloudflareBucketObject { object })),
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
    type Object = CloudflareBucketObject;

    fn custom_metadata(mut self, metadata: HashMap<String, String>) -> Self {
        self.builder.0 = self.builder.0.custom_metadata(metadata);
        self
    }

    async fn execute(self) -> Result<Option<Self::Object>, BucketError> {
        async move {
            match self.builder.0.execute().await {
                Ok(Some(object)) => Ok(Some(CloudflareBucketObject { object })),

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
    type Objects = CloudflareBucketObjects;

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

    async fn execute(self) -> Result<Self::Objects, BucketError> {
        async move {
            match self.builder.execute().await {
                Ok(objects) => Ok(CloudflareBucketObjects { objects }),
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

pub struct CloudflareBucketObject {
    object: worker::Object,
}

impl BucketObject for CloudflareBucketObject {
    type Body<'body>
        = CloudflareBucketObjectBody<'body>
    where
        Self: 'body;

    fn key(&self) -> String {
        self.object.key()
    }

    fn size(&self) -> Option<u64> {
        Some(self.object.size())
    }

    fn modified(&self) -> Option<Timestamp> {
        timestamp_from_date(self.object.uploaded())
    }

    fn body(&self) -> Option<Self::Body<'_>> {
        self.object
            .body()
            .map(|body| CloudflareBucketObjectBody { body })
    }

    fn custom_metadata(&self) -> Option<HashMap<String, String>> {
        self.object.custom_metadata().ok()
    }
}

pub struct CloudflareBucketObjectBody<'a> {
    body: ObjectBody<'a>,
}

impl BucketObjectBody for CloudflareBucketObjectBody<'_> {
    fn bytes(self) -> impl std::future::Future<Output = Option<Vec<u8>>> + Send {
        async move { self.body.bytes().await.ok() }.into_send()
    }
}

pub struct CloudflareBucketObjects {
    objects: worker::Objects,
}

impl BucketObjects for CloudflareBucketObjects {
    type Object = CloudflareBucketObject;

    fn objects(&self) -> Vec<Self::Object> {
        self.objects
            .objects()
            .into_iter()
            .map(|object| CloudflareBucketObject { object })
            .collect()
    }

    fn common_prefixes(&self) -> Vec<String> {
        self.objects.delimited_prefixes()
    }
}
