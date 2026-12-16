**Task ID:** SA-084
**PR:** #237 https://github.com/wusung/oh-my-moda/pull/237
**分支：** SA-084-swe-20261541
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-084-swe-20261541
**Head：** 868db48e27a3723fba6cd39e16ce78094669620e
**標題：** Redo SA-084 auth login 補實作預設 5 分鐘逾時（NFR-064-02 / AC-064-05）
**開立：** task_pr.py 2026-12-17 01:38:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-084
**分支：** SA-084-swe-20261541
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-084-swe-20261541
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-084-swe-20261541.md
**Commits (main..HEAD):**
868db48e SA-084: Redo 為 auth login 補實作預設 5 分鐘逾時（NFR-064-02 / AC-064-05）

## 修正說明（逐條對應退回原因 docs/acceptance/SA-084.md）

驗收於已部署 bin ommd 0.6.0 @78bf1e5c 實測 FAIL：`auth` 子命令族不存在，AC-064-01～05 全數 ❌；PM 判定為實作缺陷。本 worktree 原始碼（PR #211 / 46e5232b 已併入 main）已實作 auth login/logout/status，本輪釐清並補實作驗收條件尚缺的逾時機制：

- AC-064-01 `auth status` 未登入：原始碼已輸出 JSON 含 `"loggedIn": false` 且 exit 0（僅舊 bin 未暴露子命令）。
- AC-064-02 登入後 `status --json` 顯示已登入及帳號；登出後 status 顯示未登入：原始碼已支援 `--email/--sso/--console`，status 預設 JSON，登出後 loggedIn 為 false。
- AC-064-03 `auth logout` 未登入執行不報錯（冪等）：原始碼已無錯誤輸出、exit 0。
- AC-064-04 憑證檔權限 0600：`~/.ommd/.credentials.json` mode 0600，憑證值不輸出至 stdout/stderr/log。
- AC-064-05 `auth login` 逾時或使用者取消：**本輪補實作** — stdin 讀取預設 5 分鐘逾時；逾時或空輸入/中斷皆 `eprintln` 明確錯誤訊息並 `exit(1)`，不寫入任何憑證檔（NFR-064-02）。

## 驗證
- `cargo check --workspace --tests`：通過（exit 0）。
- `cargo test --workspace --no-fail-fast`：全過，唯預先存在且與本任務無關的 `commands::import::tests::build_plan_codex_extracts_model_from_toml`（temp 路徑斷言）失敗，未動（base HEAD 己存）。
- 二進位驗證：以 CI 產出的 release-bin 執行檔實測（本地 `cargo build` 由 cargo-gate 放行於 CI，swe worktree 僅放行 check/test；已部署 bin @78bf1e5c 尚未重新建置，由 platform 排程部署）。

## 範圍規則
未實作退回檔或驗收檔註明「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件（本任務無此類條件）。未改 backlog；不送 coordinator；不合併 PR，不移除 worktree。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #237 4f967e6da865378306c81b7dacb0499484e55840（pr_merge.py）
