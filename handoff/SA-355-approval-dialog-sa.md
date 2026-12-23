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

