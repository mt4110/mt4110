//! Pure-Rust profile README repository list updater (`<!-- REPOS:START -->` .. `<!-- REPOS:END -->`).
//! Zero external crate dependencies: parses `groups.yml`, queries GitHub REST API via `curl`,
//! groups and formats public non-fork repositories, and updates `README.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const START_MARK: &str = "<!-- REPOS:START -->";
const END_MARK: &str = "<!-- REPOS:END -->";
const GENERATED_NOTE: &str =
    "<!-- この範囲は tools/readme-sync が上書きします。手で編集しないでください。 -->";
const DESC_LIMIT: usize = 140;

#[derive(Debug, Clone)]
struct GroupDef {
    id: String,
    title: String,
    topic: String,
    order: i32,
    collapsed: bool,
    blurb: String,
}

#[derive(Debug, Clone)]
struct FallbackRule {
    prefix: String,
    group_id: String,
}

#[derive(Debug, Clone)]
struct GroupsConfig {
    owner: String,
    skip: BTreeSet<String>,
    groups: Vec<GroupDef>,
    uncategorized_title: String,
    uncategorized_blurb: String,
    fallbacks: Vec<FallbackRule>,
    assignments: BTreeMap<String, String>,
}

#[derive(Debug, Clone)]
struct RepoInfo {
    name: String,
    html_url: String,
    description: String,
    private: bool,
    fork: bool,
    archived: bool,
    topics: Vec<String>,
}

fn unquote(raw: &str) -> String {
    let s = raw.trim();
    if s.len() >= 2
        && ((s.starts_with('"') && s.ends_with('"')) || (s.starts_with('\'') && s.ends_with('\'')))
    {
        s[1..s.len() - 1].to_string()
    } else {
        s.to_string()
    }
}

fn parse_groups_yml(text: &str) -> Result<GroupsConfig, String> {
    let mut owner = String::new();
    let mut skip = BTreeSet::new();
    let mut groups: Vec<GroupDef> = Vec::new();
    let mut uncat_title = "未分類".to_string();
    let mut uncat_blurb = String::new();
    let mut fallbacks: Vec<FallbackRule> = Vec::new();
    let mut assignments: BTreeMap<String, String> = BTreeMap::new();

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Sec {
        Root,
        Skip,
        Groups,
        Uncategorized,
        Fallback,
        Assignments,
    }
    let mut sec = Sec::Root;
    let mut cur_group: Option<GroupDef> = None;
    let mut cur_fb: Option<FallbackRule> = None;
    let mut cur_assign_repo: Option<String> = None;

    let flush_group = |cur: &mut Option<GroupDef>, list: &mut Vec<GroupDef>| {
        if let Some(g) = cur.take() {
            list.push(g);
        }
    };
    let flush_fb = |cur: &mut Option<FallbackRule>, list: &mut Vec<FallbackRule>| {
        if let Some(f) = cur.take() {
            list.push(f);
        }
    };

    for raw_line in text.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = raw_line.len() - raw_line.trim_start_matches(' ').len();
        if indent == 0 {
            flush_group(&mut cur_group, &mut groups);
            flush_fb(&mut cur_fb, &mut fallbacks);
            cur_assign_repo = None;
            if let Some((k, v)) = trimmed.split_once(':') {
                let k = k.trim();
                let v = v.trim();
                match k {
                    "owner" => {
                        owner = unquote(v);
                        sec = Sec::Root;
                    }
                    "skip" => sec = Sec::Skip,
                    "groups" => sec = Sec::Groups,
                    "uncategorized" => sec = Sec::Uncategorized,
                    "fallback" => sec = Sec::Fallback,
                    "assignments" => sec = Sec::Assignments,
                    _ => sec = Sec::Root,
                }
            }
            continue;
        }

        match sec {
            Sec::Skip => {
                if let Some(item) = trimmed.strip_prefix("- ") {
                    skip.insert(unquote(item));
                }
            }
            Sec::Groups => {
                let body = if let Some(rest) = trimmed.strip_prefix("- ") {
                    flush_group(&mut cur_group, &mut groups);
                    cur_group = Some(GroupDef {
                        id: String::new(),
                        title: String::new(),
                        topic: String::new(),
                        order: 99,
                        collapsed: false,
                        blurb: String::new(),
                    });
                    rest.trim()
                } else {
                    trimmed
                };
                if let (Some(g), Some((k, v))) = (cur_group.as_mut(), body.split_once(':')) {
                    let val = unquote(v);
                    match k.trim() {
                        "id" => g.id = val,
                        "title" => g.title = val,
                        "topic" => g.topic = val,
                        "order" => g.order = val.parse().unwrap_or(99),
                        "collapsed" => {
                            g.collapsed = matches!(val.as_str(), "true" | "True" | "yes")
                        }
                        "blurb" => g.blurb = val,
                        _ => {}
                    }
                }
            }
            Sec::Uncategorized => {
                if let Some((k, v)) = trimmed.split_once(':') {
                    match k.trim() {
                        "title" => uncat_title = unquote(v),
                        "blurb" => uncat_blurb = unquote(v),
                        _ => {}
                    }
                }
            }
            Sec::Fallback => {
                let body = if let Some(rest) = trimmed.strip_prefix("- ") {
                    flush_fb(&mut cur_fb, &mut fallbacks);
                    cur_fb = Some(FallbackRule {
                        prefix: String::new(),
                        group_id: String::new(),
                    });
                    rest.trim()
                } else {
                    trimmed
                };
                if let (Some(f), Some((k, v))) = (cur_fb.as_mut(), body.split_once(':')) {
                    match k.trim() {
                        "prefix" => f.prefix = unquote(v),
                        "group_id" => f.group_id = unquote(v),
                        _ => {}
                    }
                }
            }
            Sec::Assignments => {
                let body = if let Some(rest) = trimmed.strip_prefix("- ") {
                    cur_assign_repo = None;
                    rest.trim()
                } else {
                    trimmed
                };
                if let Some((k, v)) = body.split_once(':') {
                    match k.trim() {
                        "repo" => cur_assign_repo = Some(unquote(v)),
                        "topic" => {
                            if let Some(repo) = cur_assign_repo.clone() {
                                assignments.insert(repo, unquote(v));
                            }
                        }
                        _ => {}
                    }
                }
            }
            Sec::Root => {}
        }
    }
    flush_group(&mut cur_group, &mut groups);
    flush_fb(&mut cur_fb, &mut fallbacks);
    groups.sort_by_key(|g| g.order);

    if owner.is_empty() {
        return Err("groups.yml missing `owner`".into());
    }
    Ok(GroupsConfig {
        owner,
        skip,
        groups,
        uncategorized_title: uncat_title,
        uncategorized_blurb: uncat_blurb,
        fallbacks,
        assignments,
    })
}

fn has_japanese(s: &str) -> bool {
    s.chars()
        .any(|c| ('\u{3040}'..='\u{30ff}').contains(&c) || ('\u{4e00}'..='\u{9fff}').contains(&c))
}

fn split_bilingual(text: &str) -> String {
    if !has_japanese(text) {
        return text.to_string();
    }
    for (idx, _) in text.match_indices('/') {
        let left = text[..idx].trim_end();
        let right = text[idx + 1..].trim_start();
        if left.is_empty() || !has_japanese(left) || has_japanese(right) {
            continue;
        }
        if right.chars().count() < 30 || !right.starts_with(|c: char| c.is_ascii_alphabetic()) {
            continue;
        }
        return left.to_string();
    }
    text.to_string()
}

fn shorten(text: &str, limit: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= limit {
        return text.to_string();
    }
    let mut best_end: Option<usize> = None;
    for (i, &ch) in chars.iter().enumerate() {
        let end = i + 1;
        if end < 24 || end > limit {
            continue;
        }
        let is_end = matches!(ch, '。' | '！' | '？')
            || (matches!(ch, '.' | '!' | '?')
                && (end == chars.len() || chars[end].is_whitespace()));
        if is_end {
            let prefix: String = chars[..end].iter().collect();
            let balanced = prefix.matches('(').count() == prefix.matches(')').count()
                && prefix.matches('（').count() == prefix.matches('）').count();
            if balanced {
                best_end = Some(end);
            }
        }
    }
    if let Some(end) = best_end {
        return chars[..end]
            .iter()
            .collect::<String>()
            .trim_end()
            .to_string();
    }
    let mut cut: String = chars[..limit.saturating_sub(1)].iter().collect();
    if cut.matches('(').count() > cut.matches(')').count()
        && let Some(pos) = cut.rfind('(')
    {
        cut.truncate(pos);
    }
    if cut.matches('（').count() > cut.matches('）').count()
        && let Some(pos) = cut.rfind('（')
    {
        cut.truncate(pos);
    }
    let trimmed = cut.trim_end_matches([' ', '、', ',', ';', ':', '・', '-', '/']);
    format!("{trimmed}…")
}

fn clean_description(desc: &str) -> String {
    if desc.trim().is_empty() {
        return String::new();
    }
    let normalized = desc
        .replace(['\r', '\n', '\t'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let stripped = normalized
        .replace("**", "")
        .replace("__", "")
        .replace(START_MARK, "")
        .replace(END_MARK, "");
    let mono = split_bilingual(stripped.trim());
    let short = shorten(mono.trim(), DESC_LIMIT);
    short.replace('<', "&lt;").replace('>', "&gt;")
}

fn assign_group<'a>(repo: &RepoInfo, cfg: &'a GroupsConfig) -> Option<&'a str> {
    if repo.archived {
        return Some("archive");
    }
    let mut best: Option<(i32, &str)> = None;
    for t in &repo.topics {
        if let Some(g) = cfg.groups.iter().find(|g| g.topic == *t)
            && best.is_none_or(|(ord, _)| g.order < ord)
        {
            best = Some((g.order, g.id.as_str()));
        }
    }
    if let Some((_, id)) = best {
        return Some(id);
    }
    let lower = repo.name.to_ascii_lowercase();
    for fb in &cfg.fallbacks {
        if !fb.prefix.is_empty() && lower.starts_with(&fb.prefix.to_ascii_lowercase()) {
            return Some(fb.group_id.as_str());
        }
    }
    None
}

fn format_item(repo: &RepoInfo) -> String {
    let desc = clean_description(&repo.description);
    if desc.is_empty() {
        format!("- [{}]({})", repo.name, repo.html_url)
    } else {
        format!("- [{}]({}) — {}", repo.name, repo.html_url, desc)
    }
}

fn render_section(repos: &[RepoInfo], cfg: &GroupsConfig) -> String {
    let mut buckets: BTreeMap<&str, Vec<&RepoInfo>> = BTreeMap::new();
    for g in &cfg.groups {
        buckets.insert(g.id.as_str(), Vec::new());
    }
    let mut uncategorized: Vec<&RepoInfo> = Vec::new();

    for r in repos {
        if r.private || r.fork || cfg.skip.contains(&r.name) {
            continue;
        }
        if let Some(gid) = assign_group(r, cfg) {
            buckets.entry(gid).or_default().push(r);
        } else {
            uncategorized.push(r);
        }
    }

    let mut lines: Vec<String> = vec![GENERATED_NOTE.to_string(), String::new()];
    for g in &cfg.groups {
        let mut items = buckets.remove(g.id.as_str()).unwrap_or_default();
        if items.is_empty() {
            continue;
        }
        items.sort_by_key(|r| r.name.to_ascii_lowercase());
        lines.push(format!("## {}", g.title));
        lines.push(String::new());
        if !g.blurb.is_empty() {
            lines.push(g.blurb.clone());
            lines.push(String::new());
        }
        if g.collapsed {
            lines.push("<details>".into());
            lines.push(format!(
                "<summary>{}（{}件）</summary>",
                g.title,
                items.len()
            ));
            lines.push(String::new());
            for r in items {
                lines.push(format_item(r));
            }
            lines.push(String::new());
            lines.push("</details>".into());
        } else {
            for r in items {
                lines.push(format_item(r));
            }
        }
        lines.push(String::new());
    }

    if !uncategorized.is_empty() {
        uncategorized.sort_by_key(|r| r.name.to_ascii_lowercase());
        lines.push(format!("## {}", cfg.uncategorized_title));
        lines.push(String::new());
        if !cfg.uncategorized_blurb.is_empty() {
            lines.push(cfg.uncategorized_blurb.clone());
            lines.push(String::new());
        }
        for r in uncategorized {
            lines.push(format_item(r));
        }
        lines.push(String::new());
    }
    lines.join("\n").trim_end().to_string()
}

fn fetch_repos_via_gh(owner: &str) -> Result<Vec<RepoInfo>, String> {
    let jq = r#".[] | [.name, .url, (.description // ""), (.isPrivate | tostring), (.isFork | tostring), (.isArchived | tostring), ((.repositoryTopics // []) | map(.name) | join(","))] | @tsv"#;
    let out = Command::new("gh")
        .args([
            "repo",
            "list",
            owner,
            "--limit",
            "200",
            "--json",
            "name,url,description,isPrivate,isFork,isArchived,repositoryTopics",
            "--jq",
            jq,
        ])
        .output()
        .map_err(|e| format!("failed to run gh cli: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "gh repo list failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut repos = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 6 {
            continue;
        }
        let topics = cols
            .get(6)
            .map(|t| {
                t.split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        repos.push(RepoInfo {
            name: cols[0].to_string(),
            html_url: cols[1].to_string(),
            description: cols[2].to_string(),
            private: cols[3] == "true",
            fork: cols[4] == "true",
            archived: cols[5] == "true",
            topics,
        });
    }
    Ok(repos)
}

fn replace_between_markers(readme: &str, body: &str) -> Result<String, String> {
    let start_idx = readme
        .find(START_MARK)
        .ok_or("README.md missing <!-- REPOS:START -->")?;
    let end_idx = readme
        .find(END_MARK)
        .ok_or("README.md missing <!-- REPOS:END -->")?;
    if end_idx < start_idx {
        return Err("<!-- REPOS:END --> appears before <!-- REPOS:START -->".into());
    }
    let prefix = &readme[..start_idx + START_MARK.len()];
    let suffix = &readme[end_idx..];
    Ok(format!("{prefix}\n{body}\n\n{suffix}"))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let dry_run = args.iter().any(|a| a == "--dry-run");
    let overlay = args.iter().any(|a| a == "--overlay-assignments");
    let root = args
        .windows(2)
        .find(|w| w[0] == "--root")
        .map(|w| PathBuf::from(&w[1]))
        .unwrap_or_else(|| PathBuf::from("."));

    let cfg_path = root.join("groups.yml");
    let readme_path = root.join("README.md");

    let cfg_raw = match fs::read_to_string(&cfg_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("read {}: {e}", cfg_path.display());
            return ExitCode::FAILURE;
        }
    };
    let cfg = match parse_groups_yml(&cfg_raw) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("parse groups.yml: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut repos = match fetch_repos_via_gh(&cfg.owner) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    if overlay {
        for r in &mut repos {
            if let Some(topic) = cfg.assignments.get(&r.name)
                && !r.topics.contains(topic)
            {
                r.topics.push(topic.clone());
            }
        }
    }
    let rendered = render_section(&repos, &cfg);
    let readme_raw = match fs::read_to_string(&readme_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("read {}: {e}", readme_path.display());
            return ExitCode::FAILURE;
        }
    };
    let updated = match replace_between_markers(&readme_raw, &rendered) {
        Ok(u) => u,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    if dry_run {
        println!("{rendered}");
        return ExitCode::SUCCESS;
    }
    if updated != readme_raw {
        if let Err(e) = fs::write(&readme_path, &updated) {
            eprintln!("write {}: {e}", readme_path.display());
            return ExitCode::FAILURE;
        }
        eprintln!("Updated {}", Path::new(&readme_path).display());
    } else {
        eprintln!("No README changes.");
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_precedence_bilingual_trim_and_marker_replace() {
        let yaml = r#"
owner: mt4110
skip:
  - mt4110
groups:
  - id: veil
    title: veil シリーズ
    topic: group-veil
    order: 1
    collapsed: false
    blurb: セキュリティOSS
  - id: archive
    title: アーカイブ
    topic: group-archive
    order: 6
    collapsed: true
    blurb: 保管
uncategorized:
  title: 未分類
  blurb: その他
fallback:
  - prefix: "veil-"
    group_id: veil
"#;
        let cfg = parse_groups_yml(yaml).unwrap();
        let repos = vec![
            RepoInfo {
                name: "veil-presign".into(),
                html_url: "https://github.com/mt4110/veil-presign".into(),
                description: "署名ゲートです。 / Fail-closed pure-Rust pre-execution admission gate for L1-L7.".into(),
                private: false,
                fork: false,
                archived: false,
                topics: vec![],
            },
            RepoInfo {
                name: "veil-blackhole".into(),
                html_url: "https://github.com/mt4110/veil-blackhole".into(),
                description: "Archived DNS observer".into(),
                private: false,
                fork: false,
                archived: true,
                topics: vec!["group-veil".into()],
            },
            RepoInfo {
                name: "mt4110".into(),
                html_url: "https://github.com/mt4110/mt4110".into(),
                description: "profile".into(),
                private: false,
                fork: false,
                archived: false,
                topics: vec![],
            },
        ];
        let rendered = render_section(&repos, &cfg);
        assert!(rendered.contains("veil-presign"));
        assert!(rendered.contains("署名ゲートです。"));
        assert!(!rendered.contains("Fail-closed"));
        assert!(rendered.contains("<details>"));
        assert!(rendered.contains("veil-blackhole"));
        assert!(!rendered.contains("[mt4110]"));

        let base = format!("Header\n{START_MARK}\nold\n{END_MARK}\nFooter");
        let replaced = replace_between_markers(&base, &rendered).unwrap();
        assert!(replaced.contains("veil-presign"));
        assert!(replaced.ends_with("Footer"));
    }
}
