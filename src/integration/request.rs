use std::ops::Deref;

use ::laravel::axum::extract::FromRequestParts;
use ::laravel::axum::http::request::Parts;
use ::laravel::http::Request;
use ::laravel::routing::CurrentRoute;
use ::laravel::view::Html;

use crate::error::Error;
use crate::integration::config::BreadcrumbsConfig;
use crate::integration::routes::{handler_key, uri_key};
use crate::params::Params;
use crate::registry::Breadcrumbs;
use crate::render::HtmlOptions;
use crate::trail::Trail;

/// The trail of the matched route.
///
/// The breadcrumb is the one bound to the route's handler, then the one bound to its URI pattern
/// (see [`BindsRoutes`](crate::BindsRoutes)). The route's parameters, such as `post` in
/// `/posts/{post}`, are passed to the definition as strings. A route without a breadcrumb gives an
/// empty trail, or [`Error::Unbound`] when `strict` is set.
///
/// # Errors
///
/// [`Error::Unbound`] in strict mode, or any error of [`Breadcrumbs::generate`].
pub fn trail_for_route(breadcrumbs: &Breadcrumbs, route: &CurrentRoute, strict: bool) -> Result<Trail, Error> {
    let name = breadcrumbs
        .name_for(&handler_key(route.handler()))
        .or_else(|| breadcrumbs.name_for(&uri_key(route.uri())));

    let Some(name) = name else {
        return if strict {
            Err(Error::Unbound(route.uri().to_owned()))
        } else {
            Ok(Trail::default())
        };
    };

    let params = Params::from_pairs(route.params().iter().cloned());

    breadcrumbs.generate(name, &params)
}

/// The breadcrumbs of the current request, ready to render.
///
/// ```ignore
/// async fn show(trail: CurrentTrail) -> Html {
///     Html::raw(format!("{}<h1>Post</h1>", trail.html()))
/// }
/// ```
///
/// It derefs to the [`Trail`]. [`html`](Self::html) uses the configured style, and
/// [`json_ld_script`](Self::json_ld_script) makes URLs absolute with the application's URL.
/// The extractor does not read the request body.
#[derive(Debug, Clone)]
pub struct CurrentTrail {
    trail: Trail,
    options: HtmlOptions,
    base_url: String,
}

impl CurrentTrail {
    /// The trail without the rendering settings.
    #[must_use]
    pub fn trail(&self) -> &Trail {
        &self.trail
    }

    /// The HTML `<nav>`, in the configured style. Already escaped, so it can be sent as markup.
    pub fn html(&self) -> Html {
        Html::raw(self.trail.html(&self.options))
    }

    /// The JSON-LD `<script>` element for search engines.
    pub fn json_ld_script(&self) -> Html {
        Html::raw(self.trail.json_ld_script(Some(&self.base_url)))
    }

    /// The JSON-LD as a value, with absolute URLs.
    #[must_use]
    pub fn json_ld(&self) -> serde_json::Value {
        self.trail.json_ld(Some(&self.base_url))
    }
}

impl Deref for CurrentTrail {
    type Target = Trail;

    fn deref(&self) -> &Trail {
        &self.trail
    }
}

async fn current_trail(route: Option<&CurrentRoute>) -> ::laravel::Result<CurrentTrail> {
    let breadcrumbs = ::laravel::resolve::<Breadcrumbs>().await?;
    let config = ::laravel::config();
    let settings = config.section::<BreadcrumbsConfig>();
    let options = settings.html_options()?;

    let trail = match route {
        Some(route) => trail_for_route(&breadcrumbs, route, settings.strict)?,
        None if settings.strict => return Err(Error::Unbound("(no route matched)".to_owned()).into()),
        None => Trail::default(),
    };

    Ok(CurrentTrail {
        trail,
        options,
        base_url: ::laravel::url::to(""),
    })
}

/// The matched route of a request that is only available as parts.
///
/// Newer framework releases keep the route in the request context instead of the request's
/// extensions, so reading the extensions directly finds nothing. [`Request::current_route`] knows
/// both places, and it is the framework's own public way to ask.
fn matched_route(parts: &Parts) -> Option<CurrentRoute> {
    let mut http = ::laravel::axum::http::Request::new(::laravel::axum::body::Body::empty());
    *http.extensions_mut() = parts.extensions.clone();

    Request::from_http(http).current_route().cloned()
}

impl<S: Send + Sync> FromRequestParts<S> for CurrentTrail {
    type Rejection = ::laravel::Error;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> ::laravel::Result<Self> {
        let route = matched_route(parts);

        current_trail(route.as_ref()).await
    }
}

/// Adds [`breadcrumbs`](BreadcrumbsRequest::breadcrumbs) to [`Request`].
pub trait BreadcrumbsRequest {
    /// The trail of the matched route, see [`CurrentTrail`].
    fn breadcrumbs(&self) -> impl Future<Output = ::laravel::Result<CurrentTrail>> + Send;
}

impl BreadcrumbsRequest for Request {
    fn breadcrumbs(&self) -> impl Future<Output = ::laravel::Result<CurrentTrail>> + Send {
        current_trail(self.current_route())
    }
}
