//! The Laravel Rust integration, behind the `laravel` feature.
//!
//! Everything that touches the framework's API lives in this module so beta changes stay local.
//! The core ([`crate::Breadcrumbs`], [`crate::Trail`]) never depends on it.

mod config;
mod provider;
mod request;
mod routes;
#[cfg(feature = "minijinja")]
mod view;

pub use config::BreadcrumbsConfig;
pub use provider::BreadcrumbsServiceProvider;
pub use request::{BreadcrumbsRequest, CurrentTrail, trail_for_route};
pub use routes::BindsRoutes;
