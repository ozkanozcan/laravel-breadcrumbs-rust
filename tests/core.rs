//! Definitions, parents, parameters, HTML templates and JSON-LD, without the framework.

use laravel_breadcrumbs::{Breadcrumbs, Error, HtmlOptions, Params, Style, json_ld_script};
use serde_json::json;

fn registry() -> Breadcrumbs {
    let mut breadcrumbs = Breadcrumbs::new();

    breadcrumbs.define("home", |trail, _| {
        trail.push("Home", "/");
    });
    breadcrumbs.define("blog", |trail, _| {
        trail.parent("home");
        trail.push("Blog", "/blog");
    });
    breadcrumbs.define("category", |trail, params| {
        let slug = params.string("slug").unwrap_or_default();

        trail.parent("blog");
        trail.push(format!("Category {slug}"), format!("/blog/{slug}"));
    });
    breadcrumbs.define("post", |trail, params| {
        let slug = params.string("category").unwrap_or_default();
        let id: i64 = params.parse("id").unwrap_or_default();

        trail.parent_with("category", &Params::new().with("slug", &slug));
        trail.push_title(params.string("title").unwrap_or_else(|| format!("Post {id}")));
        trail.data("id", id);
    });

    breadcrumbs
}

fn titles(trail: &laravel_breadcrumbs::Trail) -> Vec<&str> {
    trail.iter().map(|crumb| crumb.title.as_str()).collect()
}

#[test]
fn a_trail_runs_from_the_root_through_the_parents() {
    let trail = registry()
        .generate("post", &Params::new().with("category", "rust").with("id", 5))
        .expect("trail");

    assert_eq!(titles(&trail), ["Home", "Blog", "Category rust", "Post 5"]);
    assert_eq!(trail[2].url.as_deref(), Some("/blog/rust"));
    assert_eq!(trail.current().and_then(|crumb| crumb.url.clone()), None);
    assert_eq!(trail.current().map(|crumb| crumb.data["id"].clone()), Some(json!(5)));
}

#[test]
fn route_style_string_parameters_convert_to_numbers() {
    let trail = registry()
        .generate("post", &Params::from_pairs([("category", "go"), ("id", "42")]))
        .expect("trail");

    assert_eq!(trail.current().map(|crumb| crumb.title.as_str()), Some("Post 42"));
}

#[test]
fn unknown_names_and_unknown_parents_fail() {
    let mut breadcrumbs = registry();

    breadcrumbs.define("orphan", |trail, _| {
        trail.parent("missing");
        trail.push("Orphan", "/o");
    });

    assert_eq!(
        breadcrumbs.generate("nope", &Params::new()),
        Err(Error::NotDefined("nope".to_owned()))
    );
    assert_eq!(
        breadcrumbs.generate("orphan", &Params::new()),
        Err(Error::NotDefined("missing".to_owned()))
    );
    assert!(breadcrumbs.exists("home"));
    assert!(!breadcrumbs.exists("nope"));
    assert_eq!(breadcrumbs.names(), ["blog", "category", "home", "orphan", "post"]);
}

#[test]
fn a_parent_loop_is_an_error_not_a_stack_overflow() {
    let mut breadcrumbs = Breadcrumbs::new();

    breadcrumbs.define("a", |trail, _| {
        trail.parent("b");
        trail.push("A", "/a");
    });
    breadcrumbs.define("b", |trail, _| {
        trail.parent("a");
        trail.push("B", "/b");
    });

    assert!(matches!(
        breadcrumbs.generate("a", &Params::new()),
        Err(Error::TooDeep(_))
    ));
}

#[test]
fn a_failed_url_is_reported_as_a_definition_error() {
    let mut breadcrumbs = Breadcrumbs::new();

    breadcrumbs.define("bad", |trail, _| {
        trail.push_url("Bad", Err::<String, _>("the route has no URL"));
    });

    assert_eq!(
        breadcrumbs.generate("bad", &Params::new()),
        Err(Error::Definition("the route has no URL".to_owned()))
    );
}

#[test]
fn bootstrap_html_marks_the_current_page() {
    let trail = registry()
        .generate("post", &Params::new().with("category", "rust").with("id", 5))
        .expect("trail");

    assert_eq!(
        trail.html(&HtmlOptions::new(Style::Bootstrap5)),
        "<nav aria-label=\"breadcrumb\"><ol class=\"breadcrumb\">\
<li class=\"breadcrumb-item\"><a href=\"/\">Home</a></li>\
<li class=\"breadcrumb-item\"><a href=\"/blog\">Blog</a></li>\
<li class=\"breadcrumb-item\"><a href=\"/blog/rust\">Category rust</a></li>\
<li class=\"breadcrumb-item active\" aria-current=\"page\">Post 5</li></ol></nav>"
    );
}

#[test]
fn the_last_crumb_can_be_linked() {
    let trail = registry().generate("blog", &Params::new()).expect("trail");
    let html = trail.html(&HtmlOptions::new(Style::Bootstrap5).link_current(true));

    assert!(html.contains("<li class=\"breadcrumb-item\"><a href=\"/blog\">Blog</a></li></ol>"));
    assert!(!html.contains("active"));
}

#[test]
fn tailwind_html_has_separators_and_aria_current() {
    let trail = registry().generate("blog", &Params::new()).expect("trail");
    let html = trail.html(&HtmlOptions::new(Style::Tailwind));

    assert!(html.starts_with("<nav class=\"flex\" aria-label=\"breadcrumb\"><ol class=\"inline-flex items-center"));
    assert!(html.contains("<li class=\"inline-flex items-center\"><a href=\"/\""));
    assert!(html.contains("<li aria-current=\"page\"><div class=\"flex items-center\"><svg"));
    assert!(html.contains("<span class=\"text-sm font-medium text-gray-500 dark:text-gray-400\">Blog</span>"));
    assert_eq!(html.matches("<svg").count(), 1);
}

#[test]
fn an_empty_trail_renders_nothing() {
    let trail = laravel_breadcrumbs::Trail::default();

    assert_eq!(trail.html(&HtmlOptions::default()), "");
}

#[test]
fn titles_and_urls_are_escaped_and_script_urls_are_not_linked() {
    let mut breadcrumbs = Breadcrumbs::new();

    breadcrumbs.define("evil", |trail, _| {
        trail.push("<b>\"Tom\" & 'Jerry'</b>", "/a?x=1&y=\"2\"");
        trail.push("JS", "  JaVaScRiPt:alert(1)");
        trail.push("Data", "data:text/html,<script>");
        trail.push("Tab", "java\tscript:alert(1)");
        trail.push("Mail", "mailto:a@example.com");
        trail.push_title("end");
    });

    let trail = breadcrumbs.generate("evil", &Params::new()).expect("trail");

    for style in [Style::Bootstrap5, Style::Tailwind] {
        let html = trail.html(&HtmlOptions::new(style));

        assert!(
            html.contains("&lt;b&gt;&quot;Tom&quot; &amp; &#39;Jerry&#39;&lt;/b&gt;"),
            "{style:?}"
        );
        assert!(html.contains("href=\"/a?x=1&amp;y=&quot;2&quot;\""), "{style:?}");
        assert!(!html.to_lowercase().contains("href=\"  javascript"), "{style:?}");
        assert!(!html.contains("alert(1)\""), "{style:?}");
        assert!(!html.contains("href=\"data:"), "{style:?}");
        assert!(html.contains("href=\"mailto:a@example.com\""), "{style:?}");
        assert!(!html.contains("<b>"), "{style:?}");
    }
}

#[test]
fn style_names_parse() {
    assert_eq!("bootstrap5".parse::<Style>(), Ok(Style::Bootstrap5));
    assert_eq!("Tailwind".parse::<Style>(), Ok(Style::Tailwind));
    assert_eq!(
        "foundation".parse::<Style>(),
        Err(Error::UnknownStyle("foundation".to_owned()))
    );
}

#[test]
fn json_ld_is_a_breadcrumb_list_with_absolute_urls() {
    let trail = registry()
        .generate("post", &Params::new().with("category", "rust").with("id", 5))
        .expect("trail");

    assert_eq!(
        trail.json_ld(Some("https://example.com/")),
        json!({
            "@context": "https://schema.org",
            "@type": "BreadcrumbList",
            "itemListElement": [
                { "@type": "ListItem", "position": 1, "name": "Home", "item": "https://example.com/" },
                { "@type": "ListItem", "position": 2, "name": "Blog", "item": "https://example.com/blog" },
                { "@type": "ListItem", "position": 3, "name": "Category rust", "item": "https://example.com/blog/rust" },
                { "@type": "ListItem", "position": 4, "name": "Post 5" }
            ]
        })
    );
}

#[test]
fn json_ld_keeps_absolute_urls_and_works_without_a_base() {
    let mut breadcrumbs = Breadcrumbs::new();

    breadcrumbs.define("x", |trail, _| {
        trail.push("Abs", "https://other.example/x");
        trail.push("Rel", "/rel");
        trail.push("Proto", "//cdn.example/y");
    });

    let value = breadcrumbs.generate("x", &Params::new()).expect("trail").json_ld(None);

    assert_eq!(value["itemListElement"][1]["item"], "/rel");

    let value = breadcrumbs
        .generate("x", &Params::new())
        .expect("trail")
        .json_ld(Some("https://example.com"));

    assert_eq!(value["itemListElement"][0]["item"], "https://other.example/x");
    assert_eq!(value["itemListElement"][1]["item"], "https://example.com/rel");
    assert_eq!(value["itemListElement"][2]["item"], "//cdn.example/y");
}

#[test]
fn the_script_element_cannot_be_closed_early() {
    let mut breadcrumbs = Breadcrumbs::new();

    breadcrumbs.define("x", |trail, _| {
        trail.push_title("</script><script>alert(1)</script> & more");
    });

    let script = breadcrumbs
        .generate("x", &Params::new())
        .expect("trail")
        .json_ld_script(None);

    assert!(script.starts_with("<script type=\"application/ld+json\">"));
    assert!(script.ends_with("</script>"));
    assert_eq!(script.matches("</script>").count(), 1);
    assert!(script.contains("\\u003c/script\\u003e"));

    let inner = script
        .trim_start_matches("<script type=\"application/ld+json\">")
        .trim_end_matches("</script>");
    let parsed: serde_json::Value = serde_json::from_str(inner).expect("valid JSON");

    assert_eq!(
        parsed["itemListElement"][0]["name"],
        "</script><script>alert(1)</script> & more"
    );
    assert_eq!(json_ld_script(&json!({})).matches("<script").count(), 1);
}

#[test]
fn params_convert_values() {
    let params = Params::new()
        .with("n", 5)
        .with("s", "7")
        .with("b", true)
        .with("t", "text");

    assert_eq!(params.string("n").as_deref(), Some("5"));
    assert_eq!(params.string("b").as_deref(), Some("true"));
    assert_eq!(params.parse::<i64>("s"), Some(7));
    assert_eq!(params.parse::<u8>("n"), Some(5));
    assert_eq!(params.parse::<i64>("t"), None);
    assert_eq!(params.parse::<i64>("missing"), None);
    assert!(params.contains("t"));
}

#[test]
fn a_trail_serializes_for_json_apis() {
    let trail = registry().generate("blog", &Params::new()).expect("trail");
    let value = serde_json::to_value(&trail).expect("json");

    assert_eq!(value[1]["title"], "Blog");
    assert_eq!(value[1]["url"], "/blog");
}
