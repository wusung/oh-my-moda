# D-177 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** D-177（defect，Medium）：managed 設定檔有 `hooks` 時，使用者與專案的 hook 全部不執行；應合併各層的 hook。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-177-swe-ommd`（分支 `D-177-swe-ommd`，已建好）。

## 需求
- managed 與其他層的 `hooks` 依事件合併，全部執行；managed 排在前面。
- managed 設 `allowManagedHooksOnly: true`：只執行 managed 的 hook。其他層寫這個鍵無效。
- 使用者、專案、local 設 `disableAllHooks: true`：這些層的 hook 都停用，managed 的照常執行。managed 設 `disableAllHooks: true`：全部停用。
- 因上述限制而不執行的 hook，不得出現「Matching actions are blocked」警告。
- 注意：這兩個鍵目前只影響 `/goal`，對一般 hook 沒有作用。所以這次要一起做，否則合併後 `allowManagedHooksOnly` 會失效。
- **這次不做：** 外掛的 hook、REQ-167 的其他條文。

## 規則
- 所有指令用 Bash tool 實際執行；改既有檔先 Read 再 Edit，新檔用 Write；路徑一律用絕對路徑。
- Edit 的 `old_string` 只放要改的行，不要刪掉相鄰的 `use` 或註解。程式碼照下文逐字抄，引號前不要加反斜線。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列檔案。

`W` 代表 `/home/ubuntu/Workspace/oh-my-moda-wt/D-177-swe-ommd`，`C` 代表 `W/oh-my-moda/crates`，執行時請換成完整路徑。

## 步驟 1：`C/oh-my-moda-config/src/hooks_gate.rs`（3 處）
1. 檔頭這一行：
```rust
//! 直接讀磁碟上的設定層（與 `Settings::load` 同一組候選路徑），不改動 `Settings`。
```
換成：
```rust
//! 直接讀磁碟上的設定層（與 `Settings::load` 同一組候選路徑）。載入設定時以 [`HooksGate::strip`]
//! 移除不得執行的 hook（D-177）。
```
2. `load` 函式（從 `    /// 讀取 managed 與使用者／專案設定層。` 到該函式的右大括號）整段換成：
```rust
    /// 讀取 managed 與使用者／專案設定層。
    pub fn load() -> Self {
        Self::load_with(crate::settings::resolve_managed_settings().as_ref())
    }

    /// 同 [`Self::load`]，managed 檔由參數指定。
    pub(crate) fn load_with(managed: Option<&(String, PathBuf)>) -> Self {
        let mut paths = crate::settings::candidate_settings_paths();
        paths.extend(managed.cloned());
        let layers: Vec<(String, serde_json::Value)> = paths
            .into_iter()
            .filter_map(|(layer, path)| read_value(&path).map(|v| (layer, v)))
            .collect();
        Self::from_layers(&layers)
    }

    /// 從非 managed 層的原始物件移除不得執行的 `hooks`；managed 層由 `read_managed` 處理。
    pub(crate) fn strip(&self, obj: &mut serde_json::Map<String, serde_json::Value>) {
        if self.disable_all_hooks || self.allow_managed_hooks_only {
            obj.remove("hooks");
        }
    }
```
3. `use std::path::Path;` 換成 `use std::path::{Path, PathBuf};`。

## 步驟 2：`C/oh-my-moda-config/src/settings/layer_merge.rs`（7 處）
1. `use crate::permission_gate::GateValue;` 的上一行加：
```rust
use crate::hooks_gate::HooksGate;
```
2. `overlay_managed` 內的 `overlay! {` 清單，刪掉 `        hooks: "hooks",` 這一行（其他行不動）。
3. `    overlay_gate(&mut base.disable_auto_mode, &managed.disable_auto_mode);`（縮排 4 格，參數是 `&managed.` 的那一行）的上一行加：
```rust
    merge_hooks(&mut base.hooks, &managed.hooks);
```
4. `/// 裸字串只覆蓋名稱；物件的空字串欄位視為未設，取 file 層。` 這一行的上方加（含最後的空行）：
```rust
/// 各事件的 hook 合併，managed 在前；完全相同的群組只留一份（D-177）。
fn merge_hooks(base: &mut super::HooksSettings, managed: &super::HooksSettings) {
    for (event, groups) in &managed.hooks {
        let lower = base.hooks.remove(event).unwrap_or_default();
        let mut merged = groups.clone();
        merged.extend(lower.into_iter().filter(|g| !groups.contains(g)));
        base.hooks.insert(event.clone(), merged);
    }
}

```
5. `read_managed` 內，`    warnings.extend(super::sandbox::legacy_key_warnings(path, &obj));`（縮排 4 格的那一行）的上一行加：
```rust
    if obj.get("disableAllHooks") == Some(&Value::Bool(true)) {
        obj.remove("hooks"); // D-177：managed 停用時，managed 自己的 hook 也不執行
    }
```
6. `load_file_layers`：參數 `    safe_mode: bool,` 的下一行加 `    managed: Option<&(String, PathBuf)>,`；函式最後一行 `    merge_candidates(super::candidate_settings_paths(), safe_mode, project_allow, warnings, sources)` 換成：
```rust
    let gate = HooksGate::load_with(managed);
    merge_candidates(super::candidate_settings_paths(), safe_mode, project_allow, &gate, warnings, sources)
```
7. `merge_paths` 內的 `merge_candidates(candidates, false, true, warnings, sources)` 換成 `merge_candidates(candidates, false, true, &HooksGate::default(), warnings, sources)`。
   `merge_candidates`：參數 `    project_allow: bool,` 的下一行加 `    gate: &HooksGate,`；函式內 `                warnings.extend(guard.strip(&layer, &path, &mut obj)); // D-117` 的下一行加：
```rust
                gate.strip(&mut obj); // D-177
```

## 步驟 3：呼叫端（2 個檔）
1. `C/oh-my-moda-config/src/settings.rs`：`layer_merge::load_file_layers(safe_mode, &mut warnings, &mut sources)` 換成 `layer_merge::load_file_layers(safe_mode, managed_file.as_ref(), &mut warnings, &mut sources)`。同一行，不增加行數。
2. `C/oh-my-moda-config/src/settings/layer_merge/tests.rs`：
   - `merge_candidates(cands, true, true, &mut w, &mut sources)` 換成 `merge_candidates(cands, true, true, &HooksGate::default(), &mut w, &mut sources)`；
   - `merge_candidates(cands.clone(), safe_mode, trusted, &mut Vec::new(), &mut Vec::new())` 換成 `merge_candidates(cands.clone(), safe_mode, trusted, &HooksGate::default(), &mut Vec::new(), &mut Vec::new())`。
   - 先 Read 檔頭：有 `use super::*;` 就不用加 import；沒有才加 `use crate::hooks_gate::HooksGate;`。

## 步驟 4：新檔 `C/oh-my-moda-cli/tests/d177_managed_hooks_merge.rs`
```rust
//! D-177：managed 與其他層的 hook 合併執行；`allowManagedHooksOnly`、`disableAllHooks` 與 safe mode 照常限制。
#![cfg(unix)]

mod sa314_support;

use sa314_support::{bash, Env};
use serde_json::{json, Value};

const ALL: [&str; 4] = ["local", "managed", "project", "user"];

fn put(env: &Env, rel: &str, value: &Value) {
    let path = env.at(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, value.to_string()).unwrap();
}

/// 執行時把 `tag` 附加到紀錄檔的 hook。
fn hooks(env: &Env, event: &str, tag: &str) -> Value {
    let command = format!("echo {tag} >> '{}'", env.at("ran").display());
    json!({event: [{"hooks": [{"type": "command", "command": command}]}]})
}

/// 四層各一個 hook；managed 用 `managed_event`，其他層用 `event`。
fn four_layers(managed_event: &str, event: &str) -> Env {
    let env = Env::new();
    put(&env, "managed.json", &json!({"hooks": hooks(&env, managed_event, "managed")}));
    put(&env, "work/.claude/settings.json", &json!({"hooks": hooks(&env, event, "project")}));
    put(&env, "work/.claude/settings.local.json", &json!({"hooks": hooks(&env, event, "local")}));
    let managed = env.at("managed.json").display().to_string();
    let user = hooks(&env, event, "user");
    env.setting("hooks", user).var("OMMD_MANAGED_SETTINGS_FILE", &managed)
}

/// 在 managed 檔加一個設為 true 的鍵。
fn managed_flag(env: &Env, key: &str) {
    let text = std::fs::read_to_string(env.at("managed.json")).unwrap();
    let mut value: Value = serde_json::from_str(&text).unwrap();
    value[key] = json!(true);
    put(env, "managed.json", &value);
}

/// 執行一次（模型呼叫一次 Bash），回傳有執行的 hook，依名稱排序。
fn ran(env: &Env, args: &[&str]) -> Vec<String> {
    env.print(args, vec![bash("true")]);
    let text = std::fs::read_to_string(env.at("ran")).unwrap_or_default();
    let mut tags: Vec<String> = text.lines().map(String::from).collect();
    tags.sort();
    tags
}

#[test]
fn all_layers_run_for_the_same_event() {
    for event in ["PreToolUse", "Stop"] {
        assert_eq!(ran(&four_layers(event, event), &[]), ALL, "{event}");
    }
}

#[test]
fn all_layers_run_for_different_events() {
    assert_eq!(ran(&four_layers("Stop", "PreToolUse"), &[]), ALL);
    assert_eq!(ran(&four_layers("PreToolUse", "Stop"), &[]), ALL);
}

#[test]
fn allow_managed_hooks_only_counts_only_in_managed_settings() {
    let env = four_layers("Stop", "Stop");
    managed_flag(&env, "allowManagedHooksOnly");
    assert_eq!(ran(&env, &[]), ["managed"]);
    let env = four_layers("Stop", "Stop").setting("allowManagedHooksOnly", json!(true));
    assert_eq!(ran(&env, &[]), ALL, "使用者層的同名鍵無效");
}

#[test]
fn disable_all_hooks_depends_on_the_layer() {
    let env = four_layers("Stop", "Stop").setting("disableAllHooks", json!(true));
    assert_eq!(ran(&env, &[]), ["managed"], "使用者層不得停用 managed 的 hook");
    let env = four_layers("Stop", "Stop");
    managed_flag(&env, "disableAllHooks");
    assert_eq!(ran(&env, &[]), Vec::<String>::new());
}

#[test]
fn safe_mode_runs_only_managed_hooks() {
    assert_eq!(ran(&four_layers("Stop", "Stop"), &["--safe-mode"]), ["managed"]);
}

/// 「會擋下動作」的警告只出現在真的會生效的 hook。
#[test]
fn blocking_warning_only_for_hooks_that_apply() {
    let blocking = json!({"PreToolUse": [{"hooks": [{"type": "prompt", "prompt": "x", "onFailure": "block"}]}]});
    let note = "Matching actions are blocked";
    for restricted in [false, true] {
        let env = Env::new().setting("hooks", blocking.clone());
        put(&env, "managed.json", &json!({"hooks": hooks(&env, "Stop", "managed"), "allowManagedHooksOnly": restricted}));
        let managed = env.at("managed.json").display().to_string();
        let env = env.var("OMMD_MANAGED_SETTINGS_FILE", &managed);
        let run = env.print(&[], vec![bash("true")]);
        assert_eq!(run.stderr.contains(note), !restricted, "限定 managed={restricted}：{}", run.stderr);
    }
}
```

## 步驟 5：`W/docs/usage.md`（worktree **根目錄**的 `docs/usage.md`，約 3500 行；不是 `oh-my-moda/docs/usage.md`）
把 `- `hooks`、`sandbox`、`providers` 等其他區段不逐鍵合併：managed 有寫就整段取代。` 這一行換成：
```markdown
- `hooks`（v0.11.0 起，D-177）：各層的 hook 依事件合併，全部執行，managed 排在前面。managed 設 `allowManagedHooksOnly: true` 時只執行 managed 的 hook，其他層寫這個鍵無效。使用者、專案或 local 設 `disableAllHooks: true` 時停用這些層的 hook，managed 的照常執行；managed 設 `disableAllHooks: true` 時全部停用。v0.10.0 只要 managed 有寫 `hooks`，其他層的 hook 就都不執行。
- `sandbox`、`providers` 等其他區段不逐鍵合併：managed 有寫就整段取代。
```

## 步驟 6：自查與提交
1. Bash，貼原始輸出：
   - `git -C W status --short`（應為 5 個 M、1 個 ??）
   - `git -C W diff`
   - `grep -rn 'merge_candidates(\|load_file_layers(' C/oh-my-moda-config/src`
2. Bash：`git -C W add oh-my-moda/crates docs/usage.md`，再 `git -C W commit -m 'D-177: managed 與其他層的 hook 合併執行，並套用 allowManagedHooksOnly 與 disableAllHooks（試跑）'`。不 amend、不 push。
3. **用 Edit 寫進本檔**（只印在對話裡不算完成）：把本檔最後一行換成 commit hash、`git show --stat HEAD` 原始輸出與未完成事項。沒有做的檢查照實寫「沒有做」。

## Reply

COMMIT=79f1e8aa6434d5729e7103f270827c51d86bbe38

git show --stat HEAD 原始輸出：
commit 79f1e8aa6434d5729e7103f270827c51d86bbe38
Author: wusung <twkoci@gmail.com>
Date:   Wed Dec 23 19:07:09 2026 +0800

    D-177: managed 與其他層的 hook 合併執行，並套用 allowManagedHooksOnly 與 disableAllHooks（試跑）

 .../tests/d177_managed_hooks_merge.rs              | 100 +++++++++++++++++++++
 .../crates/oh-my-moda-config/src/hooks_gate.rs     |  21 +++--
 .../crates/oh-my-moda-config/src/settings.rs       |   2 +-
 .../oh-my-moda-config/src/settings/layer_merge.rs  |  25 +++++-
 .../src/settings/layer_merge/tests.rs              |   4 +-
 5 files changed, 141 insertions(+), 11 deletions(-)

未完成事項：
- 沒有跑 cargo（規則禁止：不跑 cargo、不執行 ommd）。測試未驗收。
- 沒有執行 ommd。沒有進行端到端測試。
- git 狀態：已 commit，未 push（試跑不 push）。

## 退回修正 1（OMMD-WATCH，2026-12-23）
程式碼正確。兩處要補：`docs/usage.md` 已改但沒有提交，Reply 也沒寫；`merge_hooks` 函式結尾多一行空行。

1. Read `/home/ubuntu/Workspace/oh-my-moda-wt/D-177-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/layer_merge.rs` 第 130～145 行，用 Edit 刪掉 `merge_hooks` 內 `for` 的右大括號與函式右大括號之間的空行。其他不動。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-177-swe-ommd add docs/usage.md oh-my-moda/crates`，再 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-177-swe-ommd commit -m 'D-177: usage 說明各層 hook 合併與限制（試跑）'`。不 amend、不 push、不跑 cargo、不執行 ommd。
3. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-177-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-177-swe-ommd show --stat HEAD`（只有 2 個檔）。
4. 用 Edit 把下一行換成 commit hash 與步驟 3 的原始輸出。

COMMIT=f8c06a0848ef954279e2adc3b29f89e746855184

git show --stat HEAD 原始輸出：
commit f8c06a0848ef954279e2adc3b29f89e746855184
Author: wusung <twkoci@gmail.com>
Date:   Wed Dec 23 19:27:32 2026 +0800

    D-177: usage 說明各層 hook 合併與限制（試跑）

 docs/usage.md                                                   | 3 ++-
 oh-my-moda/crates/oh-my-moda-config/src/settings/layer_merge.rs | 1 -
 2 files changed, 2 insertions(+), 2 deletions(-)

全部完成。`merge_hooks` 多餘空行已刪除；`docs/usage.md` 與 `layer_merge.rs` 已提交為 f8c06a084；工作區乾淨（status 無輸出）。測試未跑（試跑規則禁止 cargo/執行 ommd），未 push。
