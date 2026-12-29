**Task ID:** SA-359
**PR:** #947 https://github.com/wusung/oh-my-moda/pull/947
**分支：** SA-359-swe-20262576
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-359-swe-20262576
**Head：** c1161e31a27aaf9dd8df5b3ab31cf2e4dbe5bd25
**標題：** SA-359: 會話支援 HTTP MCP 伺服器（批次 1a）
**開立：** task_pr.py 2026-12-29 06:43:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 範圍（SA-359 批次 1a，未完成）

本 PR 只做 REQ-319 第一批（FR-319-01～08、10～12、14）。**SA-359 尚未完成**：1b（FR-319-09 閒置逾時、`timeout`、`notifications/cancelled`、FR-319-13 健康檢查）與批次 2～4 另開單。

- `oh-my-moda-mcp`：`transport.rs` 分派 stdio／HTTP；`http.rs` 與 `http/{response,sse,headers,session,error}.rs`。
- `oh-my-moda-model`：`mcp_client_builder()`，只跟隨同來源 307、308，`referer` 關閉。
- `type: "sse"` 維持明確的「尚未支援」訊息。
- `usage.md`（根目錄）與 `docs/notes/swe/SA-359.md`（1b 清單與未涵蓋項目）。

## 驗收對應（已由測試證明）

| AC | 測試 |
|---|---|
| 319-01 | mcp `sa359_mcp_http`：JSON、SSE、順序、標頭；CLI `ac01_tool_result_reaches_the_model` |
| 319-02 | mcp：兩行 `data`、通知回 200、`text/html` 失敗 |
| 319-03 | CLI `ac03_pages_resources_deny_and_instructions`（分頁、ReadMcpResource、deny、instructions） |
| 319-04 | mcp：`sampling/createMessage` → -32601；`ping` 回覆不阻塞工具呼叫 |
| 319-05 | mcp：404 重新初始化一次；兩個併發 404 只初始化一次 |
| 319-06 | CLI `ac06_…`（`${VAR}`、`${UNSET}`、`<${MODA_API_KEY}>`→`<>`）；mcp：保留標頭、含換行的值 |
| 319-07 | mcp：302、308、307 跨來源不送達 B（B 的請求數為 0，原始請求各 1 次）；同來源 307 跟隨、無 Referer |
| 319-08 | CLI `ac08_refused_servers_are_never_connected`（TCP accept 計數 0）；`ac08_control_…`（同一份專案檔經使用者層 `home/.ommd/settings.json` 核准後連線） |
| 319-10 | mcp：收到 `tools/call` 後斷線只送一次且含「結果不明」；429 不加、503 加 |
| 319-11 | mcp：30 MB 回應 → 工具錯誤，下一次成功（記憶體增量未量測） |
| 319-12 | CLI `ac12_…`（stdout、stderr、模型請求、debug log 不含 token、無 ESC；工具呼叫確實送出） |
| 319-14 | CLI `ac14_…`（`HTTP_PROXY` 經過 proxy；`NO_PROXY` 直接連線）；mcp：`ftp://`、帳密遮蔽 |

## 未涵蓋（不得視為全部通過）

- **AC-319-08 允許清單情況**：`allowedMcpServers` 在 `crates/` 沒有實作，對應 SA-316（REQ-295）。SA-316 補 HTTP 的連線數 0 測試。
- **AC-319-08 互動模式未核准情況**：未測。
- **AC-319-11 記憶體上限**：只驗證行為（工具錯誤、下一次成功），未量測記憶體增量。
- **AC-319-02／03 的 `instructions` 與分頁**：以 `-p` 驗證；互動模式未測。

## 已知行為與測試變更

- 批次 1a 起 `http` 型伺服器在會話列出工具時會連線，因此 d207 的「不得連線到 url」斷言改為「遠端流量只允許 `/web`，且 n1、n3 至少一筆 `/web`；n4 核准前不得連線」。
- 既有測試 `stdio_client_test`、`mcp_session_test`、d207 的舊訊息斷言已改為新行為；fixture 的 `mcp.example.invalid` 改為 `127.0.0.1:9`（不連外部網路）。
- 一次 `ommd -p` 對 HTTP 伺服器送出 `tools/list` 兩次（測試觀察；未查證是否為既有行為）。
- 使用者層核准檔為 `home/.ommd/settings.json`（既有測試使用的路徑）。lead 提到的 `~/.claude/settings.json` 不是 ommd 讀取的路徑。
- 本 PR 不含 `handoff/`。

## 驗證

- `module_lint`：`MODULE-LINT OK 1177`。
- `quick_test check`：mcp、model、agent、cli 四個 crate PASS（`--tests`）。
- GitHub 七組 PASS（HEAD `c1161e31a`，已併 main）：`oh-my-moda-mcp mcp`、`oh-my-moda-model --lib redirect`、`oh-my-moda-cli sa359_`、`oh-my-moda-cli d207_`、`oh-my-moda-cli sa351_`、`oh-my-moda-cli d151_`、`oh-my-moda-agent mcp`。另加 `oh-my-moda-mcp --lib http`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #947 2d38d712ccb486a39365abdea979f0acf6f2dd6e（pr_merge.py）
