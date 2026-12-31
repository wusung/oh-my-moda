# REQ-401：依工具輸入參數比對的權限規則 `Tool(param:value)`（SA-415）

## 功能描述

`deny`、`ask` 規則可以針對工具的某個輸入參數，例如 `Agent(model:opus)`、`Bash(run_in_background:true)`、`mcp__github__create_pull_request(repo:acme-private*)`。使用者寫了這種規則卻沒有生效，呼叫會在他以為已禁止的情況下執行。

## 現況（ommd 部署版實測，2026-12-31）

輸出：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-415/out/om-bin.txt`。`deny` 規則、`bypassPermissions`、`-p`：

| 規則與呼叫 | 結果 |
|---|---|
| `Bash(run_in_background:true)` | 照常背景執行 |
| `Bash(command:touch *)` | 照常執行，沒有警告 |
| `mcp__s__plain(repo:acme-private*)`，值大小寫不同、陣列、物件 | 三者都照常執行 |
| 同上，字串前綴相符 | 被拒 |
| `mcp__s(repo:x)` | 整個呼叫被拒（CC 略過這條規則） |

讀碼：樣式一律比對工具的主參數（`config/src/permission_rules.rs` 的 `applies`）。`Agent(...)` 的情形本次部署版未能實跑（子代理工具在該組態下回報停用）。

## Claude Code 行為（2.1.358）

來源：https://code.claude.com/docs/en/permissions （Match by input parameter、Match a parameter on an MCP tool）；實測 `sa-415/out/cc-bin.txt`。

- `Agent(model:opus)` 拒絕 `model` 為 `opus` 的呼叫〔實〕，訊息 `Permission to use Agent with model:opus has been denied.`；`model` 為 `sonnet` 或省略（含規則寫 `model:*`）不命中〔實〕。
- 冒號兩側空白忽略，值支援 `*`，沒有 `*` 時須整值相符〔文；`( model : op* )` 實測命中〕。
- `ask` 參數規則在 `bypassPermissions` 下仍要詢問，`-p` 沒有回答者時拒絕〔實〕。
- 主要內容欄位不可這樣寫：Bash／PowerShell 的 `command`、Read／Edit／Write 的 `file_path`、Grep／Glob 的 `path`、NotebookEdit 的 `notebook_path`、WebFetch 的 `url`。這種規則被忽略並在啟動時警告〔文、實〕。
- 內建工具只比對字串、數字、布林的直接欄位〔文〕。
- MCP 工具：參數名稱與值不分大小寫；陣列任一元素相符即命中；值為物件或含物件的陣列時直接命中〔文、實〕。
- MCP 的 server 整體或工具萬用字元加參數（`mcp__s(repo:x)`、`mcp__s__*(repo:x)`）與帶括號的 MCP `allow` 規則會被略過並列為無效設定〔文；`mcp__s(repo:x)` 實測略過且呼叫照常〕。
- `allow` 規則不支援參數寫法，沿用各工具自己的樣式語法〔文〕。

## 使用者故事

作為管理權限的使用者，我寫 `deny: ["Agent(model:opus)"]` 時，要確定指定 opus 的子代理一定不會啟動。

## 功能需求

- FR-401-01：`deny`、`ask` 支援 `Tool(param:value)`。`param` 是工具輸入的直接欄位；每條規則一個參數；冒號兩側空白忽略；`*` 比對任意字元序列；沒有 `*` 時整值相符；比對模型送出的原值，不做別名展開。
- FR-401-02：模型沒有送該參數時不命中。
- FR-401-03：內建工具只比對字串、數字、布林。
- FR-401-04：主要內容欄位（上列清單）的參數寫法：忽略該規則，啟動時印一行警告並指出應改用的語法。既有的主參數樣式（`Bash(rm *)`、`Read(./path)`、`Bash(git:*)` 等前綴寫法）行為不變；只有冒號前的字是該工具的輸入欄位名稱時才視為參數規則。
- FR-401-05：MCP 工具的參數名稱與值不分大小寫；陣列任一元素相符即命中；物件或含物件的陣列直接命中。
- FR-401-06：MCP server 整體或萬用字元工具加參數、帶括號的 MCP `allow`：略過並列入無效設定（啟動提示與 `ommd doctor`）。
- FR-401-07：`allow` 規則行為不變。
- FR-401-08：適用所有設定層、`--disallowedTools`、agent 定義的對應欄位與子代理的工具呼叫。CC 的工具名稱（`Agent`、`Bash`）要對到 ommd 的對應工具。

## 非功能需求

- NFR-401-01：判定不出參數值是否相符時不得放行（deny 視為命中）。

## 驗收條件

均為 `-p`、`bypassPermissions`、stub。每條的對照：拿掉該規則 → 呼叫成功。

- AC-401-01：`deny: ["Agent(model:opus)"]`，子代理呼叫帶 `model:"opus"` → 被拒、沒有子代理請求。同規則 `model:"sonnet"` 與省略 `model` → 啟動。
- AC-401-02：`deny: ["Bash(run_in_background:true)"]` → 背景呼叫被拒；同一命令前景執行成功。
- AC-401-03：`deny: ["Bash(command:touch *)"]` → `touch x` 執行、stderr 有一行指出該規則無效。`deny: ["Bash(touch *)"]` → 被拒。
- AC-401-04：`deny: ["mcp__s__plain(repo:acme-private*)"]`，`repo` 分別為 `ACME-Private-x`、`["zz","acme-private"]`、`{"a":1}` → 都被拒、server 沒有收到呼叫；`repo:"other"` → 執行。
- AC-401-05：`deny: ["mcp__s(repo:x)"]` → 呼叫執行、有無效規則訊息。
- AC-401-06：`ask: ["Agent(model:opus)"]`，`-p` → 被拒。

## 相依

REQ-152（權限模型）。

## 開放問題

無。

**PM 裁決（2026-12-31）：** 參數規則與舊語法撞名時取聯集（任一命中即生效，僅 deny／ask）；內建工具的非純量值，deny／ask 視為命中；FR-401-06 使現有 `mcp__s__*(p:v)` 類 `deny` 失效（比現行寬鬆），照 CC，啟動警告並寫入 changelog。

**PM 裁決（2026-12-31，D-362 實測後）：** 核准工具（`--permission-prompt-tool`）以 `updatedInput` 改寫參數後，不重新檢查參數規則，照 CC 2.1.358（`ommd-sandbox/sa-tmp/d362/out/cc-2.1.358.txt`：`Bash(run_in_background:true)` 改寫後照樣執行）。檔案工具既有的重驗（D-148）保留。PreToolUse hook 改寫後仍重驗參數規則（CC 未實測，實測不同再改）。取代派工單中「prompt tool 改寫後都要重驗」。

## 變更紀錄

- 2026-12-31：初版（SA-415；CC 2.1.358 與 ommd 部署版實測）。
