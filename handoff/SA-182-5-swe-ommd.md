# SA-182-5（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-182 第五步：以 `claudeMdExcludes` 排除 AGENTS.md 與規則檔（REQ-182 FR-182-10 的前半）。接續 SA-182-4-swe-ommd 的 b044ab50c。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-5-swe-ommd`（分支 `SA-182-5-swe-ommd`，已建好）。

## 需求
- 設定鍵 `claudeMdExcludes` 是字串陣列，各層設定合併；型別不對的項目略過，警告一次。
- 樣式比對絕對路徑，支援規則 `paths` 的寫法。
- 檔案是連結時，連結的位置或實際位置相符都排除。
- 不做：`--add-dir` 目錄的規則、`trustedExternalRules`。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 用 Write 建立新檔時，內容直接換行，不要把換行寫成兩個字元；寫完用 `wc -l` 確認不是 1 行。
- 指令或 Edit 沒有效果時，先逐字核對自己抄的內容與本單是否相同，不要假設本單寫錯。
- 同一個檔案有多處修改時，依編號逐一用 Edit 完成，不要合併，也不要整檔重寫；新內容要抄到最後一行。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 9 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-5-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/claude_md_excludes.rs`
```
//! SA-182（REQ-182 FR-182-10）：`claudeMdExcludes`，不載入的 AGENTS.md 與規則檔。

use crate::denied_mcp::SettingsLayer;
use serde_json::Value;
use std::sync::Once;

const KEY: &str = "claudeMdExcludes";

/// 本次選取的各層設定檔與 managed 設定中的樣式，全部合併。
pub fn load() -> Vec<String> {
    static WARNED: Once = Once::new();
    let (patterns, warnings) = from_layers(&crate::settings::broken_files::read_policy_files().layers);
    if !warnings.is_empty() {
        WARNED.call_once(|| warnings.iter().for_each(|warning| eprintln!("{warning}")));
    }
    patterns
}

/// 回傳（樣式, 警告）；型別不對的項目略過並警告。
fn from_layers(layers: &[SettingsLayer]) -> (Vec<String>, Vec<String>) {
    let (mut patterns, mut warnings) = (Vec::new(), Vec::new());
    for source in layers {
        let entries = match source.value.get(KEY) {
            None | Some(Value::Null) => continue,
            Some(Value::Array(entries)) => entries.as_slice(),
            Some(other) => std::slice::from_ref(other),
        };
        let is_list = source.value[KEY].is_array();
        let valid: Vec<String> = entries.iter().filter(|_| is_list).filter_map(Value::as_str).map(str::to_string).collect();
        if valid.len() < entries.len() {
            warnings.push(format!("ommd: warning: {KEY} in {} must be an array of strings", source.path.display()));
        }
        patterns.extend(valid);
    }
    (patterns, warnings)
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-5-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/claude_md_excludes/tests.rs`
```
use super::*;
use serde_json::json;

fn layer(name: &str, value: Value) -> SettingsLayer {
    SettingsLayer { layer: name.to_string(), path: format!("/cfg/{name}.json").into(), value }
}

#[test]
fn every_layer_adds_its_patterns() {
    let layers = [
        layer("project", json!({"claudeMdExcludes": ["/a/**"]})),
        layer("local", json!({"claudeMdExcludes": null})),
        layer("user", json!({"model": "x"})),
        layer("managed", json!({"claudeMdExcludes": ["/b.md"]})),
    ];
    assert_eq!(from_layers(&layers), (vec!["/a/**".to_string(), "/b.md".to_string()], Vec::new()));
}

#[test]
fn wrong_types_are_reported_and_skipped() {
    let layers = [
        layer("project", json!({"claudeMdExcludes": "/a/**"})),
        layer("user", json!({"claudeMdExcludes": ["/b.md", 1]})),
    ];
    let (patterns, warnings) = from_layers(&layers);
    assert_eq!(patterns, ["/b.md"]);
    assert_eq!(warnings.len(), 2);
    assert!(warnings[0].contains("/cfg/project.json") && warnings[1].contains("/cfg/user.json"), "{warnings:?}");
}
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-5-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/excludes.rs`
```
//! SA-182（REQ-182 FR-182-10）：以 `claudeMdExcludes` 排除 AGENTS.md 與規則檔。

use super::rule_paths::RulePaths;
use oh_my_moda_config::link_registry::canonicalize;
use serde_yaml::Value;
use std::path::Path;

pub(super) struct Excludes(RulePaths);

impl Excludes {
    pub(super) fn load() -> Self {
        Self::new(oh_my_moda_config::claude_md_excludes::load())
    }

    fn new(patterns: Vec<String>) -> Self {
        Self(RulePaths::new(&Value::Sequence(patterns.into_iter().map(Value::String).collect())))
    }

    /// `path` 是絕對路徑；它是連結時，連結的位置或實際位置相符都算。
    pub(super) fn hides(&self, path: &Path) -> bool {
        let real = canonicalize(path).ok();
        let mut places = std::iter::once(path).chain(real.as_deref());
        places.any(|place| place.strip_prefix("/").is_ok_and(|place| self.0.matches(place)))
    }
}

#[cfg(test)]
mod tests;
```

## 步驟 4：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-5-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/excludes/tests.rs`
```
use super::*;

#[test]
fn either_end_of_a_link_can_be_excluded() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let (real, link) = (root.join("real.md"), root.join("link.md"));
    std::fs::write(&real, "").unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let hides = |pattern: String, path: &Path| Excludes::new(vec![pattern]).hides(path);
    assert!(hides(format!("{}/real.md", root.display()), &link));
    assert!(hides(format!("{}/link.*", root.display()), &link));
    assert!(!hides(format!("{}/link.md", root.display()), &real));
    assert!(hides("**/real.md".to_string(), &real));
    assert!(!hides("/real.md".to_string(), &real));
    assert!(!Excludes::new(Vec::new()).hides(&real));
}
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-5-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/lib.rs`（1 處，用 Edit）

1. 舊：
```
pub mod block;
```
新：
```
pub mod block;
pub mod claude_md_excludes;
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-5-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md.rs`（2 處，用 Edit）

1. 舊：
```
pub mod rule_paths;
```
新：
```
mod excludes;
pub mod rule_paths;
```

2. 舊：
```
    for layer in layers {
        if !oh_my_moda_config::link_registry::exists(&layer.path) {
```
新：
```
    let excludes = excludes::Excludes::load();
    for layer in layers {
        if !oh_my_moda_config::link_registry::exists(&layer.path) || excludes.hides(&layer.path) {
```

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-5-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/rules.rs`（2 處，用 Edit）

1. 舊：
```
use super::rule_paths::RulePaths;
```
新：
```
use super::excludes::Excludes;
use super::rule_paths::RulePaths;
```

2. 舊：
```
    found
}
```
新：
```
    if !found.is_empty() {
        let excludes = Excludes::load();
        found.retain(|(_, path, _)| !excludes.hides(path));
    }
    found
}
```

## 步驟 8：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-5-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa182_rules.rs`（1 處，用 Edit）

1. 舊：
```
#[test]
fn project_rules_need_the_project_source() {
```
新：
```
/// AC-182-10：各層的 `claudeMdExcludes` 合併，AGENTS.md 與規則檔都適用。
#[test]
fn excluded_files_are_not_sent() {
    let sandbox = Sandbox::new();
    let excludes = |patterns: &[&str]| serde_json::json!({"claudeMdExcludes": patterns}).to_string();
    let rules = format!("{}/**", sandbox.path("proj/.claude/rules").display());
    sandbox.write("home/.ommd/settings.json", &excludes(&[&rules]));
    sandbox.write("proj/.claude/settings.json", &excludes(&["**/proj/AGENTS.md"]));
    sandbox.write("proj/AGENTS.md", "MARK-AGENTS");
    sandbox.write("proj/.claude/rules/p.md", "MARK-PROJECT");
    sandbox.write("home/.claude/rules/u.md", "MARK-USER");
    let run = sandbox.run(&["-p", "hi"]);
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    let sent = sandbox.requests().concat();
    assert!(sent.contains("MARK-USER") && !sent.contains("MARK-PROJECT") && !sent.contains("MARK-AGENTS"));
}

#[test]
fn project_rules_need_the_project_source() {
```

## 步驟 9：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e '$_ .= q{- 設定鍵 `claudeMdExcludes`（字串陣列，各層設定合併）列出的 AGENTS.md 與規則檔不載入。樣式比對絕對路徑，例如 `/home/me/repo/other/.claude/rules/**`；檔案是連結時，連結的位置或實際位置相符都算。} . $/ if index($_, q{- 規則檔是連結時})==0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-5-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-5-swe-ommd diff --stat docs/usage.md`，應為 1 行新增。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 10：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-5-swe-ommd status --short`（應為 5 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-5-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-5-swe-ommd commit -m 'SA-182: 以 claudeMdExcludes 排除說明檔與規則（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-5-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-5-swe-ommd show --stat HEAD`（應為 9 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-182-5-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply

c171138552cdb0f0a556ddb9e591ef3e52f1dc8e

第 4 項輸出：
status --short：（無輸出，已淨）
show --stat HEAD：9 個檔
未跑測試
