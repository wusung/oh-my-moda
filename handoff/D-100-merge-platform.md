**Task ID:** D-100
**PR:** #597 https://github.com/wusung/oh-my-moda/pull/597
**分支：** D-100-swe-20262202
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-100-swe-20262202
**Head：** f550c4f1a18dec4cf9cd3db04339a9db191937cb
**標題：** D-100: managed settings 逐鍵優先於 file 層（權限模式、model）
**開立：** task_pr.py 2026-12-22 19:24:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
managed 與 file 層並存時，managed 有設定的鍵一律優先；沒設定的鍵取 file 層。修正前，組織強制的 `permissions.defaultMode` 等鍵會被使用者／專案設定蓋過。

## 做法
- `LayerKeys` 記錄該層原始 JSON 有出現的鍵（只存鍵名；解析失敗、`null`、空物件不算），取代「是否等於預設值」的判斷。
- `overlay_permissions`：`mode`、`prompts`、`denyInsteadOfPrompting`、`plansDirectory`、`block_writes_outside_working_directories` 逐鍵以 managed 為準；allow／deny／ask 維持 managed 在前串接。
- `overlay_model`：裸字串只覆蓋名稱；物件的空字串欄位取 file 層。
- 閘門維持 any-true-wins，managed 的 `false` 不解除 file 層的閘門。
- 為了傳遞鍵是否存在，`Settings` 加一個 `#[serde(skip)]` 欄位，由 `from_obj` 填入。`settings.rs` 1350 → 1348 行，`merge_and_validate` 降到上限內，lint 基準同步下修。

## AC 對應（`settings/layer_merge/managed_tests.rs`，修正前 12 項中 9 項失敗）
1. `managed_default_mode_wins`、`managed_prompts_wins`、`managed_deny_instead_of_prompting_wins`、`managed_other_permission_scalars_win`
2. `managed_explicit_default_values_win`、`managed_explicit_default_section_wins`
3. `managed_bare_model_keeps_file_endpoint_and_key`、`managed_model_object_empty_fields_fall_back_to_file`
4. `keys_absent_from_managed_come_from_file`、`single_layer_is_unchanged`
5. `unparsable_managed_sections_are_not_treated_as_set`、`managed_false_does_not_lift_file_gates`，以及既有測試全過

## 審查重點
- 其他區段（hooks、sandbox 等）仍是整段覆蓋，原本會覆蓋的情況都保留。新增的情況：managed 區段非空但解析後等於預設值時，現在也會覆蓋整段 file 層。
- managed 的 model 物件只給 `api_key`、不給 `endpoint` 時，會搭配 file 層的 endpoint 使用（依 lead 裁決 3）。

## 測試
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast` 依目標分組執行：unit 1285、integration 735（1 ignored）、doc 1，0 失敗
- integration 第一次執行時 `sa201_paste_collapse` 有 2 項失敗（與其他 cargo 工作並行，提示 10 秒內未出現）；單獨重跑 3 次全過，整組重跑 0 失敗
- `module_lint.py`：`MODULE-LINT OK 520`
- `cargo clippy`：本機被 cargo-gate 擋下，未執行

🤖 Generated with [Claude Code](https://claude.com/claude-code)
