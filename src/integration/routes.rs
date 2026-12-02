use ::laravel::routing::RouteHandler;

use crate::registry::Breadcrumbs;

/// Binds Laravel Rust routes to breadcrumb names.
///
/// diglactic names breadcrumbs after named routes. Laravel Rust routes have no names: they are
/// identified by their handlers. Bind a breadcrumb to a handler (the route's identity) or to a URI
/// pattern as written in the route file, such as `/posts/{post}`.
pub trait BindsRoutes {
    /// Use the breadcrumb `name` for the route handled by `handler`.
    fn bind_handler<H, T>(&mut self, handler: H, name: &str) -> &mut Self
    where
        H: RouteHandler<T>;

    /// Use the breadcrumb `name` for the route with this URI pattern, such as `/posts/{post}`.
    fn bind_uri(&mut self, uri: &str, name: &str) -> &mut Self;
}

pub(crate) fn handler_key(path: &str) -> String {
    format!("handler:{path}")
}

pub(crate) fn uri_key(uri: &str) -> String {
    format!("uri:{uri}")
}

impl BindsRoutes for Breadcrumbs {
    fn bind_handler<H, T>(&mut self, handler: H, name: &str) -> &mut Self
    where
        H: RouteHandler<T>,
    {
        drop(handler);

        self.bind(handler_key(std::any::type_name::<H>()), name)
    }

    fn bind_uri(&mut self, uri: &str, name: &str) -> &mut Self {
        self.bind(uri_key(uri), name)
    }
}
