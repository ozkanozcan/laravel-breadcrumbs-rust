//! Defines breadcrumbs, generates a trail and prints the HTML and JSON-LD. No framework needed.
//!
//! ```shell
//! cargo run --example breadcrumbs
//! ```

use laravel_breadcrumbs::{Breadcrumbs, HtmlOptions, Params, Style};

fn main() -> laravel_breadcrumbs::Result<()> {
    let mut breadcrumbs = Breadcrumbs::new();

    breadcrumbs.define("home", |trail, _| {
        trail.push("Home", "/");
    });
    breadcrumbs.define("blog", |trail, _| {
        trail.parent("home");
        trail.push("Blog", "/blog");
    });
    breadcrumbs.define("post", |trail, params| {
        let slug = params.string("slug").unwrap_or_default();

        trail.parent("blog");
        trail.push_title(params.string("title").unwrap_or(slug));
    });

    let trail = breadcrumbs.generate(
        "post",
        &Params::new().with("slug", "hello-world").with("title", "Hello world"),
    )?;

    println!("{}", trail.html(&HtmlOptions::new(Style::Bootstrap5)));
    println!("{}", trail.html(&HtmlOptions::new(Style::Tailwind)));
    println!("{}", trail.json_ld_script(Some("https://example.com")));

    Ok(())
}
