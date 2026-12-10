use bindings::{KvError, KvPutOptionsBuilder, KvStore};
use worker::kv::PutOptionsBuilder;
use worker::send::IntoSendFuture;

pub struct CloudflareKv {
    kv: worker::KvStore,
}

impl From<worker::kv::KvStore> for CloudflareKv {
    fn from(kv: worker::kv::KvStore) -> Self {
        Self { kv }
    }
}

struct CloudflareKvPutOptionsBuilder {
    builder: Result<PutOptionsBuilder, worker::KvError>,
    expiration_unix_timestamp: Option<u64>,
}

impl KvPutOptionsBuilder for CloudflareKvPutOptionsBuilder {
    fn expiration(mut self, unix_timestamp: u64) -> Self {
        self.expiration_unix_timestamp = Some(unix_timestamp);
        self
    }

    async fn execute(self) -> Result<(), KvError> {
        async move {
            let put = {
                let mut put = self.builder.map_err(|e| KvError {
                    message: "failed to prepare kv put".into(),
                    source: e.into(),
                })?;

                if let Some(ts) = self.expiration_unix_timestamp {
                    put = put.expiration(ts);
                }

                put
            };

            put.execute().await.map_err(|e| KvError {
                message: "kv put failed".into(),
                source: e.into(),
            })
        }
        .into_send()
        .await
    }
}

impl KvStore for CloudflareKv {
    async fn get(&self, key: &str) -> Result<Option<Vec<u8>>, KvError> {
        async move {
            self.kv.get(key).bytes().await.map_err(|e| KvError {
                message: "kv get failed".into(),
                source: e.into(),
            })
        }
        .into_send()
        .await
    }

    fn put(&self, key: &str, value: &[u8]) -> impl KvPutOptionsBuilder {
        CloudflareKvPutOptionsBuilder {
            builder: self.kv.put_bytes(key, value),
            expiration_unix_timestamp: None,
        }
    }

    async fn delete(&self, key: &str) -> Result<(), KvError> {
        async move {
            self.kv.delete(key).await.map_err(|e| KvError {
                message: "kv delete failed".into(),
                source: e.into(),
            })
        }
        .into_send()
        .await
    }
}
