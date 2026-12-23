# D-157 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** D-157（defect，Low）：設定檔缺少整個區段時，部分欄位的預設值與宣告不符（例如 `skills.auto_load` 應為 `true`，實際為 `false`）。
**性質：試跑。** 做到哪算哪；成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-157-swe-ommd`（分支 `D-157-swe-ommd`，從 main 1b8cf8c2a 開，已建好）。

## 原因
欄位用 `#[serde(default = "函式")]` 宣告預設值，結構卻用 `derive(Default)`。整個區段不存在時程式呼叫 `<型別>::default()`，拿到的是零值。做法比照已修好的 `settings/worktree.rs`：拿掉 `derive` 的 `Default`，手寫 `impl Default`，與 serde 共用同一組函式。

## 修正範圍（8 個檔）
下列路徑都在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-157-swe-ommd/oh-my-moda/crates/` 之下。
**`settings.rs` 已達行數基準 1286 行，改完不得超過 1286 行。**

1. `oh-my-moda-config/src/settings/skills.rs`：只有 `SkillsSettings` 的 derive 拿掉 `Default, `（`SkillOverride` 的不要動）；在 `impl SkillsSettings { … }` 之後加：
   ```rust
   impl Default for SkillsSettings {
       fn default() -> Self {
           Self { paths: Vec::new(), auto_load: Self::default_auto_load() }
       }
   }
   ```
2. `oh-my-moda-config/src/settings/context.rs`：derive 拿掉 `Default, `；檔尾加：
   ```rust

   impl Default for ContextSettings {
       fn default() -> Self {
           Self {
               autocompact: String::new(),
               auto_compact_window: None,
               summary_length: Self::default_summary_length(),
               preserve_remember: Self::default_preserve_remember(),
           }
       }
   }
   ```
3. `oh-my-moda-config/src/settings/checkpoint.rs`：derive 拿掉 `Default, `；`/// 是否啟用檢查點（預設 true）。` 改為 `/// 是否啟用檢查點（預設 false）。`；檔尾加：
   ```rust

   impl Default for CheckpointSettings {
       fn default() -> Self {
           Self {
               enabled: false,
               max_checkpoints: default_max_checkpoints(),
               cleanup_period_days: default_cleanup_days(),
           }
       }
   }
   ```
4. 新檔 `oh-my-moda-config/src/settings/permissions_default.rs`：
   ```rust
   //! D-157：`PermissionsSettings` 的預設值，與 serde 欄位預設共用同一個函式。
   use super::{default_plans_directory, permission_gate::GateValue, PermissionMode, PermissionPrompts, PermissionsSettings};

   impl Default for PermissionsSettings {
       fn default() -> Self {
           Self {
               mode: PermissionMode::default(),
               prompts: PermissionPrompts::default(),
               allow: Vec::new(),
               deny: Vec::new(),
               ask: Vec::new(),
               deny_instead_of_prompting: false,
               disable_bypass_permissions_mode: GateValue::default(),
               disable_auto_mode: GateValue::default(),
               plans_directory: default_plans_directory(),
               block_writes_outside_working_directories: false,
               headless: false,
               prompt_tool: None,
           }
       }
   }
   ```
5. `oh-my-moda-config/src/settings.rs`（只改 3 行，總行數不變）：
   - 352 行 `PermissionsSettings` 的 derive 拿掉 `Default, `。它後面還有 `KeybindingsSettings` 與 `HooksSettings` 用一樣的 derive，**那兩個不要動**；Edit 的 old_string 要包含 `pub struct PermissionsSettings {` 才能唯一。
   - 15 行 `#[cfg(test)] mod managed_file_tests;` 改為 `#[cfg(test)] mod managed_file_tests; #[cfg(test)] mod section_default_tests;`
   - 16 行 `mod safe_mode;` 改為 `mod permissions_default; mod safe_mode;`
6. 新檔 `oh-my-moda-config/src/settings/section_default_tests.rs`：
   ```rust
   //! D-157：設定檔沒有某個區段，與該區段寫成 `{}`，解析結果必須相同，且等於宣告的預設值。
   use super::*;

   fn parse(json: &str) -> Settings {
       serde_json::from_str(json).expect("settings parse")
   }

   #[test]
   fn skills_missing_equals_empty() {
       let missing = parse("{}").skills;
       assert_eq!(missing, parse(r#"{"skills": {}}"#).skills);
       assert!(missing.auto_load && missing.paths.is_empty());
   }
   ```
   再依同樣寫法加三個測試：`context_missing_equals_empty`（`summary_length` 是 30、`preserve_remember` 是 `true`、`autocompact` 是空字串）、`checkpoint_missing_equals_empty`（`enabled` 是 `false`、`max_checkpoints` 是 100、`cleanup_period_days` 是 30）、`permissions_missing_equals_empty`（`plans_directory` 是 `"~/.moda/plans"`，`allow`、`deny`、`ask` 都是空的）。
7. `oh-my-moda-config/src/settings/managed_file_tests.rs` 81 行：`assert!(s.skills.paths.is_empty() && !s.skills.auto_load);` 改為 `assert_eq!(s.skills, crate::settings::SkillsSettings::default());`（這行原本寫死了錯誤的零值）。
8. `oh-my-moda-cli/src/commands/insights.rs` 293 行註解：`不可沿用 `checkpoint.cleanup_period_days`：缺 `checkpoint` 區段時為 0，會把上一次的副本當逾期刪掉（AC-082-02）。` 改為 `不可沿用 `checkpoint.cleanup_period_days`：那是檢查點快照的設定，與本項無關（AC-082-02）。`，行首的 `/// ` 保留。

## Steps
1. Read 上述各段。`settings.rs` 只用 offset 與 limit 讀 1-30、345-405 行。不需要用待辦清單工具。
2. 依修正範圍改檔。既有檔一律用 Edit，不要用 Write 重寫；**old_string 只放要改的那一行或兩行，不要連帶刪到相鄰的行**（前兩個任務都發生過）。新檔用 Write，內容以換行結尾。
3. commit 前用 Bash 執行下列指令，**把原始輸出貼進 Reply**，不要改寫成結論：
   - `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-157-swe-ommd diff | grep '^-'`（扣掉 `---` 檔頭應剛好 9 行：4 個 derive、`settings.rs` 的 2 個 `mod`、`enabled` 註解、`managed_file_tests.rs` 1 行、`insights.rs` 1 行）
   - `wc -l /home/ubuntu/Workspace/oh-my-moda-wt/D-157-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings.rs`（必須是 1286）
   - `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-157-swe-ommd 2>&1 | tail -5`（末行必須是 OK；不要調高基準）
4. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-157-swe-ommd add oh-my-moda/crates && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-157-swe-ommd diff --cached --stat`，確認只有上述 8 個檔，再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-157-swe-ommd commit -m "D-157: 設定檔缺少區段時改用宣告的預設值（試跑）"`。
5. **必做：** 用 Edit 把本檔最後一行的待填標記換成：commit hash、`--stat` 完整輸出、步驟 3 的原始輸出、交接單沒要求但有改的地方、未完成的步驟與原因。不論成功或中途停下都要填。

## 不要做
- 不跑任何 cargo 指令，也不執行 ommd：編譯檢查由 OMMD-WATCH 在 commit 後代跑。
- 不改 `auto_load_skills()` 與其他設定結構；`checkpoint.enabled` 的行為不變，只改註解。
- 不 push、不 fetch、不 git stash、不 amend。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；不改真實 `~/.ommd/`、`~/.claude/`。

## Reply

Commit: ba152c54c

--stat 輸出：
```
 .../crates/oh-my-moda-cli/src/commands/insights.rs |  2 +-
 .../crates/oh-my-moda-config/src/settings.rs       |  6 ++--
 .../oh-my-moda-config/src/settings/checkpoint.rs   | 14 ++++++--
 .../oh-my-moda-config/src/settings/context.rs      | 13 ++++++-
 .../src/settings/managed_file_tests.rs             |  2 +-
 .../src/settings/permissions_default.rs            | 21 +++++++++++
 .../src/settings/section_default_tests.rs          | 41 ++++++++++++++++++++++
 .../oh-my-moda-config/src/settings/skills.rs       |  8 ++++-
 8 files changed, 98 insertions(+), 9 deletions(-)
```

步驟 3 原始輸出：
- `git diff | grep '^-'`（9 行，扣掉 `---` 檔頭）：
```
-/// 不可沿用 `checkpoint.cleanup_period_days`：缺 `checkpoint` 區段時為 0，會把上一次的副本當逾期刪掉（AC-082-02）。
-#[cfg(test)] mod managed_file_tests;
-mod safe_mode;
-#[derive(Debug, Deserialize, Clone, Default, PartialEq)]
-#[derive(Debug, Deserialize, Clone, Default, PartialEq)]
-    /// 是否啟用檢查點（預設 true）。
-#[derive(Debug, Deserialize, Clone, Default, PartialEq)]
-    assert!(s.skills.paths.is_empty() && !s.skills.auto_load);
-#[derive(Debug, Deserialize, Clone, Default, PartialEq)]
```
- `wc -l settings.rs`：`1286`
- `module_lint.py`：`MODULE-LINT OK 804`

步驟 4 已執行：`git add oh-my-moda/crates` 僅 8 個檔，commit `ba152c54c` 完成，8 個檔 98 行新增／9 行刪除。

交接單沒要求但有改的地方：無（嚴格依修正範圍 8 個檔，未額外改動）。

未完成的步驟：無（全部完成）。
