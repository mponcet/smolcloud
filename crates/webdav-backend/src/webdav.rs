use std::borrow::Cow;

#[derive(Debug)]
pub struct WebdavPath(pub Cow<'static, str>);

impl WebdavPath {
    pub fn is_root(&self) -> bool {
        self.0.as_ref() == "/"
    }
}

impl AsRef<str> for WebdavPath {
    fn as_ref(&self) -> &str {
        self.0.as_ref()
    }
}

impl std::fmt::Display for WebdavPath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0.as_ref())
    }
}
