//! Structural validation for Claude and Cursor rule files.

use crate::frontmatter::{self, Value};
use crate::rule::Format;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Warning,
    Error,
}

#[derive(Debug)]
pub struct Issue {
    pub severity: Severity,
    pub msg: String,
}

fn err(v: &mut Vec<Issue>, m: impl Into<String>) {
    v.push(Issue { severity: Severity::Error, msg: m.into() });
}
fn warn(v: &mut Vec<Issue>, m: impl Into<String>) {
    v.push(Issue { severity: Severity::Warning, msg: m.into() });
}

fn check_globs(v: &mut Vec<Issue>, key: &str, globs: &[String]) {
    for g in globs {
        if g.trim().is_empty() {
            err(v, format!("{key}: empty glob"));
        } else if g.contains('\\') {
            err(v, format!("{key}: '{g}' uses backslashes; use '/'"));
        } else if g.starts_with('/') {
            warn(v, format!("{key}: '{g}' is absolute; globs are project-relative"));
        } else if g.matches('[').count() != g.matches(']').count()
            || g.matches('{').count() != g.matches('}').count()
        {
            err(v, format!("{key}: '{g}' has unbalanced brackets/braces"));
        }
    }
}

pub fn validate(text: &str, fmt: Format, file_ext: Option<&str>) -> Vec<Issue> {
    let mut v = Vec::new();
    if let Some(e) = file_ext {
        if e != fmt.ext() {
            err(&mut v, format!("{fmt:?} rules must use .{} (found .{e})", fmt.ext()));
        }
    }
    let doc = frontmatter::split(text);
    for e in &doc.errors {
        err(&mut v, format!("frontmatter: {e}"));
    }
    let body = doc.body.trim_start_matches(['\n', '\r']);
    if body.trim().is_empty() {
        err(&mut v, "rule body is empty");
    } else if !body.starts_with('#') {
        warn(&mut v, "body does not start with a markdown heading");
    }

    match fmt {
        Format::Cursor => {
            let Some(fm) = &doc.frontmatter else {
                if doc.errors.is_empty() {
                    err(&mut v, "missing frontmatter (Cursor skips .mdc files without it)");
                }
                return v;
            };
            if !doc.body.starts_with('\n') && !doc.body.starts_with("\r\n") {
                warn(&mut v, "no blank line after frontmatter");
            }
            match fm.get("description") {
                None => err(&mut v, "missing 'description'"),
                Some(Value::Str(s)) if s.trim().is_empty() => warn(&mut v, "'description' is empty"),
                Some(Value::Str(_)) => {}
                Some(_) => err(&mut v, "'description' must be a string"),
            }
            match fm.get("globs") {
                None => err(&mut v, "missing 'globs'"),
                Some(Value::List(l)) => check_globs(&mut v, "globs", l),
                Some(Value::Str(s)) => check_globs(&mut v, "globs", &frontmatter::split_list(s)),
                Some(Value::Bool(_)) => err(&mut v, "'globs' must be a list or comma-separated string"),
            }
            let always = match fm.get("alwaysApply") {
                None => { err(&mut v, "missing 'alwaysApply'"); false }
                Some(Value::Bool(b)) => *b,
                Some(_) => { err(&mut v, "'alwaysApply' must be true or false"); false }
            };
            let has_globs = matches!(fm.get("globs"), Some(Value::List(l)) if !l.is_empty())
                || matches!(fm.get("globs"), Some(Value::Str(s)) if !s.trim().is_empty());
            let has_desc = matches!(fm.get("description"), Some(Value::Str(s)) if !s.trim().is_empty());
            if !always && !has_globs && !has_desc {
                warn(&mut v, "rule is Manual-only (no alwaysApply, globs, or description)");
            }
            for k in fm.keys() {
                if !["description", "globs", "alwaysApply"].contains(&k) {
                    warn(&mut v, format!("unknown frontmatter key '{k}'"));
                }
            }
        }
        Format::Claude => {
            if let Some(fm) = &doc.frontmatter {
                match fm.get("paths") {
                    None => {}
                    Some(Value::List(l)) => {
                        if l.is_empty() {
                            warn(&mut v, "'paths' is empty; rule will load always");
                        }
                        check_globs(&mut v, "paths", l);
                    }
                    Some(Value::Str(s)) if s.trim().is_empty() => warn(&mut v, "'paths' is empty; rule will load always"),
                    Some(Value::Str(s)) => {
                        warn(&mut v, "'paths' is a string; a YAML list is the documented form");
                        check_globs(&mut v, "paths", &frontmatter::split_list(s));
                    }
                    Some(Value::Bool(_)) => err(&mut v, "'paths' must be a list of globs"),
                }
                if let Some(d) = fm.get("description") {
                    if !matches!(d, Value::Str(_)) {
                        err(&mut v, "'description' must be a string");
                    }
                }
                for k in fm.keys() {
                    match k {
                        "paths" | "description" => {}
                        "globs" | "alwaysApply" => warn(&mut v, format!("'{k}' is a Cursor key; Claude uses 'paths'")),
                        _ => warn(&mut v, format!("unknown frontmatter key '{k}'")),
                    }
                }
            }
            for (n, line) in doc.body.lines().enumerate() {
                if line.contains(".mdc`") {
                    warn(&mut v, format!("body line {}: references a .mdc file", n + 1));
                }
            }
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_cursor() {
        let t = "---\ndescription: d\nglobs: [\"*.rs\"]\nalwaysApply: false\n---\n\n# H\n";
        assert!(validate(t, Format::Cursor, Some("mdc")).is_empty());
    }

    #[test]
    fn bad_cursor() {
        let i = validate("---\nalwaysApply: maybe\n---\n# H\n", Format::Cursor, Some("md"));
        assert!(i.iter().filter(|x| x.severity == Severity::Error).count() >= 4);
    }

    #[test]
    fn good_claude_no_frontmatter() {
        assert!(validate("# H\n\ntext\n", Format::Claude, Some("md")).is_empty());
    }

    #[test]
    fn claude_bad_glob() {
        let i = validate("---\npaths:\n  - \"src\\\\*.rs\"\n---\n# H\n", Format::Claude, None);
        assert!(i.iter().any(|x| x.severity == Severity::Error));
    }
}
