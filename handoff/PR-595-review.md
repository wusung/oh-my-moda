**Task ID:** PR-595-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-119 的 PR #595（swe 分支 `SA-119-swe-20261653`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 311d755f5692d7008d6a9cb202903e845c893384
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-595/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-119 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-119-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-595/PR.diff | 538／19 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-595/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-595/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `311d755f5692d7008d6a9cb202903e845c893384`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-595-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 311d755f5692d7008d6a9cb202903e845c893384
**Review：** PASS

摘要：已讀完整 diff、REQ-110 與相關原始碼（engine／target／git／format／level／command）；只做靜態審查，未執行測試。FR-110-01～07 均有對應實作：根目錄規則取自預設分支，資料夾規則沿變更路徑逐級蒐集且不經 glob，過大者截斷並標示，超出總量或讀取失敗者逐項列出原因且不中止審查，輸出列出規則來源與路徑。規則同時送入驗證輪，違規不會因缺少規則而被剔除。既有的 `Tag::ReviewMd` 可解析並呈現。ultra 傳 `None`，prompt 不變。前次退回的問題（缺實作、夾帶 SA-138、改 handoff/、`RuleMock.fix_patch` 未讀欄位）在本 diff 中均已不存在。

FR-110-08 取捨：repo 完全沒有 REVIEW.md 時，輸出不提示「無適用規則檔」，只寫 debug log。此處 FR-110-08 與 NFR-110-04（不得改變無 REVIEW.md 的 repo 既有行為）互相牴觸，PR 已說明取捨，AC-110-05 仍符合，不列為缺陷；建議 SA 之後在 REQ 補明文。

不阻擋合入的觀察：AC-110-06 的 debug log 已實作，但沒有自動測試；`command.rs:86` 的 `.map_err` 縮排被無關地改動；已追蹤但工作樹中已刪除的資料夾 REVIEW.md，會被列為「不適用」而非「讀取失敗」；審查其他分支或 PR 時，資料夾規則仍讀目前工作樹的版本（docs/usage.md 已載明讀工作區）。
