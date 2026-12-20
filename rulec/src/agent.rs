//! Agent-name translation. IDE/app references are swapped between formats;
//! model references are a separate namespace and are never touched.
//!
//!   IDE/app   Claude Code | Claude   <->  Cursor IDE | Cursor   (Cursor.sh -> Claude Code)
//!   template  claude_version         <->  cursor_version
//!   model     Claude Opus/Sonnet/Haiku/Fable/Instant/<digit>, claude-opus-..., etc.  (kept)
//!   both      "Claude and Cursor", "Cursor or Claude", "Claude/Cursor"            (kept)

use crate::rule::Format;

const MODEL_FAMILIES: &[&str] = &["Opus", "Sonnet", "Haiku", "Fable", "Instant"];

/// One-way app aliases: (source format, alias, replacement). Checked first.
const IDE_ALIASES: &[(Format, &str, &str)] = &[
    (Format::Cursor, "Cursor.sh", "Claude Code"),
];

/// IDE term pairs, longest first: (claude form, cursor form).
const IDE_TERMS: &[(&str, &str)] = &[
    ("Claude Code", "Cursor IDE"),
    ("claude_version", "cursor_version"),
    ("Claude", "Cursor"),
];

fn is_word(c: Option<char>) -> bool {
    c.is_some_and(|c| c.is_alphanumeric() || c == '_')
}

/// Is the agent name at `pos` (length `len`) a model reference?
fn is_model(text: &str, pos: usize, len: usize) -> bool {
    let tail = &text[pos + len..];
    if let Some(t) = tail.strip_prefix(' ').or_else(|| tail.strip_prefix('-')) {
        let t_lc = t.to_ascii_lowercase();
        if MODEL_FAMILIES.iter().any(|m| t_lc.starts_with(&m.to_ascii_lowercase()))
            || t.starts_with(|c: char| c.is_ascii_digit())
        {
            return true;
        }
    }
    false
}

/// Does the name at `pos` sit in a phrase naming both agents?
fn is_pair(text: &str, pos: usize, len: usize, other: &str) -> bool {
    let tail = &text[pos + len..];
    let head = &text[..pos];
    [" and ", " or ", "/", " & ", ", "].iter().any(|sep| {
        tail.strip_prefix(sep).is_some_and(|t| t.starts_with(other))
            || head.strip_suffix(sep).is_some_and(|h| h.ends_with(other))
    })
}

pub fn translate(text: &str, from: Format, to: Format) -> String {
    if from == to {
        return text.to_string();
    }
    let pick = |f: Format, (c, k): (&'static str, &'static str)| if f == Format::Claude { c } else { k };
    let (src_agent, dst_agent) = (from.agent(), to.agent());
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    'scan: while i < text.len() {
        let rest = &text[i..];
        let before = text[..i].chars().next_back();
        if !is_word(before) {
            for &(f, a, r) in IDE_ALIASES {
                if f == from && rest.starts_with(a) && !is_word(rest[a.len()..].chars().next()) {
                    out += r;
                    i += a.len();
                    continue 'scan;
                }
            }
            for &pair in IDE_TERMS {
                let (s, d) = (pick(from, pair), pick(to, pair));
                if rest.starts_with(s) && !is_word(rest[s.len()..].chars().next()) {
                    let keep = is_model(text, i, s.len()) || is_pair(text, i, s.len(), dst_agent)
                        || (s == src_agent && is_pair(text, i, s.len(), dst_agent));
                    out += if keep { s } else { d };
                    i += s.len();
                    continue 'scan;
                }
            }
        }
        let c = rest.chars().next().unwrap();
        out.push(c);
        i += c.len_utf8();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use Format::*;

    #[test]
    fn ide_swapped_models_kept() {
        let s = "Claude Code runs Claude Sonnet 4 (claude-opus-5-5). Default Claude behavior. IDE: Claude {{claude_version}}. CLAUDE.md";
        assert_eq!(translate(s, Claude, Cursor),
            "Cursor IDE runs Claude Sonnet 4 (claude-opus-5-5). Default Cursor behavior. IDE: Cursor {{cursor_version}}. CLAUDE.md");
    }

    #[test]
    fn reverse_and_roundtrip() {
        let s = "Cursor IDE and the default Cursor behavior; Cursor {{cursor_version}}";
        let c = translate(s, Cursor, Claude);
        assert_eq!(c, "Claude Code and the default Claude behavior; Claude {{claude_version}}");
        assert_eq!(translate(&c, Claude, Cursor), s);
    }

    #[test]
    fn app_alias() {
        assert_eq!(translate("me | Cursor.sh | {model}", Cursor, Claude), "me | Claude Code | {model}");
    }

    #[test]
    fn pairs_kept() {
        let s = "Claude and Cursor SHALL ignore it; Cursor/Claude too.";
        assert_eq!(translate(s, Claude, Cursor), s);
        assert_eq!(translate(s, Cursor, Claude), s);
    }

    #[test]
    fn words_containing_name_kept() {
        assert_eq!(translate("Claudette cursor_rules", Claude, Cursor), "Claudette cursor_rules");
    }
}
