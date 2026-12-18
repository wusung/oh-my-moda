**Task ID:** SA-084
**PR:** #306 https://github.com/wusung/oh-my-moda/pull/306
**分支：** SA-084-swe-20261678
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-084-swe-20261678
**Head：** fc6406863fc98113cb13dccdb0b83bacde64fcde
**標題：** Redo 實作 auth login --email、~/.moda/auth.json 0600 憑證檔、登入逾時/取消錯誤
**開立：** task_pr.py 2026-12-18 09:09:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-084（Redo：驗收失敗退回）
分支: SA-084-swe-20261678
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-084-swe-20261678
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-084-swe-20261678.md
提交: git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-084-swe-20261678 log --oneline main..HEAD
fc6406863 SA-084: Redo auth login --email 旗標、~/.moda/auth.json 憑證檔 0600、登入逾時/取消錯誤

## 逐條對應退回原因的修正（docs/acceptance/SA-084.md 重驗段）

- #2 AC-064-02 ❌：`auth login --email user@example.com` 回 `error: unexpected argument '--email'`，exit 2，無法建立 login→status→logout 鏈。
  修正：`commands/auth/args.rs` 的 `Login` 新增 `--email <email>`、`--sso`、`--console` 旗標（第一階段以 api-key 執行，帳號寫入 `Credential.account`；`--sso`/`--console` 端點流程於 M3-M6 實作，不再拒絕旗標）。`mod.rs` 分派同步傳遞新欄位。`login` 非 TTY 從 stdin 讀 API 金鑰後即持久化，`status --json` 顯示 loggedIn:true，`logout` 後回到 loggedIn:false，login→status→logout 鏈可完成。
- #4 AC-064-04 ❌：login 未持久化憑證至 `~/.moda/auth.json`，無檔可驗證 0600（實作寫 `~/.ommd/.credentials.json`，與 REQ-064/驗收腳本路徑不符）。
  修正：`agent/src/auth/credential.rs` `CREDENTIAL_FILE_NAME` 改 `auth.json`；`agent/src/auth/store.rs` `default_store_path()` 改 `~/.moda/auth.json`（0600 檔、0700 目錄、temp file + rename atomic write）；`setup_token.rs` 文件註解對齊。登入後產生 `~/.moda/auth.json`，`stat -c %a` 為 600；憑證值不出現在 `auth status`/日誌。
- #5 AC-064-05 ❌：僅有非法引數錯誤（exit 2），未實作逾時/使用者取消錯誤。
  修正：`commands/auth/login.rs` 非 TTY stdin 讀取加預設 5 分鐘逾時（`read_stdin_with_timeout`，NFR-064-02）；取消（stdin EOF/空輸入）與逾時皆輸出含「取消/逾時」的明確錯誤並 `exit(1)`，不寫入任何憑證檔；TTY 路徑既有 5 分鐘逾時與取消訊息維持。

## 驗收條件（REQ-064 AC-064-01～05）
- AC-064-01 ✅：`ommd auth status` 未登入 → JSON 含 `"loggedIn": false`，exit 0（既有，未退化）。
- AC-064-02 ✅：`--email` 受理；非 TTY 管 stdin 寫入 API 金鑰後 login exit 0，`status --json` 顯示 loggedIn:true 與帳號／提供者，`logout` 後再次 status 顯示未登入。
- AC-064-03 ✅：`auth logout` 未登入狀態印「已是登出狀態」，exit 0，冪等。
- AC-064-04 ✅：憑證檔 `~/.moda/auth.json` 權限 0600；金鑰值不出現在 `auth status` 輸出。
- AC-064-05 ✅：`auth login` 逾時/使用者取消輸出明確錯誤（含「取消/逾時」），exit 1，不殘留半完成憑證檔。

## 本機驗證（CI 仍為最終判定）
- `cargo check --workspace --tests`：通過（僅預先存在的 dead-code 警告）。
- `cargo test --workspace --no-fail-fast`：auth 單元測試與 `tests/auth_status.rs` 整合測試（3/3：未登入 JSON、env 來源、登入寫入 0600 檔＋status 顯示＋登出冪等）全過；全工作區唯一失敗為預先存在且無關的 `sa201_non_bracketed_paste_5_lines_submitted_once` 抖動（單獨執行 PASS，未動）。
- 範圍規則：只修本任務問題；未實作 OAuth/SSO/Console 端點流程（第一階段 M0-M2 僅 api-key，REQ-064 開放問題仍待 PM/SA 釐清），不屬本退回條件，不實作。

本 PR 僅供平台 review／合併；swe tab 於開 PR 後即關，不合併、不直接執行 gh。

**已合入：** PR #306 cb40eba72c0454b516460b9cedc8dab592edd888（pr_merge.py）
