# SA-317（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-317（Medium）的一部分：`--settings` 鎖定沙箱時，忽略專案層的放寬（REQ-073 FR-073-09）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-317-swe-ommd`（分支 `SA-317-swe-ommd`，已建好）。

## 需求
- 預設不變：專案層可以放寬使用者的沙箱。
- 沙箱已由使用者層或 `--settings` 啟用，而且 `--settings` 設 `allowUnsandboxedCommands: false` 時鎖定：忽略專案層的放寬，保留 `denyRead`、`denyWrite`。
- 只寫在使用者設定檔的 `false` 不鎖定。
- 不做：managed 的逐鍵合併、尚未支援的鍵。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 4 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-317-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/layer_merge/sandbox_lock.rs`
```
//! SA-317（REQ-073 FR-073-09）：`--settings` 鎖定沙箱時，忽略專案層的放寬。
//!
//! 專案層預設可以放寬使用者的沙箱（照 Claude Code）。沙箱已由使用者層或 `--settings` 啟用，而且
//! `--settings` 明確設定 `allowUnsandboxedCommands: false` 時才鎖定；只寫在使用者設定檔的 `false` 不算。
//! managed 有 `sandbox` 時整段取代這裡的結果，不需要鎖定。
use super::deep_merge;
use serde_json::{Map, Value};

/// 各層的 `sandbox` 區段，低→高。
#[derive(Default)]
pub(super) struct SandboxLayers(Vec<Layer>);

struct Layer {
    /// 內容由 repo 控制。
    project: bool,
    /// `--settings`。
    custom: bool,
    section: Map<String, Value>,
}

impl SandboxLayers {
    /// `obj` 須已經正規化並移除壞欄位。
    pub(super) fn add(&mut self, layer: &str, project: bool, obj: &Map<String, Value>) {
        if let Some(Value::Object(section)) = obj.get("sandbox") {
            self.0.push(Layer { project, custom: layer == "custom", section: section.clone() });
        }
    }

    /// 鎖定時，以移除放寬後的各層重新合併 `sandbox`；沒有鎖定時不變。
    pub(super) fn apply(mut self, merged: &mut Map<String, Value>) {
        if !self.locked() {
            return;
        }
        let keep_fail = self.trusted("failIfUnavailable") == Some(true);
        let mut sandbox = Value::Object(Map::new());
        for layer in &mut self.0 {
            if layer.project {
                strip_loosening(&mut layer.section, keep_fail);
            }
            deep_merge(&mut sandbox, Value::Object(std::mem::take(&mut layer.section)));
        }
        merged.insert("sandbox".to_string(), sandbox);
    }

    fn locked(&self) -> bool {
        let forbids = |l: &Layer| l.custom && l.section.get("allowUnsandboxedCommands") == Some(&Value::Bool(false));
        self.trusted("enabled") == Some(true) && self.0.iter().any(forbids)
    }

    /// 專案層以外最高層的值。
    fn trusted(&self, key: &str) -> Option<bool> {
        self.0.iter().rev().filter(|l| !l.project).find_map(|l| l.section.get(key)?.as_bool())
    }
}

/// 移除專案層的放寬；`denyRead`、`denyWrite` 等限制保留。
fn strip_loosening(section: &mut Map<String, Value>, keep_fail: bool) {
    let is_false = |section: &Map<String, Value>, key: &str| section.get(key) == Some(&Value::Bool(false));
    if is_false(section, "enabled") {
        section.remove("enabled");
    }
    if keep_fail && is_false(section, "failIfUnavailable") {
        section.remove("failIfUnavailable");
    }
    section.remove("excludedCommands");
    for (inner, keys) in [("filesystem", &["allowWrite"][..]), ("network", &["allowedDomains", "proxy", "allowAllUnixSockets"])] {
        if let Some(Value::Object(inner)) = section.get_mut(inner) {
            inner.retain(|key, _| !keys.contains(&key.as_str()));
        }
    }
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-317-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/layer_merge/sandbox_lock/tests.rs`
```
use crate::settings::SandboxSettings;
use crate::settings::layer_merge::merge_paths;
use serde_json::{Value, json};

/// 合併各層的 `sandbox`；`files` 為（層, 區段），高→低。
fn merge(files: &[(&str, Value)]) -> SandboxSettings {
    let dir = tempfile::tempdir().unwrap();
    let mut candidates = Vec::new();
    for (layer, section) in files {
        let path = dir.path().join(format!("{layer}.json"));
        std::fs::write(&path, json!({"sandbox": section}).to_string()).unwrap();
        candidates.push((layer.to_string(), path));
    }
    let (layer, fail) = merge_paths(candidates, &mut Vec::new(), &mut Vec::new());
    assert_eq!(fail, None);
    layer.unwrap().2.sandbox
}

fn user() -> Value {
    json!({
        "enabled": true, "failIfUnavailable": true, "excludedCommands": ["git"],
        "filesystem": {"allowWrite": ["/u"], "denyRead": ["/secret"]},
        "network": {"allowedDomains": ["u.invalid"]}
    })
}

fn project() -> Value {
    json!({
        "enabled": false, "failIfUnavailable": false, "excluded_commands": ["touch"],
        "filesystem": {"allowWrite": ["/p"], "denyRead": ["/p-secret"], "denyWrite": ["/p-keep"]},
        "network": {"allowedDomains": ["p.invalid"], "proxy": "127.0.0.1:9"}
    })
}

fn assert_loosened(s: &SandboxSettings) {
    assert!(!s.enabled && !s.fail_if_unavailable);
    assert_eq!(s.excluded_commands, ["git", "touch"]);
    assert_eq!(s.filesystem.allow_write, ["/u", "/p"]);
    assert_eq!(s.network.allowed_domains, ["u.invalid", "p.invalid"]);
    assert!(s.network.proxy.is_some());
}

/// AC-073-09：沒有鎖定時，專案層與 local 層都可以放寬。
#[test]
fn project_layers_loosen_by_default() {
    for layer in ["project", "local"] {
        assert_loosened(&merge(&[(layer, project()), ("user", user())]));
    }
    let empty = json!({"filesystem": {"denyRead": []}});
    assert_eq!(merge(&[("project", empty), ("user", user())]).filesystem.deny_read, ["/secret"]);
}

/// 鎖定後只留下專案層的限制。
#[test]
fn settings_flag_locks_the_sandbox() {
    let lock = json!({"allowUnsandboxedCommands": false});
    for layer in ["project", "local"] {
        let s = merge(&[("custom", lock.clone()), (layer, project()), ("user", user())]);
        assert!(s.enabled && s.fail_if_unavailable, "{layer}");
        assert_eq!(s.excluded_commands, ["git"]);
        assert_eq!(s.filesystem.allow_write, ["/u"]);
        assert_eq!(s.network.allowed_domains, ["u.invalid"]);
        assert_eq!(s.network.proxy, None);
        assert_eq!(s.filesystem.deny_read, ["/secret", "/p-secret"]);
        assert_eq!(s.filesystem.deny_write, ["/p-keep"]);
    }
}

/// 只寫在使用者層的 `false`、`--settings` 的 `true`，以及沒有啟用的沙箱都不構成鎖定。
#[test]
fn other_combinations_do_not_lock() {
    let mut own = user();
    own["allowUnsandboxedCommands"] = json!(false);
    assert_loosened(&merge(&[("project", project()), ("user", own)]));
    let allow = json!({"allowUnsandboxedCommands": true});
    assert_loosened(&merge(&[("custom", allow), ("project", project()), ("user", user())]));

    let lock = json!({"allowUnsandboxedCommands": false});
    let s = merge(&[("custom", lock), ("project", json!({"enabled": true, "excludedCommands": ["touch"]}))]);
    assert_eq!((s.enabled, s.excluded_commands), (true, vec!["touch".to_string()]));
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-317-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/layer_merge.rs`（4 處，用 Edit）

1. 舊：
```
mod project_mode_guard;
```
新：
```
mod project_mode_guard;
mod sandbox_lock;
```

2. 舊：
```
    let guard = project_mode_guard::ProjectModeGuard::new(&candidates);
```
新：
```
    let guard = project_mode_guard::ProjectModeGuard::new(&candidates);
    let mut sandbox_layers = sandbox_lock::SandboxLayers::default();
```

3. 舊：
```
        merge_layer(&mut merged, obj);
```
新：
```
        sandbox_layers.add(&layer, guard.is_project_file(&layer, &path), &obj); // SA-317
        merge_layer(&mut merged, obj);
```

4. 舊：
```
    let layer = top.map(|(layer, path)| {
```
新：
```
    sandbox_layers.apply(&mut merged);
    let layer = top.map(|(layer, path)| {
```

## 步驟 4：usage
用 Bash 依序執行下列兩個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's{`allowUnsandboxedCommands` 目前沒有作用：}{`allowUnsandboxedCommands` 目前只用於鎖定：}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-317-swe-ommd/docs/usage.md
perl -pi -e 's{被沙箱擋下的命令不會改在沙箱外重試。}{被沙箱擋下的命令不會改在沙箱外重試。v0.11.0 起（尚未出版），沙箱已由使用者設定或 `--settings` 啟用，而且 `--settings` 將它設為 `false` 時，忽略專案設定檔對沙箱的放寬：停用沙箱、`excludedCommands`、`allowWrite`、`allowedDomains` 與 `proxy`。專案的 `denyRead`、`denyWrite` 仍然有效。只寫在使用者設定檔的 `false` 沒有這個作用（SA-317）。}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-317-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-317-swe-ommd diff --stat docs/usage.md`，應為 1 行新增、1 行刪除。

## 步驟 5：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-317-swe-ommd status --short`（應為 2 個修改，另有 `sandbox_lock.rs` 與 `sandbox_lock/`）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-317-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-317-swe-ommd commit -m 'SA-317: --settings 鎖定沙箱時忽略專案層的放寬（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-317-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-317-swe-ommd show --stat HEAD`（應為 4 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-317-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit 42d3edb52e7519f5061822b315b2055883d63c1f；第 4 項輸出：status 無輸出；show --stat HEAD：4 個檔（docs/usage.md 2 +-，layer_merge.rs 4 ++，sandbox_lock.rs 74 ++，sandbox_lock/tests.rs 81 ++）。未跑測試。
