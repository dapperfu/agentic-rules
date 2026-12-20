//! Format-neutral rule model and the two format mappings.
//!
//! Cursor `.mdc` (cursor.com/docs/rules): frontmatter `description`, `globs`,
//! `alwaysApply`. Activation: Always (alwaysApply), Auto Attached (globs),
//! Agent Requested (description only), Manual (nothing).
//!
//! Claude Code `.claude/rules/*.md` (code.claude.com/docs/en/memory):
//! optional frontmatter `paths` (glob list). No `paths` = loaded at launch;
//! with `paths` = loaded when Claude touches a matching file.

use crate::frontmatter::{self, dq, maybe_quote, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Claude,
    Cursor,
}

impl Format {
    pub fn ext(self) -> &'static str {
        match self { Format::Claude => "md", Format::Cursor => "mdc" }
    }
    pub fn other(self) -> Format {
        match self { Format::Claude => Format::Cursor, Format::Cursor => Format::Claude }
    }
    pub fn agent(self) -> &'static str {
        match self { Format::Claude => "Claude", Format::Cursor => "Cursor" }
    }
    pub fn from_path(p: &std::path::Path) -> Option<Format> {
        match p.extension()?.to_str()? {
            "mdc" => Some(Format::Cursor),
            "md" => Some(Format::Claude),
            _ => None,
        }
    }
}

impl std::str::FromStr for Format {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().as_str() {
            "claude" => Ok(Format::Claude),
            "cursor" => Ok(Format::Cursor),
            o => Err(format!("unknown format '{o}' (expected claude|cursor)")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activation {
    Always,
    Globs,
    AgentRequested,
    Manual,
}

#[derive(Debug, Clone)]
pub struct Rule {
    pub description: Option<String>,
    pub globs: Vec<String>,
    pub activation: Activation,
    /// Keys neither format knows; carried across verbatim.
    pub extra: Vec<(String, Value)>,
    pub body: String,
}

fn as_globs(v: &Value) -> Vec<String> {
    match v {
        Value::List(l) => l.clone(),
        Value::Str(s) => frontmatter::split_list(s),
        Value::Bool(_) => vec![],
    }
}

fn as_str(v: &Value) -> Option<String> {
    match v {
        Value::Str(s) if !s.trim().is_empty() => Some(s.clone()),
        _ => None,
    }
}

pub fn parse(text: &str, fmt: Format) -> Result<Rule, String> {
    let doc = frontmatter::split(text);
    if let Some(e) = doc.errors.first() {
        return Err(e.clone());
    }
    let fm = doc.frontmatter.unwrap_or_default();
    let description = fm.get("description").and_then(as_str);
    let known: &[&str] = match fmt {
        Format::Claude => &["description", "paths"],
        Format::Cursor => &["description", "globs", "alwaysApply"],
    };
    let extra = fm.entries.iter().filter(|(k, _)| !known.contains(&k.as_str())).cloned().collect();
    let (globs, activation) = match fmt {
        Format::Claude => {
            let g = fm.get("paths").map(as_globs).unwrap_or_default();
            let a = if g.is_empty() { Activation::Always } else { Activation::Globs };
            (g, a)
        }
        Format::Cursor => {
            let g = fm.get("globs").map(as_globs).unwrap_or_default();
            let always = matches!(fm.get("alwaysApply"), Some(Value::Bool(true)))
                || matches!(fm.get("alwaysApply"), Some(Value::Str(s)) if s == "true");
            let a = if always {
                Activation::Always
            } else if !g.is_empty() {
                Activation::Globs
            } else if description.is_some() {
                Activation::AgentRequested
            } else {
                Activation::Manual
            };
            (g, a)
        }
    };
    Ok(Rule { description, globs, activation, extra, body: doc.body })
}

#[derive(Debug, Default, Clone)]
pub struct Options {
    /// Rewrite `foo.md` <-> `foo.mdc` references inside backticks.
    pub rewrite_links: bool,
    /// Known rule stems (relative path without extension, and bare basenames).
    /// When non-empty, only references to these are rewritten.
    pub known: std::collections::HashSet<String>,
}

/// Render `rule` as `to`. Returns (text, warnings).
pub fn render(rule: &Rule, from: Format, to: Format, opt: &Options) -> (String, Vec<String>) {
    let mut warn = Vec::new();
    let mut out = String::from("---\n");
    let desc = rule.description.as_deref().map(|d| rename_agent(d, from, to));
    match to {
        Format::Claude => {
            if let Some(d) = &desc {
                out += &format!("description: {}\n", dq(d));
            }
            match rule.activation {
                Activation::Globs => {
                    out += "paths:\n";
                    for g in &rule.globs {
                        out += &format!("  - {}\n", dq(g));
                    }
                }
                Activation::Always => {}
                Activation::AgentRequested => warn.push(
                    "Cursor 'Agent Requested' rule has no Claude equivalent; emitted as always-loaded".into(),
                ),
                Activation::Manual => warn.push(
                    "Cursor 'Manual' rule has no Claude equivalent; emitted as always-loaded".into(),
                ),
            }
            if rule.activation == Activation::Always && !rule.globs.is_empty()
                && !(rule.globs.len() == 1 && rule.globs[0] == "**/*")
            {
                warn.push(format!("globs {:?} dropped: alwaysApply overrides them", rule.globs));
            }
        }
        Format::Cursor => {
            out += &format!("description: {}\n", maybe_quote(desc.as_deref().unwrap_or("")));
            if rule.description.is_none() {
                warn.push("no description; Cursor expects one".into());
            }
            let gl: Vec<String> = rule.globs.iter().map(|g| dq(g)).collect();
            out += &format!("globs: [{}]\n", gl.join(", "));
            out += &format!("alwaysApply: {}\n", rule.activation == Activation::Always);
        }
    }
    for (k, v) in &rule.extra {
        warn.push(format!("unknown frontmatter key '{k}' carried over"));
        match v {
            Value::Bool(b) => out += &format!("{k}: {b}\n"),
            Value::Str(s) => out += &format!("{k}: {}\n", dq(s)),
            Value::List(l) => {
                out += &format!("{k}:\n");
                for i in l {
                    out += &format!("  - {}\n", dq(i));
                }
            }
        }
    }
    out += "---\n";
    let mut body = rule.body.clone();
    if from != to {
        if opt.rewrite_links {
            body = rewrite_links(&body, from, to, &opt.known);
        }
        body = rename_agent(&body, from, to);
    }
    if !body.starts_with('\n') {
        out.push('\n');
    }
    out += &body;
    (out, warn)
}

/// Names that are never rule files, so their `.md` extension is kept.
const KEEP_MD: &[&str] = &["README", "CLAUDE", "AGENTS", "CHANGELOG", "LICENSE", "CONTRIBUTING", "SKILL", "GEMINI"];

/// Rewrite rule-file references inside `inline code` spans.
pub fn rewrite_links(body: &str, from: Format, to: Format, known: &std::collections::HashSet<String>) -> String {
    let dir = |f: Format| match f { Format::Claude => ".claude/rules", Format::Cursor => ".cursor/rules" };
    let body = &body.replace(dir(from), dir(to));
    let (fe, te) = (format!(".{}", from.ext()), format!(".{}", to.ext()));
    let mut out = String::with_capacity(body.len());
    let mut in_fence = false;
    for line in body.split_inclusive('\n') {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
        }
        if in_fence {
            out += line;
            continue;
        }
        let parts: Vec<&str> = line.split('`').collect();
        for (i, p) in parts.iter().enumerate() {
            if i > 0 {
                out.push('`');
            }
            let is_code = i % 2 == 1 && i < parts.len() - 1;
            if is_code && p.ends_with(fe.as_str()) && !p.contains(char::is_whitespace) {
                let stem = &p[..p.len() - fe.len()];
                let base = stem.rsplit('/').next().unwrap_or(stem);
                let listed = known.is_empty() || known.contains(stem) || known.contains(base);
                if listed && !base.is_empty() && !KEEP_MD.contains(&base) && !p.contains("://") {
                    out += stem;
                    out += &te;
                    continue;
                }
            }
            out += p;
        }
    }
    out
}

pub fn rename_agent(body: &str, from: Format, to: Format) -> String {
    crate::agent::translate(body, from, to)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CURSOR: &str = "---\ndescription: Demo rule\nglobs: [\"**/*.rs\", \"**/*.c\"]\nalwaysApply: false\n---\n\n# Demo\n\nSee `git/x.mdc` and `README.md`. Cursor default.\n";

    #[test]
    fn roundtrip_cursor_claude_cursor() {
        let o = Options { rewrite_links: true, ..Default::default() };
        let r = parse(CURSOR, Format::Cursor).unwrap();
        let (claude, w) = render(&r, Format::Cursor, Format::Claude, &o);
        assert!(w.is_empty(), "{w:?}");
        assert!(claude.contains("paths:\n  - \"**/*.rs\"\n  - \"**/*.c\"\n"));
        assert!(claude.contains("`git/x.md`") && claude.contains("Claude default"));
        let r2 = parse(&claude, Format::Claude).unwrap();
        let (back, _) = render(&r2, Format::Claude, Format::Cursor, &o);
        assert_eq!(back, CURSOR);
    }

    #[test]
    fn always_apply_maps_to_no_paths() {
        let r = parse("---\ndescription: x\nglobs: []\nalwaysApply: true\n---\n# A\n", Format::Cursor).unwrap();
        let (c, _) = render(&r, Format::Cursor, Format::Claude, &Options::default());
        assert!(!c.contains("paths"));
    }

    #[test]
    fn agent_requested_warns() {
        let r = parse("---\ndescription: x\nglobs:\nalwaysApply: false\n---\n# A\n", Format::Cursor).unwrap();
        assert_eq!(r.activation, Activation::AgentRequested);
        let (_, w) = render(&r, Format::Cursor, Format::Claude, &Options::default());
        assert_eq!(w.len(), 1);
    }

}
