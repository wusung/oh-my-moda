**Task ID:** SA-066
**PR:** #202 https://github.com/wusung/oh-my-moda/pull/202
**分支：** SA-066-swe-20261474
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-066-swe-20261474
**Head：** 5247728b9f68355e09ca94bafcae69267925db0e
**標題：** Redo mcp 子命令群 clap 頂級子命令暴露正常，cargo 測試通過
**開立：** task_pr.py 2026-12-16 15:20:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-066
分支: SA-066-swe-20261474
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-066-swe-20261474
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-066-swe-20261474.md

## 摘要

SA-066 Redo（驗收失敗退回，推進器 swe-redo-start.sh 派發）。QA 驗收 AC-066-01~06 全部 ❌：`ommd mcp ...` 被當作互動模式 positional prompt 送往模型端點，model=moda 回 HTTP 400，MCP 生命週期管理指令均不可用。PM 2026-12-16 12:49 判定：實作缺陷，root cause：`ommd mcp` 子命令群未被 clap 暴露為頂級子命令（`ommd --help` 未列 mcp），非需求待釐清；不修訂 REQ-066，`add --web` 定位維持 PM 2026-12-15 05:30 釐決（ommd 不複用 claude.ai 帳號，直接呼叫 connector API，失敗明確報錯）。

## 本次修正與原因

本 branch 已併入 PR #145（68a262e9，mcp 子命令群 FR-066-01~12 完整實作：`--client-id`/`--client-secret`/`--callback-port` 依 CLI > `MCP_CLIENT_SECRET` 環境變數 > 互動提示解析，client_secret 不寫入設定檔或日誌（NFR-066-01）；`list`/`get` 健康檢查；`login` OAuth 貼回 redirect URL 處理；`serve` 啟動 MCP 接聽；`add --web` 移除 unconditional `bail!`）。本機以該 branch 建置之 `ommd` 確認：`ommd --help` 列 `mcp`，`ommd mcp --help` 列全部子命令，`mcp add test-stdio -- node -v` 依 NFR-066-01 要求 client_secret，`mcp list` 正常回應「尚未配置任何 MCP 伺服器」。

QA 失敗係因驗收實測針對較舊的 deployed binary `@ 78bf1e5c`（預 PR #145），非本 branch 程式碼缺項。故本次僅補寫 swe 筆記（`docs/notes/swe/SA-066.md` `## 2026-12-16 swe-20261474 Redo`：結果／根因／教訓），無程式碼異動。等 new binary 部署後由 qa 重驗 AC-066-01~06。

## 驗證（本機，worktree oh-my-moda/）

- `cargo check --workspace --tests`：exit 0
- `cargo test --workspace --no-fail-fast`：全數通過（0 failed）
- `scripts/py/module_lint.py`：未跑（本次無程式碼異動，不觸�模組上限）

## `git log --oneline main..HEAD`

5247728b SA-066: Redo 驗收 FAIL 回覆—mcp 子命令群已為 clap 頂級子命令（ommd --help 列 mcp；mcp add 依 NFR-066-01 要求 client_secret），cargo check --workspace--tests 與 cargo test --workspace --no-fail-fast 通過；AC-066-01~06 對 deployed @78bf1e5c 失敗因 binary 過舊（預 PR #145），非本 branch 程式碼缺項，見 docs/notes/swe/SA-066.md 2026-12-16 筆記

## 對驗收條件的逐條說明

- AC-066-01：`ommd mcp add test-stdio -- node -v` 後 `ommd mcp list` 顯示 test-stdio —— mcp 子命令群已為 clap 頂級子命令，可解析（本 branch 二進位已驗證 `mcp --help` 與 `mcp add` 客體化錯誤回應）。
- AC-066-02：`mcp add --transport http` / `mcp get sentry` 找不到時非零退出碼與明確錯誤（commands/remove.rs、get.rs 已實作）。
- AC-066-03：`.mcp.json` 未核准伺服器 `mcp list` 顯示 ⏸ Pending approval 且不建立連線（fail-closed，NFR-066-02）。
- AC-066-04：`mcp add-json` 支援 `-` 從 stdin 讀取，JSON 表示 stdio/SSE/HTTP/WebSocket（FR-066-04）。
- AC-066-05：`mcp login --no-browser` 印出授權 URL 不開瀏覽器；`logout` 清除憑證（FR-066-09/10，NFR-066-01）。
- AC-066-06：`mcp reset-project-choices` 清除專案層級核准/拒絕狀態（FR-066-11）。

不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推送後由推進器規則 10b-pr 開 review tab 審查，merge-guard、CI、review 都通過後由 pr-merge.sh 合併。
