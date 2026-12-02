use std::collections::BTreeMap;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// The parameters a breadcrumb is generated with, like the arguments of `Breadcrumbs::render('post', $post)`.
///
/// Values are stored as JSON, so any `Serialize` value works. Route parameters arrive as strings;
/// [`parse`](Self::parse) converts them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Params(BTreeMap<String, Value>);

impl Params {
    /// No parameters.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a parameter.
    #[must_use]
    pub fn with(mut self, name: impl Into<String>, value: impl Serialize) -> Self {
        self.insert(name, value);

        self
    }

    /// Add a parameter in place. A value that cannot be serialized is stored as `null`.
    pub fn insert(&mut self, name: impl Into<String>, value: impl Serialize) {
        self.0
            .insert(name.into(), serde_json::to_value(value).unwrap_or(Value::Null));
    }

    /// Parameters from `(name, value)` string pairs, such as a route's parameters.
    #[must_use]
    pub fn from_pairs<K, V>(pairs: impl IntoIterator<Item = (K, V)>) -> Self
    where
        K: Into<String>,
        V: Into<String>,
    {
        Self(
            pairs
                .into_iter()
                .map(|(key, value)| (key.into(), Value::String(value.into())))
                .collect(),
        )
    }

    /// The raw JSON value of a parameter.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.0.get(name)
    }

    /// Whether a parameter is present.
    #[must_use]
    pub fn contains(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    /// A parameter as text: strings as they are, numbers and booleans formatted.
    #[must_use]
    pub fn string(&self, name: &str) -> Option<String> {
        match self.0.get(name)? {
            Value::String(text) => Some(text.clone()),
            Value::Number(number) => Some(number.to_string()),
            Value::Bool(flag) => Some(flag.to_string()),
            _ => None,
        }
    }

    /// A parameter converted to a type. A string such as `"5"` also converts to numbers and booleans,
    /// which is how route parameters arrive.
    #[must_use]
    pub fn parse<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
        let value = self.0.get(name)?;

        serde_json::from_value(value.clone()).ok().or_else(|| match value {
            Value::String(text) => serde_json::from_str(text).ok(),
            _ => None,
        })
    }
}

impl<K: Into<String>, V: Serialize> FromIterator<(K, V)> for Params {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut params = Self::new();

        for (key, value) in iter {
            params.insert(key, value);
        }

        params
    }
}
