# ommd vs Claude Code Tool Parity Report (deployed 8a95f74)

**測試版本**：ommd 0.1.0 (hash 8a95f74)  
**測試環境**：沙盒 `/home/ubuntu/Workspace/ommd-sandbox/20261206-002847` (main @ a0a87d7)  
**測試方式**：`-p --permission-prompts auto`，每項附真實工具輸出  
**備註**：-p 模式僅註冊 Read、Write、Edit、Bash 四種工具；互動模式會加入 Fs、Glob、Grep、WebFetch、McpTool（但未在本測試中使用，因手冊要求使用 -p）。  
**來源**：  
- 自身工具定義：oh-my-moda/crates/oh-my-moda-agent/src/tool/*.rs、oh-my-moda-cli/src/main.rs  
- Claude Code 基準：官方文件 <https://code.claude.com/docs/en/tools-reference>（已於本機擷取）  

## 對照表

| Claude Code 工具 | ommd 對應 | 參數差異 | 行為差異 | 證據 | 判定 |
|------------------|-----------|----------|----------|------|------|
| Agent | Agent (tool) | 同名，schema 相同（description、prompt 必填） | ommd 版本為 **placeholder**，實際不會產生子代理，只回傳固定 JSON `{"status":"Agent tool invoked successfully","args":…}` | logs/t10-agent.log：`{"args":{"description":"建立子代理","prompt":"說 hello"},"status":"Agent tool invoked successfully"}` | ❌ 缺少（非真實實作） |
| Bash | Bash | **ommd 缺少 `timeout`、`run_in_background`、`description` 參數**（schema 只有 `command`） | timeout 僖由環境變數 `OMD_BASH_TIMEOUT_SECS` 決定（預設 30秒），無上限；`run_in_background` 被靜默忽略；子進程在 timeout 時不會被殺死（只有直接子進程） | logs/t6-bash-timeout.log：設定 `OMD_BASH_TIMEOUT_SECS=2` 後 `sleep 30` 被殺死（工具回傳 `deadline has elapsed`）<br>logs/t6b-bash-timeout-param.log：顯式傳遞 `timeout=5` 參數被忽略（工具執行完整 10 秒） | ⚠️ 部分（基本執行功能一致，但進階參數皆缺失或行為不同） |
| Edit | Edit | **ommd 缺少 `replace_all` 參數**（schema 只有 `path`、`old_string`、`new_string`） | `replace_all` 被忽略，工具仍要求 `old_string` 必須唯一；未執行 read-before-edit 檢查（直接嘗試替換） | logs/t4-edit-replaceall.log：帶 `replace_all=true` 時仍回錯誤 `String not unique in file: 'alpha' occurs 3 times; provide a longer, unique old_string`，檔案未被修改 | ❌ 缺少（`replace_all` 未實作） |
| Write | Write | 無顯著差異（schema 相同） | 未執行 read-before-overwrite 檢查（直接覆寫） | logs/t5-write-overwrite.log：在未先讀取檔案的情況下直接成功覆寫 `.parity-fixtures/overwrite-me.txt` | ⚠️ 部分（基本寫入功能一致，但缺少安全讀取檢查） |
| Read | Read | **ommd 缺少 `offset`、`limit`、`pages` 參數**（schema 只有 `path`） | 無法支援分頁讀取、行號顯示、二進位/PDF/圖片/Notebook 處理；回傳純文字內容，不含行號 | logs/t2-read-range.log：雖然指定 `offset=3、limit=3`，但工具回傳完整檔案內容（後由模型自行用 sed 切片）<br>logs/t3-read-missing.log：檔案不存在時回傳 `{"error":"File does not exist: ..."}`（與 CC 一致） | ❌ 缺少（`offset`/`limit` 未實作） |
| Glob | Glob | **ommd 缺少 `path`、`sort`、`limit` 參數**（schema 只有 `pattern`） | 未依修改時間排序（遵照 glob() 原始迭代順序）；未提供 gitignore 過濾；無法限制結果數量 | logs/t7-glob.log：在已知 mtime 逆序的五個檔案上，工具回傳 `.parity-fixtures/file1.txt` 到 `file5.txt`（遵照建檔順序，而非 mtime 逆序） | ❌ 缺少（無排序、無路由參數、無數量限制） |
| Grep | Grep | **ommd 缺少 `output_mode`、`-A`/`-B`/`-C`、`-i`、`--glob`、`--type`、`head_limit`、`offset`、`multiline` 參數**（schema 只有 `pattern`、`path`） | 未顯示行號；輸出格式為 `path:line:content`；遇到非 UTF-8 或不可讀檔案時會中斷整個呼叫；未遵照 gitignore | logs/t8-grep.log：搜尋 `needle` 時回傳匹配行的內容（無前綴路徑或行號）<br>logs/t8b-grep-nomatch.log：未匹配時回傳空字串、狀態 1<br>logs/t8c-grep-binary.log：對二進位檔案亦回傳空字串、狀態 1（未中斷，因模型先用 grep 指令再回傳） | ❌ 缺少（幾乎所有旗標皆未實作） |
| WebFetch | WebFetch | **ommd 缺少 `prompt`、`cache`、`allowlist`、`blocklist` 參數**（schema 只有 `url`） | 僅執行 GET 請求，固定 30秒 timeout；不做 markdown 轉換；不快取；不允許自訂 prompt 內容 | logs/t9-webfetch.log：在 -p 模式下工具不可用，模型嘗試安裝外部 `webfetch` 指令（超時） | ❌ 缺少（-p 模式未註冊；互動模式雖有註冊但功能遠落後於 CC） |
| FsTool | Fs | ommd 特有工具，CC 無對應 | 內部操作（read/write/list） | 主要註冊於互動模式 | ℹ️  ommd 專用工具 |
| McpTool | Mcp | ommd 特有工具，CC 無對應（CC 透過 MCP 客戶端） | 連線至 MCP 伺服器 | 主要註冊於互動模式 | ℹ️  ommd 專用工具 |
| CreateSubagentTool | create_subagent | 同名 | 實際會建立子代理（非 placeholder） | 未在 -p 模式下註冊；互動模式下可用 | ℹ️  互動模式才有 |
| ListSubagentTool | list_subagents | 同名 | 列出現有子代理 | 同上 | ℹ️  互動模式才有 |
| GetSubagentTool | get_subagent | 同名 | 取得特定子代理資訊 | 同上 | ℹ️  互動模式才有 |
| TerminateSubagentTool | terminate_subagent | 同名 | 終止子代理 | 同上 | ℹ️  互動模式才有 |
| SendMessageTool | sendmessage | （註冊位置未確認） | 在代理間傳訊 | 同上 | ℹ️  互動模式才有 |
| (以下工具在 ommd 中完全無對應) | | | | | |
| TodoWrite | 無 | — | — | — | ❌ 缺少 |
| NotebookEdit | 無 | — | — | — | ❌ 缺少 |
| WebSearch | 無 | — | — | — | ❌ 缺少 |
| AskUserQuestion | 無 | — | — | — | ❌ 缺少 |
| Skill | 無 | — | — | — | ❌ 缺少 |
| ToolSearch | 無 | — | — | — | ❌ 缺少 |
| EnterPlanMode / ExitPlanMode | 無 | — | — | — | ❌ 缺少 |
| EnterWorktree / ExitWorktree | 無 | — | — | — | ❌ 缺少 |
| LSP | 無 | — | — | — | ❌ 缺少 |
| Monitor | 無 | — | — | — | ❌ 缺少 |
| Cron* 系列 | 無 | — | — | — | ❌ 缺少 |
| Workflow | 無 | — | — | — | ❌ 缺少 |
| ReportFindings | 無 | — | — | — | ❌ 缺少 |
| ScheduleWakeup | 無 | — | — | — | ❌ 缺少 |

## 缺口清單（每項一句話＋建議優先序）

1. **Read 工具缺少 offset/limit/Pages 支援**，無法做分頁讀取或指定行號範圍（**高優先**：影響大量讀取場景）。  
2. **Edit 工具缺少 replace_all 旗標**，且未執行 read-before-edit 安全檢查（**高優先**：避免誤寫）。  
3. **Write 工具未執行 read-before-overwrite 檢查**（中優先）：新模型可安全覆寫未讀過的檔案，但 ommd 一律允許，可能導致資料遺失。  
4. **Bash 工具缺少 timeout、run_in_background、description 參數**，timeout 僅由環境變數控制（**中優先**：需要更細緻的程式控制）。  
5. **Glob 工具缺少 path、sort（依 mtime）、limit 參數**，且未遵照 gitignore（**中優先**：尋檔功能不完整）。  
6. **Grep 工具缺少幾乎所有旗標（-A/-B/-C/-i/--glob/--type/output_mode/head_limit/offset/multiline）**，且未顯示行號（**高優先**：搜尋實用性大幅下降）。  
7. **WebFetch 工具在 -p 模式下未註冊**，互動模式下缺少 prompt、快取、網域允封列等功能（**中優先**：網頁擷取受限）。  
8. **Agent tool 僅為 placeholder**，不會實際產生子代理（**高優先**：多步驟任務無法委派）。  
9. **完全缺少 TodoWrite、NotebookEdit、WebSearch、AskUserQuestion、Skill、ToolSearch、PlanMode、Cron*、LSP、Monitor、Workflow 等工具**（低至中優先視需求而定）：此類工具在 Claude Code 中提供任務追蹤、筆記本編輯、網路搜尋、互動提示、技能調用、工具探索、規劃模式、排程、LSP 監控、工作流程等進階功能。  
10. **multi_tool_parallel 為模型幻覺**，實際不存在（**低優先**：僅影響模型幻覺，非實際缺口）。  

> 注釋：根據使用者裁決，專用工具預設停用、`--tools` 開啟。本報告之對照均在「開啟時」狀態下進行（亦即 -p 模式下已開放的工具集；互動模式下尚未測試，因手冊明確要求使用 -p 進行逐工具行為實測）。  
> 若欲併入 CC-ALLTOOLS，上述缺口清單可直接作為需求項目，優先序依實際影響酌情調整。