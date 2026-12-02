//! Rendering a [`Trail`](crate::Trail): HTML templates and JSON-LD.

mod html;
mod json_ld;

pub use html::{HtmlOptions, Style};
pub use json_ld::json_ld_script;

use serde_json::Value;

use crate::trail::Trail;

impl Trail {
    /// Render the trail as an HTML `<nav>` with the given options. An empty trail renders as an
    /// empty string. Titles and URLs are escaped; URLs with a script scheme are not linked.
    #[must_use]
    pub fn html(&self, options: &HtmlOptions) -> String {
        html::render(self, options)
    }

    /// The trail as a schema.org `BreadcrumbList`.
    ///
    /// Relative URLs are made absolute with `base_url` (such as `https://example.com`) because
    /// schema.org items should be absolute; without a base they stay as they are.
    #[must_use]
    pub fn json_ld(&self, base_url: Option<&str>) -> Value {
        json_ld::build(self, base_url)
    }

    /// The JSON-LD as a `<script type="application/ld+json">` element, safe to place in HTML.
    #[must_use]
    pub fn json_ld_script(&self, base_url: Option<&str>) -> String {
        json_ld::json_ld_script(&self.json_ld(base_url))
    }
}
