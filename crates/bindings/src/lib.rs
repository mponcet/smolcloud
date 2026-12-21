pub use secrecy::{ExposeSecret, SecretString};

pub use crate::bucket::{
    Bucket, BucketError, BucketGetOptionsBuilder, BucketListOptionsBuilder, BucketObject,
    BucketObjectBody, BucketObjects, BucketPutOptionsBuilder, BucketRange,
};
pub use crate::kv::{KvError, KvPutOptionsBuilder, KvStore};
pub use crate::secret::SecretError;

mod bucket;
mod kv;
mod secret;

pub trait Bindings: Clone + Send + Sync + 'static {
    type B: Bucket + Send + Sync;
    fn bucket(&self, name: &str) -> Option<Self::B>;

    type K: KvStore + Send + Sync;
    fn kv(&self, name: &str) -> Option<Self::K>;

    fn secret(&self, name: &str) -> Result<SecretString, SecretError>;
}
