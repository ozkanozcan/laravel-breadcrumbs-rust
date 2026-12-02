use ::laravel::config::{Config, Env};
use ::laravel::container::Registrar;
use ::laravel::foundation::ServiceProvider;

use crate::registry::Breadcrumbs;

/// Registers the `breadcrumbs` config section and the [`Breadcrumbs`] singleton. With the `minijinja` feature it also
/// adds the `breadcrumbs()` and `breadcrumbs_json_ld()` view functions and the `web` middleware that feeds them.
///
/// Pass a function that defines your breadcrumbs and binds them to routes:
///
/// ```ignore
/// fn breadcrumbs(b: &mut Breadcrumbs) {
///     b.define("home", |trail, _| { trail.push("Home", "/"); });
///     b.bind_uri("/", "home");
/// }
///
/// Application::configure().with_providers(|providers| {
///     providers.add(BreadcrumbsServiceProvider::new(breadcrumbs));
/// })
/// ```
///
/// Resolve the registry anywhere with `laravel::resolve::<Breadcrumbs>().await?` or `Inject<Breadcrumbs>`.
#[derive(Debug, Clone, Copy, Default)]
pub struct BreadcrumbsServiceProvider {
    define: Option<fn(&mut Breadcrumbs)>,
}

impl BreadcrumbsServiceProvider {
    /// A provider that builds the registry by calling `define`.
    #[must_use]
    pub fn new(define: fn(&mut Breadcrumbs)) -> Self {
        Self { define: Some(define) }
    }
}

impl ServiceProvider for BreadcrumbsServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        let mut breadcrumbs = Breadcrumbs::new();

        if let Some(define) = self.define {
            define(&mut breadcrumbs);
        }

        app.instance(breadcrumbs);

        #[cfg(feature = "minijinja")]
        {
            app.middleware().web(|web| {
                web.append(crate::integration::view::RememberTrail);
            });
            app.views().minijinja(crate::integration::view::install);
        }
    }
}
