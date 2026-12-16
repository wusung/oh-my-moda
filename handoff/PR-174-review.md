**Task ID:** PR-174-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 CC-ALLTOOLS 的 PR #174（swe 分支 `CC-ALLTOOLS-pm-accept`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d8ef23c346f6bf2462ef56c6faf8b6e655aeebcd
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-174/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| CC-ALLTOOLS | /home/ubuntu/Workspace/oh-my-moda/handoff/CC-ALLTOOLS-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-174/PR.diff | 6／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-174/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-174/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d8ef23c346f6bf2462ef56c6faf8b6e655aeebcd`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-174-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** d8ef23c346f6bf2462ef56c6faf8b6e655aeebcd
**Review：** PASS

任務 CC-ALLTOOLS（PR #174）：純文件 PM 驗收重推，只異動兩份 doc 檔——docs/acceptance/CC-ALLTOOLS.md 附「PM 判定（2026-12-15 14:13:18）……ACCEPTANCE FAIL」，docs/requirements/backlog.md  CC-ALLTOOLS 列由 Deployed 改 Redo 並補「驗收 FAIL：條件 #2（實作缺陷）」註記。與合併單 CC-ALLTOOLS-merge-platform.md 及 PR 訊息「Accept CC-ALLTOOLS: FAIL（PM 判定）」一致；無程式碼異動、無與任務無關的改動、未碰 scripts／hooks／.claude／.github／AGENTS.md、無備份暫存檔、無巢狀重複目錄、無衝突標記；變更區間亦無憑證問題（backlog.md openai 註記不在本 diff 範圍內，非本 PR 引入）。PM 判定與 QA 證據（#1 ✅、#2 ❌、#3–7 ⏭ 因 REQ-016 --tools 未完成）及 REQ-250 §6 AC-250-R04 對應，分類實作缺陷屬實，建議合入 main。
