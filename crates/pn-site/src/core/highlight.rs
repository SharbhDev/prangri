use crate::core::markdown::{html_escape, protect_emails};

/// Parse a fenced code block info string into `(lang, optional title)`.
pub fn parse_info_string(info: &str) -> (&str, Option<&str>) {
    let trimmed = info.trim();
    if trimmed.is_empty() {
        return ("text", None);
    }
    let (lang, rest) = match trimmed.split_once(char::is_whitespace) {
        Some((l, r)) => (l, r.trim()),
        None => (trimmed, ""),
    };
    let title = if let Some(pos) = rest.find("title=\"") {
        let after = &rest[pos + 7..];
        after.find('"').map(|end| &after[..end])
    } else if let Some(pos) = rest.find("title=") {
        let after = &rest[pos + 6..];
        Some(after.split_whitespace().next().unwrap_or(after))
    } else {
        None
    };
    (lang, title)
}

/// Renders a fenced code block with zero-dependency pure-Rust syntax highlighting.
pub fn highlight_code(info: &str, code: &str) -> String {
    let (lang_raw, title_opt) = parse_info_string(info);
    let lang = lang_raw.to_ascii_lowercase();
    let is_shell = matches!(lang.as_str(), "sh" | "bash" | "shell" | "console" | "zsh");
    let has_prompt = is_shell && code.lines().any(|l| l.trim_start().starts_with("$ "));

    let raw_inner = match lang.as_str() {
        "rust" | "rs" => highlight_c_like(
            code,
            &[
                "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else",
                "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match",
                "mod", "move", "mut", "pub", "ref", "return", "self", "static", "struct", "super",
                "trait", "true", "type", "unsafe", "use", "where", "while",
            ],
            &[
                "bool", "char", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "str",
                "u8", "u16", "u32", "u64", "u128", "usize", "Option", "Result", "Some", "None",
                "Ok", "Err", "String", "Vec", "Box", "Arc", "Rc", "Self", "Path", "PathBuf",
                "BTreeMap", "HashMap", "BTreeSet", "HashSet",
            ],
            true,
        ),
        "c" | "h" => highlight_c_like(
            code,
            &[
                "auto",
                "break",
                "case",
                "char",
                "const",
                "continue",
                "default",
                "do",
                "double",
                "else",
                "enum",
                "extern",
                "float",
                "for",
                "goto",
                "if",
                "inline",
                "int",
                "long",
                "register",
                "restrict",
                "return",
                "short",
                "signed",
                "sizeof",
                "static",
                "struct",
                "switch",
                "typedef",
                "union",
                "unsigned",
                "void",
                "volatile",
                "while",
                "_Static_assert",
            ],
            &[
                "bool",
                "int8_t",
                "int16_t",
                "int32_t",
                "int64_t",
                "uint8_t",
                "uint16_t",
                "uint32_t",
                "uint64_t",
                "size_t",
                "ssize_t",
                "ptrdiff_t",
                "NULL",
            ],
            false,
        ),
        "sn" | "shulni" => highlight_c_like(
            code,
            &[
                "fn", "let", "mut", "struct", "enum", "impl", "return", "if", "else", "while",
                "for", "in", "match", "pub", "const", "type", "true", "false", "mod", "use",
            ],
            &[
                "bool", "u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64", "f32", "f64",
                "usize", "void",
            ],
            true,
        ),
        "toml" => highlight_toml(code),
        "yaml" | "yml" => highlight_yaml(code),
        "json" | "jsonc" => highlight_json(code),
        "diff" | "patch" => highlight_diff(code),
        "sh" | "bash" | "shell" | "console" | "zsh" => highlight_shell(code, has_prompt),
        _ => html_escape(code),
    };
    let inner = protect_emails(&raw_inner);

    let frame_cls = if has_prompt {
        "code-frame cli-card"
    } else {
        "code-frame"
    };
    let title_html = match title_opt {
        Some(t) if !t.is_empty() => format!("<span class=\"code-title\">{}</span>", html_escape(t)),
        _ => String::new(),
    };
    let hint_html = if has_prompt {
        "<span class=\"cli-hint\">Click command to select</span>"
    } else {
        ""
    };
    let label = if lang_raw.is_empty() {
        "text"
    } else {
        lang_raw
    };

    format!(
        "<div class=\"{frame_cls}\"><div class=\"code-head\"><span class=\"code-lang\">{}</span>{title_html}{hint_html}</div><pre><code>{inner}</code></pre></div>\n",
        html_escape(label)
    )
}

fn push_span(out: &mut String, cls: &str, text: &str) {
    out.push_str("<span class=\"");
    out.push_str(cls);
    out.push_str("\">");
    out.push_str(&html_escape(text));
    out.push_str("</span>");
}

fn slice_chars(chars: &[char], start: usize, end: usize) -> String {
    chars[start..end].iter().collect()
}

fn highlight_c_like(code: &str, kws: &[&str], types: &[&str], rust_attrs: bool) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut i = 0usize;
    let mut out = String::with_capacity(code.len().saturating_mul(2));
    let mut after_fn = false;

    while i < chars.len() {
        let ch = chars[i];
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            let start = i;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            push_span(&mut out, "syn-cmt", &slice_chars(&chars, start, i));
            continue;
        }
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            let start = i;
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i = (i + 2).min(chars.len());
            push_span(&mut out, "syn-cmt", &slice_chars(&chars, start, i));
            continue;
        }
        if rust_attrs
            && ch == '#'
            && i + 1 < chars.len()
            && (chars[i + 1] == '['
                || (chars[i + 1] == '!' && i + 2 < chars.len() && chars[i + 2] == '['))
        {
            let start = i;
            let mut depth = 0i32;
            while i < chars.len() {
                if chars[i] == '"' {
                    i += 1;
                    while i < chars.len() {
                        if chars[i] == '\\' && i + 1 < chars.len() {
                            i += 2;
                            continue;
                        }
                        if chars[i] == '"' {
                            i += 1;
                            break;
                        }
                        i += 1;
                    }
                    continue;
                }
                if chars[i] == '\'' {
                    if i + 3 < chars.len() && chars[i + 1] == '\\' && chars[i + 3] == '\'' {
                        i += 4;
                        continue;
                    }
                    if i + 2 < chars.len() && chars[i + 1] != '\'' && chars[i + 2] == '\'' {
                        i += 3;
                        continue;
                    }
                }
                if chars[i] == '[' {
                    depth += 1;
                } else if chars[i] == ']' {
                    depth -= 1;
                    if depth <= 0 {
                        i += 1;
                        break;
                    }
                }
                if chars[i] == '\n' && depth == 0 {
                    break;
                }
                i += 1;
            }
            push_span(&mut out, "syn-prop", &slice_chars(&chars, start, i));
            continue;
        }
        if !rust_attrs && ch == '#' {
            let start = i;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            push_span(&mut out, "syn-mac", &slice_chars(&chars, start, i));
            continue;
        }
        if ch == '"' {
            let start = i;
            i += 1;
            while i < chars.len() {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    i += 2;
                    continue;
                }
                if chars[i] == '"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            push_span(&mut out, "syn-str", &slice_chars(&chars, start, i));
            continue;
        }
        if ch.is_ascii_digit() {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '.')
            {
                i += 1;
            }
            push_span(&mut out, "syn-num", &slice_chars(&chars, start, i));
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word = slice_chars(&chars, start, i);
            if rust_attrs && i < chars.len() && chars[i] == '!' && !kws.contains(&word.as_str()) {
                i += 1;
                push_span(&mut out, "syn-mac", &format!("{word}!"));
                after_fn = false;
            } else if after_fn {
                push_span(&mut out, "syn-fn", &word);
                after_fn = false;
            } else if kws.contains(&word.as_str()) {
                push_span(&mut out, "syn-kw", &word);
                after_fn = word == "fn";
            } else if types.contains(&word.as_str())
                || word.chars().next().is_some_and(|c| c.is_ascii_uppercase())
            {
                push_span(&mut out, "syn-ty", &word);
            } else if i < chars.len() && chars[i] == '(' {
                push_span(&mut out, "syn-fn", &word);
            } else {
                out.push_str(&html_escape(&word));
            }
            continue;
        }
        if matches!(ch, '=' | '-' | '>' | '<' | '&' | '|' | '+' | '*' | ':') {
            push_span(&mut out, "syn-op", &ch.to_string());
        } else {
            out.push_str(&html_escape(&ch.to_string()));
        }
        if !ch.is_whitespace() {
            after_fn = false;
        }
        i += 1;
    }
    out
}

fn highlight_toml(code: &str) -> String {
    let mut out = String::with_capacity(code.len().saturating_mul(2));
    for line in code.split_inclusive('\n') {
        let (content, nl) = match line.strip_suffix('\n') {
            Some(c) => (c, "\n"),
            None => (line, ""),
        };
        let trimmed = content.trim_start();
        let indent = &content[..content.len() - trimmed.len()];
        out.push_str(indent);
        if trimmed.starts_with('#') {
            push_span(&mut out, "syn-cmt", trimmed);
        } else if trimmed.starts_with('[') && trimmed.ends_with(']') {
            push_span(&mut out, "syn-ty", trimmed);
        } else if let Some((k, v)) = trimmed.split_once('=') {
            push_span(&mut out, "syn-prop", k.trim_end());
            out.push_str(" = ");
            let val = v.trim_start();
            if val.starts_with('"') || val.starts_with('\'') {
                push_span(&mut out, "syn-str", val);
            } else if val.starts_with("true") || val.starts_with("false") {
                push_span(&mut out, "syn-kw", val);
            } else if val.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                push_span(&mut out, "syn-num", val);
            } else {
                out.push_str(&html_escape(val));
            }
        } else {
            out.push_str(&html_escape(trimmed));
        }
        out.push_str(nl);
    }
    out
}

fn highlight_yaml(code: &str) -> String {
    let mut out = String::with_capacity(code.len().saturating_mul(2));
    for line in code.split_inclusive('\n') {
        let (content, nl) = match line.strip_suffix('\n') {
            Some(c) => (c, "\n"),
            None => (line, ""),
        };
        let trimmed = content.trim_start();
        let indent = &content[..content.len() - trimmed.len()];
        out.push_str(indent);
        if trimmed.starts_with('#') {
            push_span(&mut out, "syn-cmt", trimmed);
        } else if let Some((k, v)) = trimmed.split_once(':') {
            push_span(&mut out, "syn-prop", k);
            out.push(':');
            let val = v.trim_start();
            if !val.is_empty() {
                out.push(' ');
                if val.starts_with('"') || val.starts_with('\'') {
                    push_span(&mut out, "syn-str", val);
                } else if matches!(val, "true" | "false" | "null") {
                    push_span(&mut out, "syn-kw", val);
                } else if val.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                    push_span(&mut out, "syn-num", val);
                } else {
                    out.push_str(&html_escape(val));
                }
            }
        } else {
            out.push_str(&html_escape(trimmed));
        }
        out.push_str(nl);
    }
    out
}

fn highlight_json(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut i = 0usize;
    let mut out = String::with_capacity(code.len().saturating_mul(2));
    while i < chars.len() {
        let ch = chars[i];
        if ch == '"' {
            let start = i;
            i += 1;
            while i < chars.len() {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    i += 2;
                    continue;
                }
                if chars[i] == '"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            let mut look = i;
            while look < chars.len() && chars[look].is_whitespace() {
                look += 1;
            }
            let cls = if look < chars.len() && chars[look] == ':' {
                "syn-prop"
            } else {
                "syn-str"
            };
            push_span(&mut out, cls, &slice_chars(&chars, start, i));
            continue;
        }
        if ch.is_ascii_digit()
            || (ch == '-' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit())
        {
            let start = i;
            i += 1;
            while i < chars.len()
                && (chars[i].is_ascii_digit() || matches!(chars[i], '.' | 'e' | 'E' | '+' | '-'))
            {
                i += 1;
            }
            push_span(&mut out, "syn-num", &slice_chars(&chars, start, i));
            continue;
        }
        if ch.is_ascii_alphabetic() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_alphabetic() {
                i += 1;
            }
            let w = slice_chars(&chars, start, i);
            if matches!(w.as_str(), "true" | "false" | "null") {
                push_span(&mut out, "syn-kw", &w);
            } else {
                out.push_str(&html_escape(&w));
            }
            continue;
        }
        out.push_str(&html_escape(&ch.to_string()));
        i += 1;
    }
    out
}

fn highlight_diff(code: &str) -> String {
    let mut out = String::with_capacity(code.len().saturating_mul(2));
    for line in code.split_inclusive('\n') {
        let (content, nl) = match line.strip_suffix('\n') {
            Some(c) => (c, "\n"),
            None => (line, ""),
        };
        if content.starts_with("+++") || content.starts_with("---") || content.starts_with("@@") {
            push_span(&mut out, "syn-ty", content);
        } else if content.starts_with('+') {
            push_span(&mut out, "syn-add", content);
        } else if content.starts_with('-') {
            push_span(&mut out, "syn-del", content);
        } else {
            out.push_str(&html_escape(content));
        }
        out.push_str(nl);
    }
    out
}

fn highlight_shell(code: &str, has_prompt: bool) -> String {
    let mut out = String::with_capacity(code.len().saturating_mul(2));
    for line in code.split_inclusive('\n') {
        let (content, nl) = match line.strip_suffix('\n') {
            Some(c) => (c, "\n"),
            None => (line, ""),
        };
        let trimmed = content.trim_start();
        if trimmed.starts_with('#') {
            push_span(&mut out, "syn-cmt", content);
        } else if has_prompt && let Some(cmd) = trimmed.strip_prefix("$ ") {
            out.push_str("<span class=\"cli-line\"><span class=\"cli-cmd\">");
            out.push_str(&html_escape(cmd));
            out.push_str("</span></span>");
        } else {
            out.push_str(&html_escape(content));
        }
        out.push_str(nl);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_attr_skips_quoted_brackets_and_char_literals() {
        let html = highlight_code("rust", "#[doc = \"a]b\"]\nfn ok() {}");
        assert!(html.contains("<span class=\"syn-prop\">#[doc = &quot;a]b&quot;]</span>"));
        assert!(html.contains("<span class=\"syn-kw\">fn</span>"));

        let inner = highlight_code("rust", "#![cfg(feature = \"x]y\")]\nlet c = ']';");
        assert!(
            inner.contains("<span class=\"syn-prop\">#![cfg(feature = &quot;x]y&quot;)]</span>")
        );

        let char_attr = highlight_code("rust", "#[attr(']')]\nfn next() {}");
        assert!(char_attr.contains("<span class=\"syn-prop\">#[attr(&#39;]&#39;)]</span>"));
        assert!(char_attr.contains("<span class=\"syn-kw\">fn</span>"));
    }

    #[test]
    fn bare_shebang_is_not_treated_as_rust_attribute() {
        let html = highlight_code("rust", "#!/usr/bin/env rust\nfn main() {}");
        assert!(!html.contains("<span class=\"syn-prop\">#!/usr/bin/env rust</span>"));
        assert!(html.contains("<span class=\"syn-kw\">fn</span>"));
    }
}
