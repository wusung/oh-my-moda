# 斜線命令與 usage.md 覆蓋檢查

行號以目前工作樹的 docs/usage.md 為準。

## (A) 缺漏

除另有註明者外，下列指令在 v0.11.0-rc.3 已存在（git grep／git show 查證），新增文字不加「v0.12.0 起」。新增文字插在錨點行之後。

### A-1 /help
- 錨點行號：771
- 原文：

````text
有些斜線指令只能在互動模式使用。以 `-p` 執行時，ommd 印出說明後以結束碼 0 結束，不執行指令，也不送出模型請求：
````
- 新增：

> 互動模式輸入 `/help` 列出主要的斜線指令；清單未涵蓋全部指令（例如 `/model`、`/resume`、`/tasks`）。

- 依據：oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs:624

### A-2 /model（moda 基本用法）
- 錨點行號：5137
- 原文：

````text
歡迎畫面的 `Model:` 顯示實際送出的模型名稱。
````
- 新增：

> 互動模式輸入 `/model` 列出端點可用模型（`*` 為目前使用者），`/model <名稱>` 切換本會話的模型，不寫入設定檔；被模型政策擋下或端點沒有的名稱維持原模型。

- 依據：oh-my-moda/crates/oh-my-moda-cli/src/interactive/model_command.rs:16-110、apply()

### A-3 /agent
- 錨點行號：1402
- 原文：

````text
Agent 工具啟動的 subagent 沒有指定模型時，沿用主對話當下的模型（含 `/model` 切換後的模型）。指定模型的方式見下方。
````
- 新增：

> 互動模式的 `/agent list`、`/agent types` 可查看子代理登記與可用類型。`/agent create`、`send`、`terminate` 只修改登記狀態，不會啟動模型，`send` 的訊息也不會送給任何子代理；委派工作請直接要求模型使用 Agent 工具。

- 依據：oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs:452；oh-my-moda/crates/oh-my-moda-agent/src/subagent.rs:248-330、371-400

### A-4 /run
- 錨點行號：2064
- 原文：

````text
以下不在沙箱內執行：hooks、`statusLine`、skill 內嵌的命令、MCP 伺服器、plugin 安裝、互動模式的 `/run`，以及 Read、Write、Edit 等工具。
````
- 新增：

> `/run <命令>` 直接以 Bash 執行並印出結束狀態、stdout 與 stderr，結果不送給模型；不經權限詢問，也不套用 `permissions` 規則（`deny` 亦然）。v0.12.0 起（尚未出版），`-p` 與遠端控制不可用。

- 依據：oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs:549（直接 tool.invoke）；oh-my-moda/crates/oh-my-moda-agent/src/tool/bash.rs:283 註解（權限閘門在 agent loop）；遠端拒絕與 -p 不可用為 v0.12.0 起（usage.md 179、771-779 行）

### A-5 /skill
- 錨點行號：5337
- 原文：

````text
模型會在系統提示中看到可用技能的名稱與描述，工作內容符合時自行以 `Skill` 工具載入，不必由你輸入 `/名稱`。互動模式、`-p` 與 subagent 都適用。
````
- 新增：

> 互動模式另有 `/skill` 子指令：`available`（列出已安裝技能）、`load <名稱>`、`list`（已載入）、`remove <名稱>`、`help`。`/skill <名稱> [參數]` 只在畫面印出腳本輸出或技能內文，不送給模型；要讓模型執行技能，請用 `/<名稱>`。

- 依據：oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs:256；oh-my-moda/crates/oh-my-moda-agent/src/slash_commands/top_level_skill.rs:34-39（內建名稱不展開）

### A-6 /skill-doctor
- 錨點行號：5337
- 原文：

````text
模型會在系統提示中看到可用技能的名稱與描述，工作內容符合時自行以 `Skill` 工具載入，不必由你輸入 `/名稱`。互動模式、`-p` 與 subagent 都適用。
````
- 新增：

> `/skill-doctor` 列出本會話已載入技能的描述、目錄與腳本路徑；沒有已載入的技能時顯示 `No skills loaded.`（`skills.auto_load` 或 `/skill load` 才會載入）。（與 A-5 同錨點，接在 A-5 之後）

- 依據：oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs:574

### A-7 /permissions add|remove
- 錨點行號：5191
- 原文：

````text
互動模式的 `/permissions` 開頭兩行會列出允許與拒絕清單，並逐層顯示所有 settings 層。
````
- 新增：

> `/permissions add|remove <allow|deny> <規則>` 新增或移除規則（不支援 `ask`）；無效規則不寫入，下次啟動生效。寫入 `OMMD_SETTINGS_FILE`，否則為目前目錄既有的 `ommd.json`、`.claude/settings.json` 或對應 YAML，都沒有時寫 `~/.ommd/settings.json`。

- 依據：oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs:383；oh-my-moda/crates/oh-my-moda-config/src/permission_rules.rs:403-428

### A-8 /teleport
- 錨點行號：1724
- 原文：

````text
- `/resume` 與 `/teleport` 使用同一條切換路徑，切換後上述項目都改用目標會話。
````
- 新增：

> `/teleport <會話 id 或名稱>` 切換到既有會話；不帶參數時返回切換前的會話，尚未傳送時顯示用法。

- 依據：oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs:436-506

### A-9 -p 不可用清單漏列 /model（原句修改）
- 錨點行號：779
- 原文：

````text
- 以下內建指令在 `-p` 不可用：`/agent`、`/config`、`/copy`、`/exit`、`/help`、`/keybindings`、`/login`、`/logout`、`/permission-mode`、`/permissions`、`/plan`、`/quit`、`/resume`、`/run`、`/skill`、`/skill-doctor`、`/statusline`、`/tasks`、`/teleport`、`/usage-credits`。有同名的自訂命令時仍以內建為準。
````
- 新增：

> 在第 779 行清單補上 `/model`（插在 `/logout` 與 `/permission-mode` 之間）：「…`/logout`、`/model`、`/permission-mode`…」。所屬段落已是 v0.12.0 內容。

- 依據：oh-my-moda/crates/oh-my-moda-agent/src/slash_commands/registry.rs（`cmd("/model", Unavailable)`）

### A-10 /statusline
- 錨點行號：3103
- 原文：

````text
- 刪除設定：`ommd statusline delete`，或在互動模式輸入 `/statusline delete`。
````
- 新增：

> `/statusline` 不帶參數時顯示目前的 `statusLine` 設定；`/statusline <文字>` 產生只印出該段文字的 `statusline.sh`（不會依描述生成腳本），並覆寫 `statusLine`。`delete`、`clear`、`remove` 三者皆可移除。

- 依據：oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs:64；oh-my-moda/crates/oh-my-moda-config/src/settings/statusline.rs:75-121

## (B) 說明有、程式沒有

### B-1 `/forward-subagent` 不存在
- 原文：

````text
9: ### 前向子代理指令
11: ommd 支援透過 `/forward-subagent` 指令將工具呼叫轉發給子代理，以實現更細粒度的子代理協作。
13: - `/forward-subagent <agent_id> <message>`：將 `<message>` 作為工具呼叫傳送給指定的子代理 `<agent_id>`（必須是有效的 UUID）。
14:   - 子代理必須已經啟動並註冊至主代理的子代理管理器。
15:   - 轉發的訊息會被子代理視為一般工具呼叫，子代理會執行並將結果返回至主代理。
16:   - 若子代理不存在或無法聯繫，主代理會回傳錯誤訊息。
20: ommd /forward-subagent 123e4567-e89b-12d3-a456-426614174000 "read /path/to/file"
````
- 證據：oh-my-moda/crates/oh-my-moda-agent/src/slash_commands/registry.rs 無此名稱（互動模式回 Unknown command，除非有同名技能）；實際是 CLI 子命令 `ommd forward-subagent --subagent-type <類型> --prompt <文字>`（oh-my-moda/crates/oh-my-moda-cli/src/args.rs:370-378、commands/forward_subagent.rs），參數為代理類型而非 UUID。
- 建議：第 9-21 行改寫為 CLI 子命令：「`ommd forward-subagent --subagent-type <類型> --prompt <文字>` 把一段提示交給指定類型的子代理執行，輸出 JSON 結果。」刪除斜線指令與 UUID 敘述。

### B-2 /usage 無 API／牆鐘時長與行數增刪
- 原文：

````text
3190: - Session 區塊：預估花費（USD）、API/牆鐘時長、行數增刪、分模型用量（含 cache 讀寫）。
````
- 證據：oh-my-moda/crates/oh-my-moda-cli/src/commands/usage.rs:170-174 固定輸出「本機未記錄」。
- 建議：改為「Session 區塊：預估花費（USD）、輸入／輸出與 cache 讀寫 tokens、分模型用量。API／牆鐘時長與行數增刪顯示「本機未記錄」。」

### B-3 Prompt cache 行沒有命中率等欄位
- 原文：

````text
3191: - Prompt cache 行：請求數、cache 命中率、misses 次數與最近 miss 時間、預期 rebuild 次數、warm/cold 狀態（含 TTL）。
````
- 證據：oh-my-moda/crates/oh-my-moda-cli/src/commands/usage.rs:197、213 固定輸出 `no prompt caching reported by the API`。
- 建議：改為「Prompt cache 行目前固定顯示 `no prompt caching reported by the API`；cache 讀寫 tokens 見 Session 區塊。」

### B-4 /mcp 沒有管理面與健康狀態
- 原文：

````text
3263: `/mcp` 在互動會話中開啟 MCP 伺服器管理面，輸出導向 `ommd mcp get <name>` 與 `ommd mcp list`，可檢視已核准遠端 HTTP MCP 伺服器的健康狀態與 JSON-RPC 錯誤訊息（Server message 列），不重新連線、不重試，也不改變 `.mcp.json` 核准狀態。`/mcp` 已在 slash_commands.rs 註冊並列入 get_help，對應 REQ-066 / REQ-122。
````
- 證據：oh-my-moda/crates/oh-my-moda-agent/src/slash_commands/mcp.rs:7-17 只印固定兩行指引與缺少環境變數的警告。
- 建議：改為「`/mcp` 印出查看方式（`ommd mcp list`、`ommd mcp get <名稱>`），並列出本會話缺少環境變數的伺服器警告；不顯示連線狀態，也沒有選單。`/mcp` 已列入 `/help`。」

### B-5 /copy N 是倒數第 N 則
- 原文：

````text
4143: - `/copy <N>`：複製第 N 則可用助手回應（N 為正整數）。N＝0 或非整數會拒絕；N 超出可用範圍時回報錯誤且剪貼簿未變更。
4152: /copy 2          # 複製第 2 則助手回應
````
- 證據：oh-my-moda/crates/oh-my-moda-agent/src/copy_command.rs（select_response：`responses[len - n]`）。
- 建議：4143 改「`/copy <N>`：複製倒數第 N 則助手回應（1 為最後一則）…」；4152 註解改「# 複製倒數第 2 則助手回應」。

### B-6 /usage 沒有容量警示
- 原文：

````text
3193: - 容量警示：使用率超過可設定閾值（建議 80%）時明確警告；超過 100% 時顯示超出量與釋放空間的指令建議（如 `/autocompact` 或 `/clear`）。
````
- 證據：oh-my-moda/crates/oh-my-moda-cli/src/commands/usage.rs（report、build_usage_section）與 usage/{plan,breakdown}.rs 無任何使用率警示。
- 建議：刪除第 3193 行（容量警示見 `/context` 一節）。

### B-7 `/insights` 斜線指令未提供
- 原文：

````text
4620: `/insights` 產生會話使用模式報告，依賴 REQ-010 session-resume（會話歷史）、REQ-011 config-layers、REQ-081 usage、REQ-002 permission-mode；本機分析、≤200 會話、自包含 HTML 報告。
````
- 證據：oh-my-moda/crates/oh-my-moda-agent/src/slash_commands/registry/unsupported.rs:SKILLS 含 `/insights`。
- 建議：行首改為「`ommd insights` 產生會話使用模式報告…」。

## (C) help 文字與行為不符（僅列有把握者）

- C-1 `oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs:643`：「顯示 MCP 伺服器狀態摘要」；實際不顯示任何伺服器狀態，只印查看指令與缺變數警告（oh-my-moda/crates/oh-my-moda-agent/src/slash_commands/mcp.rs:7-17）。
- C-2 `/agent help`（oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs:528）：「Create a new subagent」「Send a message to a subagent」；實際只寫入登記表與佇列，佇列被標記為已處理但不執行模型（oh-my-moda/crates/oh-my-moda-agent/src/subagent.rs:371-400）。
- C-3 `/help`（oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs:624）：標題「Available slash commands」，缺 `/model`、`/output-style`、`/recap`、`/resume`、`/teleport`、`/tasks`、`/usage-credits`。
- C-4 `/skill-doctor`（oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs:590）：每個技能固定輸出 `Tools: <none>`，與技能實際宣告無關。

## 未決行

- 1503：OK — oh-my-moda/crates 全部 .rs 無 `strictPluginOnlyCustomization`／`strict_plugin_only` 實作（rg 無命中）；需求檔 REQ-165 存在。
- 1664：OK — 清單依手冊整理：oh-my-moda/crates/oh-my-moda-config/src/permission/readonly/commands/macos.rs:1-3；實際程式測試只在 Linux（permission/readonly/tests/real_programs.rs:3）。repo 外是否有人工實機核對無法由程式判定。
- 2171：OK — 非 Unix 走同一 Ask 介面、raw mode 與丟棄輸入（oh-my-moda/crates/oh-my-moda-ui/src/secret_prompt.rs:17-18、secret_prompt/windows.rs）；CI 的 Windows job 只做編譯檢查（.github/workflows/ci.yml:626-631）。
- 3247：OK（第 3248-3250 行亦 OK） — 時長：commands/usage.rs:170-174；Prompt cache 無細項：usage.rs:197；方案用量端點：usage/plan.rs:58-60、185；單一模型鍵精確比對：oh-my-moda-config/src/model_pricing.rs:63-65。3248 與 3190-3191 互相矛盾，應改 3190-3191（B-2、B-3）。「moda／LiteLLM 沒有 plan usage 端點」屬外部服務事實，程式無法判定。
- 4890：OK — 新增成功訊息為「下次啟動生效」（oh-my-moda-agent/src/slash_commands.rs handle_permissions 的 AddOutcome::Added）。「不停止既有訂閱」由規則不重載推得，未實測。
- 5368：OK — oh-my-moda-agent/src/skill_catalog/sources.rs:101-104 只在 scan_plugin 代入兩變數；資料目錄只組路徑不建立（plugin.rs:40-42；loading.rs 無 create_dir）。
- 5674：OK — oh-my-moda-config/src/permission/bash_files.rs:4-6、186-192 略過含未知內容或萬用字元的字詞。
- 5678：OK — cd 到未知目錄的相對路徑略過（permission/bash_files.rs:5、protected/walk.rs:414-418）；可能目錄超過 32 個即視為未知（walk.rs:48、60-62）。
- 6522：OK — model_access/custom.rs:44-49（api 缺省依主機）、oh-my-moda-model/src/chat_completions/responses/request.rs:45（store: false）。「OpenAI 端點尚未實測」為測試狀態，程式無法判定。

## SKIP
`/status`（SA-116）相關段落未檢查。
