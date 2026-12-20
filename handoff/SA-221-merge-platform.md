**Task ID:** SA-221
**PR:** #462 https://github.com/wusung/oh-my-moda/pull/462
**分支：** SA-221-swe-20261920
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920
**Head：** 69635a5b1d97f0cc2a3a4c1d78d9015c28bcff62
**標題：** Redo 請求路徑依優先序讀憑證庫＋憑證庫改 ~/.ommd/.credentials.json＋/login /logout
**開立：** task_pr.py 2026-12-20 16:05:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-221（Redo：rc.6 驗收 FAIL #2 #3 #4 #5 #9，PM 判定 2026-12-20 08:40）
**分支：** SA-221-swe-20261920
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-swe-20261920.md（本輪：handoff/SA-221-swe-20262006.md）
**驗收檔：** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-221.md（以最後的 PM 判定段為正本）

```
69635a5b1 SA-221: merge main，解 auth/mod.rs active_provider 與 D-064 衝突；sa221 整合測試補設 OMMD_MODEL
689ba812e SA-221: 再 merge main，解 anthropic.rs with_default_max_tokens 註解與 with_key_resolver 插入點衝突
2b34e2811 SA-221: merge main，解 config/lib.rs 模組清單（credentials／debug）衝突
34472352b SA-221: merge main，解 anthropic.rs generate 與 D-049 衝突
3e9fd3eb9 SA-221: merge main，解 settings.rs 與 REQ-013 allowed_tools 衝突
856a1d008 SA-221: merge main，解 anthropic.rs／module-baseline.json 與 D-048 衝突
db3283953 SA-221: Redo 模型請求路徑依 FR-221-08 讀憑證庫、憑證庫改 ~/.ommd/.credentials.json、/login /logout
```
（`git log --oneline --first-parent main..HEAD`）

## 本輪（swe-20262006，2026-12-20）：解 main 衝突
- 退回原因：PR #462（head 689ba812e）與 main 衝突（handoff/SA-221-verify-fail.md 最後一段）。
- `git merge main`（ace979cf2，落後 105 commit，未 rebase），唯一衝突 `oh-my-moda-agent/src/auth/mod.rs` `active_provider`：
  - 本分支：回傳 provider id `DEFAULT_PROVIDER`（PM rc.6 判定 #5：`activeProvider` 須為 provider id，不得為模型名）。
  - main D-064：回傳 `settings.resolved_model()`，未設模型才退回 `DEFAULT_AUTH_PROVIDER`。
  - 取本分支版；D-064 的目的（未設模型時不回傳模型名 "moda"）在本分支版仍成立；`DEFAULT_AUTH_PROVIDER` 在 main 無其他引用，一併移除。
- `tests/sa221_auth_request_path.rs`：D-064 起 `-p` 未設模型直接報錯，merge 後 4 個測試失敗；比照 D-064 對既有整合測試的做法，明確設 `OMMD_MODEL`。只改測試。

## 本機驗證（merge 後）
- `cargo check --workspace --tests`：Finished，0 error。
- 本任務測試：`sa221_auth_request_path` `test result: ok. 4 passed; 0 failed`；`auth_status` `ok. 6 passed`；agent `auth` `ok. 10 passed`；config `credentials` `ok. 7 passed`。
- `cargo test --workspace --no-fail-fast`：128 suites，1671 passed / 17 failed：
  - 14 個為 main 共同失敗（D-064 後未設模型），測試檔與 main 相同：`d060_max_tokens` 5 個（D-060 Redo 負責）、`sa104_background_flow` 1、`sa133_unchecked_action` 5、`sa202`／`sa202_interactive_tools` 3（MAIN-CI-fail-b3edeebdc874 負責，見 handoff/MAIN-CI-fail-b3edeebdc874-verify-fail.md）。非本單範圍，未改。
  - `d018_input_echo` 2 個：既有 PTY flaky，`--test-threads=1` 重跑 `ok. 4 passed; 0 failed`。
  - `commands::plugin::install::tests::run_install_commands_aggregates_any_failure`：並行 flaky，單獨重跑 `ok. 1 passed`；`commands/plugin` 與 main 無差異。
- `module_lint.py`：MODULE-LINT OK 443。
- 推送前 `git merge-tree --write-tree HEAD main`（main 014ab14d1）無衝突。

## Redo 主體（前輪，不變）
1. 請求路徑依優先序取金鑰：`oh_my_moda_config::credentials::resolve_with`（設定檔 > 憑證庫（OAuth／Device 先於 ApiKey）> `OMMD_AUTH_TOKEN`／`OMMD_API_KEY`／`MODA_API_KEY`）；`Settings::model_api_key()` 與 `auth::resolve_auth_source` 共用。
2. 憑證庫 `~/.ommd/.credentials.json`（0600，目錄 0700），舊 `~/.moda/auth.json` 自動遷移。
3. 同 session 立即生效：`AnthropicModel::with_key_resolver`。
4. 無金鑰錯誤提示 `ommd auth login`／`/login`（`missing_key_error()`）。
5. `activeProvider` 回傳 provider id；`loggedIn` 由實際來源判定。
6. TTY `auth login` 不回顯提示。
7. 互動 `/login`、`/logout`。

## 驗收條件
下一輪 qa 重驗 AC-221-01～09 全部 9 條，包含 #6 logout。

## 未做
- main 共同失敗的 14 個測試：屬 D-060 Redo 與 MAIN-CI-fail-b3edeebdc874，本單不改（避免衝突）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #462 3fbdcc12088e6563ccd55b4efee033147c0c77d8（pr_merge.py）
