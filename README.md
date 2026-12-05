# laravel-breadcrumbs

> Part of **OzSuite**, open-source packages for Laravel Rust by Özkan Özcan. A community package, not an official Laravel package. See [all OzSuite packages](https://github.com/ozkanozcan/laravel-rust-packages).

Breadcrumbs for [Laravel Rust](https://laravel.com/rust): define named breadcrumbs with parents and parameters,
generate the trail for the current route, and render it as Bootstrap 5 or Tailwind HTML and as a JSON-LD
`BreadcrumbList` for search engines. It is the counterpart of the PHP package
[`diglactic/laravel-breadcrumbs`](https://github.com/diglactic/laravel-breadcrumbs), and the core works without the
framework.

> **Beta notice.** Laravel Rust (`laravel-rust` 0.1.x and 0.2.x) is in beta and its API may change before 1.0. All framework
> code in this crate lives in the `integration` module behind the `laravel` feature, so a framework change only
> touches that layer. The core does not depend on the framework.

## Installation

```shell
cargo add laravel-breadcrumbs
```

Use only the core, without Laravel Rust:

```shell
cargo add laravel-breadcrumbs --no-default-features
```

## Define breadcrumbs

Laravel Rust has no package auto-discovery, so you register the provider with a function that defines your
breadcrumbs (diglactic's `routes/breadcrumbs.php`) in `src/app.rs`:

```rust
use laravel::Application;
use laravel_breadcrumbs::{BindsRoutes, Breadcrumbs, BreadcrumbsServiceProvider};

fn breadcrumbs(b: &mut Breadcrumbs) {
    b.define("home", |trail, _| {
        trail.push_url("Home", laravel::url::route(handlers::home, ()));
    });
    b.define("blog", |trail, _| {
        trail.parent("home");
        trail.push_url("Blog", laravel::url::route(handlers::blog, ()));
    });
    b.define("post", |trail, params| {
        trail.parent("blog");
        trail.push_title(format!("Post {}", params.string("post").unwrap_or_default()));
    });

    // Routes have no names in Laravel Rust: bind by handler or by URI pattern.
    b.bind_handler(handlers::home, "home");
    b.bind_handler(handlers::blog, "blog");
    b.bind_uri("/posts/{post}", "post");
}

Application::configure().with_providers(|providers| {
    providers.add(BreadcrumbsServiceProvider::new(breadcrumbs));
})
```

In a definition, `trail.parent(name)` starts with another breadcrumb, `trail.push(title, url)` adds a link,
`trail.push_title(title)` adds a crumb without a link (usually the current page), `trail.push_url(title, result)` takes
a fallible URL such as `laravel::url::route(..)` and `trail.data(key, value)` attaches data for custom templates.
`trail.parent_with(name, &Params)` passes parameters to the parent.

Definitions are synchronous. A route's path parameters arrive as strings in `params` (`params.string("post")`,
`params.parse::<i64>("post")`). To use data you loaded in the handler, generate the trail yourself and pass it as
`Params` (below).

## Render in a handler

```rust
use laravel_breadcrumbs::CurrentTrail;
use laravel::view::Html;

async fn show(trail: CurrentTrail) -> Html {
    Html::raw(format!("{}<h1>A post</h1>{}", trail.html(), trail.json_ld_script()))
}
```

`CurrentTrail` finds the breadcrumb bound to the matched route (handler first, then URI pattern) and passes the route
parameters. It derefs to the `Trail` and does not read the request body. In a handler that takes a `Request`, call
`request.breadcrumbs().await?` (trait `BreadcrumbsRequest`). A route without a breadcrumb renders an empty trail,
or fails when `BREADCRUMBS_STRICT=true`. Without a route, generate directly:

```rust
use laravel_breadcrumbs::{Breadcrumbs, Params};

let breadcrumbs = laravel::resolve::<Breadcrumbs>().await?;
let trail = breadcrumbs.generate("post", &Params::new().with("post", 7).with("title", post.title))?;
```

## Render in a template

With the `minijinja` feature the provider registers two functions for the framework's MiniJinja views. They render
the trail of the route the request matched, in the configured style, and return nothing when the page has no trail:

```html
<head>{{ breadcrumbs_json_ld() }}</head>
<main>
    {{ breadcrumbs() }}
    {# per call: {{ breadcrumbs(style="tailwind", link_current=true, aria_label="You are here") }} #}
</main>
```

The provider adds a small `web` middleware that works out the trail before the handler runs, because a view function
cannot see the request. Pages outside the `web` group (and error pages for unmatched routes) get an empty trail. In
strict mode (`BREADCRUMBS_STRICT=true`) a web route without a breadcrumb fails in that middleware. The output is
marked safe, so no `|safe` filter is needed. JSON-LD URLs are absolute, built from `APP_URL`.

## Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `BREADCRUMBS_STYLE` | `bootstrap5` | `bootstrap5` or `tailwind`. |
| `BREADCRUMBS_LINK_CURRENT` | `false` | Link the last crumb too. |
| `BREADCRUMBS_ARIA_LABEL` | `breadcrumb` | `aria-label` of the `<nav>`. |
| `BREADCRUMBS_STRICT` | `false` | Fail when the current route has no breadcrumb. |

To change one field in code, use `config.section_mut::<BreadcrumbsConfig>()` in `with_config`.

## Using the core without the framework

```rust
use laravel_breadcrumbs::{Breadcrumbs, HtmlOptions, Params, Style};

let mut breadcrumbs = Breadcrumbs::new();
breadcrumbs.define("home", |trail, _| { trail.push("Home", "/"); });
breadcrumbs.define("blog", |trail, _| { trail.parent("home"); trail.push("Blog", "/blog"); });

let trail = breadcrumbs.generate("blog", &Params::new())?;

let bootstrap = trail.html(&HtmlOptions::new(Style::Bootstrap5));
let tailwind = trail.html(&HtmlOptions::new(Style::Tailwind).link_current(true));
let json_ld = trail.json_ld_script(Some("https://example.com"));
```

Bootstrap 5 output is `nav > ol.breadcrumb > li.breadcrumb-item`, with `active` and `aria-current="page"` on the last
item. The Tailwind output follows Flowbite's breadcrumb with chevron separators. `Crumb` and `Trail` are `Serialize`,
so you can also build your own template or a JSON API from `trail.crumbs()` and `crumb.data`.

Titles and URLs are HTML-escaped, URLs other than relative, `http`, `https`, `mailto` and `tel` are not linked, and the
JSON-LD `<script>` escapes `<`, `>` and `&` so a title cannot close it. JSON-LD URLs are made absolute with the base URL
you pass (`CurrentTrail` uses the application's URL).

A complete example is in [`examples/breadcrumbs.rs`](examples/breadcrumbs.rs).

## Feature flags

| Feature | Default | Effect |
| --- | --- | --- |
| `laravel` | yes | The `integration` module: config, provider, route bindings, `CurrentTrail`. |
| `minijinja` | yes | `breadcrumbs()` and `breadcrumbs_json_ld()` template functions (needs `laravel`). |

## Testing

```shell
cargo test
cargo test --no-default-features
```

The core is covered by pure unit tests; the integration by feature tests through the framework's own test application.

## OzSuite packages

OzSuite is a family of open-source packages for Laravel Rust, maintained by Özkan Özcan. The full, up-to-date list lives at [ozkanozcan/laravel-rust-packages](https://github.com/ozkanozcan/laravel-rust-packages).

## Support and custom work

This package is built and maintained by [Özkan Özcan](https://ozkanozcan.com). See it running in the
[live demo](https://rustdemo.ozkanozcan.com).

Need a fix sooner, a custom feature, a port of another Laravel package, or a project moved to Laravel Rust?
[Hire me](https://ozkanozcan.com/laravel-rust/?utm_source=github&utm_medium=readme&utm_campaign=laravel-breadcrumbs-rust): I reply within one working day.

## License

MIT. See [LICENSE](LICENSE).
