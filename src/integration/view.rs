//! The `breadcrumbs()` and `breadcrumbs_json_ld()` view functions, behind the `minijinja` feature.
//!
//! A view function cannot see the request, so a `web` middleware works out the trail of the matched route and keeps
//! it as a hidden context value for the rest of the request. The functions read it back.

use ::laravel::http::{Middleware, Next, Request, Response};
use ::laravel::view::minijinja::value::Kwargs;
use ::laravel::view::minijinja::{Environment, Error as ViewError, ErrorKind, Value};

use crate::error::Error;
use crate::integration::config::BreadcrumbsConfig;
use crate::integration::request::BreadcrumbsRequest;
use crate::render::{HtmlOptions, Style};
use crate::trail::Trail;

const KEY: &str = "laravel_breadcrumbs.trail";

/// `web` middleware that stores the trail of the matched route for the view functions.
///
/// The service provider adds it. In strict mode (`BREADCRUMBS_STRICT`) a route without a breadcrumb fails here, as it
/// does for [`CurrentTrail`](crate::CurrentTrail).
#[derive(Debug, Clone, Copy, Default)]
pub struct RememberTrail;

impl Middleware for RememberTrail {
    async fn handle(&self, request: Request, next: Next) -> ::laravel::Result<Response> {
        let current = request.breadcrumbs().await?;

        ::laravel::context::add_hidden(KEY, current.trail());

        Ok(next.run(request).await)
    }
}

fn recall() -> Trail {
    ::laravel::context::get_hidden::<Trail>(KEY).unwrap_or_default()
}

/// Adds `breadcrumbs(..)` (the `<nav>` markup) and `breadcrumbs_json_ld()` (the JSON-LD `<script>`) for the route the
/// request matched. Both return nothing on a page without a trail, and outside the `web` group.
///
/// ```text
/// <head>{{ breadcrumbs_json_ld() }}</head>
/// <main>{{ breadcrumbs() }}</main>
/// {{ breadcrumbs(style="tailwind", link_current=true, aria_label="You are here") }}
/// ```
///
/// The keyword arguments `style`, `link_current` and `aria_label` override the configured ones.
pub(crate) fn install(environment: &mut Environment<'static>) {
    environment.add_function("breadcrumbs", |kwargs: Kwargs| {
        let options = options(&kwargs)?;

        Ok::<_, ViewError>(Value::from_safe_string(recall().html(&options)))
    });

    environment.add_function("breadcrumbs_json_ld", || {
        let trail = recall();

        if trail.is_empty() {
            return Value::from_safe_string(String::new());
        }

        Value::from_safe_string(trail.json_ld_script(Some(&::laravel::url::to(""))))
    });
}

fn options(kwargs: &Kwargs) -> Result<HtmlOptions, ViewError> {
    let mut options = ::laravel::config()
        .section::<BreadcrumbsConfig>()
        .html_options()
        .map_err(failed)?;

    if let Some(style) = kwargs.get::<Option<String>>("style")? {
        options.style = style.parse::<Style>().map_err(failed)?;
    }

    if let Some(link) = kwargs.get::<Option<bool>>("link_current")? {
        options.link_current = link;
    }

    if let Some(label) = kwargs.get::<Option<String>>("aria_label")? {
        options.aria_label = label;
    }

    kwargs.assert_all_used()?;

    Ok(options)
}

fn failed(error: Error) -> ViewError {
    ViewError::new(ErrorKind::InvalidOperation, error.to_string())
}
