**Task ID:** SA-221
**PR:** #462 https://github.com/wusung/oh-my-moda/pull/462
**分支：** SA-221-swe-20261920
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920
**Head：** 689ba812e8a207e2990dd22b395fbb6040387a86
**標題：** Redo 請求路徑依優先序讀憑證庫＋憑證庫改 ~/.ommd/.credentials.json＋/login /logout
**開立：** task_pr.py 2026-12-20 14:51:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-221（Redo：rc.6 驗收 FAIL #2 #3 #4 #5 #9，PM 判定 2026-12-20 08:40）
**分支：** SA-221-swe-20261920
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-swe-20261920.md（本輪：handoff/SA-221-swe-20261992.md）
**驗收檔：** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-221.md（以最後的 PM 判定段為正本）

```
689ba812e SA-221: 再 merge main，解 anthropic.rs with_default_max_tokens 註解與 with_key_resolver 插入點衝突
2b34e2811 SA-221: merge main，解 config/lib.rs 模組清單（credentials／debug）衝突
34472352b SA-221: merge main，解 anthropic.rs generate 與 D-049 衝突
3e9fd3eb9 SA-221: merge main，解 settings.rs 與 REQ-013 allowed_tools 衝突
856a1d008 SA-221: merge main，解 anthropic.rs／module-baseline.json 與 D-048 衝突
db3283953 SA-221: Redo 模型請求路徑依 FR-221-08 讀憑證庫、憑證庫改 ~/.ommd/.credentials.json、/login /logout
```
（`git log --oneline --first-parent main..HEAD`）

## 本輪（swe-20261992，2026-12-20）：解 main 衝突
- 退回原因：PR #462（head 34472352b）與 main 衝突（handoff/SA-221-verify-fail.md 最後一段）。
- 第一次 `git merge main`（7bb78f856，落後 118 commit，未 rebase）：`oh-my-moda-config/src/lib.rs` 模組清單 `pub mod credentials;`（本分支）對 `pub mod debug;`（main），兩筆都保留、依字母序。
- 測試期間 main 再前進 33 commit，第二次 `git merge main`：`oh-my-moda-model/src/anthropic.rs` 的 `with_default_max_tokens` 註解（main 改為預設 32000、含 `CLAUDE_CODE_MAX_OUTPUT_TOKENS`）與本分支 `with_key_resolver`／`missing_key_error` 插入點衝突；保留兩邊，註解取 main。
- `git diff main -- crates/oh-my-moda-model/src/anthropic.rs` 只剩 SA-221 改動（`key_resolver`、`with_key_resolver`、`missing_key_error`）。
- 本輪無其他行為改動。
- 本機（第二次 merge 後）：`cargo check --workspace --tests` Finished 0 error；`cargo test --workspace --no-fail-fast` 125 suites，1663 passed / 2 failed——失敗僅 `d018_input_echo` 的 `d018_pretyped_input_not_double_echoed`、`d018_backspace_edits_line`（既有 PTY flaky，測試檔與 main 相同，SA-251／SA-093／SA-101 皆有紀錄），`--test-threads=1` 重跑 `test result: ok. 4 passed; 0 failed`；`module_lint.py` MODULE-LINT OK 436。推送前 `git merge-tree --write-tree HEAD main` 無衝突。

## 前輪
- swe-20261972：解 `anthropic.rs` `Model::generate` 與 D-049 衝突（取 main 委派 `generate_with_events`）。
- swe-20261961：解 `settings.rs` 與 REQ-013 衝突（`providers`／`allowed_tools`／`disallowed_tools` 並存）。
- swe-20261943：`anthropic.rs` 保留 SA-221 `with_key_resolver`／`missing_key_error` 與 D-048 `with_default_max_tokens`／`with_retry_policy`；`module-baseline.json` 依 main。

## 根因（Redo 主體）
`resolve_auth_source` 只在 `auth status` 呼叫；請求路徑 `Settings::model_api_key()` 只看 `model.api_key`＋env，兩邊優先序不同，登入後 `-p` 仍回 no API key，status 的 source 與實際送出的金鑰不一致。

## 逐條修正（Redo 主體，對應 PM Redo 範圍 1～7）
1. 請求路徑依優先序取金鑰：`oh_my_moda_config::credentials::resolve_with`（設定檔 `providers.<id>.apiKey`／相容 `model.api_key` > 憑證庫（OAuth／Device 先於 ApiKey）> `OMMD_AUTH_TOKEN`／`OMMD_API_KEY`／`MODA_API_KEY`）；`Settings::model_api_key()` 與 `auth::resolve_auth_source` 共用 → status source＝實際來源（AC-221-03／04／05）。
2. 憑證庫路徑 `~/.ommd/.credentials.json`（0600，目錄 0700），舊 `~/.moda/auth.json` 自動遷移。
3. 同 session 立即生效：`AnthropicModel::with_key_resolver` 每次請求重新解析。
4. 無金鑰錯誤提示 `ommd auth login`／`/login`，保留 OMMD_* 名稱（`missing_key_error()`）。
5. `activeProvider` 回傳 provider id；`loggedIn` 由實際來源判定。
6. TTY `auth login` 顯示不回顯提示。
7. 互動 `/login`、`/logout`（`slash_commands/login.rs`、`logout.rs`，清單登記並列入 `/help`）。

## 測試（不讀真實金鑰檔）
- `config/src/credentials/tests.rs`、`agent/src/auth/tests.rs`、`cli/tests/sa221_auth_request_path.rs`（127.0.0.1 stub 只接受隨機 K，涵蓋 AC-02／03／04a／04b／05／06 與舊檔遷移）。

## 驗收條件
下一輪 qa 重驗 AC-221-01～09 全部 9 條，包含 #6 logout。

## 未做
無。退回檔沒有「屬其他任務」的條件。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
