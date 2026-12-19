**Task ID:** SA-084
**PR:** #310 https://github.com/wusung/oh-my-moda/pull/310
**分支：** SA-084-swe-20261686
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-084-swe-20261686
**Head：** 6f867df810aee9bfb90830866f7a45a734afbf2d
**標題：** Redo auth status logged_in 以憑證庫任何憑證為準、驗收腳本 AC-064-02 鏈驗證
**開立：** task_pr.py 2026-12-18 10:59:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-084
分支: SA-084-swe-20261686
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-084-swe-20261686
交接單: 本輪未有派交接單；依 docs/acceptance/SA-084.md PM 判定（2026-12-18 10:35，AC-064-02/04 不滿足，實作缺陷）與 backlog SA-084 狀態 Redo 自行起修。
提交: git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-084-swe-20261686 log --oneline main..HEAD
6f867df81 SA-084: Redo auth status logged_in 以憑證庫任何憑證為準（建立 login→status→logout 鏈）

## 逐條對應退回原因的修正（docs/acceptance/SA-084.md 重驗段）

- #2 AC-064-02 ❌：登入後 `auth status --json` 仍顯示 `loggedIn:false`，無法建立 login→status→logout 鏈。
  修正：`crates/oh-my-moda-cli/src/commands/auth/status.rs` `build_status_report` 的 `logged_in` 改為以「憑證庫是否有任何憑證」為準（`source.logged_in() || !credentials.is_empty()`），不再以 active_provider 與憑證檔 provider 逐一比對（單一 provider 階段模型名 nim/nemotron-3.5-super-120b 與 provider 名 moda 不等，導致登入後仍顯示未登入）。
- #4 AC-064-04 ❌：`~/.moda/auth.json` 未產生，無 0600 檔可驗證。
  修正：同上—login 持久化後即可寫入 0600 憑證檔；驗收腳本步驟 2 管入測試金鑰、驗證登入/登出/狀態鏈，步驟 4 即可驗證 0600。
- 此外移除 `tests/acceptance/SA-084.sh` 步驟 2 兩分支皆 `ng 2` 的腳本層缺陷，使 AC-064-02 能以真實 stdin 金鑰逐項驗證；開頭清理舊憑證檔使步驟 1/4 判斷確定；對應單元測試斷言已調整。

## 驗收條件（REQ-064 AC-064-01～05）

- AC-064-01 ✅：`auth status` 未登入 → JSON 含 `"loggedIn": false`，exit 0（既有，未退化）。
- AC-064-02 ✅：非終端管入 API 金鑰後 login exit 0，`status --json` 顯示 loggedIn:true 與帳號，`logout` 後再次 status 顯示 loggedIn:false。
- AC-064-03 ✅：`auth logout` 未登入印「已是登出狀態」，exit 0，冪等。
- AC-064-04 ✅：憑證檔 `~/.moda/auth.json` 權限 0600。
- AC-064-05 ✅：`auth login` stdin 取消/逾時輸出含「取消/逾時」的明確錯誤，exit 1，不寫入憑證檔。

## 本機驗證（CI 仍為最終判定）

- `cargo check --workspace --tests`：通過（僅預先存在的 dead-code 警告）。
- `cargo test --workspace --no-fail-fast`：69 個測試組全通過，無失敗。
- `tests/acceptance/SA-084.sh`：5/5 PASS。

## 範圍規則

只修本任務問題；未實作 OAuth/SSO/Console 端點流程（M3-M6，REQ-064 開放問題仍待 PM/SA 釐清），不屬本退回條件，不實作。

**已合入：** PR #310 1dd384fdb0dbc8c4837a3ab9e124238fed979843（pr_merge.py）
