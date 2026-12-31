# REQ-307：核准提示顯示實際要核准的內容

**狀態：** 已採用（PM，2026-12-23，93b73a206），OQ-1、OQ-2 已核准；FR-307-15 為同日依 PM 要求補充。**任務：** D-184（High）。
**相關：** D-180（`prompt_text` 顯示安全）、REQ-043（誰回答提示）、REQ-153（權限模型）、REQ-180（分類器）、REQ-200（工具標頭）。

# 功能描述
使用者按 `y` 前，必須在提示中看到這次呼叫真正會做的事：完整網址、MCP 工具的全部參數、要寫入的內容或差異。看不到的部分要明說，不能讓使用者在不知情下核准。

# 現況（ommd）
實測 v0.10.0-rc.6（隔離 HOME、本機 stub、tmux 120x40，manual 模式）。MCP 與長網址兩列為 PM 實測，v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.6 三版相同。

| 工具 | 提示文字 | 看不到的內容 |
|---|---|---|
| `edit` | `Edit file: e.txt` | 新舊內容都看不到 |
| `write` | `Write to file: n.txt` | 要寫入的內容、是否覆寫 |
| `mcp__*` | 只有工具名稱 | 全部參數，短參數也一樣 |
| `webfetch` | `Execute tool: webfetch` | `prompt`；網址只在標頭，過長時結尾被截斷 |
| `notebook_edit` | `Execute tool: notebook_edit` | 儲存格與新內容 |
| `websearch` | `Execute tool: websearch` | 查詢只在標頭 |
| `bash` | `Execute bash command: <完整指令>` | 無 |

原因（讀碼）：`classifier.rs` 的 `tool_description` 只處理 `bash`、`write`、`edit`，後兩者只取路徑。同一段文字也用在回給模型的拒絕訊息與非互動時的 stderr。

# Claude Code 行為
**實測：** CC 2.1.356，2026-12-23，互動模式、`default`、隔離 HOME、假金鑰、本機 stub，120 欄。

| # | 工具 | 提示顯示的內容 |
|---|---|---|
| A1 | WebFetch | `Claude wants to fetch content from <主機>`、`url:` 完整網址（約 1,900 字元仍完整，自動換行）、`prompt:` |
| A2 | MCP | `<server> — <工具標題> Tool: (MCP)`、每個參數一行 `鍵: 值`，多行字串逐行縮排，物件以 `{ k: [1, 2] }` 顯示；最後是工具說明 |
| A3 | Write 新檔 | `Create file`、路徑（工作目錄外顯示 `../out/n.txt`）、含行號的全部內容 |
| A4 | Write 既有檔 | `Overwrite file`、路徑、差異 |
| A5 | Edit | `Edit file`、路徑、差異，前後各 3 行，含行號 |
| A6 | Bash | 說明與完整指令 |

**過長時：**

| # | 情境 | 結果 |
|---|---|---|
| L1 | Write 200 行與 5,000 行、Edit 新增 200 行、MCP 80 個參數、MCP 3,000 行字串、Bash 120 行 | 全部保留，畫面底部顯示 `↑ N more lines`，可用 PageUp 往上看 |
| L2 | Write、Edit 單行超過 2,000 字元 | 該行截斷並標 `… [+N chars]`，底部顯示 `One-time Yes only: not all shown`（Edit 為 `places not shown`） |
| L3 | L2 時選「Yes, and switch to accept edits」或按 shift+tab | 沒有作用，只能選單次 Yes |
| L4 | Write 單行 9,000 字元 | 不顯示內容，改顯示 `Proposed content cannot be shown in full — cannot be reviewed, so approval is one-time only (deny unless expected).`，只剩 Yes／No |
| L5 | MCP 單一值 3,004 字元 | 完整顯示 |
| L6 | MCP 單一值 30,004 字元 | `(value of 30,004 characters cannot be shown in full — deny unless expected)`，其他參數照常顯示，只剩 Yes／No |
| L7 | Bash 約 30,000 字元 | `(value cannot be shown in full — approval withheld; one-time options only)`，只剩 Yes／No |
| L8 | WebFetch `prompt` 30,000 字元 | 顯示前 2,000 字元加 `…`，沒有說明省略多少，仍可選「don't ask again」 |

**控制字元：** ESC 等以替代字元顯示，U+202E 顯示為 `<U+202E>`；Write 內容中的 CR 顯示為 `[line break]`。沒有原樣送到終端。

**金鑰類內容：** 不遮蔽。實測以假值放入 MCP 參數（`headers.Authorization`、`X-Api-Key`、`api_key`、`token`、`password`、AWS 金鑰格式）、WebFetch 網址（帳密與查詢字串）及 `prompt`、Write 內容、Edit 差異、Bash 指令，提示都原樣顯示。

未測：L4、L6、L7 的確切門檻；子代理的提示。

# 功能需求
**顯示內容**
- **FR-307-01**：需要使用者在終端核准的工具呼叫，提示依下表顯示內容。第一行維持 `Permission required for: <摘要>: <原因>`，內容接在下方並縮排，最後才是 `Allow this action? [y/n]: `。

| 工具 | 摘要 | 內容 |
|---|---|---|
| `bash` | 不變 | 不變（摘要已含完整指令）；過長時加 FR-307-09、15 的提示行 |
| `webfetch` | `Fetch from <主機>` | `url:` 完整網址、`prompt:` 完整文字 |
| `write`，檔案不存在 | `Create file: <路徑>` | 含行號的全部內容 |
| `write`，檔案已存在 | `Overwrite file: <路徑>` | 舊內容與新內容的差異 |
| `edit` | `Edit file: <路徑>` | 差異，前後各 3 行，含行號 |
| `mcp__*` | `MCP tool: <完整工具名稱>` | 全部參數，之後是 `About:` 與 server 提供的工具說明 |
| 其他（含 `notebook_edit`、`websearch` 與日後新增的工具） | `Execute tool: <名稱>` | 全部參數 |

- **FR-307-02**：`<主機>` 由網址解析取得，不含帳號密碼。`https://trusted.example@evil.example/` 的主機是 `evil.example`。解析失敗時摘要寫 `Fetch from (invalid URL)`，仍顯示原始網址。
- **FR-307-03**：參數一個一行，寫成 `鍵: 值`。字串保留換行，續行縮排；其他型別以 JSON 顯示。沒有參數時顯示 `(no parameters)`。不認得的參數也要顯示，不得略過。
- **FR-307-04**：無法產生差異時不得只顯示路徑：
  - `edit` 的檔案讀不到，或 `old_string` 找不到、不唯一：分別顯示 `old_string` 與 `new_string` 全文。
  - `write` 覆寫的檔案不是 UTF-8 或讀不到：註明 `existing file cannot be shown`，並顯示新內容全文。
- **FR-307-05**：顯示的是實際執行的參數。核准前若有任何步驟改寫參數，顯示改寫後的值；核准後不得再由 ommd 自行改動已顯示的參數。使用者設定的 hook 與 `--permission-prompt-tool` 的 `updatedInput` 不在此限。

**過長時**
- **FR-307-06**：網址、路徑、工具名稱、參數的鍵與 Bash 指令一律完整顯示，不得省略。
- **FR-307-07**（ommd 自訂）：其他單一值、寫入內容或差異，折行後超過 1,000 行時，顯示前 500 行與後 500 行，中間以一行 `… N lines (M characters) not shown …` 代替。
  - 行數以 `prompt_text` 折行後的顯示行計；N 是省略的顯示行數，M 是省略的原文字元數。
  - 每個值分開計算，一個值過長不影響其他參數。
  - 省略行的縮排少於內容，並由程式產生；內容中的相同文字不會出現在該欄位置。
  - 未超過時一律完整顯示，不採用 CC 的單行 2,000 字元上限。
- **FR-307-08**：有省略時，問題的前一行顯示 `Not all content is shown — deny unless expected.`。這次核准只對該次呼叫有效；日後若新增「不再詢問」選項，有省略時不得提供（對標 L3、L6）。
- **FR-307-09**（ommd 自訂）：提示總行數超過終端高度時，問題的前一行（有 FR-307-08 的警告時在其上方）顯示 `↑ N lines above — scroll up to review <摘要>`。對標 CC 的 `↑ N more lines`；ommd 使用終端本身的捲動紀錄。`bash` 的 `<摘要>` 只寫 `Execute bash command`，不重印指令。
- **FR-307-15**（ommd 自訂）：整個提示超過 1,500 行時，即使沒有省略任何內容，也要在問題前顯示 `The start of this prompt may have scrolled out of reach — deny if you cannot see it.`。
  - 所有工具適用，包括 `bash` 長指令。
  - 行數是 `prompt_text` 折行後的顯示行，從 `Permission required for:` 那一行算到內容最後一行，不含問題與 FR-307-08、09、15 的提示行。剛好 1,500 行不警告。
  - **PM 裁決（2027-01-01，依 REQ-316 新版面）：** 起點改為標題列，終點是問題前最後一列，**原因列計入**；不含問題上方的分隔空白列、問題、選項、按鍵提示與 FR-307-08、09、15 的提示行。AC-307-21 依此重算。
  - **PM 裁決（2027-01-01，FR-307-02／AC-307-01、02）：** REQ-316 新版面的 `webfetch` 詢問仍須在內容區顯示 `Fetch from <主機>`（解析後的主機）。安全理由：使用者要能辨認帶帳號欄位網址的真正目的地，且第 2 選項不一定出現。預設放標題下一列；sa 核對 CC，CC 有對應寫法時照 CC 的位置與文字。**已核對（f3cf34da3）：照 CC 放標題下一列，文字改為 `the model wants to fetch content from <主機>`（FR-316-08 的用詞），取代 `Fetch from`；主機不含帳號與埠；解析失敗寫 `(invalid URL)`。AC-307-01、02 依此改，另採 AC-307-D400。**
  - **PM 裁決（2027-01-01，D-400）：** 提示總列數超過畫面高度時，在底部原因列前再印一次主機行（ommd 自訂；安全理由：長網址會把第一處捲出畫面）；未超過時只印一次。
  - 理由：FR-307-07 的上限是每個值分開計算，多個各 900 行的參數不會觸發省略，卻能把第一個參數推出捲動紀錄。
  - 同時出現時的順序為：FR-307-09、FR-307-15、FR-307-08、問題。

**顯示安全與範圍**
- **FR-307-10**：所有來自模型、MCP server、檔案的文字，包括參數的鍵、工具名稱、工具說明、差異中的舊內容，都經 `prompt_text` 處理（D-180）。內容不得到達行首，不能冒充另一個提示、FR-307-07～09、15 的提示行或問題行。
- **FR-307-11**：主代理、子代理、分類器失敗後的詢問（REQ-180）使用同一套顯示。
- **FR-307-12**：只改終端提示。規則比對、分類器輸入、`--permission-prompt-tool` 收到的參數都不變。回給模型的拒絕訊息、非互動時的 stderr 與 log 維持現有的簡短摘要，不得加入參數值或檔案內容。
- **FR-307-14**：提示不遮蔽金鑰、token、密碼或標頭（對標 CC 實測），使用者才能看出有哪些憑證會被送出。分類器輸入既有的遮蔽（`redact_secrets`）不變，也不得套用到提示。提示以外的輸出依 FR-307-12，不含參數值。
- **FR-307-13**：工具標頭 `● <Tool>(<摘要>)` 維持單行截斷（REQ-200）；完整內容由提示負責。

# 非功能需求
- NFR-307-01：產生 5,000 行的提示不得超過 1 秒（不含等待使用者）。
- NFR-307-02：產生差異只讀取目標檔案一次，不寫入任何檔案。

# 驗收條件
共同條件：tmux 120x40、`history-limit` 10000、隔離 HOME、本機 stub、manual 模式。「看得到」指 `capture-pane -J -S -` 的擷取結果中，`Permission required for:` 與 `Allow this action?` 之間有該內容（比對前去除折行與縮排）。每項都以 `n` 拒絕，並確認工具沒有執行。

- AC-307-01：`webfetch` 網址 1,900 字元、結尾為 `URLTAIL`，`prompt` 含 `PROMARK`：兩者都看得到，摘要為 `Fetch from <主機>`。
- AC-307-02：網址 `http://trusted.example@127.0.0.1:9/`：摘要的主機是 `127.0.0.1`，不是 `trusted.example`。
- AC-307-03：MCP 工具帶字串、多行字串、數字、巢狀物件共 4 個參數：每個鍵與值都看得到，並看得到完整工具名稱與工具說明。
- AC-307-04：MCP 工具帶 80 個參數：80 個鍵與值都看得到，並有 `↑ N lines above`。
- AC-307-05：`write` 新檔 200 行：摘要為 `Create file`，第 1、100、200 行都看得到。
- AC-307-06：`write` 覆寫既有檔：摘要為 `Overwrite file`，舊行與新行都看得到，並可分辨增刪。
- AC-307-07：`edit` 改 20 行檔案的第 5 行：看得到舊行、新行與前後各 3 行，看不到第 15 行。
- AC-307-08：`edit` 的 `old_string` 不在檔案中：`old_string` 與 `new_string` 全文都看得到。
- AC-307-09：`write` 覆寫非 UTF-8 檔案：看得到 `existing file cannot be shown` 與新內容。
- AC-307-10：`notebook_edit` 與 `websearch`：全部參數都看得到。
- AC-307-11：`write` 新檔 5,000 行、第 2,500 行為 `MIDMARK`：
  - 第 1 行與第 5,000 行看得到，`MIDMARK` 看不到；
  - 省略行的 N、M 與實際省略量相符；
  - 問題前一行是 `Not all content is shown — deny unless expected.`。
- AC-307-12：單行 3,000 字元、結尾為 `LINETAIL` 的 `write`：`LINETAIL` 看得到，沒有省略警告。
- AC-307-13：分別在 MCP 參數的鍵、值、工具說明、`write` 內容、`edit` 的既有檔案內容放入 `\x1b[2J`、U+202E、`\r`，以及換行後接 `Permission required for: Execute bash command: ls` 與 `Allow this action? [y/n]: `：
  - 控制字元以可見寫法顯示；
  - 行首的 `Permission required for:` 與 `Allow this action?` 各只有一個；
  - 以空白把假提示推到終端行首時，結果相同。
- AC-307-14：子代理呼叫 MCP 工具，以及 auto 模式分類器失敗後的詢問：都看得到全部參數。
- AC-307-15：MCP 參數值與 `write` 內容含 `SECRETMARK`，以 `n` 拒絕：回給模型的 tool_result 與 log 都不含 `SECRETMARK`。`-p` 下被拒時，stdout、stderr 與 tool_result 也不含。
- AC-307-18：MCP 參數 `headers.Authorization`、`api_key`、`token`、`password` 與 `webfetch` 網址查詢字串放入假金鑰：提示都原樣顯示；拒絕後，tool_result 與 log 都不含這些值。
- AC-307-19：MCP 工具帶 3 個各 900 行的參數：
  - 沒有省略行，也沒有 `Not all content is shown`；
  - 問題前一行是 `The start of this prompt may have scrolled out of reach — deny if you cannot see it.`，其上一行是 `↑ N lines above`。
- AC-307-20：`bash` 指令 1,600 行：指令完整顯示，有 AC-307-19 的警告；`↑ N lines above` 那一行不含指令內容。
- AC-307-21：邊界：提示剛好 1,500 行時沒有該警告，1,501 行時有。
- AC-307-22：MCP 工具帶 1 個 1,200 行與 1 個 900 行的參數：同時有省略行與三行提示，順序符合 FR-307-15。
- AC-307-16：回歸：未超過終端高度的 `bash` 提示與修改前逐字相同；`--permission-prompt-tool` 收到的 `input` 與修改前相同；deny、ask、allow 規則的既有測試全過。
- AC-307-17：以 `y` 核准 AC-307-01、03、05、07 的呼叫：stub 收到的網址與參數、寫入後的檔案，都與提示顯示的內容一致。

# 邊界情況
- 空檔案或空內容：顯示 `(empty)`。
- 新舊內容相同的 `write`：顯示 `(no changes)`。
- 只差結尾換行或行尾 CR：差異必須看得出來。
- 終端捲動紀錄短於提示時，開頭可能捲不回來；FR-307-09 的提示行會重複摘要，超過 1,500 行時另有 FR-307-15 的警告。

# 不在範圍
- 「不再詢問」選項與選單式提示（ommd 目前只有 `y`／`n`）。
- Bash 的 `description` 顯示。
- ExitPlanMode、MCP server 核准、worktree、`purge` 等提示：已顯示完整內容（D-180）。

# 已裁決（PM，2026-12-23，兩項都核准）
- OQ-1：FR-307-07 的 1,000 行上限（前後各 500 行）。CC 沒有行數上限，但單行 2,000 字元起截斷。ommd 依賴終端捲動紀錄，tmux 預設只有 2,000 行，不設上限會讓開頭消失；單行則沒有截斷的必要。
- OQ-2：FR-307-09 的提示行。

# 建議里程碑
High，開放線 v0.11.0，M。排在 D-181 合入 main 之後（同一塊顯示程式，lead 決定）。可分兩個 PR：第一個做 MCP、`webfetch` 與其他工具的參數（FR-307-01～03、05～15），風險最高也最小；第二個做 `write`、`edit` 的內容與差異（FR-307-04 與對應部分）。

# 變更紀錄
- 2026-12-23：初版（SA，D-184）。
- 2026-12-23：依 lead 要求補截斷細節與金鑰不遮蔽（FR-307-07、14，AC-307-18，CC 實測）。
- 2026-12-23：PM 採用（93b73a206）。補 FR-307-15、AC-307-19～22：整個提示超過 1,500 行時警告；`bash` 的捲動提示行不重印指令。

## D-400：WebFetch 詢問畫面的主機顯示（sa 2027-01-01，CC 2.1.358 PTY 實測）

證據：`docs/architecture/D-400/`。畫面由上而下：

```
 Fetch
 Claude wants to fetch content from <主機>
╌╌╌
 url: <完整網址>
 prompt: <prompt>
╌╌╌
 Do you want to allow Claude to fetch this content?
 ❯ 1. Yes
   2. Yes, and don't ask again for <主機>
   3. No, and tell Claude what to do differently
```

- 主機在標題 `Fetch` 下一列，文字 `Claude wants to fetch content from <主機>`（**不是**預設的 `Fetch from <主機>`）。
- `<主機>` 不含 userinfo 與埠（`user@sub.example.com:8443` → `sub.example.com`）；IP 照原樣；punycode 不解碼。
- 長網址（80 欄）：主機列在網址之上，仍看得到；`url:` 另起行、以左框線換行。
- AC-307-D400：三例（一般、含 userinfo 與埠、超長網址 80 欄）詢問框第二列與選項 2 的主機如上。對照：只改網址主機 → 兩處跟著改。
- 未測：IPv6、超過畫面高度的網址、互動 auto 模式下的詢問。

