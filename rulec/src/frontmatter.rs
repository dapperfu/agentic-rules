//! Minimal YAML-frontmatter reader/writer covering the subset rule files use:
//! scalars, booleans, inline `[a, b]` lists, block `- item` lists, and
//! Cursor's unquoted comma-separated glob strings.

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Str(String),
    Bool(bool),
    List(Vec<String>),
}

#[derive(Debug, Default, Clone)]
pub struct Frontmatter {
    pub entries: Vec<(String, Value)>,
}

impl Frontmatter {
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|(k, _)| k.as_str())
    }
}

/// A source document split into frontmatter and body.
#[derive(Debug)]
pub struct Document {
    /// `None` when the file has no frontmatter block.
    pub frontmatter: Option<Frontmatter>,
    pub body: String,
    /// Problems found while parsing (line-numbered, 1-based).
    pub errors: Vec<String>,
}

pub fn split(text: &str) -> Document {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lines = text.split_inclusive('\n');
    let first = lines.clone().next().unwrap_or("");
    if first.trim_end() != "---" {
        return Document { frontmatter: None, body: text.to_string(), errors: vec![] };
    }
    lines.next();
    let mut fm_lines = Vec::new();
    let mut consumed = first.len();
    let mut closed = false;
    for l in lines {
        consumed += l.len();
        if l.trim_end() == "---" {
            closed = true;
            break;
        }
        fm_lines.push(l.trim_end_matches(['\n', '\r']));
    }
    if !closed {
        return Document {
            frontmatter: None,
            body: text.to_string(),
            errors: vec!["frontmatter opened with '---' but never closed".into()],
        };
    }
    let (fm, errors) = parse(&fm_lines);
    Document { frontmatter: Some(fm), body: text[consumed..].to_string(), errors }
}

fn parse(lines: &[&str]) -> (Frontmatter, Vec<String>) {
    let mut fm = Frontmatter::default();
    let mut errors = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let raw = lines[i];
        let lineno = i + 2; // +1 for 1-based, +1 for opening '---'
        i += 1;
        if raw.trim().is_empty() || raw.trim_start().starts_with('#') {
            continue;
        }
        if raw.starts_with(' ') || raw.starts_with('\t') || raw.trim_start().starts_with("- ") {
            errors.push(format!("line {lineno}: unexpected indented/list line outside a key"));
            continue;
        }
        let Some((key, rest)) = raw.split_once(':') else {
            errors.push(format!("line {lineno}: expected 'key: value'"));
            continue;
        };
        let key = key.trim().to_string();
        let rest = rest.trim();
        if fm.get(&key).is_some() {
            errors.push(format!("line {lineno}: duplicate key '{key}'"));
        }
        let value = if rest.is_empty() {
            let mut items = Vec::new();
            while i < lines.len() {
                let t = lines[i].trim_start();
                if let Some(item) = t.strip_prefix("- ").or(if t == "-" { Some("") } else { None }) {
                    items.push(unquote(item.trim()));
                    i += 1;
                } else if t.is_empty() {
                    i += 1;
                } else {
                    break;
                }
            }
            if items.is_empty() { Value::Str(String::new()) } else { Value::List(items) }
        } else if rest.starts_with('[') {
            match rest.strip_suffix(']') {
                Some(inner) => Value::List(split_list(&inner[1..])),
                None => {
                    errors.push(format!("line {lineno}: unterminated inline list for '{key}'"));
                    Value::List(split_list(&rest[1..]))
                }
            }
        } else if rest == "true" || rest == "false" {
            Value::Bool(rest == "true")
        } else {
            match try_unquote(rest) {
                Ok(s) => Value::Str(s),
                Err(e) => {
                    errors.push(format!("line {lineno}: {e}"));
                    Value::Str(rest.to_string())
                }
            }
        };
        fm.entries.push((key, value));
    }
    (fm, errors)
}

/// Split a comma-separated list, honouring quotes.
pub fn split_list(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut q: Option<char> = None;
    let mut esc = false;
    for c in s.chars() {
        if esc {
            cur.push(c);
            esc = false;
            continue;
        }
        match (q, c) {
            (Some('"'), '\\') => { cur.push(c); esc = true; }
            (Some(qc), c) if c == qc => { q = None; cur.push(c); }
            (None, '"' | '\'') => { q = Some(c); cur.push(c); }
            (None, ',') => { out.push(std::mem::take(&mut cur)); }
            _ => cur.push(c),
        }
    }
    out.push(cur);
    out.into_iter().map(|x| unquote(x.trim())).filter(|x| !x.is_empty()).collect()
}

fn unquote(s: &str) -> String {
    try_unquote(s).unwrap_or_else(|_| s.to_string())
}

fn try_unquote(s: &str) -> Result<String, String> {
    let b = s.as_bytes();
    if b.len() >= 2 && b[0] == b'"' && b[b.len() - 1] == b'"' {
        let mut out = String::new();
        let mut it = s[1..s.len() - 1].chars();
        while let Some(c) = it.next() {
            if c == '\\' {
                match it.next() {
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some(o) => out.push(o),
                    None => return Err("dangling escape in quoted string".into()),
                }
            } else {
                out.push(c);
            }
        }
        Ok(out)
    } else if b.len() >= 2 && b[0] == b'\'' && b[b.len() - 1] == b'\'' {
        Ok(s[1..s.len() - 1].replace("''", "'"))
    } else if s.starts_with('"') || s.starts_with('\'') {
        Err(format!("unterminated quoted string: {s}"))
    } else {
        Ok(s.to_string())
    }
}

/// Always double-quote: safe for every YAML scalar.
pub fn dq(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Quote only when a plain scalar would be misparsed.
pub fn maybe_quote(s: &str) -> String {
    let needs = s.is_empty()
        || s.contains(": ")
        || s.contains(" #")
        || s.ends_with(':')
        || s.starts_with(|c: char| "[]{}&*!|>'\"%@`#,-?".contains(c))
        || s == "true"
        || s == "false"
        || s.trim() != s;
    if needs { dq(s) } else { s.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_block_and_inline_lists() {
        let d = split("---\ndescription: \"a: b\"\npaths:\n  - \"**/*.rs\"\n  - src/*.c\nglobs: [\"a\", 'b']\nalwaysApply: true\n---\n\n# H\n");
        let fm = d.frontmatter.unwrap();
        assert!(d.errors.is_empty(), "{:?}", d.errors);
        assert_eq!(fm.get("description"), Some(&Value::Str("a: b".into())));
        assert_eq!(fm.get("paths"), Some(&Value::List(vec!["**/*.rs".into(), "src/*.c".into()])));
        assert_eq!(fm.get("globs"), Some(&Value::List(vec!["a".into(), "b".into()])));
        assert_eq!(fm.get("alwaysApply"), Some(&Value::Bool(true)));
        assert_eq!(d.body, "\n# H\n");
    }

    #[test]
    fn unclosed_is_error() {
        assert!(!split("---\na: b\n").errors.is_empty());
    }

    #[test]
    fn no_frontmatter() {
        let d = split("# Title\n");
        assert!(d.frontmatter.is_none());
    }
}
