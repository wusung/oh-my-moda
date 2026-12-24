# SA-182（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-182 第一步：啟動時載入 `.claude/rules/` 中沒有 `paths` 的規則（REQ-182 FR-182-01～03、07～09、13 的這一部分）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-swe-ommd`（分支 `SA-182-swe-ommd`，已建好）。

## 需求
- 讀取 `~/.claude/rules/` 與專案 `.claude/rules/` 下所有 `.md`（含子目錄），接在 AGENTS.md 之後，先 user 後 project。
- 去掉 frontmatter；有 `paths` 的規則先略過。frontmatter 壞掉視為沒有 `paths`。
- 連結的實際位置要在專案內（user 規則為規則目錄內）；繞成一圈不會卡住。
- 讀不到的檔案警告一行，其餘照常載入。`--setting-sources` 沒有 `project` 時不看專案的規則。
- 不做：依路徑載入、`claudeMdExcludes`、`trustedExternalRules`、`--add-dir`。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 用 Write 建立新檔時，內容直接換行，不要把換行寫成兩個字元；寫完用 `wc -l` 確認不是 1 行。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 5 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/rules.rs`
```
//! SA-182（REQ-182 FR-182-01～03、07～09、13）：`.claude/rules/` 的規則檔。
//! 目前只載入沒有 `paths` 的規則；帶 `paths` 的要等讀寫到相符的檔案才載入，尚未實作。

use super::{ClaudeMdInjection, find_project_root, render_layer};
use oh_my_moda_config::link_registry::{canonicalize, read_to_string};
use serde_yaml::Value;
use std::path::{Path, PathBuf};

const NEWLINE: char = 10u8 as char;

/// 把規則檔接在 `injection` 之後：先 user 後 project，各依路徑排序。
pub(super) fn append(injection: ClaudeMdInjection, cwd: &Path, home: &Path) -> ClaudeMdInjection {
    let sources = oh_my_moda_config::env::lookup_env("OMMD_SETTING_SOURCES");
    let project = sources.is_none_or(|list| list.split(',').any(|source| source.trim() == "project"));
    let (rules, warnings) = load(cwd, home, project);
    let blocks: Vec<String> = injection.block.into_iter().chain(rules).collect();
    let gap: String = [NEWLINE; 2].iter().collect();
    ClaudeMdInjection {
        block: (!blocks.is_empty()).then(|| blocks.join(&gap)),
        warnings: injection.warnings.into_iter().chain(warnings).collect(),
    }
}

/// 回傳（各規則的區塊, 警告）。`project` 為 false 時不看專案的規則。
fn load(cwd: &Path, home: &Path, project: bool) -> (Vec<String>, Vec<String>) {
    let user = home.join(".claude/rules");
    let mut layers = vec![("user rule", canonicalize(&user).ok(), user)];
    if project {
        let root = find_project_root(cwd);
        let folder = root.join(".claude/rules");
        layers.push(("project rule", Some(root), folder));
    }
    let (mut blocks, mut warnings, mut visited) = (Vec::new(), Vec::new(), Vec::new());
    for (tag, inside, folder) in layers {
        let Some(inside) = inside else { continue };
        let mut files = Vec::new();
        collect(&folder, &inside, &mut visited, &mut files);
        files.sort();
        for path in files {
            match read_to_string(&path) {
                Ok(content) => blocks.extend(unscoped(&content).map(|body| render_layer(tag, &path, body))),
                Err(e) => warnings.push(format!("ommd: warning: cannot read {tag} at {}: {e}", path.display())),
            }
        }
    }
    (blocks, warnings)
}

/// 收集 `path` 之下的 `.md`。連結可以跟隨，但實際位置要在 `inside` 之內；
/// 同一個檔案或目錄只走一次，連結繞成一圈時也會停。
fn collect(path: &Path, inside: &Path, visited: &mut Vec<PathBuf>, files: &mut Vec<PathBuf>) {
    let Ok(real) = canonicalize(path) else { return };
    if visited.contains(&real) {
        return;
    }
    if !real.starts_with(inside) {
        tracing::debug!("rule skipped (external-unapproved): {}", path.display());
        return;
    }
    if real.is_dir() {
        let entries = std::fs::read_dir(&real).into_iter().flatten().flatten();
        let mut names: Vec<_> = entries.map(|entry| entry.file_name()).collect();
        names.sort();
        visited.push(real);
        for name in names {
            collect(&path.join(name), inside, visited, files);
        }
    } else if real.is_file() && path.extension().is_some_and(|extension| extension == "md") {
        visited.push(real);
        files.push(path.to_path_buf());
    }
}

/// 去掉 frontmatter 的內容；有 `paths` 時為 `None`。frontmatter 不是合法 YAML 時視為沒有 `paths`。
fn unscoped(content: &str) -> Option<&str> {
    let (yaml, body) = split(content);
    let fields: Value = serde_yaml::from_str(yaml).unwrap_or_default();
    let scoped = fields.get("paths").is_some_and(|paths| !paths.is_null());
    (!scoped).then_some(body)
}

/// 切成（frontmatter, 內文）；沒有 frontmatter 或沒有結尾時，整份都是內文。
fn split(content: &str) -> (&str, &str) {
    let mut lines = content.split_inclusive(NEWLINE);
    let start = match lines.next() {
        Some(first) if first.trim_end() == "---" => first.len(),
        _ => return ("", content),
    };
    let mut at = start;
    for line in lines {
        if line.trim_end() == "---" {
            return (&content[start..at], &content[at + line.len()..]);
        }
        at += line.len();
    }
    ("", content)
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/rules/tests.rs`
```
use super::*;
use std::fs;
use std::os::unix::fs::symlink;

struct Fixture {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

impl Fixture {
    /// `proj` 是 git repo，`home` 是家目錄。
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        fs::create_dir_all(root.join("proj/.git")).unwrap();
        Self { _dir: dir, root }
    }

    fn write(&self, path: &str, content: impl AsRef<[u8]>) -> PathBuf {
        let path = self.root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, content).unwrap();
        path
    }

    fn load(&self, project: bool) -> (Vec<String>, Vec<String>) {
        load(&self.root.join("proj"), &self.root.join("home"), project)
    }

    /// 專案的規則，沒有警告。
    fn project(&self, expected: &[(&str, &str)]) {
        let expected = expected.iter().map(|(path, body)| self.block("project rule", path, body)).collect();
        assert_eq!(self.load(true), (expected, Vec::new()));
    }

    fn block(&self, tag: &str, path: &str, body: &str) -> String {
        render_layer(tag, &self.root.join(path), body)
    }
}

fn text(lines: &[&str]) -> String {
    lines.iter().flat_map(|line| line.chars().chain([NEWLINE])).collect()
}

#[test]
fn user_rules_come_first_and_each_layer_is_sorted() {
    let f = Fixture::new();
    for path in ["proj/.claude/rules/b.md", "proj/.claude/rules/a/z.md", "home/.claude/rules/u.md", "proj/.claude/rules/no.txt"] {
        f.write(path, path);
    }
    let user = f.block("user rule", "home/.claude/rules/u.md", "home/.claude/rules/u.md");
    let nested = f.block("project rule", "proj/.claude/rules/a/z.md", "proj/.claude/rules/a/z.md");
    let top = f.block("project rule", "proj/.claude/rules/b.md", "proj/.claude/rules/b.md");
    assert_eq!(f.load(true), (vec![user.clone(), nested, top], Vec::new()));
    assert_eq!(f.load(false), (vec![user], Vec::new()));
}

#[test]
fn frontmatter_is_removed_and_scoped_rules_wait() {
    let f = Fixture::new();
    f.write("proj/.claude/rules/1.md", text(&["---", "title: x", "---", "one"]));
    f.write("proj/.claude/rules/2.md", text(&["---", "paths: [unclosed", "---", "two"]));
    f.write("proj/.claude/rules/3.md", text(&["---", "paths:", "  - src/**", "---", "three"]));
    f.write("proj/.claude/rules/4.md", text(&["---", "four"]));
    let (one, two, four) = (text(&["one"]), text(&["two"]), text(&["---", "four"]));
    f.project(&[("proj/.claude/rules/1.md", &one), ("proj/.claude/rules/2.md", &two), ("proj/.claude/rules/4.md", &four)]);
}

#[test]
fn links_must_stay_inside_and_may_loop() {
    let f = Fixture::new();
    let inside = f.write("proj/docs/inside.md", "in");
    let outside = f.write("other/outside.md", "out");
    let folder = f.root.join("proj/.claude/rules");
    fs::create_dir_all(&folder).unwrap();
    symlink(inside, folder.join("a.md")).unwrap();
    symlink(outside, folder.join("b.md")).unwrap();
    symlink(f.root.join("other"), folder.join("c")).unwrap();
    symlink(&folder, folder.join("d")).unwrap();
    symlink(folder.join("e.md"), folder.join("e.md")).unwrap();
    f.project(&[("proj/.claude/rules/a.md", "in")]);
}

#[test]
fn an_unreadable_rule_only_warns() {
    let f = Fixture::new();
    let bad = f.write("proj/.claude/rules/a.md", [0xff, 0xfe]);
    f.write("proj/.claude/rules/b.md", "ok");
    let (blocks, warnings) = f.load(true);
    assert_eq!(blocks, [f.block("project rule", "proj/.claude/rules/b.md", "ok")]);
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].contains(&bad.display().to_string()), "{warnings:?}");
}
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa182_rules.rs`
```
//! SA-182（REQ-182 AC-182-01、02、09）：`.claude/rules/` 的規則在啟動時送給模型。
#![cfg(unix)]

mod d114_support;

use d114_support::Sandbox;

/// 以 `args` 執行一次，回傳送給模型的全部請求。
fn sent(args: &[&str]) -> String {
    let sandbox = Sandbox::new();
    sandbox.write("proj/AGENTS.md", "MARK-AGENTS");
    sandbox.write("proj/.claude/rules/api/p.md", "MARK-PROJECT");
    sandbox.write("home/.claude/rules/u.md", "MARK-USER");
    let run = sandbox.run(&[args, &["-p", "hi"]].concat());
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    sandbox.requests().concat()
}

#[test]
fn rules_follow_the_instruction_files() {
    let sent = sent(&[]);
    let at = |mark: &str| sent.find(mark).unwrap_or_else(|| panic!("沒有 {mark}"));
    assert!(at("MARK-AGENTS") < at("MARK-USER") && at("MARK-USER") < at("MARK-PROJECT"));
}

#[test]
fn project_rules_need_the_project_source() {
    let sent = sent(&["--setting-sources", "user"]);
    assert!(sent.contains("MARK-USER") && !sent.contains("MARK-PROJECT"));
}
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md.rs`（2 處，用 Edit）

1. 舊：
```
use std::path::{Path, PathBuf};
```
新：
```
use std::path::{Path, PathBuf};

mod rules;
```

2. 舊：
```
    load_layers(hierarchy(cwd, home))
```
新：
```
    rules::append(load_layers(hierarchy(cwd, home)), cwd, home)
```

## 步驟 5：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e '$_ .= q{- 接著讀取 `~/.claude/rules/` 與 `<root>/.claude/rules/` 下所有 `.md`（含子目錄），先 user 後 project，各依路徑排序；frontmatter 不送給模型（SA-182）。} . $/ . q{- frontmatter 有 `paths` 的規則目前不載入。`--setting-sources` 沒有列出 `project` 時，不載入專案的規則。} . $/ . q{- 規則檔是連結時，實際位置必須在專案內（user 規則為 `~/.claude/rules/` 內），否則不載入。} . $/ if index($_, q{- 不再讀取 CLAUDE.md／CLAUDE.local.md。})==0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-swe-ommd diff --stat docs/usage.md`，應為 3 行新增。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 6：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-swe-ommd status --short`（應為 2 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-swe-ommd commit -m 'SA-182: 啟動時載入 .claude/rules 的規則（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-swe-ommd show --stat HEAD`（應為 5 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-182-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit aa0378dc2ebca4e0bfe9ccdb3b197a080747e3ce；第 4 項輸出：status --short 無輸出；show --stat HEAD：5 個檔（docs/usage.md 3 +；claude_md.rs 4 +-；新增 rules.rs、rules/tests.rs、sa182_rules.rs）。未跑測試。
