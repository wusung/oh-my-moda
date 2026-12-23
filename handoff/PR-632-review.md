**Task ID:** PR-632-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-313 的 PR #632（swe 分支 `SA-313-swe-20262222`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2faf2a3fa119307fad73ef8ccc69e2bce00f15ad
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-632/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-313 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-313-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-632/PR.diff | 757／12 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-632/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-632/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `2faf2a3fa119307fad73ef8ccc69e2bce00f15ad`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-632-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2faf2a3fa119307fad73ef8ccc69e2bce00f15ad
**Review：** PASS

摘要：完整 diff 已讀完，未發現實作缺陷。以下為讀碼核對，未執行測試。

規格：分頁、行號、256 KB 與 25,000 tokens 上限、PARTIAL view 提示、範圍超限與單行超長報錯，符合 FR-250-01-01～03、FR-294-06、FR-294-10 及 lead 裁決。AC-250-01-01～02 與 AC-294-08 都有對應測試，另有 `ommd -p` 先 Read 再 Edit 的端到端測試。

正確性：指定範圍時逐行讀取，單行累積長度有上限；使用者輸入路徑沒有 unwrap，極大的 offset 不會溢位。Read 去掉的行尾 `\r` 與檔首 BOM，`edit.rs` 比對時也會正規化。`estimate_tokens` 抽出換算式後結果不變。

範圍：改動都與任務相關，沒有改到 scripts 或 hooks；crates/ 外只有 `docs/usage.md` 與 swe 筆記。

不影響判定的事項：PR 說明記載本機全套測試有 1 項失敗（`second_sigint_ends_process_and_kills_interrupt_hook`），成因未查明；本 diff 沒有改到中斷相關程式，仍以 CI 結果為準。`fs` 工具的 read 沒有上限，已登錄為 D-147，不在本單範圍。
