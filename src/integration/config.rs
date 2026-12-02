use ::laravel::config::Section;

use crate::error::Result;
use crate::render::{HtmlOptions, Style};

/// The `breadcrumbs` configuration section, read from the environment (`config/breadcrumbs.php`).
///
/// Override single fields in `src/app.rs` with
/// `config.section_mut::<BreadcrumbsConfig>().link_current = true`.
#[derive(Debug, Clone, Section)]
pub struct BreadcrumbsConfig {
    /// HTML template: `bootstrap5` or `tailwind`.
    #[env("BREADCRUMBS_STYLE", default = "bootstrap5")]
    pub style: String,
    /// Link the last crumb too (diglactic's `current-route` behaviour is plain text).
    #[env("BREADCRUMBS_LINK_CURRENT", default = false)]
    pub link_current: bool,
    /// `aria-label` of the `<nav>` element.
    #[env("BREADCRUMBS_ARIA_LABEL", default = "breadcrumb")]
    pub aria_label: String,
    /// Fail when the current route has no breadcrumb, instead of rendering nothing. This is the
    /// opposite default of diglactic's exceptions, which are on unless you turn them off.
    #[env("BREADCRUMBS_STRICT", default = false)]
    pub strict: bool,
}

impl BreadcrumbsConfig {
    /// The HTML options for this configuration.
    ///
    /// # Errors
    ///
    /// [`crate::Error::UnknownStyle`] when `BREADCRUMBS_STYLE` is not a known style.
    pub fn html_options(&self) -> Result<HtmlOptions> {
        Ok(HtmlOptions {
            style: self.style.parse::<Style>()?,
            link_current: self.link_current,
            aria_label: self.aria_label.clone(),
        })
    }
}
