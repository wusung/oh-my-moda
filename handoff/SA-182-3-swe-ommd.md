# SA-182-3（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-182 第三步：讀寫到相符的檔案後載入帶 `paths` 的規則（REQ-182 FR-182-04 的 Read／Write／Edit 部分、FR-182-11）。接續 SA-182-2-swe-ommd 的 6fe3eedd0。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd`（分支 `SA-182-3-swe-ommd`，已建好）。

## 需求
- Read、Write、Edit 成功後，把相符的規則接在該回合工具結果之後送給模型。
- 規則還在對話中就不重送；壓縮後消失時會再載入。
- 專案規則從專案根目錄算起，user 規則從工作目錄算起；經由連結存取也算。
- 不做：`cat` 等 Bash 指令的判定、`claudeMdExcludes`、`trustedExternalRules`、`--add-dir`。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 用 Write 建立新檔時，內容直接換行，不要把換行寫成兩個字元；寫完用 `wc -l` 確認不是 1 行。
- 指令或 Edit 沒有效果時，先逐字核對自己抄的內容與本單是否相同，不要假設本單寫錯。
- 同一個檔案有多處修改時，依編號逐一用 Edit 完成，不要合併，也不要整檔重寫。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 10 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/scoped_rules.rs`
```
//! SA-182（REQ-182 FR-182-04、11）：Read、Write、Edit 存取到相符的檔案後，載入帶 `paths` 的規則。
//!
//! 與技能內文相同，等同一回合的工具結果都放好，再接在後面送出。是否載入過只看目前的對話，
//! 所以接續會話時不會重複，壓縮後規則消失時會再載入。

use super::file_gate::cwd_and_home;
use super::AgenticLoop;
use crate::claude_md::rules;
use crate::history::HistoryEntry;
use crate::tool::file_access::FileTarget;
use crate::tool::AccessKind;
use oh_my_moda_model::traits::Generation;

impl AgenticLoop {
    /// 記下成功讀寫的檔案；搜尋不算。
    pub(super) fn note_touched(&mut self, target: Option<&FileTarget>, failed: bool) {
        if let Some(access) = target.map(FileTarget::access).filter(|access| !failed && access.kind != AccessKind::Search) {
            self.touched_files.push(access.path.to_path_buf());
        }
    }

    /// 把相符且不在對話中的規則接在 `messages` 之後。
    pub(super) fn push_scoped_rules(&mut self, messages: &mut Vec<Generation>) {
        let touched = std::mem::take(&mut self.touched_files);
        if touched.is_empty() {
            return;
        }
        let (cwd, home) = cwd_and_home();
        for text in rules::scoped(&cwd, &home.unwrap_or_else(|| cwd.clone()), touched) {
            let marker = text.lines().next().unwrap_or_default();
            if messages.iter().any(|m| m.tool_calls.is_empty() && m.text.starts_with(marker)) {
                continue;
            }
            let entry = HistoryEntry::Injected { text };
            messages.push(entry.to_generation());
            self.record_history(entry);
        }
    }
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/rules.rs`（8 處，用 Edit）

1. 舊：
```
//! 目前只載入沒有 `paths` 的規則；帶 `paths` 的要等讀寫到相符的檔案才載入，尚未實作。
```
新：
```
//! 沒有 `paths` 的規則在啟動時載入；帶 `paths` 的等讀寫到相符的檔案才載入（`loop_::scoped_rules`）。
```

2. 舊：
```
use super::{ClaudeMdInjection, find_project_root, render_layer};
```
新：
```
use super::rule_paths::RulePaths;
use super::{ClaudeMdInjection, find_project_root, render_layer};
```

3. 舊：
```
    let sources = oh_my_moda_config::env::lookup_env("OMMD_SETTING_SOURCES");
    let project = sources.is_none_or(|list| list.split(',').any(|source| source.trim() == "project"));
    let (rules, warnings) = load(cwd, home, project);
```
新：
```
    let (rules, warnings) = load(cwd, home, project_enabled());
```

4. 舊：
```
/// 回傳（各規則的區塊, 警告）。`project` 為 false 時不看專案的規則。
fn load(cwd: &Path, home: &Path, project: bool) -> (Vec<String>, Vec<String>) {
```
新：
```
/// `--setting-sources` 沒有列出 `project` 時為 false。
fn project_enabled() -> bool {
    let sources = oh_my_moda_config::env::lookup_env("OMMD_SETTING_SOURCES");
    sources.is_none_or(|list| list.split(',').any(|source| source.trim() == "project"))
}

/// `paths` 與 `touched` 任一個檔案相符的規則。讀不到的規則在啟動時已警告，這裡略過。
pub(crate) fn scoped(cwd: &Path, home: &Path, touched: Vec<PathBuf>) -> Vec<String> {
    // 經由連結存取時，以實際位置再比對一次。
    let real: Vec<PathBuf> = touched.iter().filter_map(|file| canonicalize(file).ok()).collect();
    let touched = [touched, real].concat();
    let mut blocks = Vec::new();
    for (tag, path, base) in files(cwd, home, project_enabled()) {
        let Ok(content) = read_to_string(&path) else { continue };
        let (yaml, body) = split(&content);
        let fields: Value = serde_yaml::from_str(yaml).unwrap_or_default();
        let Some(paths) = fields.get("paths").map(RulePaths::new) else { continue };
        if touched.iter().any(|file| file.strip_prefix(&base).is_ok_and(|relative| paths.matches(relative))) {
            blocks.push(render_layer(tag, &path, body));
        }
    }
    blocks
}

/// 回傳（沒有 `paths` 的各規則區塊, 警告）。`project` 為 false 時不看專案的規則。
fn load(cwd: &Path, home: &Path, project: bool) -> (Vec<String>, Vec<String>) {
    let (mut blocks, mut warnings) = (Vec::new(), Vec::new());
    for (tag, path, _) in files(cwd, home, project) {
        match read_to_string(&path) {
            Ok(content) => blocks.extend(unscoped(&content).map(|body| render_layer(tag, &path, body))),
            Err(e) => warnings.push(format!("ommd: warning: cannot read {tag} at {}: {e}", path.display())),
        }
    }
    (blocks, warnings)
}

/// 所有規則檔，依載入順序：（標記, 路徑, `paths` 的基準目錄）。
fn files(cwd: &Path, home: &Path, project: bool) -> Vec<(&'static str, PathBuf, PathBuf)> {
```

5. 舊：
```
    let mut layers = vec![("user rule", canonicalize(&user).ok(), user)];
```
新：
```
    let start = canonicalize(cwd).unwrap_or_else(|_| cwd.to_path_buf());
    let mut layers = vec![("user rule", canonicalize(&user).ok(), user, start)];
```

6. 舊：
```
        layers.push(("project rule", Some(root), folder));
```
新：
```
        layers.push(("project rule", Some(root.clone()), folder, root));
```

7. 舊：
```
    let (mut blocks, mut warnings, mut visited) = (Vec::new(), Vec::new(), Vec::new());
    for (tag, inside, folder) in layers {
```
新：
```
    let (mut found, mut visited) = (Vec::new(), Vec::new());
    for (tag, inside, folder, base) in layers {
```

8. 舊：
```
        for path in files {
            match read_to_string(&path) {
                Ok(content) => blocks.extend(unscoped(&content).map(|body| render_layer(tag, &path, body))),
                Err(e) => warnings.push(format!("ommd: warning: cannot read {tag} at {}: {e}", path.display())),
            }
        }
    }
    (blocks, warnings)
}
```
新：
```
        found.extend(files.into_iter().map(|path| (tag, path, base.clone())));
    }
    found
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/rules/tests.rs`（1 處，用 Edit）

1. 舊：
```
#[test]
fn links_must_stay_inside_and_may_loop() {
```
新：
```
#[test]
fn scoped_rules_match_the_files_touched() {
    let f = Fixture::new();
    let rule = |paths: &str, body: &str| text(&["---", &format!("paths: '{paths}'"), "---", body]);
    f.write("home/.claude/rules/u.md", rule("/*.md", "user"));
    f.write("proj/.claude/rules/p.md", rule("src/**/*.{ts,tsx}", "project"));
    f.write("proj/.claude/rules/plain.md", "plain");
    let source = f.write("proj/src/a/x.ts", "");
    symlink(f.root.join("proj"), f.root.join("link")).unwrap();
    let user = f.block("user rule", "home/.claude/rules/u.md", &text(&["user"]));
    let project = f.block("project rule", "proj/.claude/rules/p.md", &text(&["project"]));
    let scoped = |cwd: &str, touched: Vec<PathBuf>| scoped(&f.root.join(cwd), &f.root.join("home"), touched);
    assert_eq!(scoped("proj", vec![source]), [project.clone()]);
    assert_eq!(scoped("proj", vec![f.root.join("link/src/a/x.ts")]), [project]);
    assert!(scoped("proj", vec![f.root.join("proj/src/x.js"), f.root.join("other/src/x.ts")]).is_empty());
    // user 規則從工作目錄算起，不是專案根目錄。
    assert_eq!(scoped("proj/src", vec![f.root.join("proj/src/n.md")]), [user]);
    assert!(scoped("proj/src", vec![f.root.join("proj/n.md")]).is_empty());
}

#[test]
fn links_must_stay_inside_and_may_loop() {
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md.rs`（1 處，用 Edit）

1. 舊：
```
mod rules;
```
新：
```
pub(crate) mod rules;
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/rule_paths.rs`（1 處，用 Edit）

1. 舊：
```
//! 只看相對於基準目錄的路徑；尚未接到讀寫檔案的工具。
```
新：
```
//! 只看相對於基準目錄的路徑。
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`（3 處，用 Edit）

1. 舊：
```
mod safety_gate;
```
新：
```
mod safety_gate;
mod scoped_rules;
```

2. 舊：
```
    skill_launches: Vec<crate::tool::skill::SkillLaunch>,
```
新：
```
    skill_launches: Vec<crate::tool::skill::SkillLaunch>,
    /// 上一個請求之後成功讀寫的檔案（REQ-182）。
    touched_files: Vec<PathBuf>,
```

3. 舊：
```
            skill_launches: Vec::new(),
```
新：
```
            skill_launches: Vec::new(),
            touched_files: Vec::new(),
```

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/tool_call.rs`（1 處，用 Edit）

1. 舊：
```
            let result_string = self.tool_result_text(&tool_call.name, result);
```
新：
```
            let result_string = self.tool_result_text(&tool_call.name, result);
            self.note_touched(target.as_ref(), is_error);
```

## 步驟 8：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/skill_call.rs`（2 處，用 Edit）

1. 舊：
```
    /// 組下一個請求；先送出暫存的技能內容。
```
新：
```
    /// 組下一個請求；先送出暫存的技能內容與相符的規則。
```

2. 舊：
```
            recorder.skills_sent();
        }
```
新：
```
            recorder.skills_sent();
        }
        self.push_scoped_rules(messages);
```

## 步驟 9：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa182_rules.rs`（3 處，用 Edit）

1. 舊：
```
use d114_support::Sandbox;
```
新：
```
use d114_support::{RUN_MKDIR, Sandbox, THEN_WRITE};
```

2. 舊：
```
#[test]
fn project_rules_need_the_project_source() {
```
新：
```
/// AC-182-04：寫入相符的檔案之後才送出規則，而且只送一次。
#[test]
fn scoped_rules_wait_for_a_matching_file() {
    let sandbox = Sandbox::new();
    sandbox.write("proj/.claude/rules/api.md", &["---", "paths: src/**", "---", "MARK-API"].join(&NEWLINE.to_string()));
    sandbox.write("proj/.claude/rules/web.md", &["---", "paths: web/**", "---", "MARK-WEB"].join(&NEWLINE.to_string()));
    let prompt = format!("{RUN_MKDIR} {THEN_WRITE}{};", sandbox.path("proj/src/a.ts").display());
    let run = sandbox.run(&["--permission-mode", "acceptEdits", "-p", &prompt]);
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert!(sandbox.path("proj/src/a.ts").exists(), "{}{}", run.stdout, run.stderr);
    let requests: Vec<String> = sandbox.requests().into_iter().filter(|request| request.contains(RUN_MKDIR)).collect();
    let sent: Vec<usize> = requests.iter().map(|request| request.matches("MARK-API").count()).collect();
    assert!(sent.len() >= 3 && sent[0] == 0 && sent[1] == 0 && sent[2] == 1, "{sent:?}");
    assert!(!requests.concat().contains("MARK-WEB"));
}

#[test]
fn project_rules_need_the_project_source() {
```

3. 舊：
```
/// 以 `args` 執行一次，回傳送給模型的全部請求。
```
新：
```
const NEWLINE: char = 10u8 as char;

/// 以 `args` 執行一次，回傳送給模型的全部請求。
```

## 步驟 10：usage
用 Bash 依序執行下列 2 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's#有 `paths` 的規則目前不載入。#有 `paths` 的規則，在 Read、Write、Edit 成功存取相符的檔案後才載入，同一段對話只載入一次；用 Bash 存取檔案不會載入。#' /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd/docs/usage.md
perl -pi -e '$_ .= q{- `paths` 可以是清單，或以逗號分隔的字串，例如 `src/**/*.{ts,tsx}`。沒有 `/` 的樣式比對任意深度；其他樣式從專案根目錄算起（user 規則從工作目錄算起）。} . $/ if index($_, q{- frontmatter 有 `paths` 的規則})==0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd diff --stat docs/usage.md`，應為 1 行修改、1 行新增。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 11：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd status --short`（應為 9 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd commit -m 'SA-182: 讀寫相符的檔案後載入帶 paths 的規則（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd show --stat HEAD`（應為 10 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-182-3-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit: 8ff9d5dd650f47ef31b818caf441be0889c7bea9
第 4 項輸出：
status --short：（無輸出）
show --stat HEAD：10 files changed, 124 insertions(+), 21 deletions(-)
測試：未跑測試

## 退回修正 1

比對結果：10 個檔中 9 個正確。`rules.rs` 少了 12 行：步驟 2 第 4 處的新內容只抄到 `fn load` 的第一行，後面的函式內容與 `fn files` 的開頭漏掉，因此無法編譯。

規則同前：不要搜尋或閱讀其他檔案，不跑 cargo，依序完成 M1～M4。

### M1：用 Edit 修改 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/rules.rs`（1 處）
舊：
```
fn load(cwd: &Path, home: &Path, project: bool) -> (Vec<String>, Vec<String>) {
    let user = home.join(".claude/rules");
```
新：
```
fn load(cwd: &Path, home: &Path, project: bool) -> (Vec<String>, Vec<String>) {
    let (mut blocks, mut warnings) = (Vec::new(), Vec::new());
    for (tag, path, _) in files(cwd, home, project) {
        match read_to_string(&path) {
            Ok(content) => blocks.extend(unscoped(&content).map(|body| render_layer(tag, &path, body))),
            Err(e) => warnings.push(format!("ommd: warning: cannot read {tag} at {}: {e}", path.display())),
        }
    }
    (blocks, warnings)
}

/// 所有規則檔，依載入順序：（標記, 路徑, `paths` 的基準目錄）。
fn files(cwd: &Path, home: &Path, project: bool) -> Vec<(&'static str, PathBuf, PathBuf)> {
    let user = home.join(".claude/rules");
```

### M2：核對
Bash，貼原始輸出：`sha256sum /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/rules.rs`
必須是 `6d281f9a8d34a09ee719a2229004ebf91102c6cafbcf4505bbbea2fdd89c416d`。不同就停下來回報，不要自行改檔，不要提交。

### M3：提交
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd add oh-my-moda/crates`
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd commit -m 'SA-182: 補回規則載入漏掉的內容（試跑）'`
3. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-3-swe-ommd show --stat HEAD`（應為 1 個檔）。

### M4：回報
用 Edit 把本檔最後一行 `FIX1-PENDING` 換成新的 commit hash、M2 與 M3 的原始輸出。

### 退回修正 1 的 Reply
commit: cfe3c36400322771f64643235a00146e77e1d138
M2 sha256sum：6d281f9a8d34a09ee719a2229004ebf91102c6cafbcf4505bbbea2fdd89c416d
M3 status --short：（無輸出）
M3 show --stat HEAD：1 file changed, 12 insertions(+)
