//! Zero-JS HTML5 kit renderers for shadcn catalog parity (`ADR-0020`).

use super::{esc, esc_code};

const MAX_KIT_HTML_ITEMS: usize = 16;

fn push_list_items(out: &mut String, items: &[&str]) {
    for item in items.iter().take(MAX_KIT_HTML_ITEMS) {
        out.push_str("<li>");
        out.push_str(&esc(item));
        out.push_str("</li>");
    }
}

/// Renders a status badge.
#[must_use]
pub fn render_kit_badge(label: &str, tone: &str) -> String {
    format!(
        "<span class=\"nx-badge\" data-tone=\"{}\">{}</span>",
        esc(tone),
        esc(label)
    )
}

/// Renders a content card.
#[must_use]
pub fn render_kit_card(title: &str, body: &str) -> String {
    format!(
        "<article class=\"nx-card\"><h2>{}</h2><p>{}</p></article>",
        esc(title),
        esc(body)
    )
}

/// Renders a separator.
#[must_use]
pub fn render_kit_separator() -> String {
    "<hr class=\"nx-separator\" />".to_owned()
}

/// Renders a keyboard chord.
#[must_use]
pub fn render_kit_kbd(chord: &str) -> String {
    format!("<kbd class=\"nx-kbd\">{}</kbd>", esc(chord))
}

/// Renders a static spinner status.
#[must_use]
pub fn render_kit_spinner(label: &str) -> String {
    format!("<p class=\"nx-spinner\" role=\"status\">{}</p>", esc(label))
}

/// Renders a code block.
#[must_use]
pub fn render_kit_code(code: &str) -> String {
    format!(
        "<pre class=\"nx-code\"><code>{}</code></pre>",
        esc_code(code)
    )
}

/// Renders a chat message.
#[must_use]
pub fn render_kit_message(text: &str) -> String {
    format!("<p class=\"nx-message\">{}</p>", esc(text))
}

/// Renders a sidebar list.
#[must_use]
pub fn render_kit_sidebar(label: &str, items: &[&str]) -> String {
    let mut out = format!(
        "<nav class=\"nx-sidebar\" aria-label=\"{}\"><ul>",
        esc(label)
    );
    push_list_items(&mut out, items);
    out.push_str("</ul></nav>");
    out
}

/// Renders a form label.
#[must_use]
pub fn render_kit_label(text: &str, required: bool) -> String {
    if required {
        format!("<label class=\"nx-label\">{} *</label>", esc(text))
    } else {
        format!("<label class=\"nx-label\">{}</label>", esc(text))
    }
}

/// Renders a labeled form field.
#[must_use]
pub fn render_kit_field(id: &str, label: &str, value: &str) -> String {
    format!(
        "<p class=\"nx-field\"><label for=\"{}\">{}</label>\
<input id=\"{}\" name=\"{}\" value=\"{}\" /></p>",
        esc(id),
        esc(label),
        esc(id),
        esc(id),
        esc(value)
    )
}

/// Renders a prefixed and suffixed input group.
#[must_use]
pub fn render_kit_input_group(prefix: &str, value: &str, suffix: &str) -> String {
    format!(
        "<p class=\"nx-input-group\"><span>{}</span>\
<input value=\"{}\" /><span>{}</span></p>",
        esc(prefix),
        esc(value),
        esc(suffix)
    )
}

/// Renders a native select.
#[must_use]
pub fn render_kit_native_select(name: &str, options: &[&str]) -> String {
    let mut out = format!("<select class=\"nx-native-select\" name=\"{}\">", esc(name));
    for option in options.iter().take(MAX_KIT_HTML_ITEMS) {
        out.push_str("<option>");
        out.push_str(&esc(option));
        out.push_str("</option>");
    }
    out.push_str("</select>");
    out
}

/// Renders an aspect-ratio frame.
#[must_use]
pub fn render_kit_aspect(label: &str, width: u32, height: u32) -> String {
    format!(
        "<div class=\"nx-aspect\" data-w=\"{}\" data-h=\"{}\">{}</div>",
        width.max(1),
        height.max(1),
        esc(label)
    )
}

/// Renders a typography block.
#[must_use]
pub fn render_kit_type(role: &str, text: &str) -> String {
    format!(
        "<p class=\"nx-type\" data-role=\"{}\">{}</p>",
        esc(role),
        esc(text)
    )
}

/// Renders a direction scope.
#[must_use]
pub fn render_kit_direction(dir: &str, text: &str) -> String {
    format!(
        "<div class=\"nx-direction\" dir=\"{}\">{}</div>",
        esc(dir),
        esc(text)
    )
}

/// Renders a confirmation dialog.
#[must_use]
pub fn render_kit_alert_dialog(id: &str, title: &str, body: &str) -> String {
    format!(
        "<dialog class=\"nx-alert-dialog\" id=\"{}\" open>\
<h2>{}</h2><p>{}</p>\
<form method=\"dialog\"><button>Cancel</button><button>Confirm</button></form>\
</dialog>",
        esc(id),
        esc(title),
        esc(body)
    )
}

/// Renders a disclosure menu.
#[must_use]
pub fn render_kit_dropdown(label: &str, items: &[&str]) -> String {
    let mut out = format!(
        "<details class=\"nx-dropdown\"><summary>{}</summary><ul>",
        esc(label)
    );
    push_list_items(&mut out, items);
    out.push_str("</ul></details>");
    out
}

/// Renders a hover preview card.
#[must_use]
pub fn render_kit_hover_card(label: &str, body: &str) -> String {
    format!(
        "<aside class=\"nx-hover-card\"><strong>{}</strong><p>{}</p></aside>",
        esc(label),
        esc(body)
    )
}

/// Renders a popover panel.
#[must_use]
pub fn render_kit_popover(label: &str, body: &str) -> String {
    format!(
        "<details class=\"nx-kit-popover\"><summary>{}</summary><p>{}</p></details>",
        esc(label),
        esc(body)
    )
}

/// Renders a horizontal menu bar.
#[must_use]
pub fn render_kit_menubar(items: &[&str]) -> String {
    let mut out = String::from("<nav class=\"nx-menubar\"><ul>");
    push_list_items(&mut out, items);
    out.push_str("</ul></nav>");
    out
}

/// Renders a navigation menu.
#[must_use]
pub fn render_kit_nav_menu(label: &str, items: &[&str]) -> String {
    let mut out = format!(
        "<nav class=\"nx-nav-menu\" aria-label=\"{}\"><ul>",
        esc(label)
    );
    push_list_items(&mut out, items);
    out.push_str("</ul></nav>");
    out
}

/// Renders a carousel pager.
#[must_use]
pub fn render_kit_carousel(label: &str, slides: &[&str]) -> String {
    let mut out = format!(
        "<section class=\"nx-carousel\" aria-label=\"{}\"><ol>",
        esc(label)
    );
    for slide in slides.iter().take(MAX_KIT_HTML_ITEMS) {
        out.push_str("<li>");
        out.push_str(&esc(slide));
        out.push_str("</li>");
    }
    out.push_str("</ol></section>");
    out
}

/// Renders a date picker field.
#[must_use]
pub fn render_kit_date(id: &str, label: &str, value: &str) -> String {
    format!(
        "<p class=\"nx-date\"><label for=\"{}\">{}</label>\
<input id=\"{}\" type=\"date\" value=\"{}\" /></p>",
        esc(id),
        esc(label),
        esc(id),
        esc(value)
    )
}

/// Renders a list item row.
#[must_use]
pub fn render_kit_item(title: &str, detail: &str) -> String {
    format!(
        "<div class=\"nx-item\"><strong>{}</strong><span>{}</span></div>",
        esc(title),
        esc(detail)
    )
}

/// Renders a chat bubble.
#[must_use]
pub fn render_kit_bubble(text: &str) -> String {
    format!("<p class=\"nx-bubble\">{}</p>", esc(text))
}

/// Renders an attachment card.
#[must_use]
pub fn render_kit_attachment(name: &str) -> String {
    format!("<p class=\"nx-attachment\">{}</p>", esc(name))
}

/// Renders a chat marker.
#[must_use]
pub fn render_kit_marker(text: &str) -> String {
    format!("<p class=\"nx-marker\" role=\"status\">{}</p>", esc(text))
}

/// Renders a message scroller.
#[must_use]
pub fn render_kit_scroller(label: &str, messages: &[&str]) -> String {
    let mut out = format!(
        "<section class=\"nx-scroller\" aria-label=\"{}\"><ol>",
        esc(label)
    );
    push_list_items(&mut out, messages);
    out.push_str("</ol></section>");
    out
}

/// Names answers by their zero-based question index, from `answer_0` to `answer_15`.
#[must_use]
pub fn render_kit_questionnaire(title: &str, questions: &[&str]) -> String {
    use std::fmt::Write as _;

    let mut out = format!(
        "<form class=\"nx-questionnaire\"><h2>{}</h2><ol>",
        esc(title)
    );
    for (index, question) in questions.iter().take(MAX_KIT_HTML_ITEMS).enumerate() {
        out.push_str("<li><label>");
        out.push_str(&esc(question));
        let _ = write!(out, r#"<input name="answer_{index}" /></label></li>"#);
    }
    out.push_str("</ol><button type=\"submit\">Submit</button></form>");
    out
}

/// Renders a trace panel.
#[must_use]
pub fn render_kit_trace(text: &str) -> String {
    format!(
        "<pre class=\"nx-trace\" role=\"status\">{}</pre>",
        esc_code(text)
    )
}
