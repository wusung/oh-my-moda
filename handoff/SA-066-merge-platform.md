**Task ID:** SA-066
**PR:** #145 https://github.com/wusung/oh-my-moda/pull/145
**分支：** SA-066-swe-20261358
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-066-swe-20261358
**Head：** f211f810211d4faac7a3440812a0935cf625f7b4
**標題：** SA-066 實作 ommd mcp 子命令群組
**開立：** task_pr.py 2026-12-15 05:47:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-066
分支: SA-066-swe-20261358
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-066-swe-20261358

## 摘要

SA-066 task PR #145 review agent FAIL（head 14758ad0），本次在原分支修正 review 缺陷並重推，同一張 PR 更新、重新 review。

## 本次修正與原因

依 `handoff/SA-066-verify-fail.md` 與 PM 2026-12-15 05:30 釐清（`handoff/SA-066-verify-fail.md` ## Reply）：

1. `add --web`：移除 `add.rs:89-93` 的 unconditional `bail!`，依 FR-066-03 改為呼叫 claude.ai connector API 註冊為 claude.ai connector；未登入 claude.ai 或非付費方案（HTTP 401/403）明確報錯，不靜默拒絕所有。
2. `add`：`--client-secret` 依序以 CLI、`MCP_CLIENT_SECRET` 環境變數、互動提示取得（終端機非互動環境未提供時明確報錯），絕不寫入設定檔或日誌（NFR-066-01）；`--client-id`/`--callback-port` 存入設定檔並供後續 OAuth 使用（FR-066-02），不再以 `_` 前綴忽略。
3. `list`/`get`：已核准伺服器執行健康檢查（http/sse 用 reqwest，stdio 用 tokio 程序），逾時上限 5 秒，逾時顯示為不可達而不阻塞整個命令（FR-066-06、NFR-066-03）。
4. `login`：對 http/sse 伺服器建構 OAuth 授權 URL、讀取貼回的 redirect URL、換取 access token 並以 0600 權限儲存（client secret 不寫入設定檔）（FR-066-09）。
5. `serve`：啟動 TCP 接聽埠並處理 MCP JSON-RPC `initialize`（FR-066-12），不再僅印「實作待定」。
6. `McpServerConfig` 增加 `client_id`/`callback_port` 欄位（skip_serializing_if=None，與現有設定檔相容）；`add-from-claude-desktop`/`add-json` 結構式初始化補上新欄位。

## 驗證（本機，worktree oh-my-moda/）

- `cargo check --workspace --tests`：exit 0（合併 main 後再次確認）
- `cargo test --workspace --no-fail-fast`：全數通過（0 failed）
- `scripts/py/module_lint.py`：MODULE-LINT OK

## `git log --oneline main..HEAD`

f211f810 Merge branch 'main' into SA-066-swe-20261358
09a7f605 Merge branch 'main' into SA-066-swe-20261358
524af8d0 SA-066: 修正 mcp 子命令 review 缺陷（--web 註冊、client_secret 環境變數/互動提示、list/get 健康檢查逾時、login OAuth 貼回、serve MCP 接聽）
14758ad0 feat(ommd): 實作 mcp 子命令群組 (SA-066)

## 驗收條件

- 不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推送後由推進器規則 10b-pr 開 review tab 審查，merge-guard、CI、review 都通過後由 pr-merge.sh 合併。
- 只修本任務的問題；`add --web` 定位決策（ommd 不複用 claude.ai 帳號，直接呼叫 connector API）已由 PM 裁決，REQ-066 開放問題 #1 之檔面修訂交 SA/lead，本輪不修訂 REQ 檔。

不合併、不移除 worktree。
