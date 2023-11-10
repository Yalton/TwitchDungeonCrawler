use std::sync::Arc;

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct Username(Arc<String>);

impl<T: AsRef<str>> From<T> for Username {
    fn from(value: T) -> Self {
        Username(Arc::new(value.as_ref().to_string()))
    }
}
