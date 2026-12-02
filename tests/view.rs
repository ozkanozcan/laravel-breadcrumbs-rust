//! The `breadcrumbs()` and `breadcrumbs_json_ld()` template functions.
#![cfg(feature = "minijinja")]

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel::view::{View, view};
use laravel_breadcrumbs::{BindsRoutes, Breadcrumbs, BreadcrumbsServiceProvider};

async fn home() -> View {
    view("crumbs::page", ())
}

async fn about() -> View {
    view("crumbs::page", ())
}

async fn custom() -> View {
    view("crumbs::custom", ())
}

async fn broken() -> View {
    view("crumbs::broken", ())
}

async fn unbound() -> View {
    view("crumbs::page", ())
}

fn define(breadcrumbs: &mut Breadcrumbs) {
    breadcrumbs.define("home", |trail, _| {
        trail.push("Home", "/");
    });
    breadcrumbs.define("about", |trail, _| {
        trail.parent("home");
        trail.push_title("About <us>");
    });

    breadcrumbs.bind_handler(home, "home");
    breadcrumbs.bind_handler(about, "about");
    breadcrumbs.bind_handler(custom, "about");
    breadcrumbs.bind_handler(broken, "about");
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(BreadcrumbsServiceProvider::new(define));
        })
        .with_views(|views, _| {
            views.namespace("crumbs", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/views"));
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", home);
                route.get("/about", about);
                route.get("/custom", custom);
                route.get("/broken", broken);
                route.get("/unbound", unbound);
            });
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn the_functions_render_the_trail_of_the_current_route(app: Application) {
    let page = app.get("/about").await;

    page.assert_ok();
    let html = page.text();

    assert!(html.contains(r#"<ol class="breadcrumb">"#), "{html}");
    assert!(html.contains(r#"<a href="/">Home</a>"#), "{html}");
    assert!(html.contains("About &lt;us&gt;"), "the title is escaped: {html}");
    assert!(html.contains(r#"<script type="application/ld+json">"#), "{html}");
    assert!(html.contains(r#""@type":"BreadcrumbList""#), "{html}");
    assert!(!html.contains("&lt;nav"), "the markup is not escaped again: {html}");
}

#[laravel::test(app = create)]
async fn a_page_without_a_breadcrumb_renders_nothing(app: Application) {
    let html = app.get("/unbound").await.text();

    assert!(!html.contains("breadcrumb"), "{html}");
    assert!(!html.contains("ld+json"), "{html}");
}

#[tokio::test]
async fn the_config_chooses_the_style() {
    let app = configure().with_envs([("BREADCRUMBS_STYLE", "tailwind")]).create();
    let html = app.get("/about").await.text();

    assert!(!html.contains(r#"class="breadcrumb""#), "{html}");
    assert!(html.contains(r#"<nav class="flex""#), "{html}");
}

#[laravel::test(app = create)]
async fn keyword_arguments_override_the_configuration(app: Application) {
    let html = app.get("/custom").await.text();

    assert!(html.contains(r#"aria-label="You are here""#), "{html}");
    assert!(
        html.contains(r#"<nav class="flex""#),
        "the style argument beats the configured bootstrap5: {html}"
    );
    assert!(html.contains(r#"<a href="/""#), "{html}");
}

#[laravel::test(app = create)]
async fn an_unknown_style_fails_the_render(app: Application) {
    app.get("/broken").await.assert_status(500);
}
