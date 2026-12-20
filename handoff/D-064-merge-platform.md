**Task ID:** D-064
**PR:** #497 https://github.com/wusung/oh-my-moda/pull/497
**分支：** D-064-swe-20261966
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-064-swe-20261966
**Head：** 42e45e0cca89d4de0733850efa9212e790d1c59a
**標題：** D-064: 預設模型不再寫死 moda，未設定時列出可用模型並報錯
**開立：** task_pr.py 2026-12-20 13:46:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-064
**分支：** D-064-swe-20261966
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-064-swe-20261966

## 本次修正（swe-20261983，推進器退回：與 main 衝突，head 51e7f05a7）
- 原因：main 的 D-058 將 `PermissionMode` 移到 `permission_mode.rs`，`settings.rs` 變 1496 行並下修 `scripts/module-baseline.json` 同一行（1497）；本分支先前也下修該行（1513），同行衝突。
- 修正：`git merge main`（不 rebase），基準取合併後實際 `wc -l` = 1496；`module_lint.py`：MODULE-LINT OK 415。無程式碼改動。
- main 新增的整合測試 `d058_permission_mode_cli.rs` 只跑 `--version`（提早結束，不需模型），不需補 `OMMD_MODEL`。
- 驗證（merge 後）：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast`：118 組 test result 全 ok，合計 1595 passed、0 failed。

```
42e45e0cc Merge branch 'main' into D-064-swe-20261966（解 module-baseline settings.rs 基準衝突，取合併後實際 1496 行）
51e7f05a7 D-064: d049／d052 測試啟動 ommd 時明確設定 OMMD_MODEL=moda（main 新增測試依賴舊的隱含預設模型）
5538ac49a Merge branch 'main' into D-064-swe-20261966
452c795f8 D-064: 預設模型不再寫死 moda，未設定時列出可用模型並報錯
```

## 前一輪修正（swe-20261977，CI run 50582827843 退回）
- 原因：CI NEWFAIL 6（d049_print_text_streaming 1 項、d052_mcp_session_load 5 項），stderr `ommd: no model configured…`。這兩個測試檔是分支開出後才進 main，依賴舊的隱含 `moda` 預設；CI 跑的是與 main 合併後的結果。
- 修正：`git merge main`（不 rebase），在兩檔啟動 ommd 的地方加 `.env("OMMD_MODEL", "moda")`，與其他 34 個測試檔做法相同；斷言未改。
  - `crates/oh-my-moda-cli/tests/d052_mcp_session_load.rs:54`
  - `crates/oh-my-moda-cli/tests/d049_print_text_streaming.rs:116`
- 驗證（merge main 後）：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast`：d049、d052 全過；只有 `sa201_paste_collapse::sa201_non_bracketed_paste_5_lines_submitted_once` 失敗（`prompt never appeared; output: ""`，PTY 啟動時序），單檔重跑 3 次中 2 次 `4 passed; 0 failed`，屬不穩定測試，上一輪 CI 該項 PASS。

```
51e7f05a7 D-064: d049／d052 測試啟動 ommd 時明確設定 OMMD_MODEL=moda（main 新增測試依賴舊的隱含預設模型）
5538ac49a Merge branch 'main' into D-064-swe-20261966
452c795f8 D-064: 預設模型不再寫死 moda，未設定時列出可用模型並報錯
```

---
## 裁決對照

| 裁決 | 實作（檔案:行號） | 測試 |
|---|---|---|
| 1 不自動挑模型；`-p` 未設模型 → `GET /v1/models`、非零、stderr 列 id＋設定提示、不送 messages | `crates/oh-my-moda-cli/src/setup/model_unset.rs:16`（`unset_model_message`）、`:45`（`require_print_model`）；`commands/default.rs:149` 呼叫 | `d064_a_print_without_model_lists_models_and_fails` |
| 1 Lead 補充：註明清單來自 `/v1/models`、不保證可用 | `setup/model_unset.rs:27`（`Available models reported by the endpoint /v1/models (availability not guaranteed):`） | (a) 斷言 `/v1/models` 與 `availability not guaranteed` |
| 1 `/v1/models` 失敗／逾時 → 說明無法取得清單＋原因，非零 | `setup/model_unset.rs:37` | `d064_d_models_endpoint_failure_reports_reason` |
| 1 互動模式：歡迎畫面 `Model: (not set)`；第一句不送請求、session 不結束；`/model <id>` 後可用 | `welcome.rs:51`；`interactive.rs:438` → `setup/model_unset.rs:55`（`block_unset_turn`） | `d064_f_interactive_without_model_blocks_turn_and_keeps_session`（PTY，含 `/model` 後正常對話） |
| 2 單一函式；刪除兩處寫死 `"moda"` | `crates/oh-my-moda-config/src/settings/default_model.rs:10` `resolve_model() -> Option<String>`；`settings.rs:930` `model_name()`＝`resolved_model().unwrap_or_default()`、`:934` `resolved_model()`；`oh-my-moda-model/src/moda.rs:69` `model: None`、`:74` `with_default_model`、`:97` 未設模型回錯；CLI 12 個 `ModaModel::new` 呼叫點改傳 `settings.resolved_model()` | (b) `d064_b_print_with_env_model_uses_it`、(e) 每個測試的 `assert_no_moda` |
| 3 別名展開與 model_policy 不變 | `default_model.rs` 沿用 `resolve_alias_str`；policy 仍以 `resolve_default` 處理（未設時以空字串進 policy，enforce＋清單時照舊改道） | (c) `d064_c_precedence_unchanged`；既有 req175／alias 測試全過 |
| 4 列出模型不塞大檔；`instance.rs` 的 `"moda"` 不動 | 重用既有 `AnthropicModel::list_models()`（setup.rs `validate_model_override` 已在用），新增邏輯放新檔 `setup/model_unset.rs`；`instance.rs` 未改 | — |

舊碼驗證：新測試在原始碼還原狀態下 (a)(d)(f) FAIL——(a)(d) stub 收到 `model=moda` 的 messages 請求（`assert_no_moda`），(f) 歡迎畫面為 `Model: moda`。

## 額外修正（非裁決明列，屬同一回歸）
- `crates/oh-my-moda-agent/src/auth/mod.rs`：`active_provider()` 原為 `settings.model_name()`，碰巧等於憑證庫 provider `moda`。模型未設時改退回 `DEFAULT_AUTH_PROVIDER = "moda"`（憑證庫 provider 鍵，與 `auth login` 預設 provider 相同，不是送給端點的模型名），避免 `auth status` 找不到已登入憑證。`tests/auth_status.rs` 斷言未改即通過。

## 改動的既有斷言
1. `crates/oh-my-moda-config/src/settings/tests.rs:311`（`test_default_settings`）：`model_name() == "moda"` → `(resolved_model(), model_name()) == (None, "")`。理由：未設模型不再有預設名。
2. `settings/tests.rs:396`（`test_safe_mode_ignores_custom_settings_file`）：同上，`safe.model_name() == "moda"` → `(None, "")`。
3. `settings/tests.rs:1116`（`req175_enforce_reroutes_default_and_warns`）：警告須含 `moda` → 須含 `(未設定)`。理由：enforce 改道警告的 from 原為寫死的 `moda`，現在未設定時顯示 `(未設定)`（`settings.rs` 警告訊息）。

其餘 34 個整合測試檔（background_mode、boot1*／boot2／boot3、claudemd_injection、d008、d018、d023、d036、fork_session、from_pr、name_validation、permissions_*、resume、sa012、sa013、sa049、sa090、sa103、sa118、sa154、sa184、sa201、sa202、safe_mode、session*、worktree）**沒有改斷言**，只在啟動 `ommd` 的共用 helper 明確加 `OMMD_MODEL=moda`（stub 接受任何模型；這些測試原本依賴隱含的 `moda` 預設）。其中 boot1_default_interactive、boot1b_model、sa090、sa154 ac154_05 原本 `env_remove("OMMD_MODEL")` 是為了隔離開發者環境，改為固定值後一樣隔離。`d056_interactive_model.rs` 只改 doc comment。

## 驗證
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：1317 passed，1 failed＝`commands::plugin::install::tests::run_install_commands_aggregates_any_failure`（plugin 安裝命令 stderr，與本單無關、本單未碰該檔）；同一 bin 重跑 251/251 全過、單獨跑也通過 → 不穩定測試
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 409；`settings.rs` 1514→1513，基準同步下修

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #497 bbdd97e98295e121ea5143d678395ba2b672ef12（pr_merge.py）
