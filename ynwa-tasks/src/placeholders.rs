/// One segment of a parsed template description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DescriptionPart {
    Text(String),
    Param { name: String, default_value: String },
    Ref { name: String },
}

/// A parameter declaration extracted from a template description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateParam {
    pub name: String,
    pub default_value: String,
}

pub fn parse_description(description: &str) -> Vec<DescriptionPart> {
    let mut parts = Vec::new();
    let mut text = String::new();
    let mut rest = description;

    while !rest.is_empty() {
        let Some(open) = rest.find('{') else {
            text.push_str(rest);
            break;
        };
        text.push_str(&rest[..open]);
        let after_open = &rest[open + 1..];
        match after_open.find(['}', '{']) {
            Some(closing) if after_open.as_bytes()[closing] == b'}' => {
                let inner = &after_open[..closing];
                let trimmed = inner.trim();
                if trimmed.is_empty() {
                    text.push('{');
                    text.push_str(inner);
                    text.push('}');
                } else if let Some((name, default_value)) = parse_param(trimmed) {
                    flush_text(&mut parts, &mut text);
                    parts.push(DescriptionPart::Param {
                        name,
                        default_value,
                    });
                } else {
                    flush_text(&mut parts, &mut text);
                    parts.push(DescriptionPart::Ref {
                        name: trimmed.to_string(),
                    });
                }
                rest = &after_open[closing + 1..];
            }
            Some(next_open) => {
                text.push('{');
                text.push_str(&after_open[..next_open]);
                rest = &after_open[next_open..];
            }
            None => {
                text.push('{');
                text.push_str(after_open);
                break;
            }
        }
    }

    flush_text(&mut parts, &mut text);
    parts
}

pub fn extract_params(description: &str) -> Vec<TemplateParam> {
    parse_description(description)
        .into_iter()
        .filter_map(|part| match part {
            DescriptionPart::Param {
                name,
                default_value,
            } => Some(TemplateParam {
                name,
                default_value,
            }),
            DescriptionPart::Text(_) | DescriptionPart::Ref { .. } => None,
        })
        .collect()
}

fn flush_text(parts: &mut Vec<DescriptionPart>, text: &mut String) {
    if !text.is_empty() {
        parts.push(DescriptionPart::Text(std::mem::take(text)));
    }
}

fn parse_param(inner: &str) -> Option<(String, String)> {
    let rest = inner.strip_prefix("let")?;
    let first = rest.chars().next()?;
    if !first.is_ascii_whitespace() {
        return None;
    }
    let rest = rest.trim_start_matches(|ch: char| ch.is_ascii_whitespace());
    let name_len = identifier_len(rest);
    if name_len == 0 {
        return None;
    }
    let name = &rest[..name_len];
    let after_ident = rest[name_len..].trim_start_matches(|ch: char| ch.is_ascii_whitespace());
    let default_value = after_ident.strip_prefix('=')?;
    Some((name.to_string(), default_value.trim().to_string()))
}

fn identifier_len(text: &str) -> usize {
    let bytes = text.as_bytes();
    let Some(&first) = bytes.first() else {
        return 0;
    };
    if !(first.is_ascii_alphabetic() || first == b'_') {
        return 0;
    }
    bytes
        .iter()
        .take_while(|byte| byte.is_ascii_alphanumeric() || **byte == b'_')
        .count()
}
