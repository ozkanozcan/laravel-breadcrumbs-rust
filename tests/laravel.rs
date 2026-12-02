//! The Laravel Rust integration: provider, config, route bindings and the request extractor.
#![cfg(feature = "laravel")]

use laravel::foundation::ApplicationBuilder;
use laravel::http::Request;
use laravel::testing::prelude::*;
use laravel::view::Html;
use laravel_breadcrumbs::{
    BindsRoutes, Breadcrumbs, BreadcrumbsConfig, BreadcrumbsRequest, BreadcrumbsServiceProvider, CurrentTrail, Style,
};

pub async fn home(trail: CurrentTrail) -> Html {
    trail.html()
}

pub async fn posts_show(trail: CurrentTrail) -> Html {
    Html::raw(format!("{}{}", trail.html(), trail.json_ld_script()))
}

pub async fn about(request: Request) -> laravel::Result<String> {
    let trail = request.breadcrumbs().await?;

    Ok(trail
        .iter()
        .map(|crumb| crumb.title.clone())
        .collect::<Vec<_>>()
        .join(" > "))
}

pub async fn plain(trail: CurrentTrail) -> String {
    format!("crumbs={}", trail.len())
}

fn define(breadcrumbs: &mut Breadcrumbs) {
    breadcrumbs.define("home", |trail, _| {
        trail.push_url("Home", laravel::url::route(home, ()));
    });
    breadcrumbs.define("about", |trail, _| {
        trail.parent("home");
        trail.push_title("About");
    });
    breadcrumbs.define("post", |trail, params| {
        let id = params.string("post").unwrap_or_default();

        trail.parent("home");
        trail.push_title(format!("Post {id}"));
    });

    breadcrumbs.bind_uri("/", "home");
    breadcrumbs.bind_uri("/about", "about");
    breadcrumbs.bind_handler(posts_show, "post");
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(BreadcrumbsServiceProvider::new(define));
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", home);
                route.get("/about", about);
                route.get("/posts/{post}", posts_show);
                route.get("/plain", plain);
            });
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn the_registry_is_resolved_from_the_container(app: Application) -> laravel::Result<()> {
    let breadcrumbs = app.resolve::<Breadcrumbs>().await;

    assert!(breadcrumbs.exists("post"));
    assert_eq!(breadcrumbs.names(), ["about", "home", "post"]);

    Ok(())
}

#[laravel::test]
async fn a_route_bound_by_handler_gets_its_parameters_and_urls() {
    let app = create();
    let response = app.get("/posts/17").await;

    response
        .assert_ok()
        .assert_see("<li class=\"breadcrumb-item\"><a href=\"http://localhost\">Home</a></li>")
        .assert_see("<li class=\"breadcrumb-item active\" aria-current=\"page\">Post 17</li>")
        .assert_see("<script type=\"application/ld+json\">")
        .assert_see("\"@type\":\"BreadcrumbList\"")
        .assert_see("\"name\":\"Post 17\"");
}

#[laravel::test]
async fn a_route_bound_by_uri_works_through_the_request_helper() {
    let app = create();

    app.get("/about").await.assert_ok().assert_see("Home > About");
}

#[laravel::test]
async fn a_route_without_a_breadcrumb_has_an_empty_trail() {
    let app = create();

    app.get("/plain").await.assert_ok().assert_see("crumbs=0");
}

#[laravel::test]
async fn strict_mode_fails_for_a_route_without_a_breadcrumb() {
    let app = configure().with_env("BREADCRUMBS_STRICT", "true").create();

    app.get("/plain").await.assert_status(500);
    app.get("/about").await.assert_ok();
}

#[laravel::test]
async fn the_style_comes_from_the_environment() {
    let app = configure().with_env("BREADCRUMBS_STYLE", "tailwind").create();

    app.get("/posts/3")
        .await
        .assert_ok()
        .assert_see("<nav class=\"flex\" aria-label=\"breadcrumb\">")
        .assert_see("rtl:rotate-180");
}

#[laravel::test]
async fn an_unknown_style_is_an_error_not_a_silent_fallback() {
    let app = configure().with_env("BREADCRUMBS_STYLE", "foundation").create();

    app.get("/posts/3").await.assert_status(500);
}

#[laravel::test]
async fn the_last_crumb_can_be_linked_from_the_environment() {
    let app = configure()
        .with_env("BREADCRUMBS_LINK_CURRENT", "true")
        .with_env("BREADCRUMBS_ARIA_LABEL", "Trail")
        .create();

    app.get("/")
        .await
        .assert_ok()
        .assert_see("<li class=\"breadcrumb-item\"><a href=\"http://localhost\">Home</a></li>");
    app.get("/posts/3").await.assert_ok().assert_see("aria-label=\"Trail\"");
}

#[laravel::test]
async fn the_config_section_has_the_documented_defaults() {
    let app = create();
    let settings = app.config().section::<BreadcrumbsConfig>().clone();

    assert_eq!(settings.style, "bootstrap5");
    assert!(!settings.link_current);
    assert!(!settings.strict);
    assert_eq!(settings.html_options().expect("options").style, Style::Bootstrap5);
}
