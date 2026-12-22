//! Safe theme token rename across `rsx.toml` and static RSX class literals.
use super::{RefactorPlan, TextEdit};
use crate::{byte_offset, class_literals, discovery, walk_body};
use gpui_rsx_core::Theme;
use gpui_rsx_core::syntax::{RsxAttribute, RsxBody};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Plans a safe rename of a theme token in `rsx.toml` and all static RSX class literals.
pub fn rename_theme_token(
    theme: &Theme,
    theme_path: &Path,
    theme_source: &str,
    files: &[(PathBuf, String)],
    old_token: &str,
    new_token: &str,
) -> Result<RefactorPlan, String> {
    if new_token.is_empty()
        || !new_token
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
    {
        return Err(format!("invalid theme token name `{new_token}`"));
    }
    let matching_tokens: Vec<_> = theme
        .tokens()
        .into_iter()
        .filter(|t| t.name == old_token)
        .collect();
    if matching_tokens.is_empty() {
        return Err(format!("theme token `{old_token}` not found in rsx.toml"));
    }
    if matching_tokens.len() > 1 {
        let sections: Vec<_> = matching_tokens.iter().map(|t| t.kind.as_str()).collect();
        return Err(format!(
            "theme token `{old_token}` is defined in multiple sections ({}); refusing ambiguous rename",
            sections.join(", ")
        ));
    }
    let token = &matching_tokens[0];
    let section = token.kind.as_str();
    if theme
        .tokens()
        .iter()
        .any(|t| t.kind == token.kind && t.name == new_token)
    {
        return Err(format!(
            "theme token `{new_token}` already exists in [{section}]"
        ));
    }

    let mut edits: BTreeMap<PathBuf, Vec<TextEdit>> = BTreeMap::new();
    let mut warnings = Vec::new();

    let (toml_start, toml_end) = find_toml_key_span(theme_source, section, old_token)
        .ok_or_else(|| format!("could not locate `{old_token}` under [{section}] in rsx.toml"))?;
    edits
        .entry(theme_path.to_path_buf())
        .or_default()
        .push(TextEdit {
            start: toml_start,
            end: toml_end,
            replacement: new_token.to_owned(),
        });

    for (path, source) in files {
        if !source.contains("rsx") {
            continue;
        }
        let (calls, _) = discovery::scan(source, true);
        for call in calls {
            let body_src = &source[call.start..call.end];
            let Ok(body) = syn::parse_str::<RsxBody>(body_src) else {
                continue;
            };
            walk_body(&body, &mut |el| {
                for attr in &el.attributes {
                    if let RsxAttribute::Value { name, .. } = attr
                        && name == "class"
                        && class_literals(attr).is_none()
                    {
                        warnings.push(format!(
                            "{}: dynamic class expression cannot be statically checked for `{old_token}`",
                            path.display()
                        ));
                        continue;
                    }
                    let Some(lits) = class_literals(attr) else {
                        continue;
                    };
                    for lit in lits {
                        let val = lit.value();
                        let lit_start = byte_offset(body_src, lit.span(), false);
                        let lit_end = byte_offset(body_src, lit.span(), true);
                        let raw = &body_src[lit_start..lit_end];
                        let Some(content_offset) = raw
                            .find('"')
                            .map(|i| i + 1)
                            .filter(|&p| raw.get(p..p + val.len()) == Some(val.as_str()))
                        else {
                            continue;
                        };
                        for cls in val.split_ascii_whitespace() {
                            let (variants, base) =
                                cls.rsplit_once(':').map_or(("", cls), |(v, b)| (v, b));
                            let Some(exp) = theme.explain_class(base) else {
                                continue;
                            };
                            if exp.token.kind == token.kind && exp.token.name == old_token {
                                let Some(prefix) = base.strip_suffix(old_token) else {
                                    continue;
                                };
                                let new_cls = if variants.is_empty() {
                                    format!("{prefix}{new_token}")
                                } else {
                                    format!("{variants}:{prefix}{new_token}")
                                };
                                let begin = cls.as_ptr() as usize - val.as_ptr() as usize;
                                let abs_start = call.start + lit_start + content_offset + begin;
                                edits.entry(path.clone()).or_default().push(TextEdit {
                                    start: abs_start,
                                    end: abs_start + cls.len(),
                                    replacement: new_cls,
                                });
                            }
                        }
                    }
                }
            });
        }
    }
    Ok(RefactorPlan { edits, warnings })
}

fn find_toml_key_span(toml: &str, section: &str, key_name: &str) -> Option<(usize, usize)> {
    let target_header = format!("[{section}]");
    let mut in_section = false;
    let mut offset = 0;
    for line in toml.split_inclusive('\n') {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_section = trimmed == target_header;
        } else if in_section && let Some((lhs, _)) = line.split_once('=') {
            let key = lhs.trim();
            let unquoted = key.trim_matches('"');
            if unquoted == key_name {
                let rel = lhs.find(unquoted)?;
                return Some((offset + rel, offset + rel + unquoted.len()));
            }
        }
        offset += line.len();
    }
    None
}
