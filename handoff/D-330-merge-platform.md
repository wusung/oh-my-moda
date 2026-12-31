**Task ID:** D-330
**PR:** #1043 https://github.com/wusung/oh-my-moda/pull/1043
**分支：** D-330-swe-20262698
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-330-swe-20262698
**Head：** af409e9f5b3e91e8c5559b120cdbec1c125a9b01
**標題：** 自訂供應商接上 Chat Completions 用戶端
**開立：** task_pr.py 2026-12-30 19:35:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-330
分支: D-330-swe-20262698
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-330-swe-20262698
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-330-swe-20262698.md

## 範圍

接續 #1031（只做設定解析）。這個 PR 之後，選用 `<供應商>/<模型>` 時，請求會以 Chat Completions 格式直接送到該供應商，不經過 moda。

不在範圍內，留給 SA-365 段三：以 `/model` 或 `fallbackModel` 換供應商（FR-323-16、23）、模型名稱檢查與清單（FR-323-10、11）、effort（FR-323-25）、計價（FR-323-24）、`availableModels`（FR-323-26、27）、恢復會話（FR-323-28）。FR-323-29、30 由 SA-320 實作，因為專案設定的 `env` 目前整段不生效。

## 改動

- **路由**：`--model`、`OMMD_MODEL`、設定檔的 `model`、子代理、分類器、goal 評估與 `agent-prompt` 都由 `agent/src/model_access/` 決定送往哪個供應商。`/model` 換到自訂供應商時說明尚未支援並維持原模型；`fallbackModel` 中的自訂供應商會略過。
- **金鑰**（`config/src/settings/provider/key.rs`）：依序為該供應商的 `apiKey`、憑證庫中同 id 的憑證、`env` 列出的變數。寫了 `env` 但都沒有值時報錯且不送請求，本機位址除外。moda 與自訂供應商的金鑰不互相使用。
- **專案設定的限制**：專案的設定檔、專案或外掛提供的子代理，不能把模型換到另一個供應商；會忽略並警告（FR-323-09）。
- **子程序**：供應商 `env` 列出的變數不交給 Bash、hooks、stdio MCP 伺服器等子程序，HTTP hook 標頭與遠端 MCP 展開也不送出（FR-323-18）。`env` 不接受 `PATH`、`HOME`、`LD_*` 等名稱。
- **無效的工具參數**：模型送出的參數不是有效 JSON 時，不執行 hook、不詢問、不執行工具，直接把錯誤回給模型（FR-323-20）。moda 模型也適用。
- **文件**：`docs/usage.md` 新增「自訂模型供應商」一節。範例由整合測試從文件讀出來執行，只以本機假伺服器驗證，沒有連線到實際服務。

## 測試（GitHub Actions）

以下都在 `33416f53c` 執行，0 失敗。之後的 commit 只改 `docs/notes/swe/D-330.md`。

| 測試 | 通過 | run |
|---|---|---|
| `oh-my-moda-config --lib` | 1247（另略過 2） | 52729786150 |
| `oh-my-moda-agent --lib` | 1403 | 52730143947 |
| `oh-my-moda-model --lib` | 140 | 52731146170 |
| `oh-my-moda-cli d330_` | 25 | 52730613292 |
| `oh-my-moda-cli sa035_` | 55 | 52731539574 |
| `oh-my-moda-cli d242_` | 36（另略過 1） | 52731937089 |
| `oh-my-moda-cli fallback` | 13 | 52732375232 |
| `oh-my-moda-cli agent_prompt` | 22 | 52732863358 |

`d196_`（49）與 `json_schema`（11）在較早的 `f7d5279ce` 通過（run 52726956136、52727231285），第 5 個 commit 之後沒有單獨重跑。`oh-my-moda-cli` 整套測試由本 PR 的完整 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1043 d25058a66c307a1e6722b6f12fdc88a3f2fb6635（pr_merge.py）
