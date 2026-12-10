use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_ledgibly"))
}

fn tmpdir() -> PathBuf {
    static N: AtomicU64 = AtomicU64::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let base = std::env::temp_dir().join(format!(
        "ledgibly-test-{}-{}-{}",
        std::process::id(),
        n,
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&base).unwrap();
    base
}

fn run(args: &[&str]) -> std::process::Output {
    Command::new(bin()).args(args).output().unwrap()
}

fn run_home(home: &Path, args: &[&str]) -> std::process::Output {
    Command::new(bin())
        .args(args)
        .env("HOME", home)
        .env("USERPROFILE", home)
        .output()
        .unwrap()
}

fn assert_ok(out: &std::process::Output) {
    assert!(
        out.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn assert_fail(out: &std::process::Output) {
    assert!(
        !out.status.success(),
        "expected failure\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

fn replace_row(ledger: &Path, old_prefix: &str, new_row: &str) {
    let text = read(ledger);
    let mut out = String::new();
    let mut found = false;
    for line in text.lines() {
        if line.starts_with(old_prefix) {
            out.push_str(new_row.trim_end());
            out.push('\n');
            found = true;
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    assert!(found, "row starting with {old_prefix} not found");
    fs::write(ledger, out).unwrap();
}

#[test]
fn init_missing_name_value_fails() {
    let root = tmpdir();
    let out = run(&["init", &root.join("x").to_string_lossy(), "--name"]);
    assert_fail(&out);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("requires a value")
            || err.contains("value required")
            || err.contains("error:"),
        "stderr={err}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn init_full_modules_and_check() {
    let root = tmpdir();
    let app = root.join("app");
    let out = run(&[
        "init",
        &app.to_string_lossy(),
        "--name",
        "DemoApp",
        "--prefixes",
        "ART FE BE DOC QA",
        "--verify",
        "ledgibly check",
        "--with",
        "figma,source-docs,python-uv,formatter,database-design,rtk",
        "--harness",
        "claude,copilot",
    ]);
    assert_ok(&out);

    let leftover = Command::new("rg")
        .args(["-n", r"\{\{[A-Z][A-Z0-9_]*\}\}", &app.to_string_lossy()])
        .output();
    if let Ok(o) = leftover {
        assert!(
            o.stdout.is_empty(),
            "unreplaced placeholders:\n{}",
            String::from_utf8_lossy(&o.stdout)
        );
    } else {
        // Fallback without rg: walk markdown
        for entry in walkdir(&app) {
            if let Some(ext) = entry.extension().and_then(|e| e.to_str()) {
                if matches!(ext, "md" | "mdc") {
                    let t = read(&entry);
                    assert!(
                        !t.contains("{{PROJECT}}") && !t.contains("{{PREFIX}}"),
                        "placeholder left in {}",
                        entry.display()
                    );
                }
            }
        }
    }

    assert!(!app.join(".cursor/skills").exists());
    assert!(app.join(".agents/skills").is_dir());
    assert!(app.join(".cursor/rules/ponytail.mdc").is_file());
    assert!(app.join(".gitignore").is_file());
    assert!(app.join("docs/ui/screens.md").is_file());
    assert!(app.join("docs/sources/README.md").is_file());
    assert!(app.join(".agents/skills/source-docs/SKILL.md").is_file());
    assert!(app
        .join(".agents/skills/python-uv-workflow/SKILL.md")
        .is_file());
    assert!(app
        .join(".agents/skills/database-design/SKILL.md")
        .is_file());
    assert!(app.join(".cursor/rules/formatting.mdc").is_file());
    assert!(app.join(".cursor/rules/rtk.mdc").is_file());
    assert!(app.join("CLAUDE.md").is_file());
    assert_eq!(
        read(&app.join("CLAUDE.md")).lines().next().unwrap(),
        "@AGENTS.md"
    );
    assert!(read(&app.join("AGENTS.md")).contains(".cursor/rules"));
    assert!(read(&app.join("CLAUDE.md")).contains("@.cursor/rules/ponytail.mdc"));
    #[cfg(unix)]
    {
        assert!(app.join(".claude/skills").is_symlink());
        assert_eq!(
            fs::read_link(app.join(".claude/skills")).unwrap(),
            PathBuf::from("../.agents/skills")
        );
    }
    assert!(app.join(".github/copilot-instructions.md").is_file());
    assert!(read(&app.join("AGENTS.md")).contains("DemoApp"));
    assert!(read(&app.join("AGENTS.md")).contains("ART FE BE DOC QA"));
    assert!(read(&app.join("AGENTS.md")).contains("fileKey"));
    assert!(read(&app.join("AGENTS.md")).contains("Sources"));
    assert!(
        read(&app.join("docs/README.md")).contains("docs/ui")
            || read(&app.join("docs/README.md")).contains("ui/README")
    );
    assert!(read(&app.join("docs/README.md")).contains("sources/README"));
    assert!(read(&app.join(".agents/skills/python-uv-workflow/SKILL.md")).contains("Use when"));
    assert!(read(&app.join(".agents/skills/database-design/SKILL.md")).contains("Use when"));
    assert!(!app.join("scripts/ledger_check.py").exists());
    assert!(!app.join("implementation_ledger_archive.md").exists());

    let check = run(&["check", "--root", &app.to_string_lossy()]);
    assert_ok(&check);
    assert!(String::from_utf8_lossy(&check.stdout).contains("0 errors, 0 warnings"));

    // re-init refuses
    let again = run(&[
        "init",
        &app.to_string_lossy(),
        "--name",
        "DemoApp",
        "--prefixes",
        "ART DOC QA",
        "--verify",
        "true",
    ]);
    assert_fail(&again);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn init_bare_and_prefix_seed() {
    let root = tmpdir();
    let bare = root.join("bare");
    assert_ok(&run(&[
        "init",
        &bare.to_string_lossy(),
        "--name",
        "BareApp",
    ]));
    assert!(!bare.join(".cursor/skills").exists());
    assert!(!bare.join("docs/ui").exists());
    assert!(!bare.join(".agents/skills/source-docs/SKILL.md").exists());
    assert!(!bare.join(".cursor/rules/rtk.mdc").exists());
    assert!(!bare.join("CLAUDE.md").exists());
    assert!(!bare.join(".claude/skills").exists());
    assert!(!bare.join(".github/copilot-instructions.md").exists());
    assert_ok(&run(&["check", "--root", &bare.to_string_lossy()]));

    let existing = root.join("existing");
    fs::create_dir_all(existing.join("src")).unwrap();
    let marker = existing.join("src/t.hbs");
    fs::write(&marker, "{{PROJECT}}\r\n").unwrap();
    let orig = fs::read(&marker).unwrap();
    assert_ok(&run(&[
        "init",
        &existing.to_string_lossy(),
        "--name",
        "ExistingApp",
    ]));
    assert_eq!(fs::read(&marker).unwrap(), orig);

    let pfx = root.join("pfx");
    assert_ok(&run(&[
        "init",
        &pfx.to_string_lossy(),
        "--prefixes",
        "FE BE",
    ]));
    let agents = read(&pfx.join("AGENTS.md"));
    assert!(agents.contains("ID prefixes: FE BE"));
    let ledger = read(&pfx.join("implementation_ledger.md"));
    assert!(ledger.contains("| FE-001 |"));
    assert!(ledger.contains("| FE-002 |"));
    assert!(!ledger.contains("| ART-001 |"));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn init_harness_and_rtk_only() {
    let root = tmpdir();

    let rtk = root.join("rtk");
    assert_ok(&run(&[
        "init",
        &rtk.to_string_lossy(),
        "--name",
        "RtkApp",
        "--with",
        "rtk",
    ]));
    assert!(rtk.join(".cursor/rules/rtk.mdc").is_file());

    let claude = root.join("claude");
    assert_ok(&run(&[
        "init",
        &claude.to_string_lossy(),
        "--name",
        "ClaudeApp",
        "--harness",
        "claude",
    ]));
    assert!(claude.join("CLAUDE.md").is_file());
    assert_eq!(
        read(&claude.join("CLAUDE.md")).lines().next().unwrap(),
        "@AGENTS.md"
    );
    assert!(read(&claude.join("AGENTS.md")).contains(".cursor/rules"));
    assert!(read(&claude.join("CLAUDE.md")).contains("@.cursor/rules/ponytail.mdc"));
    #[cfg(unix)]
    {
        assert!(claude.join(".claude/skills").is_symlink());
    }
    assert!(!claude.join(".github/copilot-instructions.md").exists());

    // back-compat: --with claude still works
    let claude2 = root.join("claude2");
    assert_ok(&run(&[
        "init",
        &claude2.to_string_lossy(),
        "--name",
        "Claude2",
        "--with",
        "claude",
    ]));
    assert!(claude2.join("CLAUDE.md").is_file());

    let copilot = root.join("copilot");
    assert_ok(&run(&[
        "init",
        &copilot.to_string_lossy(),
        "--name",
        "CopilotApp",
        "--harness",
        "copilot",
    ]));
    assert!(copilot.join(".github/copilot-instructions.md").is_file());
    assert!(!copilot.join("CLAUDE.md").exists());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn install_skills_hub_claude_force_and_cursor_retire() {
    let root = tmpdir();
    let home = root.join("home");
    fs::create_dir_all(&home).unwrap();

    let out = run_home(&home, &["install-skills"]);
    assert_ok(&out);
    assert!(home
        .join(".agents/skills/keep-implementation-ledger/SKILL.md")
        .is_file());
    assert!(home.join(".agents/skills/code-review/SKILL.md").is_file());
    assert!(home.join(".agents/skills/figma-ui/SKILL.md").is_file());
    assert!(home
        .join(".agents/skills/keep-implementation-ledger/reference.md")
        .is_file());
    assert!(
        read(&home.join(".agents/skills/keep-implementation-ledger/SKILL.md"))
            .contains("harness plan todos")
    );
    assert!(!home.join(".cursor/skills").exists());
    assert!(!home.join(".claude/skills").exists());

    let out = run_home(&home, &["install-skills", "--claude"]);
    assert_ok(&out);
    assert!(home
        .join(".claude/skills/keep-implementation-ledger/SKILL.md")
        .is_file());

    let out = run_home(&home, &["install-skills"]);
    assert_ok(&out);
    assert!(String::from_utf8_lossy(&out.stdout).contains("already installed"));

    fs::write(home.join(".agents/skills/code-review/SKILL.md"), "dirty").unwrap();
    let out = run_home(&home, &["install-skills", "--force"]);
    assert_ok(&out);
    assert!(String::from_utf8_lossy(&out.stdout).contains("backed up"));
    assert!(read(&home.join(".agents/skills/code-review/SKILL.md")).contains("name: code-review"));
    assert!(home.join(".ledgibly/backups").is_dir());

    fs::create_dir_all(home.join(".cursor/skills/code-review")).unwrap();
    fs::write(home.join(".cursor/skills/code-review/SKILL.md"), "leftover").unwrap();
    let out = run_home(&home, &["install-skills"]);
    assert_ok(&out);
    assert!(String::from_utf8_lossy(&out.stdout).contains("backed up"));
    assert!(!home.join(".cursor/skills/code-review").exists());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn check_pass_fail_and_warnings() {
    let root = tmpdir();
    let bare = root.join("bare");
    assert_ok(&run(&[
        "init",
        &bare.to_string_lossy(),
        "--name",
        "BareApp",
    ]));

    // escaped pipe evidence
    let pipe = root.join("pipe");
    copy_dir(&bare, &pipe);
    replace_row(
        &pipe.join("implementation_ledger.md"),
        "| ART-002 |",
        "| ART-002 | Operational implementation ledger | | done | Ledger has Tasks table, UTC log, and checker passes | `rg 'a\\|b' docs/` passed |",
    );
    assert_ok(&run(&["check", "--root", &pipe.to_string_lossy()]));

    // bad columns
    let columns = root.join("columns");
    copy_dir(&bare, &columns);
    {
        let path = columns.join("implementation_ledger.md");
        let mut text = read(&path);
        text = text.replacen(
            "| ART-002 |",
            "| BAD | x | | done | y | z | extra |\n| ART-002 |",
            1,
        );
        fs::write(&path, text).unwrap();
    }
    assert_fail(&run(&["check", "--root", &columns.to_string_lossy()]));

    // done without evidence
    let no_ev = root.join("no-evidence");
    copy_dir(&bare, &no_ev);
    replace_row(
        &no_ev.join("implementation_ledger.md"),
        "| ART-002 |",
        "| ART-002 | Operational implementation ledger | | done | Ledger has Tasks table, UTC log, and checker passes | |",
    );
    assert_fail(&run(&["check", "--root", &no_ev.to_string_lossy()]));

    // superseded with only a dependency
    let supers = root.join("superseded-dep");
    copy_dir(&bare, &supers);
    {
        let path = supers.join("implementation_ledger.md");
        let text = read(&path);
        let text = text.replacen(
            "| ART-002 |",
            "| ART-003 | replaced | ART-002 | superseded | leftover | |\n| ART-002 |",
            1,
        );
        fs::write(&path, text).unwrap();
    }
    assert_fail(&run(&["check", "--root", &supers.to_string_lossy()]));

    // log not newest-first
    let log_order = root.join("log-order");
    copy_dir(&bare, &log_order);
    {
        let path = log_order.join("implementation_ledger.md");
        let text = read(&path);
        let marker = "## Chronological UTC Log";
        let idx = text.find(marker).unwrap();
        let nl = text[idx..].find('\n').unwrap() + idx;
        let extra = "\n\n### 2020-01-01T00:00:00Z — old (ART-002)\n\n### 2021-01-01T00:00:00Z — newer (ART-002)\n";
        let mut out = String::new();
        out.push_str(&text[..=nl]);
        out.push_str(extra);
        out.push_str(&text[nl + 1..]);
        fs::write(&path, out).unwrap();
    }
    assert_fail(&run(&["check", "--root", &log_order.to_string_lossy()]));

    // done depends on pending -> warning, 0 errors
    let depwarn = root.join("depwarn");
    copy_dir(&bare, &depwarn);
    {
        let path = depwarn.join("implementation_ledger.md");
        let text = read(&path);
        let text = text.replacen(
            "| ART-002 | Operational implementation ledger | |",
            "| ART-003 | leftover work | | pending | still open | |\n| ART-002 | Operational implementation ledger | ART-003 |",
            1,
        );
        fs::write(&path, text).unwrap();
    }
    let out = run(&["check", "--root", &depwarn.to_string_lossy()]);
    assert_ok(&out);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("warning: ART-002: done depends on ART-003"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("0 errors"));

    // multi-id log heading
    let twok = root.join("twoids");
    copy_dir(&bare, &twok);
    {
        let path = twok.join("implementation_ledger.md");
        let text = read(&path);
        let stamp = text
            .lines()
            .find_map(|l| {
                l.strip_prefix("### ")
                    .and_then(|r| r.get(..20).map(|s| s.to_string()))
            })
            .unwrap();
        let marker = "## Chronological UTC Log";
        let idx = text.find(marker).unwrap();
        let nl = text[idx..].find('\n').unwrap() + idx;
        let extra = format!("\n\n### {stamp} — two ids (ART-001, ART-002)\n");
        let mut out = String::new();
        out.push_str(&text[..=nl]);
        out.push_str(&extra);
        out.push_str(&text[nl + 1..]);
        fs::write(&path, out).unwrap();
    }
    let out = run(&["check", "--root", &twok.to_string_lossy()]);
    assert_ok(&out);
    assert!(String::from_utf8_lossy(&out.stdout).contains("0 errors"));

    // unknown id in log -> warning
    let badid = root.join("badid");
    copy_dir(&bare, &badid);
    {
        let path = badid.join("implementation_ledger.md");
        let text = read(&path);
        let stamp = text
            .lines()
            .find_map(|l| {
                l.strip_prefix("### ")
                    .and_then(|r| r.get(..20).map(|s| s.to_string()))
            })
            .unwrap();
        let marker = "## Chronological UTC Log";
        let idx = text.find(marker).unwrap();
        let nl = text[idx..].find('\n').unwrap() + idx;
        let extra = format!("\n\n### {stamp} — unknown id (ART-001, NOPE-001)\n");
        let mut out = String::new();
        out.push_str(&text[..=nl]);
        out.push_str(&extra);
        out.push_str(&text[nl + 1..]);
        fs::write(&path, out).unwrap();
    }
    let out = run(&["check", "--root", &badid.to_string_lossy()]);
    assert_ok(&out);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("log cites NOPE-001"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("0 errors"));

    let _ = fs::remove_dir_all(&root);
}

fn copy_dir(src: &Path, dest: &Path) {
    fs::create_dir_all(dest).unwrap();
    for entry in walkdir(src) {
        let meta = match entry.symlink_metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        let rel = entry.strip_prefix(src).unwrap();
        let to = dest.join(rel);
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            fs::create_dir_all(&to).unwrap();
            continue;
        }
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::copy(&entry, &to)
            .unwrap_or_else(|e| panic!("copy {} -> {}: {e}", entry.display(), to.display()));
    }
}

fn walkdir(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = fs::read_dir(dir) else {
            return;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            out.push(path.clone());
            if path.is_dir() && !path.is_symlink() {
                walk(&path, out);
            }
        }
    }
    walk(dir, &mut out);
    out
}
