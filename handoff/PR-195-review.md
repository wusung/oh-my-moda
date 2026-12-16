**Task ID:** PR-195-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-020 的 PR #195（swe 分支 `D-020-swe-20261453`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e57770a678c94da34746a8e847b7493ba1265545
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-195/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-020 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-020-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-195/PR.diff | 12／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-195/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-195/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `e57770a678c94da34746a8e847b7493ba1265545`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-195-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e57770a678c94da34746a8e847b7493ba1265545
**Review：** PASS

任務 D-020（PR #195）：淨改動僅 docs/notes/swe/D-020.md ＋12 行，純文件，未碰程式碼。D-020 互動模式非法 UTF-8 修法（line_input.rs、interactive.rs、enable_iutf8）已於 commit 94bd91f1 併入 main，本分支與 main 的淨差異即為本筆記。自動檢查：無 crates/ 外 .rs、無巢狀重複目錄、無備份暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 異動、無資源／策略路徑、無憑證。REQ 檢查：REQ-196 明確排除 D-020，本任務無關聯 REQ。驗收條件 (a)(b)(c) 係程式碼行為，修法已在 main；QA FAIL 歸因部署建 78bf1e5c 尚未發布，條件 #1／#2 待 platform 發布新建置後重跑 QA 與 PM 再判定，屬 platform/PM 職責，非本 PR 缺陷；條件 #3 非 TTY 明確報錯 rc=125 已通過。無實作缺陷，亦無需求待釐清，判定 PASS，platform 可以 merge commit 合併至 main。
