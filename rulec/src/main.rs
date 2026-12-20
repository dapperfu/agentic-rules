mod agent;
mod frontmatter;
mod rule;
mod validate;

use rule::{Format, Options};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use validate::Severity;

const USAGE: &str = "\
rulec - convert and validate Claude Code / Cursor rule files

USAGE:
  rulec convert --to <claude|cursor> [OPTIONS] <INPUT>...
  rulec validate [--format <claude|cursor>] [--strict] <INPUT>...

IDE/app references are always swapped (Claude Code|Claude <-> Cursor IDE|Cursor,
{{claude_version}} <-> {{cursor_version}}); model references (Claude Sonnet 4,
claude-opus-...) and phrases naming both agents are kept.

INPUT is any mix of files and directories (directories are walked recursively,
picking .md for Claude and .mdc for Cursor; dot-dirs and README/LICENSE are skipped).

CONVERT OPTIONS:
  -t, --to <FMT>         Target format (required)
  -f, --from <FMT>       Source format (default: by extension; .mdc=cursor, .md=claude)
  -o, --out <DIR>        Output directory; directory inputs keep their relative tree.
                         Without it, output is written next to each input.
      --stdout           Print converted files to stdout instead of writing
  -n, --dry-run          Show what would be written
      --force            Overwrite existing output files
      --no-links         Don't rewrite `x.md` <-> `x.mdc` references (only refs to
                         rule files in this batch are rewritten) or .claude/.cursor dirs
      --no-validate      Skip validating the output

VALIDATE OPTIONS:
  -F, --format <FMT>     Force a format (default: by extension)
      --strict           Treat warnings as errors

Exit status: 0 ok, 1 validation errors / conversion failures, 2 usage error.
";

struct Item {
    path: PathBuf,
    /// Path relative to the input root (for mirroring into --out).
    rel: PathBuf,
}

fn skip_name(p: &Path) -> bool {
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    matches!(stem.to_ascii_uppercase().as_str(), "README" | "LICENSE" | "CHANGELOG" | "VALIDATION" | "CLAUDE" | "AGENTS" | "CONTRIBUTING")
}

fn walk(dir: &Path, root: &Path, want: &[&str], out: &mut Vec<Item>) -> std::io::Result<()> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let p = e.path();
        let name = e.file_name();
        if name.to_string_lossy().starts_with('.') && dir != root {
            continue;
        }
        if name.to_string_lossy().starts_with('.') && !matches!(name.to_str(), Some(".claude" | ".cursor")) {
            continue;
        }
        let ft = e.file_type()?;
        if ft.is_dir() {
            if matches!(name.to_str(), Some("target" | "node_modules")) {
                continue;
            }
            walk(&p, root, want, out)?;
        } else if ft.is_file() {
            let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
            if want.contains(&ext) && !skip_name(&p) {
                out.push(Item { rel: p.strip_prefix(root).unwrap().to_path_buf(), path: p });
            }
        }
    }
    Ok(())
}

fn collect(inputs: &[String], want: &[&str]) -> Result<Vec<Item>, String> {
    let mut items = Vec::new();
    for i in inputs {
        let p = PathBuf::from(i);
        let md = std::fs::metadata(&p).map_err(|e| format!("{i}: {e}"))?;
        if md.is_dir() {
            walk(&p, &p, want, &mut items).map_err(|e| format!("{i}: {e}"))?;
        } else {
            let rel = PathBuf::from(p.file_name().unwrap());
            items.push(Item { path: p, rel });
        }
    }
    Ok(items)
}

fn take_val(args: &mut std::vec::IntoIter<String>, flag: &str) -> Result<String, String> {
    args.next().ok_or_else(|| format!("{flag} needs a value"))
}

fn report(path: &Path, issues: &[validate::Issue], strict: bool) -> (usize, usize) {
    let (mut e, mut w) = (0, 0);
    for i in issues {
        let is_err = i.severity == Severity::Error || strict;
        if is_err { e += 1 } else { w += 1 }
        eprintln!("{}: {}: {}", path.display(), if is_err { "error" } else { "warning" }, i.msg);
    }
    (e, w)
}

fn cmd_validate(args: Vec<String>) -> Result<ExitCode, String> {
    let mut fmt: Option<Format> = None;
    let mut strict = false;
    let mut inputs = Vec::new();
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-F" | "--format" => fmt = Some(take_val(&mut it, &a)?.parse()?),
            "--strict" => strict = true,
            "-h" | "--help" => { print!("{USAGE}"); return Ok(ExitCode::SUCCESS); }
            s if s.starts_with('-') => return Err(format!("unknown option {s}")),
            _ => inputs.push(a),
        }
    }
    if inputs.is_empty() {
        return Err("validate: no inputs".into());
    }
    let want: Vec<&str> = match fmt { Some(f) => vec![f.ext()], None => vec!["md", "mdc"] };
    let items = collect(&inputs, &want)?;
    let (mut errs, mut warns, mut files) = (0, 0, 0);
    for it in &items {
        let Some(f) = fmt.or_else(|| Format::from_path(&it.path)) else {
            eprintln!("{}: error: cannot infer format (use --format)", it.path.display());
            errs += 1;
            continue;
        };
        let text = std::fs::read_to_string(&it.path).map_err(|e| format!("{}: {e}", it.path.display()))?;
        let ext = it.path.extension().and_then(|s| s.to_str());
        let (e, w) = report(&it.path, &validate::validate(&text, f, ext), strict);
        errs += e;
        warns += w;
        files += 1;
    }
    eprintln!("{files} file(s) checked: {errs} error(s), {warns} warning(s)");
    Ok(if errs > 0 { ExitCode::from(1) } else { ExitCode::SUCCESS })
}

fn cmd_convert(args: Vec<String>) -> Result<ExitCode, String> {
    let (mut to, mut from): (Option<Format>, Option<Format>) = (None, None);
    let mut out: Option<PathBuf> = None;
    let (mut stdout, mut dry, mut force, mut check) = (false, false, false, true);
    let mut opt = Options { rewrite_links: true, ..Default::default() };
    let mut inputs = Vec::new();
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-t" | "--to" => to = Some(take_val(&mut it, &a)?.parse()?),
            "-f" | "--from" => from = Some(take_val(&mut it, &a)?.parse()?),
            "-o" | "--out" => out = Some(take_val(&mut it, &a)?.into()),
            "--stdout" => stdout = true,
            "-n" | "--dry-run" => dry = true,
            "--force" => force = true,
            "--no-links" => opt.rewrite_links = false,
            "--no-validate" => check = false,
            "-h" | "--help" => { print!("{USAGE}"); return Ok(ExitCode::SUCCESS); }
            s if s.starts_with('-') => return Err(format!("unknown option {s}")),
            _ => inputs.push(a),
        }
    }
    let to = to.ok_or("convert: --to is required")?;
    if inputs.is_empty() {
        return Err("convert: no inputs".into());
    }
    let src = from.unwrap_or(to.other());
    let items = collect(&inputs, &[src.ext()])?;
    for it in &items {
        let stem = it.rel.with_extension("").to_string_lossy().replace('\\', "/");
        opt.known.insert(it.rel.file_stem().unwrap().to_string_lossy().into_owned());
        opt.known.insert(stem);
    }
    let mut failures = 0;
    let mut written = 0;
    for it in &items {
        let f = from.or_else(|| Format::from_path(&it.path)).unwrap_or(src);
        let label = it.path.display();
        let text = match std::fs::read_to_string(&it.path) {
            Ok(t) => t,
            Err(e) => { eprintln!("{label}: error: {e}"); failures += 1; continue; }
        };
        if f == to {
            eprintln!("{label}: skipped: already {to:?} format");
            continue;
        }
        let rule = match rule::parse(&text, f) {
            Ok(r) => r,
            Err(e) => { eprintln!("{label}: error: {e}"); failures += 1; continue; }
        };
        let (rendered, warns) = rule::render(&rule, f, to, &opt);
        for w in &warns {
            eprintln!("{label}: warning: {w}");
        }
        if check {
            let issues: Vec<_> = validate::validate(&rendered, to, None)
                .into_iter().filter(|i| i.severity == Severity::Error).collect();
            if !issues.is_empty() {
                report(&it.path, &issues, false);
                failures += 1;
                continue;
            }
        }
        let dest = match &out {
            Some(d) => d.join(&it.rel),
            None => it.path.clone(),
        }
        .with_extension(to.ext());
        if stdout {
            println!("==> {} <==\n{rendered}", dest.display());
            continue;
        }
        if dest.exists() && !force {
            eprintln!("{}: error: exists (use --force)", dest.display());
            failures += 1;
            continue;
        }
        if dry {
            eprintln!("would write {} -> {}", label, dest.display());
            continue;
        }
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::write(&dest, rendered).map_err(|e| format!("{}: {e}", dest.display()))?;
        eprintln!("{} -> {}", label, dest.display());
        written += 1;
    }
    eprintln!("{} input(s), {written} written, {failures} failed", items.len());
    Ok(if failures > 0 { ExitCode::from(1) } else { ExitCode::SUCCESS })
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprint!("{USAGE}");
        return ExitCode::from(2);
    }
    let cmd = args.remove(0);
    let r = match cmd.as_str() {
        "convert" | "c" => cmd_convert(args),
        "validate" | "v" | "check" => cmd_validate(args),
        "-h" | "--help" | "help" => { print!("{USAGE}"); Ok(ExitCode::SUCCESS) }
        "-V" | "--version" => { println!("rulec {}", env!("CARGO_PKG_VERSION")); Ok(ExitCode::SUCCESS) }
        o => Err(format!("unknown command '{o}'")),
    };
    r.unwrap_or_else(|e| {
        eprintln!("rulec: {e}\n(see rulec --help)");
        ExitCode::from(2)
    })
}
