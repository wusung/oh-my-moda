**Task ID:** PR-314-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-097 的 PR #314（swe 分支 `SA-097-swe-20261688`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f0dbacc0eb6d5381b3638387c2612ed5738cf426
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-314/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-097 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-097-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-314/PR.diff | 1003／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-314/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-314/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f0dbacc0eb6d5381b3638387c2612ed5738cf426`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-314-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** f0dbacc0eb6d5381b3638387c2612ed5738cf426
**Review：** FAIL
- SA-097｜實作缺陷｜VISUAL 模式多行貼上（register 含換行）在 PR.diff:570～584 提前 `return`，跳過 PR.diff:627～629 的 `mode = Normal`、`anchor = None`、`clamp_cursor()` 重置；貼上後殘留 VISUAL 模式與錨點，後續按鍵會誤入 `handle_visual_key` 分支，造成編輯器狀態不一致。
- SA-097｜需求待釐清｜NORMAL 模式的 `d`/`r`/`y`/`c` 均回傳 `Action::None`，依賴上層緩衝動作鍵（PR.diff:340～343），而 AC-077-02 要求 `dw`/`dd`/`ci"`/`viw`+`y` 行為、AC-077-05 涉及 VISUAL 行操作；本 diff 僅含純 domain 引擎，未包含上層 CLI／設定層，無法單独完成驗收條件，需釐清上層是否已提供，否則 AC 無法通過。

diff 僅新增三檔（lib.rs 註冊 `pub mod vim_mode;`、vim_mode.rs 761 行、tests.rs 22 測試），未觸及 scripts／hooks／.claude／.github／AGENTS.md，亦無備份暫存檔、衝突標記、巢狀重複目錄或憑證；其餘行為（`undo` 僅清標記不復原文本、`redo_last` 目標欄位若越過目前行長度會於 `String::insert` panic、Enter 自動縮排複製整行縮排）已在註解標註為簡化或預留，非本次 FAIL 主因，建議修復上述兩點後重新提交审查。
