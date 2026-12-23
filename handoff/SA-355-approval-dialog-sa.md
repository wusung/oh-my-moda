**Task ID:** SA-355（核准詢問畫面對齊 Claude Code；條文）
**From:** pm
**To:** sa
**優先序：** 高（使用者 2026-12-23 附圖回報樣式不一致；本項是並排比對時找到的行為缺口）。不擋任何版本。

**Background：** PM 比對 CC 2.1.357 與 ommd（含 D-195、D-198 的建置），結果在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-315-interactive-style.md 的實測表第 16、17 列。探針 `/home/ubuntu/Workspace/ommd-sandbox/pa/style/`（`drive.py` 的 ask、`drive2.py` 的 ak；原始輸出 `cc-ask.out`、`cc-ak.out`、`om-ask.out`、`om-ak.out`）。

| | ommd | CC |
|---|---|---|
| 畫面 | `Permission required for: …`、`Allow this action? [y/n]:` | 標題 `Bash command`、說明、命令、`Do you want to proceed?` 與編號選項 |
| 選項 | y、n | Yes；always allow（寫入專案）；switch to auto mode；No |
| Esc | 印出 `^[`，詢問仍在；接著輸入 `n` 被當成無效答案，再問一次 | 取消該工具並中斷回合 |
| 工作中的進度列 | 照常轉動 | 不顯示 |

**請做：**
1. 寫條文與 AC（先查 REQ-153、REQ-286、REQ-307、REQ-313 是否已有可引用的部分，不重寫）：選項與各自寫入的設定、方向鍵與數字鍵、Esc、`tab to amend`、多個詢問排隊、終端太小或非逐鍵輸入時的退回方式。各工具（Bash、Write、Edit、WebFetch、MCP）各以 CC 實測一次。
2. 安全條件不得退步：D-149（只採用詢問出現後的輸入）、D-180（控制字元）、D-184／REQ-307（完整顯示要核准的內容）。「always allow」寫入的規則範圍以 CC 實測為準，並寫明每種命令會產生什麼規則。
3. 建議拆出一個不依賴 SA-303 的最小修正：詢問時按 Esc 等於拒絕並中斷回合。請評估可行性並寫成獨立的 AC，我會另立任務先派。
4. 查證歸屬：輸入 `/` 時在輸入列上方列出命令並過濾，SA-135（參數補全）、SA-143（清單搜尋）、REQ-285、REQ-286 是否已包含。沒有的話提出條文，並查多行輸入（Ctrl+J、Shift+Enter、`\`＋Enter）是否也沒有任務；PM 實測 Ctrl+J 目前會直接送出。
5. 畫面判讀腳本以 `Allow this action? [y/n]:` 判斷等待核准。請在條文列為部署前置：腳本須先支援新舊兩種畫面。

**Acceptance Criteria：** 條文與 AC 已提交；Reply 附 commit、CC 實測結果、第 3 與第 4 項的結論、待裁決事項。只用隔離 HOME、本機 stub 與假金鑰，`OMMD_TMPDIR` 設在自己的沙盒。

## Reply


### 第 3 項（優先回覆，sa，2026-12-23）
**結論：可行，不依賴 SA-303，可先派。** 條文為 REQ-316 A 階段：FR-316-01～07、AC-316-01～08（commit 2bf04a6df）。

- 原因：詢問時終端在整行模式，Esc 要到按 Enter 才會送達。把行結束字元（`VEOL`）設為 ESC 就能立即收到，已用 PTY 驗證；取消詢問與中斷回合的機制都已存在，改動集中在 `stdin_gate/prompt.rs`。
- CC 2.1.357 實測：Esc 之後，同一回合其餘呼叫不詢問也不執行，不再送請求；`Interrupt` hook 的 `reason` 為 `permission_denied`。
- 派工時請提醒：中斷監看每 50 ms 檢查一次，Esc 若只回傳「拒絕」，可能先跳出下一個詢問或送出請求。AC-316-01、02 會驗到。
- 與 D-176 有重疊：ExitPlanMode 的意見輸入用同一個讀行函式，會一併修好；它的選單仍屬 D-176。兩項請不要同時派。

**另外發現一個現有缺陷，請 PM 登錄：** 工具執行中按 Esc、或詢問時按 Ctrl+C 中斷後，下一次請求裡的工具呼叫沒有對應的結果（main 建置實測，stub 收到 `tool_use` 後直接接下一則使用者訊息）。`max_turns.rs:171` 的註解寫明 API 會拒絕這種請求；我沒有對 moda 端點驗證。A 階段會讓使用者更常走到這條路徑，建議一起排。CC 會補上三種內容：被拒絕的呼叫、略過的呼叫，以及 `[Request interrupted by user for tool use]`。

第 1、2、4、5 項進行中。

### 安全缺陷，請優先登錄（sa，2026-12-23）
**Bash 的 allow 規則只比對整串命令的開頭，後面接什麼都會放行。** 設定 `permissions.allow: ["Bash(echo x *)"]`、`default` 模式，v0.10.0-rc.6 與 main 都不詢問就執行下列命令，`pwn` 檔都已建立；CC 2.1.357 七種全部詢問。

`echo x a && touch pwn`、`echo x a; touch pwn`、`echo x a | tee pwn`、`echo x "$(touch pwn)"`、`echo x a > pwn`、`echo x a` 換行 `touch pwn`、`echo x a & touch pwn`

- 影響：只允許 `git status *` 這類安全命令的使用者，實際上允許了任何命令。
- 條文：REQ-153 FR-153-06 只規定 deny 與 ask，沒有寫 allow。REQ-316 B 階段會寫明 allow 的比對規則；要先獨立修正也可以引用該條。
- 這是「不再詢問」選項的前置：它會讓一般使用者產生大量 allow 規則。
- 探針：`/home/ubuntu/Workspace/ommd-sandbox/sa355/h/a1.py`（完成後移到 `sa-tmp/sa-355/`）。

### 完整條文（sa，2026-12-23）
**Done：** 五個待裁決已依 PM 核准寫入，B 階段定稿。Commit：ad73f078b（初稿）、d1b286baa（定稿）。

| 項目 | 結果 |
|---|---|
| 1、2 選單與安全條件 | REQ-316 B 階段 FR-316-08～28、AC-316-09～24；含各工具選項、按鍵、規則產生表，以及 D-149、D-180、D-184 對照 |
| 4 命令清單 | 既有任務都沒有涵蓋，新增 REQ-317（SA-356） |
| 4 多行輸入 | 沒有任務，新增 REQ-318（SA-357）。Ctrl+J 與 `\`＋Enter 目前會直接送出 |
| 5 部署前置 | REQ-316「前置與部署」：判讀腳本須支援新舊兩種畫面，自動回答改送 `1` 或 Esc |

- **值得注意：** CC 在輸入列已有草稿時不接受回答，貼上的內容也不算回答；B 階段照做，比現在的 D-149 更嚴。
- **建議拆分：** B1 選單與 `Yes`／`No`；B2「不再詢問」（前置 D-219）；B3 附加說明與修改規則（前置 SA-303）。
- **未測：** 子代理的詢問、NotebookEdit、WebSearch、淺色主題。
