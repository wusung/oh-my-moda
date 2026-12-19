**Task ID:** SA-090
**PR:** #429 https://github.com/wusung/oh-my-moda/pull/429
**分支：** SA-090-swe-20261890
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261890
**Head：** afe3cbd0053d044a06884e2ecde2799ec8d93dcd
**標題：** Redo setup-token 改為接收 moda 簽發憑證並經端點驗證
**開立：** task_pr.py 2026-12-20 03:59:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-090（Redo）
**Branch:** SA-090-swe-20261890
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261890
**Handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-090-swe-20261890.md
**REQ:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-079-setup-token-command.md（SA 修訂 e553e1fe9）

## Commits（git log --oneline main..HEAD）
- afe3cbd00 SA-090: Redo setup-token 改為接收 moda 簽發憑證並經端點驗證（移除本地亂數與訂閱旗標）

## 逐條對應退回原因（docs/acceptance/SA-090.md 2026-12-20 重驗＋PM 釐清 1～6）
1. 假實作（本地亂數＋`OMMD_CLAUDE_SUBSCRIPTION_ACTIVE`）→ 移除 `generate_token()`、`subscription_active()`；所有路徑都不在本地產生 token。
2. 憑證輸入 → stdin，或在終端機上以不回顯（termios 關 ECHO）方式輸入；不接受 argv（clap 拒絕多餘參數）；不寫日誌。
3. 端點驗證 → 以 `GET {endpoint}/v1/models` 帶憑證驗證（沿用 settings／`OMMD_BASE_URL`，reqwest 預設 TLS 驗證，不降級）；非 2xx 時報「憑證無效…未寫入任何檔案」並 exit 1；成功才寫 `~/.ommd/token.json`（建立時即 0600、目錄 0700），確認訊息不含憑證；錯誤訊息中若出現憑證則遮蔽。
4. `-p` 認證 → 沿用 `build_model` 後援（無其他 api key 時用長效憑證）；新增 `describe_model_error`：只用長效憑證且端點回 401 時顯示「長效憑證已失效（moda 端點回 HTTP 401），請重新執行 `ommd setup-token`。」並 exit 1（`default.rs` 只替換一行，`run` 函式行數不變）。
5. `auth logout` → 沿用既有行為，刪除本地憑證檔（整合測試覆蓋）。
6. 驗收腳本 `oh-my-moda/tests/acceptance/SA-090.sh` → #1 假端點 401/403、#2 假端點 200、#3 以 stdin 提供 moda 金鑰並移除 `OMMD_AUTH_TOKEN`／`OMMD_API_KEY`／`MODA_API_KEY` 打真實端點、#4 假端點對 messages 回 401；HOME 隔離；憑證遮蔽。

## 驗證
- `cargo check --workspace --tests`：exit 0
- 新整合測試 `crates/oh-my-moda-cli/tests/sa090_setup_token.rs`：`test result: ok. 6 passed; 0 failed`（AC-079-01～04＋空 stdin／argv 拒絕＋logout 刪檔）
- 單元測試 `commands::setup_token`：`test result: ok. 9 passed; 0 failed`
- `cargo test --workspace --no-fail-fast`：除下列與本任務無關的既有抖動外全數通過；`test result: FAILED. 316 passed; 1 failed`（oh-my-moda-agent lib）
  - `tool::todo::tests::*`（SA-251 b07bf6883 引入；本 PR 未動 agent crate，`git diff main -- crates/oh-my-moda-agent` 為空）：並行時共用狀態競爭，每次失敗的測試不同；`--test-threads=1` 時 `6 passed; 0 failed`。屬其他任務，未在本 PR 修改，請 lead 另行派工。
- 驗收腳本以本機 debug 執行檔在沙盒實跑：PASS 1、PASS 2、PASS 4；#3 需要 moda_env.py 注入的真實金鑰，依憑證規則由 qa 經 moda_env.py 執行（未注入時腳本明確 FAIL「未注入 OMMD_AUTH_TOKEN」）。
- `scripts/py/module_lint.py`：MODULE-LINT OK

## 未做（範圍外，依 PM 釐清）
- 由 ommd 向 moda 簽發／撤銷憑證（moda 沒有簽發／撤銷 API，之後另開 REQ）。
- Anthropic OAuth 取 token（moda 平台例外）。
- 不改 `auth login` 與其他認證流程。

## 驗收條件
AC-079-01～04（REQ-079 修訂版）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #429 a01aaa8dfa650eb3a80d06faf9e358bc1319b1eb（pr_merge.py）
