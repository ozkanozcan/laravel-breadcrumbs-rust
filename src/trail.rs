use std::collections::BTreeMap;
use std::fmt::Display;
use std::ops::Deref;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::Error;
use crate::params::Params;
use crate::registry::Breadcrumbs;

/// One step of a trail: a title and, usually, a link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Crumb {
    /// Text shown to the visitor.
    pub title: String,
    /// Where the crumb links to. The last crumb often has none.
    pub url: Option<String>,
    /// Extra data set with [`TrailBuilder::data`], for custom templates.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub data: BTreeMap<String, Value>,
}

/// A finished trail, from the root to the current page. Render it with [`Trail::html`] or
/// [`Trail::json_ld`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Trail(Vec<Crumb>);

impl Trail {
    /// A trail from crumbs.
    #[must_use]
    pub fn new(crumbs: Vec<Crumb>) -> Self {
        Self(crumbs)
    }

    /// The crumbs, root first.
    #[must_use]
    pub fn crumbs(&self) -> &[Crumb] {
        &self.0
    }

    /// The current page, the last crumb.
    #[must_use]
    pub fn current(&self) -> Option<&Crumb> {
        self.0.last()
    }

    /// Consume the trail into its crumbs.
    #[must_use]
    pub fn into_crumbs(self) -> Vec<Crumb> {
        self.0
    }
}

impl Deref for Trail {
    type Target = [Crumb];

    fn deref(&self) -> &[Crumb] {
        &self.0
    }
}

impl IntoIterator for Trail {
    type Item = Crumb;
    type IntoIter = std::vec::IntoIter<Crumb>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a> IntoIterator for &'a Trail {
    type Item = &'a Crumb;
    type IntoIter = std::slice::Iter<'a, Crumb>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

/// The deepest chain of parents a trail may have.
const MAX_DEPTH: usize = 32;

/// What a breadcrumb definition receives to build its part of the trail, like diglactic's `$trail`.
///
/// ```
/// use laravel_breadcrumbs::Breadcrumbs;
///
/// let mut breadcrumbs = Breadcrumbs::new();
/// breadcrumbs.define("home", |trail, _| {
///     trail.push("Home", "/");
/// });
/// breadcrumbs.define("blog", |trail, _| {
///     trail.parent("home");
///     trail.push("Blog", "/blog");
/// });
/// ```
pub struct TrailBuilder<'a> {
    registry: &'a Breadcrumbs,
    crumbs: Vec<Crumb>,
    depth: usize,
    error: Option<Error>,
}

impl<'a> TrailBuilder<'a> {
    pub(crate) fn new(registry: &'a Breadcrumbs, depth: usize) -> Self {
        Self {
            registry,
            crumbs: Vec::new(),
            depth,
            error: None,
        }
    }

    /// Start the trail with another breadcrumb, without parameters.
    pub fn parent(&mut self, name: &str) -> &mut Self {
        self.parent_with(name, &Params::new())
    }

    /// Start the trail with another breadcrumb, generated with `params`.
    pub fn parent_with(&mut self, name: &str, params: &Params) -> &mut Self {
        if self.error.is_some() {
            return self;
        }

        if self.depth >= MAX_DEPTH {
            self.error = Some(Error::TooDeep(name.to_owned()));

            return self;
        }

        match self.registry.build(name, params, self.depth + 1) {
            Ok(mut crumbs) => {
                crumbs.append(&mut self.crumbs);
                self.crumbs = crumbs;
            }
            Err(error) => self.error = Some(error),
        }

        self
    }

    /// Add a crumb with a link.
    pub fn push(&mut self, title: impl Into<String>, url: impl Into<String>) -> &mut Self {
        self.crumbs.push(Crumb {
            title: title.into(),
            url: Some(url.into()),
            data: BTreeMap::new(),
        });

        self
    }

    /// Add a crumb without a link, usually the current page.
    pub fn push_title(&mut self, title: impl Into<String>) -> &mut Self {
        self.crumbs.push(Crumb {
            title: title.into(),
            url: None,
            data: BTreeMap::new(),
        });

        self
    }

    /// Add a crumb whose URL may fail to generate, such as `laravel::url::route(..)`. A failure is
    /// reported by [`Breadcrumbs::generate`] as [`Error::Definition`].
    pub fn push_url<E: Display>(&mut self, title: impl Into<String>, url: Result<String, E>) -> &mut Self {
        match url {
            Ok(url) => {
                self.push(title, url);
            }
            Err(error) if self.error.is_none() => self.error = Some(Error::Definition(error.to_string())),
            Err(_) => {}
        }

        self
    }

    /// Attach custom data to the most recent crumb. Ignored when the trail is still empty.
    pub fn data(&mut self, key: impl Into<String>, value: impl Serialize) -> &mut Self {
        if let Some(last) = self.crumbs.last_mut() {
            last.data
                .insert(key.into(), serde_json::to_value(value).unwrap_or(Value::Null));
        }

        self
    }

    pub(crate) fn finish(self) -> Result<Vec<Crumb>, Error> {
        match self.error {
            Some(error) => Err(error),
            None => Ok(self.crumbs),
        }
    }
}
