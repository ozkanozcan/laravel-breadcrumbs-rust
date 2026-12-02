//! Typed errors, mirroring the PHP package's exceptions.

/// Result type used across the crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Everything that can go wrong while building a trail.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// No breadcrumb has that name (`InvalidBreadcrumbException`).
    #[error("Breadcrumb not found with name \"{0}\"")]
    NotDefined(String),
    /// The current route has no breadcrumb bound to it (`UnnamedRouteException` / `MissingBreadcrumbException`).
    #[error("The current route [{0}] has no breadcrumb. Bind one with `bind_uri` or `bind_handler`")]
    Unbound(String),
    /// Breadcrumbs reference each other in a loop, or nest deeper than the limit.
    #[error("Breadcrumb \"{0}\" is nested too deeply or is its own ancestor")]
    TooDeep(String),
    /// A definition reported an error, for example a failed URL generation.
    #[error("Breadcrumb definition failed: {0}")]
    Definition(String),
    /// A style name is not `bootstrap5` or `tailwind`.
    #[error("Unknown breadcrumb style [{0}]. Use bootstrap5 or tailwind.")]
    UnknownStyle(String),
}
