use std::collections::HashMap;

#[derive(Default)]
pub struct Store {
    data: HashMap<String, String>,
}

impl Store {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.data.get(key).map(String::as_str)
    }

    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) -> Option<String> {
        self.data.insert(key.into(), value.into())
    }

    pub fn del(&mut self, key: &str) -> Option<String> {
        self.data.remove(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn e2e_test() {
        let mut store = Store::new();
        assert_eq!(store.get("key"), None);
        assert_eq!(store.del("key"), None);

        assert_eq!(store.set("key", "value"), None);
        assert_eq!(store.get("key"), Some("value"));

        assert_eq!(store.set("key", "new_value").as_deref(), Some("value"));
        assert_eq!(store.get("key"), Some("new_value"));

        assert_eq!(store.del("key").as_deref(), Some("new_value"));
        assert_eq!(store.get("key"), None);
    }
}
