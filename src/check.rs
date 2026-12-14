use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use time::PrimitiveDateTime;

const STATUSES: &[&str] = &["pending", "in_progress", "blocked", "done", "superseded"];
const NEEDED: &[&str] = &[
    "ID",
    "Description",
    "Dependencies",
    "Status",
    "Acceptance condition",
    "Evidence",
];
const BUDGETS: &[(&str, usize)] = &[
    ("Description", 120),
    ("Acceptance condition", 200),
    ("Evidence", 300),
];
const EMPTY: &[&str] = &["", "-", "—", "–"];

pub struct CheckOptions {
    pub root: PathBuf,
    pub ledger: String,
    pub docs: String,
    pub threshold: u64,
}

pub fn run(opts: CheckOptions) -> Result<(), Box<dyn std::error::Error>> {
    let root = fs::canonicalize(&opts.root).unwrap_or(opts.root);
    let ledger = root.join(&opts.ledger);
    if !ledger.is_file() {
        eprintln!("error: ledger not found: {}", ledger.display());
        return Err("ledger not found".into());
    }

    let text = fs::read_to_string(&ledger)?;
    let mut errors: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    let size = fs::metadata(&ledger)?.len();
    if size > opts.threshold {
        warnings.push(format!(
            "ledger is {size} bytes (threshold {}); propose archiving",
            opts.threshold
        ));
    }

    let (header, rows, parse_errors) = parse_tasks(&text);
    errors.extend(parse_errors);

    let (by_id, row_errors, row_warnings) = if header.is_empty() {
        (BTreeMap::new(), Vec::new(), Vec::new())
    } else {
        check_rows(&header, &rows)
    };
    errors.extend(row_errors);
    warnings.extend(row_warnings);

    let (log_errors, log_warnings) = check_log(&text, &by_id);
    errors.extend(log_errors);
    warnings.extend(log_warnings);

    if !header.is_empty() {
        warnings.extend(check_docs(&root.join(&opts.docs), &by_id, &header));
    }

    let stderr = io::stderr();
    let mut err = stderr.lock();
    for item in &warnings {
        let _ = writeln!(err, "warning: {item}");
    }
    for item in &errors {
        let _ = writeln!(err, "error: {item}");
    }
    println!(
        "{} errors, {} warnings, {} tasks",
        errors.len(),
        warnings.len(),
        by_id.len()
    );

    if errors.is_empty() {
        Ok(())
    } else {
        Err("ledger check failed".into())
    }
}

fn split_row(line: &str) -> Vec<String> {
    let mut line = line.trim_end_matches(['\n', '\r']).to_string();
    if line.ends_with('|') && !line.ends_with("\\|") {
        line.pop();
    }
    let line = if let Some(rest) = line.strip_prefix('|') {
        rest
    } else {
        line.as_str()
    };
    split_unescaped(line)
        .into_iter()
        .map(|c| c.trim().replace("\\|", "|"))
        .collect()
}

fn split_unescaped(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() && chars[i + 1] == '|' {
            cur.push('\\');
            cur.push('|');
            i += 2;
            continue;
        }
        if chars[i] == '|' {
            out.push(std::mem::take(&mut cur));
            i += 1;
            continue;
        }
        cur.push(chars[i]);
        i += 1;
    }
    out.push(cur);
    out
}

fn is_separator(line: &str) -> bool {
    let cells = split_row(line);
    !cells.is_empty()
        && cells.iter().all(|c| {
            let t = c.trim();
            is_sep_cell(t)
        })
}

fn is_sep_cell(c: &str) -> bool {
    if c.is_empty() {
        return false;
    }
    let bytes = c.as_bytes();
    let mut i = 0;
    if bytes[0] == b':' {
        i = 1;
    }
    let start = i;
    while i < bytes.len() && bytes[i] == b'-' {
        i += 1;
    }
    if i - start < 3 {
        return false;
    }
    if i < bytes.len() {
        if bytes[i] == b':' {
            i += 1;
        } else {
            return false;
        }
    }
    i == bytes.len()
}

fn section<'a>(text: &'a str, heading: &str) -> &'a str {
    let needle = format!("## {heading}");
    let Some(idx) = text.find(&needle) else {
        return "";
    };
    // Ensure start-of-line match.
    if idx > 0 {
        let prev = text.as_bytes()[idx - 1];
        if prev != b'\n' {
            // try next occurrences
            let mut search_from = idx + needle.len();
            loop {
                let Some(rel) = text[search_from..].find(&needle) else {
                    return "";
                };
                let abs = search_from + rel;
                if abs == 0 || text.as_bytes()[abs - 1] == b'\n' {
                    return section_from(text, abs, &needle);
                }
                search_from = abs + needle.len();
            }
        }
    }
    section_from(text, idx, &needle)
}

fn section_from<'a>(text: &'a str, idx: usize, needle: &str) -> &'a str {
    let after_heading = idx + needle.len();
    let rest_start = match text[after_heading..].find('\n') {
        Some(n) => after_heading + n + 1,
        None => return "",
    };
    let rest = &text[rest_start..];
    // Find next ## at start of line
    if let Some(rel) = rest.find("\n## ") {
        // Include the newline before the next ## heading.
        return &rest[..rel + 1];
    }
    if rest.starts_with("## ") {
        return "";
    }
    rest
}

fn parse_tasks(text: &str) -> (Vec<String>, Vec<Vec<String>>, Vec<String>) {
    let mut errors = Vec::new();
    let body = section(text, "Tasks");
    let mut rows = Vec::new();
    let mut header: Vec<String> = Vec::new();
    for raw in body.lines() {
        if !raw.trim_start().starts_with('|') {
            if !header.is_empty() && raw.trim_start().starts_with("##") {
                break;
            }
            continue;
        }
        let cells = split_row(raw);
        if header.is_empty() {
            header = cells;
            continue;
        }
        if is_separator(raw) {
            if cells.len() != header.len() {
                errors.push(format!(
                    "separator has {} columns, header has {}",
                    cells.len(),
                    header.len()
                ));
            }
            continue;
        }
        rows.push(cells);
    }
    if header.is_empty() {
        errors.push("no Tasks table header".to_string());
    }
    (header, rows, errors)
}

fn empty(cell: &str) -> bool {
    EMPTY.contains(&cell.trim())
}

fn is_task_id(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.is_empty() {
        return false;
    }
    if !(bytes[0].is_ascii_uppercase()) {
        return false;
    }
    let Some(dash) = s.find('-') else {
        return false;
    };
    if dash == 0 {
        return false;
    }
    let prefix = &s[..dash];
    let num = &s[dash + 1..];
    if prefix.is_empty() || num.is_empty() {
        return false;
    }
    if !prefix
        .chars()
        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
    {
        return false;
    }
    num.chars().all(|c| c.is_ascii_digit())
}

fn find_ids_in_text(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_uppercase() {
            let start = i;
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_uppercase() || chars[i].is_ascii_digit()) {
                i += 1;
            }
            if i < chars.len() && chars[i] == '-' {
                i += 1;
                let num_start = i;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
                if i > num_start {
                    // word boundary: prev and next
                    let prev_ok = start == 0 || !chars[start - 1].is_ascii_alphanumeric();
                    let next_ok = i == chars.len() || !chars[i].is_ascii_alphanumeric();
                    if prev_ok && next_ok {
                        let id: String = chars[start..i].iter().collect();
                        if is_task_id(&id) {
                            out.push(id);
                        }
                    }
                    continue;
                }
            }
            continue;
        }
        i += 1;
    }
    out
}

fn check_rows(
    header: &[String],
    rows: &[Vec<String>],
) -> (BTreeMap<String, Vec<String>>, Vec<String>, Vec<String>) {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut by_id: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let col: BTreeMap<&str, usize> = header
        .iter()
        .enumerate()
        .map(|(i, name)| (name.as_str(), i))
        .collect();

    for name in NEEDED {
        if !col.contains_key(name) {
            errors.push(format!("missing column '{name}'"));
            return (by_id, errors, warnings);
        }
    }

    let id_i = col["ID"];
    let status_i = col["Status"];
    let evidence_i = col["Evidence"];
    let deps_i = col["Dependencies"];

    for (n, cells) in rows.iter().enumerate() {
        let loc = format!("row {}", n + 1);
        if cells.len() != header.len() {
            errors.push(format!(
                "{loc}: {} columns, header has {}",
                cells.len(),
                header.len()
            ));
            continue;
        }
        let task_id = &cells[id_i];
        if !is_task_id(task_id) {
            errors.push(format!("{loc}: bad ID '{task_id}'"));
            continue;
        }
        if by_id.contains_key(task_id) {
            errors.push(format!("{loc}: duplicate ID {task_id}"));
        }
        by_id.insert(task_id.clone(), cells.clone());
        let status = &cells[status_i];
        if !STATUSES.contains(&status.as_str()) {
            errors.push(format!("{task_id}: bad status '{status}'"));
        }
        let evidence = &cells[evidence_i];
        if (status == "done" || status == "blocked") && empty(evidence) {
            errors.push(format!("{task_id}: {status} requires evidence"));
        }
        if status == "superseded" {
            let others: Vec<String> = cells
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != id_i && *i != deps_i)
                .flat_map(|(_, cell)| find_ids_in_text(cell))
                .filter(|m| m != task_id)
                .collect();
            if others.is_empty() {
                errors.push(format!("{task_id}: superseded must name a replacement ID"));
            }
        }
        for (name, limit) in BUDGETS {
            let value = &cells[col[*name]];
            if value.len() > *limit {
                warnings.push(format!(
                    "{task_id}: {name} is {} chars (budget {limit})",
                    value.len()
                ));
            }
        }
    }

    let skip_ids: HashSet<usize> = [id_i, deps_i].into_iter().collect();
    // Collect keys first to avoid borrow issues while mutating errors
    let task_ids: Vec<String> = by_id.keys().cloned().collect();
    for task_id in task_ids {
        let cells = by_id.get(&task_id).unwrap();
        let deps_raw = &cells[deps_i];
        if !empty(deps_raw) {
            for dep in deps_raw.split(|c: char| c == ',' || c.is_whitespace()) {
                if dep.is_empty() {
                    continue;
                }
                if !is_task_id(dep) {
                    errors.push(format!("{task_id}: bad dependency '{dep}'"));
                } else if !by_id.contains_key(dep) {
                    errors.push(format!("{task_id}: dependency {dep} is not in the table"));
                } else if cells[status_i] == "done" {
                    let dep_status = &by_id[dep][status_i];
                    if dep_status != "done" && dep_status != "superseded" {
                        warnings.push(format!("{task_id}: done depends on {dep} ({dep_status})"));
                    }
                }
            }
        }
        if cells[status_i] == "superseded" {
            let named: String = cells
                .iter()
                .enumerate()
                .filter(|(i, _)| !skip_ids.contains(i))
                .map(|(_, c)| c.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            for other in find_ids_in_text(&named) {
                if other != task_id && !by_id.contains_key(&other) {
                    errors.push(format!(
                        "{task_id}: replacement {other} is not in the table"
                    ));
                    break;
                }
            }
        }
    }
    (by_id, errors, warnings)
}

fn check_log(text: &str, by_id: &BTreeMap<String, Vec<String>>) -> (Vec<String>, Vec<String>) {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let body = section(text, "Chronological UTC Log");
    if body.trim().is_empty() {
        errors.push("missing Chronological UTC Log section".to_string());
        return (errors, warnings);
    }
    let mut seen: Vec<PrimitiveDateTime> = Vec::new();
    for raw in body.lines() {
        if !raw.starts_with("### ") {
            continue;
        }
        match parse_log_heading(raw) {
            None => {
                let preview: String = raw.chars().take(80).collect();
                warnings.push(format!("log heading not in expected format: {preview}"));
            }
            Some((stamp, ids)) => {
                if let Some(prev) = seen.last() {
                    if stamp > *prev {
                        errors.push(format!(
                            "log not newest-first: {} follows {}",
                            format_stamp(&stamp),
                            format_stamp(prev)
                        ));
                    }
                }
                seen.push(stamp);
                for task_id in ids {
                    if !by_id.contains_key(&task_id) {
                        warnings.push(format!(
                            "log cites {task_id} which is not in the Tasks table"
                        ));
                    }
                }
            }
        }
    }
    (errors, warnings)
}

fn parse_log_heading(raw: &str) -> Option<(PrimitiveDateTime, Vec<String>)> {
    // ### YYYY-MM-DDTHH:MM:SSZ — .+ (ID[, ID]*)
    let rest = raw.strip_prefix("### ")?;
    if rest.len() < 20 {
        return None;
    }
    let stamp_str = &rest[..20];
    if !stamp_str.ends_with('Z') {
        return None;
    }
    let stamp = parse_stamp(stamp_str)?;
    let after = rest[20..].strip_prefix(" — ")?;
    let trimmed = after.trim_end();
    if !trimmed.ends_with(')') {
        return None;
    }
    let close = trimmed.len() - 1;
    let open = trimmed[..close].rfind(" (")?;
    if open == 0 {
        return None;
    }
    let ids_raw = &trimmed[open + 2..close];
    let mut ids = Vec::new();
    for part in ids_raw.split(", ") {
        if !is_task_id(part) {
            return None;
        }
        ids.push(part.to_string());
    }
    if ids.is_empty() {
        return None;
    }
    Some((stamp, ids))
}

fn parse_stamp(s: &str) -> Option<PrimitiveDateTime> {
    // YYYY-MM-DDTHH:MM:SSZ
    if s.len() != 20 || !s.ends_with('Z') {
        return None;
    }
    let date = &s[..10];
    let time_part = &s[11..19];
    if s.as_bytes()[10] != b'T' {
        return None;
    }
    let year: i32 = date[..4].parse().ok()?;
    let month: u8 = date[5..7].parse().ok()?;
    let day: u8 = date[8..10].parse().ok()?;
    let hour: u8 = time_part[..2].parse().ok()?;
    let minute: u8 = time_part[3..5].parse().ok()?;
    let second: u8 = time_part[6..8].parse().ok()?;
    if date.as_bytes()[4] != b'-' || date.as_bytes()[7] != b'-' {
        return None;
    }
    if time_part.as_bytes()[2] != b':' || time_part.as_bytes()[5] != b':' {
        return None;
    }
    let month = time::Month::try_from(month).ok()?;
    let date = time::Date::from_calendar_date(year, month, day).ok()?;
    let time_of_day = time::Time::from_hms(hour, minute, second).ok()?;
    Some(PrimitiveDateTime::new(date, time_of_day))
}

fn format_stamp(dt: &PrimitiveDateTime) -> String {
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        dt.year(),
        u8::from(dt.month()),
        dt.day(),
        dt.hour(),
        dt.minute(),
        dt.second()
    )
}

fn check_docs(
    docs: &Path,
    by_id: &BTreeMap<String, Vec<String>>,
    header: &[String],
) -> Vec<String> {
    let mut warnings = Vec::new();
    if !docs.is_dir() {
        warnings.push(format!("docs dir missing: {}", docs.display()));
        return warnings;
    }
    let status_i = match header.iter().position(|h| h == "Status") {
        Some(i) => i,
        None => return warnings,
    };
    let mut blob = String::new();
    if let Ok(()) = collect_md(docs, &mut blob) {
        for (task_id, cells) in by_id {
            if cells.get(status_i).map(|s| s.as_str()) == Some("done") {
                let found = find_ids_in_text(&blob).iter().any(|id| id == task_id);
                if !found {
                    // also accept word-boundary style: search for task_id with boundaries
                    if !id_cited_in(&blob, task_id) {
                        warnings.push(format!("{task_id} is done but not cited in docs/"));
                    }
                }
            }
        }
    }
    warnings
}

fn id_cited_in(blob: &str, task_id: &str) -> bool {
    find_ids_in_text(blob).iter().any(|id| id == task_id)
}

fn collect_md(dir: &Path, out: &mut String) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let ty = entry.file_type()?;
        if ty.is_dir() {
            collect_md(&path, out)?;
        } else if ty.is_file() && path.extension().and_then(|e| e.to_str()) == Some("md") {
            out.push_str(&fs::read_to_string(&path)?);
            out.push('\n');
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_escaped_pipe() {
        let cells = split_row("| a | `rg 'a\\|b' docs/` |");
        assert_eq!(cells.len(), 2);
        assert_eq!(cells[1], "`rg 'a|b' docs/`");
    }

    #[test]
    fn task_id_ok() {
        assert!(is_task_id("ART-001"));
        assert!(is_task_id("BP-035"));
        assert!(!is_task_id("art-001"));
        assert!(!is_task_id("ART-"));
        assert!(!is_task_id("-001"));
    }

    #[test]
    fn log_heading_multi_id() {
        let h = "### 2026-11-08T07:13:46Z — two ids (ART-001, ART-002)";
        let (stamp, ids) = parse_log_heading(h).unwrap();
        assert_eq!(format_stamp(&stamp), "2026-11-08T07:13:46Z");
        assert_eq!(ids, vec!["ART-001".to_string(), "ART-002".to_string()]);
    }

    #[test]
    fn sep_cell() {
        assert!(is_sep_cell("---"));
        assert!(is_sep_cell(":---:"));
        assert!(!is_sep_cell("--"));
        assert!(!is_sep_cell("abc"));
    }
}
