use serde_json::{Value, json};

use crate::trail::Trail;

pub(crate) fn build(trail: &Trail, base_url: Option<&str>) -> Value {
    let items: Vec<Value> = trail
        .iter()
        .enumerate()
        .map(|(index, crumb)| {
            let mut item = json!({
                "@type": "ListItem",
                "position": index + 1,
                "name": crumb.title,
            });

            if let Some(url) = &crumb.url
                && let Some(object) = item.as_object_mut()
            {
                object.insert("item".to_owned(), Value::String(absolute(url, base_url)));
            }

            item
        })
        .collect();

    json!({
        "@context": "https://schema.org",
        "@type": "BreadcrumbList",
        "itemListElement": items,
    })
}

fn absolute(url: &str, base_url: Option<&str>) -> String {
    match base_url {
        Some(base) if url.starts_with('/') && !url.starts_with("//") => {
            format!("{}{url}", base.trim_end_matches('/'))
        }
        _ => url.to_owned(),
    }
}

/// Wrap JSON-LD in a `<script type="application/ld+json">` element. `<`, `>` and `&` are written as
/// `\uXXXX` escapes so a title such as `</script>` cannot end the element early.
#[must_use]
pub fn json_ld_script(value: &Value) -> String {
    let json = serde_json::to_string(value).unwrap_or_else(|_| "{}".to_owned());
    let safe = json
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029");

    format!("<script type=\"application/ld+json\">{safe}</script>")
}
