use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use crate::error::{Error, Result};
use crate::params::Params;
use crate::trail::{Trail, TrailBuilder};

type Definition = Arc<dyn Fn(&mut TrailBuilder<'_>, &Params) + Send + Sync>;

/// The named breadcrumbs of an application, like diglactic's `Breadcrumbs` facade.
///
/// ```
/// use laravel_breadcrumbs::{Breadcrumbs, Params};
///
/// let mut breadcrumbs = Breadcrumbs::new();
///
/// breadcrumbs.define("home", |trail, _| {
///     trail.push("Home", "/");
/// });
/// breadcrumbs.define("post", |trail, params| {
///     let id = params.string("id").unwrap_or_default();
///
///     trail.parent("home");
///     trail.push(params.string("title").unwrap_or_default(), format!("/posts/{id}"));
/// });
///
/// let trail = breadcrumbs
///     .generate("post", &Params::new().with("id", 7).with("title", "Hello"))
///     .unwrap();
///
/// assert_eq!(trail.len(), 2);
/// assert_eq!(trail[1].url.as_deref(), Some("/posts/7"));
/// ```
#[derive(Default, Clone)]
pub struct Breadcrumbs {
    definitions: HashMap<String, Definition>,
    bindings: HashMap<String, String>,
}

impl fmt::Debug for Breadcrumbs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut names: Vec<&String> = self.definitions.keys().collect();

        names.sort();

        f.debug_struct("Breadcrumbs")
            .field("names", &names)
            .field("bindings", &self.bindings)
            .finish()
    }
}

impl Breadcrumbs {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Define a breadcrumb. Defining a name twice replaces the first definition.
    ///
    /// The closure adds its crumbs to the trail: call [`TrailBuilder::parent`] first to start with
    /// another breadcrumb, then [`TrailBuilder::push`] the crumb itself.
    pub fn define<F>(&mut self, name: impl Into<String>, definition: F) -> &mut Self
    where
        F: Fn(&mut TrailBuilder<'_>, &Params) + Send + Sync + 'static,
    {
        self.definitions.insert(name.into(), Arc::new(definition));

        self
    }

    /// Whether a breadcrumb with that name is defined.
    #[must_use]
    pub fn exists(&self, name: &str) -> bool {
        self.definitions.contains_key(name)
    }

    /// The defined names in alphabetical order.
    #[must_use]
    pub fn names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.definitions.keys().map(String::as_str).collect();

        names.sort_unstable();

        names
    }

    /// Generate the trail of a breadcrumb, from the root down to it.
    ///
    /// # Errors
    ///
    /// [`Error::NotDefined`] when the name or one of its parents is not defined, [`Error::TooDeep`]
    /// for a parent loop, [`Error::Definition`] when a definition reports a failure.
    pub fn generate(&self, name: &str, params: &Params) -> Result<Trail> {
        self.build(name, params, 0).map(Trail::new)
    }

    pub(crate) fn build(&self, name: &str, params: &Params, depth: usize) -> Result<Vec<crate::trail::Crumb>> {
        let definition = self
            .definitions
            .get(name)
            .ok_or_else(|| Error::NotDefined(name.to_owned()))?;
        let mut builder = TrailBuilder::new(self, depth);

        definition(&mut builder, params);

        builder.finish()
    }

    /// Bind a routing key to a breadcrumb name, for [`name_for`](Self::name_for). The Laravel layer
    /// derives the keys; see `bind_uri` and `bind_handler` in the `integration` module.
    pub fn bind(&mut self, key: impl Into<String>, name: impl Into<String>) -> &mut Self {
        self.bindings.insert(key.into(), name.into());

        self
    }

    /// The breadcrumb name bound to a routing key.
    #[must_use]
    pub fn name_for(&self, key: &str) -> Option<&str> {
        self.bindings.get(key).map(String::as_str)
    }
}
