use secrecy::SecretString;
use thiserror::Error;

#[derive(Error, Debug)]
#[error("secret error: {message}")]
pub struct SecretError {
    pub message: String,
    #[source]
    pub source: anyhow::Error,
}

pub type SecretFn = dyn Fn(&str) -> Result<SecretString, SecretError> + Sync + Send + 'static;
