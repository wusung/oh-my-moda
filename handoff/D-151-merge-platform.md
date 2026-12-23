**Task ID:** D-151
**PR:** #707 https://github.com/wusung/oh-my-moda/pull/707
**分支：** D-151-swe-20262317
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-151-swe-20262317
**Head：** d9d090ef676f3f9595661d2ede9fea795b67c9ec
**標題：** D-151: MCP 設定展開 ${VAR} 與預設值
**開立：** task_pr.py 2026-12-23 14:40:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-151（REQ-299，FR-299-01～12）
**分支：** D-151-swe-20262317
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-151-swe-20262317
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-151-swe-20262317.md

MCP 設定現在會展開 `${VAR}` 與 `${VAR:-default}`，使用者不必再把金鑰明文寫進設定檔。

## 行為變更（供 changelog 使用）

- MCP 設定中的 `${VAR}`、`${VAR:-default}` 開始展開。原本要傳遞 `${…}` 字面文字、且該變數已設定的使用者會受影響；沒有跳脫寫法。
- 遠端伺服器的 `url`、`headers` 引用憑證類變數（例：`ANTHROPIC_API_KEY`）時一律得到空值。要交給遠端伺服器的憑證請改用自訂名稱的變數。
- `deniedMcpServers` 比對時，未設定的變數保留原文，不再當成空字串；變數設為空字串時不再改用預設值。
- 子程序不再繼承 `MCP_CLIENT_SECRET`。
- 健康檢查會送出 `headers`；有 `headers` 時只跟隨同一來源的重新導向。
- `--mcp-config` 會讀取 `headers`（以前忽略）；值不是字串時整個檔案報錯。
- 核准畫面顯示設定原文與引用的變數名稱；有多個待核准的伺服器時，先全部顯示再詢問。

## 改了哪些檔與原因

- `oh-my-moda-config`：新增 `mcp_expand.rs` 與子模組（語法、變數來源、憑證名稱清單、遮蔽）。`policy_env.rs` 改用同一個解析器；`MCP_CLIENT_SECRET` 加入 `SENSITIVE_ENV_VARS`。
- `oh-my-moda-mcp`：以展開值啟動伺服器；錯誤訊息把代入的值（8 字元以上）換回 `${VAR}`；debug log 只寫變數名稱。
- `oh-my-moda-cli`：`mcp list`／`get`／`login`、健康檢查、會話載入與核准畫面。顯示與寫檔只用原文。
- `oh-my-moda-agent`：`/mcp` 列出缺少的變數；核准文字的續行縮排。
- `docs/usage.md`、`docs/notes/swe/D-151.md`（含 D-145 的接法）。

## 驗收條件

- E1：AC-299-01～16 都有對應測試，對照表在交接單 Reply。AC-299-04 的設定檔 `env` 部分留給 D-145，本 PR 未驗。
- E2：`e2_all_pending_servers_are_shown_before_the_first_question`
- E3：`e3_server_output_in_errors_is_redacted`
- E4：REQ-115、REQ-295、D-094、D-116、D-137 既有測試全部通過；因行為改變而修改的斷言有兩處，理由在交接單 Reply。

## 測試（`d9d090ef6`）

- `cargo check --workspace --tests`：exit 0
- `cargo test --workspace --no-fail-fast`：3155 通過、0 失敗、5 略過
- `MODULE-LINT OK 763`
- 重驗期間 main 又前進 27 個 commit；已試算可自動合併、無衝突，但合併後的組合沒有在本機重測，以 CI 為準。

## 已知限制

伺服器同時寫 `command` 與 `url` 時，`serverCommand` 禁止規則不會命中，但會話會啟動 `command`。這是既有問題，由讀程式碼得知、未實測，本 PR 未改，建議另立缺陷。

## Commits（`git log --oneline main..HEAD`）

```
d9d090ef6 Merge branch 'main' into D-151-swe-20262317
ca5641f96 D-151: MCP 設定展開 ${VAR} 與預設值（REQ-299）
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #707 9a7ccff7f0a2ae2157e7265c6e59aa6a6cd8d4ec（pr_merge.py）
