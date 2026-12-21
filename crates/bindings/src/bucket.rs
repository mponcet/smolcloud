use std::collections::HashMap;
use std::future::Future;
use std::str::FromStr;

use thiserror::Error;
use time::Timestamp;

#[derive(Error, Debug)]
#[error("bucket error: {message}")]
pub struct BucketError {
    pub message: String,
    #[source]
    pub source: anyhow::Error,
}

pub trait Bucket {
    type Object: BucketObject + Send + 'static;

    fn head(
        &self,
        key: &str,
    ) -> impl Future<Output = Result<Option<Self::Object>, BucketError>> + Send;
    fn get(&self, key: &str) -> impl BucketGetOptionsBuilder;
    fn put(&self, key: &str, data: &[u8]) -> impl BucketPutOptionsBuilder;
    fn delete(&self, key: &str) -> impl Future<Output = Result<(), BucketError>> + Send;
    fn list(&self) -> impl BucketListOptionsBuilder;
}

pub trait BucketGetOptionsBuilder {
    type Object: BucketObject + Send + 'static;

    fn range(self, range: BucketRange) -> Self;
    fn execute(self) -> impl Future<Output = Result<Option<Self::Object>, BucketError>> + Send;
}

pub trait BucketPutOptionsBuilder {
    type Object: BucketObject + Send + 'static;

    fn custom_metadata(self, metadata: HashMap<String, String>) -> Self;
    fn execute(self) -> impl Future<Output = Result<Option<Self::Object>, BucketError>> + Send;
}

pub trait BucketListOptionsBuilder {
    type Objects: BucketObjects + Send + 'static;

    fn limit(self, limit: u32) -> Self;
    fn prefix(self, prefix: &str) -> Self;
    fn delimiter(self, delimiter: &str) -> Self;
    fn include_custom_metadata(self) -> Self;
    fn execute(self) -> impl Future<Output = Result<Self::Objects, BucketError>> + Send;
}

pub trait BucketObject {
    type Body<'body>: BucketObjectBody + Send
    where
        Self: 'body;

    fn key(&self) -> String;
    fn size(&self) -> Option<u64>;
    fn modified(&self) -> Option<Timestamp>;
    fn body(&self) -> Option<Self::Body<'_>>;
    fn custom_metadata(&self) -> Option<HashMap<String, String>>;
}

pub trait BucketObjectBody {
    fn bytes(self) -> impl Future<Output = Option<Vec<u8>>> + Send;
}

pub trait BucketObjects {
    type Object: BucketObject + Send + 'static;

    fn objects(&self) -> Vec<Self::Object>;
    fn common_prefixes(&self) -> Vec<String>;
}

pub enum BucketRange {
    Start {
        start: u64,
    },
    /// Range 0-499 will request 500 bytes
    RangeInclusive {
        start: u64,
        end: u64,
    },
    Suffix {
        suffix: u64,
    },
}

impl FromStr for BucketRange {
    type Err = String;

    /// Convert an HTTP range header to a [`BucketRange`]. Multiple ranges are not supported.
    /// <https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Range#syntax>
    ///
    /// # Examples
    ///
    /// ```
    /// use bindings::BucketRange;
    /// use std::str::FromStr;
    ///
    /// let range = "bytes=0-499".parse::<BucketRange>().unwrap();
    /// assert!(matches!(range, BucketRange::RangeInclusive { start: 0, end: 499 }));
    ///
    /// let range = "bytes=500-".parse::<BucketRange>().unwrap();
    /// assert!(matches!(range, BucketRange::Start { start: 500 }));
    ///
    /// let range = "bytes=-500".parse::<BucketRange>().unwrap();
    /// assert!(matches!(range, BucketRange::Suffix { suffix: 500 }));
    /// ```
    fn from_str(range: &str) -> Result<Self, Self::Err> {
        fn parse_part(s: &str) -> Option<u64> {
            if s.is_empty() { None } else { s.parse().ok() }
        }

        let (start, end) = range
            .strip_prefix("bytes=")
            .and_then(|range| range.split_once('-'))
            .map(|(start, end)| (parse_part(start), parse_part(end)))
            .ok_or(format!("failed to parse range: {range}"))?;

        match (start, end) {
            (Some(start), Some(end)) if end >= start => {
                Ok(BucketRange::RangeInclusive { start, end })
            }
            (Some(start), None) => Ok(BucketRange::Start { start }),
            (None, Some(suffix)) => Ok(BucketRange::Suffix { suffix }),
            _ => Err(format!("failed to parse range: {range}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn http_range_to_bucket_range() {
        assert!("bytes=0-1024".parse::<BucketRange>().is_ok());
        assert!("bytes=-1024".parse::<BucketRange>().is_ok());
        assert!("bytes=1024-".parse::<BucketRange>().is_ok());
        assert!("bytes=-".parse::<BucketRange>().is_err());
        assert!("bytes=1024-0".parse::<BucketRange>().is_err());
        assert!("bytes=0-0".parse::<BucketRange>().is_ok());
        assert!("".parse::<BucketRange>().is_err());
    }
}
