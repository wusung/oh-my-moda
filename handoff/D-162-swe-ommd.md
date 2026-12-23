# D-162 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** D-162（defect，Medium，安全）：plan 模式加上 `--permission-prompts auto` 時，bash 與 write 不詢問就直接執行。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-162-swe-ommd`（分支 `D-162-swe-ommd`，已建好）。

## 需求
- plan 模式優先：`auto` 的自動核准只套用在非 plan 模式，plan 模式下視同沒有這個旗標。
- 離開 plan 後自動核准恢復；其他模式的行為不變；唯讀工具與 ExitPlanMode 照常可用。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`，不要用 Read tool 讀整份大檔。
- Edit 的舊文字可能只是一行的一部分：只換寫明的文字，不要改動同一行的其他部分或相鄰行。
- 程式碼照下文逐字抄，反斜線只照下文，不要另外加。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 5 個檔案。

## 步驟 1：`/home/ubuntu/Workspace/oh-my-moda-wt/D-162-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/prompt_answer.rs`（4 處）

1. 舊：
```
//! - 舊值 `auto`：自動核准。
```
新：
```
//! - 舊值 `auto`：自動核准；plan 模式不套用（D-162）。
```

2. 舊：
```
use oh_my_moda_config::settings::{PermissionPrompts, Settings};
```
新：
```
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
```

3. 舊：
```
impl AgenticLoop {
    /// 回答一次權限提示（REQ-043）。
```
新：
```
impl AgenticLoop {
    /// 目前由誰回答權限提示。plan 模式不套用 `auto` 的自動核准，視同沒有指定（D-162）；
    /// 每次都看 session 目前的模式，離開 plan 後恢復。
    pub(super) fn effective_prompts(&self) -> PermissionPrompts {
        match self.settings.permissions.prompts {
            PermissionPrompts::Auto if self.plan_mode.get() == PermissionMode::Plan => PermissionPrompts::User,
            prompts => prompts,
        }
    }

    /// 回答一次權限提示（REQ-043）。
```

4. 舊：
```
        match perms.prompts {
```
新：
```
        match self.effective_prompts() {
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/D-162-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`（2 處；第 1 處只是該行的一部分）

1. 舊：
```
apply_gate(self.plan_mode.get(), settings.permissions.prompts, &settings.disable_bypass_gate
```
新：
```
apply_gate(self.plan_mode.get(), self.effective_prompts(), &settings.disable_bypass_gate
```

2. 舊：
```
        let show_denial = render_tool_events && self.settings.permissions.prompts != PermissionPrompts::Auto;
```
新：
```
        let show_denial = render_tool_events && self.effective_prompts() != PermissionPrompts::Auto;
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/D-162-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/skill_call.rs`（1 處）

1. 舊：
```
            self.plan_mode.get(),
            permissions.prompts,
```
新：
```
            self.plan_mode.get(),
            self.effective_prompts(),
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/D-162-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/tests/sa203_redo_plan_toggle.rs`（4 處）

1. 舊：
```
use oh_my_moda_config::settings::{PermissionMode, PermissionsSettings, Settings};
```
新：
```
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, PermissionsSettings, Settings};
```

2. 舊：
```
fn run_loop(mode_setting: PermissionMode, session_mode: PermissionMode, tool: &'static str) -> usize {

```
新：
```
fn run_loop(mode_setting: PermissionMode, session_mode: PermissionMode, tool: &'static str) -> usize {
    let mut settings = Settings::default();
    settings.permissions.mode = mode_setting;
    run_loop_with(settings, session_mode, tool)
}

/// 模型呼叫一次 `tool`；回傳實際執行的次數。
fn run_loop_with(settings: Settings, session_mode: PermissionMode, tool: &'static str) -> usize {

```

3. 舊：
```
calls: calls.clone() }));
    let mut settings = Settings::default();
    settings.permissions.mode = mode_setting;

```
新：
```
calls: calls.clone() }));

```

4. 舊：
```
#[test]
fn plans_directory_camel_case_key_and_snake_case_alias() {
```
新：
```
/// D-162：plan 模式優先於 `--permission-prompts auto`；不在 plan 模式時照常自動核准。
#[test]
fn plan_mode_ignores_auto_approval() {
    for headless in [false, true] {
        let run = |mode, tool| {
            let mut settings = Settings::default();
            settings.permissions.prompts = PermissionPrompts::Auto;
            settings.permissions.headless = headless;
            run_loop_with(settings, mode, tool)
        };
        for tool in ["bash", "write"] {
            assert_eq!(run(PermissionMode::Plan, tool), 0, "{tool} headless={headless}");
            assert_eq!(run(PermissionMode::Manual, tool), 1, "{tool} headless={headless}");
        }
        for tool in ["read", "ExitPlanMode"] {
            assert_eq!(run(PermissionMode::Plan, tool), 1, "{tool} headless={headless}");
        }
    }
}

#[test]
fn plans_directory_camel_case_key_and_snake_case_alias() {
```

## 步驟 5：usage
用 Bash 執行下列指令，不要自行搜尋其他 usage.md：
`perl -pi -e 's/都受影響，尚無修正版（D-162）/都受影響；v0.11.0 起 plan 模式不套用這個旗標的自動核准，該版尚未出版（D-162）/' /home/ubuntu/Workspace/oh-my-moda-wt/D-162-swe-ommd/docs/usage.md`

## 步驟 6：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-162-swe-ommd diff`。應為 5 個檔。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-162-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-162-swe-ommd commit -m 'D-162: plan 模式不套用 --permission-prompts auto 的自動核准（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-162-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-162-swe-ommd show --stat HEAD`（應為 5 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-162-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit dc264eca0c3963e3095c8221996d68aec3429709

`git status --short`：無輸出（乾淨）。

`git show --stat HEAD`:
```
commit dc264eca0c3963e3095c8221996d68aec3429709
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 00:18:59 2026 +0800

    D-162: plan 模式不套用 --permission-prompts auto 的自動核准（試跑）

 docs/usage.md                                      |  2 +-
 oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs    |  4 +--
 .../oh-my-moda-agent/src/loop_/prompt_answer.rs    | 15 ++++++++---
 .../oh-my-moda-agent/src/loop_/skill_call.rs       |  2 +-
 .../tests/sa203_redo_plan_toggle.rs                | 31 +++++++++++++++++++---
 5 files changed, 44 insertions(+), 10 deletions(-)
```

未跑測試。
