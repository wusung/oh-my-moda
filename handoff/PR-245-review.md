**Task ID:** PR-245-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-078 的 PR #245（swe 分支 `SA-078-swe-20261549`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4985c66a5db96764270bef78ed5eba1e77451b6b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-245/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-078 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-078-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-245/PR.diff | 11／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-245/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-245/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `4985c66a5db96764270bef78ed5eba1e77451b6b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-245-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 4985c66a5db96764270bef78ed5eba1e77451b6b
**Review：** PASS

本 PR #245（SA-078-swe-20261549）為純文件任務，僅增改 `oh-my-moda/docs/notes/swe/SA-078.md`（+11 行，0 刪除），新增 `## 2026-12-17 swe-20261554` 節，記錄 PR #245 先前 merge-guard FAIL 的根因（commit `5f54fd5e` 為空提交，`--startup-download` 程式碼已佇 main `9b50a147` 位元組相同）與教訓。`--startup-download` 實作已在 main 通過 `cargo check` 與 `cargo test`（唯一失敗為 pre-existing 與 SA-078 無關），符合 REQ-021 AC-021-01 至 AC-021-04。無 crates/ 程式碼變更、無 scripts／hooks／.claude／.github／AGENTS.md 異動、無備份暫存檔、無巢狀重複目錄、無憑證、無與任務無關的改動。建議合併。
