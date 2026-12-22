**Task ID:** D-100
**PR:** #597 https://github.com/wusung/oh-my-moda/pull/597
**分支：** D-100-swe-20262202
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-100-swe-20262202
**Head：** 1f42529966785ddc4fe7e07d389216c129d41bdd
**標題：** D-100: managed settings 逐鍵優先於 file 層（權限模式、model）
**開立：** task_pr.py 2026-12-22 19:44:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
managed 與 file 層並存時，managed 有設定的鍵一律優先；沒設定的鍵取 file 層。修正前，組織強制的 `permissions.defaultMode` 等鍵會被使用者／專案設定蓋過。

## 做法
- `LayerKeys` 記錄該層原始 JSON 有出現的鍵（只存鍵名；解析失敗、`null`、空物件不算），取代「是否等於預設值」的判斷。
- `overlay_permissions`：`mode`、`prompts`、`denyInsteadOfPrompting`、`plansDirectory`、`block_writes_outside_working_directories` 逐鍵以 managed 為準；allow／deny／ask 維持 managed 在前串接。
- `overlay_model`：裸字串只覆蓋名稱；物件的空字串欄位取 file 層。**例外：managed 給了金鑰（`model.api_key` 或 `providers.moda.apiKey`，以 `config_key` 判斷）時，endpoint 只看 managed**，未給就是空字串，走既有預設。
- `read_managed`：managed 的 `model` 物件可省略欄位。原本三欄必填，少一欄整段會被丟棄。
- 閘門維持 any-true-wins，managed 的 `false` 不解除 file 層的閘門。
- 為了傳遞鍵是否存在，`Settings` 加一個 `#[serde(skip)]` 欄位，由 `from_obj` 填入。`settings.rs` 1350 → 1348 行，`merge_and_validate` 降到上限內，lint 基準同步下修。

## AC 對應（單元測試在 `settings/layer_merge/managed_tests.rs`）
1. `managed_default_mode_wins`、`managed_prompts_wins`、`managed_deny_instead_of_prompting_wins`、`managed_other_permission_scalars_win`
2. `managed_explicit_default_values_win`、`managed_explicit_default_section_wins`
3. `managed_bare_model_keeps_file_endpoint_and_key`、`managed_model_object_empty_fields_fall_back_to_file`
4. `keys_absent_from_managed_come_from_file`、`single_layer_is_unchanged`
5. `unparsable_managed_sections_are_not_treated_as_set`、`managed_false_does_not_lift_file_gates`，以及既有測試全過

補修（managed 金鑰）：`managed_api_key_never_uses_file_endpoint`、`managed_endpoint_and_key_both_win`，以及經 `load_with_report` 讀真實檔案的 `tests/d100_managed_model.rs`。

補修（managed 以 `providers.moda.apiKey` 給金鑰）：
- 沒設 model：`managed_provider_key_without_model_never_uses_file_endpoint`
- model 為裸字串：`managed_provider_key_with_bare_model_never_uses_file_endpoint`
- model 為物件：`managed_provider_key_with_model_object_uses_managed_endpoint`
- 金鑰為空字串，endpoint 仍取 file 層：`managed_empty_provider_key_keeps_file_endpoint`

## 審查重點
- managed 給了金鑰但沒給 endpoint 時，不沿用 file 層的 endpoint，避免專案設定檔把組織金鑰導到任意端點。
- 欄位可省略只適用 managed。file 層若也放寬，專案檔只寫 `endpoint` 就會與使用者層的 `api_key` 深合併，造成金鑰外送；整合測試有涵蓋。
- 不在本 PR 範圍：專案檔的 endpoint 搭配使用者憑證庫或環境變數的金鑰。這是既有問題，lead 已另交 PM。
- 其他區段（hooks、sandbox 等）仍是整段覆蓋。managed 區段非空但解析後等於預設值時，現在也會覆蓋整段 file 層（lead 已接受）。

## 測試
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast` 依目標分組執行：unit 1291、integration 736（1 ignored）、doc 1，0 失敗
- `module_lint.py`：`MODULE-LINT OK 520`
- `cargo clippy`：本機被 cargo-gate 擋下，未執行

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #597 782b539fa514da8d7cd71de9ec2acd2532f2ed4d（pr_merge.py）

**已合入：** PR #597 782b539fa514da8d7cd71de9ec2acd2532f2ed4d（pr_merge.py）
