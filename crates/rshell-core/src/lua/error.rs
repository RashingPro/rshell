use mlua::prelude::LuaError;
use std::fmt::{Display, Formatter};
use thiserror::Error;

#[derive(Clone, Debug)]
pub struct Error {
    message: Option<String>,
    inner: InnerError
}

impl Error {
    pub fn new_with_message(message: String, inner: InnerError) -> Self {
        Self {
            message: Some(message),
            inner
        }
    }
}

impl<E> From<E> for Error
where
    E: Into<InnerError>
{
    fn from(err: E) -> Self {
        Self {
            message: None,
            inner: err.into()
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.inner)
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match &self.message {
            Some(msg) => write!(f, "{msg}: {}", self.inner),
            None => write!(f, "{}", self.inner)
        }
    }
}

#[derive(Error, Clone, Debug)]
pub enum InnerError {
    #[error(transparent)]
    LuaRuntimeError(#[from] LuaError)
}

pub type Result<T> = std::result::Result<T, Error>;
