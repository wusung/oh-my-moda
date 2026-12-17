**Task ID:** PR-254-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-079 的 PR #254（swe 分支 `SA-079-swe-20261563`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a11b18e21b12a073a26d8afc12a43b3e9d8a315f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-254/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-079 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-079-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-254/PR.diff | 23／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-254/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-254/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `a11b18e21b12a073a26d8afc12a43b3e9d8a315f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-254-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a11b18e21b12a073a26d8afc12a43b3e9d8a315f
**Review：** PASS

本 PR 僅新增 docs/notes/swe/SA-079.md（+23 行），為純文件筆記，記錄 swe-20261563 Redo 與 swe-20261565 的結果／根因／教訓，無程式碼變更。

核對結果：改動僅在 docs/notes/swe/，無 crates/ 程式碼，亦無 scripts／hooks／.claude／.github／AGENTS.md 變更、無備份暫存檔、無巢狀重複目錄、無 crates/ 以外的 .rs、無憑證，與自動檢查一致。REQ-022-config（--config 設定檔旗標）的來源實作已於 main（commit 88cabcd1，PR #247：args.rs 新增 --config 欄位；setup.rs 載入 JSON/YAML、apply_config 於缺失或格式錯誤印出 Error: invalid config file 並 exit 1；main.rs 在 apply_settings_arg 之後呼叫 apply_config），本 PR 不改程式，不引入 AC-022-01／AC-022-02 缺陷。部署二進制 ommd @ 78bf1e5c 過舊（不在 e9ad0af5 祖先、不接受 --config、exit 2）導致的端對端驗收 FAIL，係平台以 CI artifact 部署新二進制後由 QA 重跑 tests/acceptance/SA-079.sh 的事項，非本 PR 可修的程式缺陷。先前 merge-guard 因「純文件任務未標註」FAIL，本輪 PR 說明已標註「**純文件：** 是」。

無明顯正確性缺陷，亦無刪除既有行為與任務無關改動，建議 PASS，合入 main。
