use std::fmt::Write;
use std::str::FromStr;

use crate::error::Error;
use crate::trail::{Crumb, Trail};

/// The built-in HTML templates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Style {
    /// Bootstrap 5: `nav > ol.breadcrumb > li.breadcrumb-item`.
    #[default]
    Bootstrap5,
    /// Tailwind CSS utility classes with chevron separators, as in Flowbite's breadcrumb.
    Tailwind,
}

impl FromStr for Style {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "bootstrap5" | "bootstrap" | "bootstrap-5" => Ok(Self::Bootstrap5),
            "tailwind" | "tailwindcss" => Ok(Self::Tailwind),
            _ => Err(Error::UnknownStyle(value.to_owned())),
        }
    }
}

/// How a trail is rendered to HTML.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HtmlOptions {
    /// The template.
    pub style: Style,
    /// Link the last crumb too. By default the current page is plain text, as Bootstrap recommends.
    pub link_current: bool,
    /// The `aria-label` of the `<nav>`.
    pub aria_label: String,
}

impl Default for HtmlOptions {
    fn default() -> Self {
        Self {
            style: Style::default(),
            link_current: false,
            aria_label: "breadcrumb".to_owned(),
        }
    }
}

impl HtmlOptions {
    /// Options for a style, otherwise default.
    #[must_use]
    pub fn new(style: Style) -> Self {
        Self {
            style,
            ..Self::default()
        }
    }

    /// Link the last crumb as well.
    #[must_use]
    pub fn link_current(mut self, link: bool) -> Self {
        self.link_current = link;

        self
    }

    /// Change the `aria-label`.
    #[must_use]
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = label.into();

        self
    }
}

pub(crate) fn render(trail: &Trail, options: &HtmlOptions) -> String {
    if trail.is_empty() {
        return String::new();
    }

    match options.style {
        Style::Bootstrap5 => bootstrap(trail, options),
        Style::Tailwind => tailwind(trail, options),
    }
}

fn bootstrap(trail: &Trail, options: &HtmlOptions) -> String {
    let mut html = format!(
        "<nav aria-label=\"{}\"><ol class=\"breadcrumb\">",
        escape(&options.aria_label)
    );
    let last = trail.len() - 1;

    for (index, crumb) in trail.iter().enumerate() {
        let is_last = index == last;

        match link(crumb, is_last, options) {
            Some(url) => {
                let _ = write!(
                    html,
                    "<li class=\"breadcrumb-item\"><a href=\"{}\">{}</a></li>",
                    escape(url),
                    escape(&crumb.title)
                );
            }
            None if is_last => {
                let _ = write!(
                    html,
                    "<li class=\"breadcrumb-item active\" aria-current=\"page\">{}</li>",
                    escape(&crumb.title)
                );
            }
            None => {
                let _ = write!(html, "<li class=\"breadcrumb-item\">{}</li>", escape(&crumb.title));
            }
        }
    }

    html.push_str("</ol></nav>");

    html
}

const CHEVRON: &str = "<svg class=\"rtl:rotate-180 w-3 h-3 text-gray-400 mx-1\" aria-hidden=\"true\" \
xmlns=\"http://www.w3.org/2000/svg\" fill=\"none\" viewBox=\"0 0 6 10\"><path stroke=\"currentColor\" \
stroke-linecap=\"round\" stroke-linejoin=\"round\" stroke-width=\"2\" d=\"m1 9 4-4-4-4\"/></svg>";

const LINK_CLASS: &str =
    "text-sm font-medium text-gray-700 hover:text-blue-600 dark:text-gray-400 dark:hover:text-white";
const TEXT_CLASS: &str = "text-sm font-medium text-gray-500 dark:text-gray-400";

fn tailwind(trail: &Trail, options: &HtmlOptions) -> String {
    let mut html = format!(
        "<nav class=\"flex\" aria-label=\"{}\"><ol class=\"inline-flex items-center space-x-1 md:space-x-2 rtl:space-x-reverse\">",
        escape(&options.aria_label)
    );
    let last = trail.len() - 1;

    for (index, crumb) in trail.iter().enumerate() {
        let is_last = index == last;
        let inner = match link(crumb, is_last, options) {
            Some(url) => format!(
                "<a href=\"{}\" class=\"{LINK_CLASS}\">{}</a>",
                escape(url),
                escape(&crumb.title)
            ),
            None => format!("<span class=\"{TEXT_CLASS}\">{}</span>", escape(&crumb.title)),
        };
        let current = if is_last { " aria-current=\"page\"" } else { "" };

        if index == 0 {
            let _ = write!(html, "<li class=\"inline-flex items-center\"{current}>{inner}</li>");
        } else {
            let _ = write!(
                html,
                "<li{current}><div class=\"flex items-center\">{CHEVRON}{inner}</div></li>"
            );
        }
    }

    html.push_str("</ol></nav>");

    html
}

/// The URL to link a crumb to, or `None` for plain text.
fn link<'a>(crumb: &'a Crumb, is_last: bool, options: &HtmlOptions) -> Option<&'a str> {
    if is_last && !options.link_current {
        return None;
    }

    crumb.url.as_deref().filter(|url| is_safe_url(url))
}

/// Allow relative URLs and `http`, `https`, `mailto` and `tel`; refuse `javascript:`, `data:` and friends.
fn is_safe_url(url: &str) -> bool {
    // Browsers ignore leading whitespace and control characters, and tabs or newlines inside the scheme.
    let cleaned: String = url
        .trim_start_matches(|c: char| c.is_whitespace() || c.is_control())
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect();

    let scheme_end = cleaned.find([':', '/', '?', '#']);

    match scheme_end {
        Some(index) if cleaned.as_bytes()[index] == b':' => {
            let scheme = cleaned[..index].to_ascii_lowercase();

            matches!(scheme.as_str(), "http" | "https" | "mailto" | "tel")
        }
        _ => true,
    }
}

pub(crate) fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());

    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }

    escaped
}
