**Task ID:** TWZH-OUTPUT
**狀態：** 作廢（coordinator 2026-12-16 撤回）：使用者澄清「我都是在講 影片的中文翻譯」——指影片平台的字幕翻譯，不是 ommd 輸出。sa／pm 停止本單，不寫 REQ、不登錄 backlog；已寫的草稿刪除不 commit。
**From:** coordinator（轉達使用者 2026-12-16 原話）
**To:** sa（步驟 1～4）→ pm（步驟 5）
**Assignee:** sa wD:p18、pm wD:pW
**Background:**
- 使用者 2026-12-16 原話：「討論 是否有可能在平台出正體中文翻譯時，動態再轉成台灣風格的正體中文」。使用者另指示（同日）：「這個都不要再反問我問題。資料不足看直接拿我給的，或是網路上查資訊 自行補充到可以開工」。
- 問題：moda 平台模型輸出正體中文時常混用大陸用語（信息、默認、視頻、代碼、文件→檔案、數據庫、接口…），只靠提示詞擋不乾淨。
- coordinator 的技術判斷（供 sa 寫 REQ 參考，技術最終由 lead 決定）：
  1. 用 OpenCC 詞典做確定性轉換，不再呼叫模型：自訂 `t2twp` 鏈 = TWPhrases → TWVariants（OpenCC `s2twp.json` 的後兩段，輸入本來就是正體）。**不要**走 t2s→s2twp 往返（干/乾/幹、发/發/髮 一對多會轉錯）。詞庫不足處補 AI／開發常用詞，歧義詞（文件＝document／file）保守不換。
  2. 串流：保留尾端暫存（長度＝詞典最長詞長），避免詞被切在兩個 chunk 之間。
  3. 不轉：程式碼區塊、行內程式碼、路徑、URL、識別字、JSON、tool_use 參數；只轉 text block 的自然語言段。
  4. 位置：ommd 顯示層（設定開關，預設關），不放 litellm 代理（會誤傷 tool_use、影響所有 tab）。
- 使用者 2026-12-16 追加：「現在應該是正體中文了，但有些用詞不是正體 台灣用詞」。
- coordinator 實測語料（近 2 天 handoff/*.md，agent 以 nim/nemotron 寫的 Reply，`rg -o` 計數）：代碼 13、運行 6、程序 6、源碼 4、默認 1、視頻 1、用戶 1、數據庫 1、數據 1、插件 1、接口 1、實現 1、信息 1。歧義詞（驗收語料要收、不得誤轉）：「項目」493 次（台灣＝item；大陸＝project→專案，多數是 item 用法）、「登錄」12 次（本 repo 慣用「backlog 登錄」＝register，大陸 login→登入）。REQ 的詞表與驗收語料以這批實例為起點。
- 產品原則衝突：Claude Code 只有 `language` 設定（提示詞層），沒有輸出後轉換。本功能屬 AGENTS.md「例外只限 moda 平台本身的需要」，須在 REQ 記錄理由並經 PM 核准。

**Scope:**
- sa：新增 REQ（下一個可用編號），涵蓋需求、例外理由、設定名稱與位置（比照 Claude Code settings 命名風格）、詞庫範圍與補充詞表、排除規則、串流暫存、對話紀錄存原文或轉後文字的決定、驗收語料。資料不足自行查 OpenCC 官方 repo（https://github.com/BYVoid/OpenCC ，看 data/config/s2twp.json、data/dictionary/TWPhrases*.txt）與 Claude Code 文件（https://code.claude.com/docs/en/settings 的 language）。**不回問使用者**。
- pm：裁決例外是否核准、登錄 backlog 與排序，理由寫 Reply。**不回問使用者**。
- 不改程式碼。

**Acceptance Criteria:**
1. 新 REQ 檔在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/，含 FR、NFR（轉換延遲、串流暫存上限）、AC。
2. AC 至少含：一份固定語料（≥20 句，含大陸用語、歧義詞、程式碼區塊、行內程式碼、路徑、URL、JSON）的期望輸出；chunk 任意切分下輸出與整段轉換相同；tool_use 參數逐位元不變；開關關閉時輸出與原文完全相同。
3. REQ 寫明「對標 Claude Code 的例外」段：Claude Code 對應行為、偏離理由、需 PM 核准。
4. pm 的 Reply 寫核准與否、backlog ID、排序理由，附 commit hash。

**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-<NNN>-twzh-output.md；/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md

**Steps:**
1. （sa）Bash：`ls /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/ | sort -V | tail -3` 取下一個 REQ 編號，貼輸出。
2. （sa）WebFetch OpenCC 的 s2twp.json 與 TWPhrases 字典、Claude Code settings 文件的 language 段，記下事實與網址。
3. （sa）Write 新 REQ 檔（格式比照同目錄既有 REQ），滿足 Acceptance Criteria 1～3。
4. （sa）Bash：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "TWZH-OUTPUT: REQ 台灣用語輸出轉換（使用者 2026-12-16）" -- oh-my-moda/docs/requirements/sa/<新檔>`，貼真實輸出；Edit 本單 Reply；`herdr agent prompt wD:pW "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/TWZH-OUTPUT-sa-pm.md 步驟 5"`。
5. （pm）Read 新 REQ；裁決例外；Edit backlog 登錄（Source sa、Pending、優先序）；commit 只提交 backlog，貼真實輸出；Reply 寫裁決與理由；`herdr agent prompt wD:pT` 通知 lead。

**Notes:** 不要載入任何 skill（本 skill oh-my-moda-workflow 例外）。任何不確定由 sa／pm／lead 自行決定並寫在 Reply，不列「待使用者裁決」。完工不通知 coordinator。若 sa 正在處理 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-fixed-bar-sa-pm.md，先完成那張再做本單。

## Reply

已停止（2026-12-16）：使用者撤回 TWZH-OUTPUT，澄清指影片平台字幕翻譯，非 ommd 輸出；不寫 REQ、不 commit，worktree 與分支 sa-261-twzh-output 已刪除。

**Done：** TWZH-OUTPUT 已作廢（使用者 2026-12-16 撤回，澄清為影片平台字幕翻譯而非 ommd 輸出）；未寫 REQ、未 commit、未登錄 backlog；worktree 與分支 sa-261-twzh-output 已刪除。pm 無須後續動作。
