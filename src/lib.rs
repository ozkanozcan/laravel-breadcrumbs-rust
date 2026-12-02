//! Breadcrumbs for [Laravel Rust](https://laravel.com/rust), the counterpart of
//! `diglactic/laravel-breadcrumbs`.
//!
//! Define named breadcrumbs with parents and parameters, generate the trail for a page, and
//! render it as Bootstrap 5 or Tailwind HTML or as a JSON-LD `BreadcrumbList` for search engines.
//!
//! The crate has two layers:
//!
//! - The **core** ([`Breadcrumbs`], [`Trail`], [`Params`], [`HtmlOptions`]) does not depend on any
//!   framework and compiles with `--no-default-features`.
//! - The **`laravel` feature** (on by default) adds the integration in [`integration`]: a config
//!   section, the [`BreadcrumbsServiceProvider`], route bindings (Laravel Rust routes are identified
//!   by their handlers, not by names) and the [`CurrentTrail`] request extractor.
//!
//! ```
//! use laravel_breadcrumbs::{Breadcrumbs, HtmlOptions, Params, Style};
//!
//! let mut breadcrumbs = Breadcrumbs::new();
//! breadcrumbs.define("home", |trail, _| {
//!     trail.push("Home", "/");
//! });
//! breadcrumbs.define("blog", |trail, _| {
//!     trail.parent("home");
//!     trail.push("Blog", "/blog");
//! });
//!
//! let trail = breadcrumbs.generate("blog", &Params::new()).unwrap();
//!
//! assert!(trail.html(&HtmlOptions::new(Style::Bootstrap5)).contains("breadcrumb-item active"));
//! assert!(trail.json_ld_script(Some("https://example.com")).contains("BreadcrumbList"));
//! ```

mod error;
mod params;
mod registry;
mod render;
mod trail;

#[cfg(feature = "laravel")]
pub mod integration;

pub use error::{Error, Result};
pub use params::Params;
pub use registry::Breadcrumbs;
pub use render::{HtmlOptions, Style, json_ld_script};
pub use trail::{Crumb, Trail, TrailBuilder};

#[cfg(feature = "laravel")]
pub use integration::{BindsRoutes, BreadcrumbsConfig, BreadcrumbsRequest, BreadcrumbsServiceProvider, CurrentTrail};
