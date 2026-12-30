//! The live fingerprint panel and the inline scripts a post can opt into.
//!
//! A post names a script in its frontmatter (`script: fingerprint`); the build
//! inlines the matching file into that page and publishes nothing. The source
//! lives under `static/scripts/`, is skipped by the static copy, and is
//! embedded at compile time so a missing file is a build error rather than a
//! page that silently does nothing.
//!
//! The table below is the same idea in markup: one row per datapoint, one
//! column for what a website can read, one for what Umber Finch's report
//! covered, one for whether ordinary desktop software asks for it too. The
//! `<FingerprintTable />` component renders it as HTML on the page and as a
//! pipe table in the markdown twin, so the twin carries the comparison without
//! carrying the markup.

use crate::html::escape;

/// Script names a post's frontmatter may carry.
pub const NAMES: [&str; 1] = ["fingerprint"];

/// The source for a named script, or `None` when the name is unknown.
pub fn source(name: &str) -> Option<&'static str> {
    match name {
        "fingerprint" => Some(include_str!("../static/scripts/fingerprint.js")),
        _ => None,
    }
}

/// One row of the comparison.
struct Row {
    label: &'static str,
    /// The `data-k` key the script fills, or `None` for a value a page cannot read.
    key: Option<&'static str>,
    /// What the value cell says before, or without, the script.
    placeholder: &'static str,
    /// How a website gets it: `server`, `CSS`, `script`, or `no`.
    web: &'static str,
    /// Whether the 136-field report covered it: `yes`, `no`, or `unknown`.
    umber: &'static str,
    /// Whether ordinary desktop software asks for it too: `routine`, `some`,
    /// `rare`, or `none` when the datapoint only exists in a browser.
    apps: &'static str,
}

const SERVER: &str = "sent with the request; a page cannot read it";
const NATIVE: &str = "not reachable from a page";
const SCRIPT: &str = "needs script";

const fn row(
    label: &'static str,
    key: Option<&'static str>,
    placeholder: &'static str,
    web: &'static str,
    umber: &'static str,
    apps: &'static str,
) -> Row {
    Row { label, key, placeholder, web, umber, apps }
}

const GROUPS: [(&str, &[Row]); 4] = [
    (
        "What the server has before the page is drawn",
        &[
            row("IP address", None, SERVER, "server", "yes", "routine"),
            row("User-Agent", None, SERVER, "server", "no", "routine"),
            row("Accept-Language", None, SERVER, "server", "yes", "routine"),
            row("Accept-Encoding", None, SERVER, "server", "no", "routine"),
            row("TLS handshake fingerprint", None, SERVER, "server", "no", "routine"),
            row("Referrer", None, SERVER, "server", "no", "none"),
        ],
    ),
    (
        "What CSS answers without a script",
        &[
            row("Color scheme", Some("scheme"), SCRIPT, "CSS", "no", "none"),
            row("Reduced motion", Some("motion"), SCRIPT, "CSS", "no", "none"),
            row("Contrast preference", Some("contrast"), SCRIPT, "CSS", "no", "none"),
            row("Forced colors", Some("forced"), SCRIPT, "CSS", "no", "none"),
            row("Pointer and hover", Some("pointer"), SCRIPT, "CSS", "no", "none"),
            row("Color gamut", Some("gamut"), SCRIPT, "CSS", "no", "none"),
            row("Display mode", Some("display"), SCRIPT, "CSS", "no", "none"),
            row("Pixel ratio", Some("dpr"), SCRIPT, "CSS", "no", "none"),
            row("Viewport", Some("viewport"), SCRIPT, "CSS", "no", "none"),
            row("Color depth", Some("depth"), SCRIPT, "script", "no", "none"),
        ],
    ),
    (
        "What a script reads",
        &[
            row("Browser", Some("ua"), SCRIPT, "script", "no", "none"),
            row("Platform", Some("platform"), SCRIPT, "script", "no", "routine"),
            row("CPU architecture", Some("arch"), SCRIPT, "script", "yes", "routine"),
            row("Languages", Some("lang"), SCRIPT, "script", "yes", "routine"),
            row("Timezone", Some("tz"), SCRIPT, "script", "yes", "routine"),
            row("Screen", Some("screen"), SCRIPT, "script", "yes", "routine"),
            row("CPU cores", Some("cores"), SCRIPT, "script", "yes", "routine"),
            row("Device memory", Some("memory"), SCRIPT, "script", "yes", "routine"),
            row("GPU renderer", Some("gpu"), SCRIPT, "script", "yes", "routine"),
            row("Canvas hash", Some("canvas"), SCRIPT, "script", "no", "none"),
            row("Audio hash", Some("audio"), SCRIPT, "script", "no", "none"),
            row("Installed fonts", Some("fonts"), SCRIPT, "script", "unknown", "none"),
            row("Touch points", Some("touch"), SCRIPT, "script", "no", "none"),
            row("Cookies enabled", Some("cookies"), SCRIPT, "script", "no", "none"),
            row("Do Not Track / GPC", Some("dnt"), SCRIPT, "script", "no", "none"),
            row("Plugins", Some("plugins"), SCRIPT, "script", "no", "none"),
            row("PDF viewer", Some("pdf"), SCRIPT, "script", "no", "none"),
            row("Speech voices", Some("voices"), SCRIPT, "script", "no", "none"),
            row("Storage quota", Some("storage"), SCRIPT, "script", "yes", "some"),
            row("Battery", Some("battery"), SCRIPT, "script", "yes", "some"),
            row("Network type", Some("net"), SCRIPT, "script", "yes", "routine"),
            row("Media devices", Some("devices"), SCRIPT, "script", "yes", "some"),
            row("Permission states", Some("permissions"), SCRIPT, "script", "no", "none"),
            row("WebRTC address", Some("rtc"), SCRIPT, "script", "yes", "routine"),
            row("Ad blocker", Some("adblock"), SCRIPT, "script", "no", "none"),
        ],
    ),
    (
        "What only a native app reaches",
        &[
            row("TPM endorsement keys", None, NATIVE, "no", "yes", "some"),
            row("Disk encryption", None, NATIVE, "no", "yes", "some"),
            row("Antivirus state", None, NATIVE, "no", "yes", "some"),
            row("Secure Boot", None, NATIVE, "no", "yes", "some"),
            row("Loaded libraries vs known tools", None, NATIVE, "no", "yes", "some"),
            row("Hosts file entries", None, NATIVE, "no", "yes", "rare"),
            row("Listening TCP ports", None, NATIVE, "no", "yes", "some"),
            row("Remote-access services", None, NATIVE, "no", "yes", "some"),
            row("Domain or Entra join", None, NATIVE, "no", "yes", "some"),
            row("Machine GUID and install date", None, NATIVE, "no", "yes", "routine"),
            row("Screen lock state", None, NATIVE, "no", "yes", "rare"),
            row("Keyboard and mouse activity", None, NATIVE, "no", "yes", "rare"),
            row("Virtual machine detection", None, NATIVE, "no", "yes", "some"),
            row("Administrator token and user name", None, NATIVE, "no", "yes", "routine"),
            row("Proxy and VPN software", None, NATIVE, "no", "yes", "some"),
        ],
    ),
];

/// The panel as HTML: the table the script fills in.
pub fn table_html() -> String {
    let mut out = String::new();
    out.push_str("<div class=\"fp\" role=\"region\" aria-label=\"Fingerprint comparison\" tabindex=\"0\"><table class=\"fp__table\">");
    out.push_str("<caption>The live column is read from your browser by one script on this page. That script sends nothing. The last column is a category judgement, explained below the table.</caption>");
    out.push_str("<thead><tr><th scope=\"col\">Datapoint</th><th scope=\"col\">Your value</th><th scope=\"col\">A website</th><th scope=\"col\">Umber Finch</th><th scope=\"col\">In desktop apps</th></tr></thead><tbody>");
    for (group, rows) in GROUPS {
        out.push_str(&format!(
            "<tr class=\"fp__group\"><td colspan=\"5\">{}</td></tr>",
            escape(group)
        ));
        for row in rows {
            let value = match row.key {
                Some(key) => format!(
                    "<td class=\"fp__v\" data-k=\"{}\">{}</td>",
                    escape(key),
                    escape(row.placeholder)
                ),
                None => format!("<td class=\"fp__v\">{}</td>", escape(row.placeholder)),
            };
            out.push_str(&format!(
                "<tr><th scope=\"row\">{}</th>{}<td><span class=\"fp__tag fp__tag--web-{}\">{}</span></td><td><span class=\"fp__tag fp__tag--{}\">{}</span></td><td><span class=\"fp__tag fp__tag--apps-{}\">{}</span></td></tr>",
                escape(row.label),
                value,
                escape(row.web),
                escape(row.web),
                escape(row.umber),
                escape(row.umber),
                escape(row.apps),
                escape(row.apps)
            ));
        }
    }
    out.push_str("</tbody></table></div>");
    out
}

/// The same comparison as a pipe table, for the markdown twin and `llms-full.txt`.
pub fn table_markdown() -> String {
    let mut out = String::from("| Datapoint | A website | Umber Finch | In desktop apps |\n| --- | --- | --- | --- |\n");
    for (group, rows) in GROUPS {
        out.push_str(&format!("| **{}** | | | |\n", group));
        for row in rows {
            out.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                row.label, row.web, row.umber, row.apps
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_named_script_resolves() {
        for name in NAMES {
            assert!(source(name).is_some_and(|s| !s.is_empty()), "{name} has no source");
        }
    }

    #[test]
    fn an_unknown_name_is_none() {
        assert!(source("nope").is_none());
    }

    #[test]
    fn the_fingerprint_script_never_touches_the_network() {
        let src = source("fingerprint").unwrap();
        for forbidden in [
            "fetch(",
            "XMLHttpRequest",
            "sendBeacon",
            "WebSocket",
            "EventSource",
            "import(",
            "new Image",
            "src=",
            "href=",
            "<a ",
            "postMessage",
        ] {
            assert!(!src.contains(forbidden), "fingerprint.js contains `{forbidden}`");
        }
    }

    #[test]
    fn every_key_in_the_table_has_a_cell_the_script_can_fill() {
        let script = source("fingerprint").unwrap();
        for (_, rows) in GROUPS {
            for row in rows {
                if let Some(key) = row.key {
                    assert!(
                        script.contains(&format!("put(\"{key}\"")),
                        "the script never writes `{key}`"
                    );
                }
            }
        }
    }

    #[test]
    fn the_table_marks_every_keyed_row_with_its_data_attribute() {
        let html = table_html();
        for (_, rows) in GROUPS {
            for row in rows {
                if let Some(key) = row.key {
                    assert!(html.contains(&format!("data-k=\"{key}\"")), "missing {key}");
                }
            }
        }
    }

    #[test]
    fn the_desktop_column_uses_only_the_four_known_values() {
        for (_, rows) in GROUPS {
            for row in rows {
                assert!(
                    ["routine", "some", "rare", "none"].contains(&row.apps),
                    "{} has an unknown desktop value `{}`",
                    row.label,
                    row.apps
                );
            }
        }
    }

    #[test]
    fn the_markdown_twin_carries_the_comparison_without_the_markup() {
        let md = table_markdown();
        assert!(md.contains("| Datapoint | A website | Umber Finch | In desktop apps |"));
        assert!(!md.contains("<"));
    }
}
