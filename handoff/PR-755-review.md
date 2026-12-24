**Task ID:** PR-755-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-242 的 PR #755（swe 分支 `D-242-swe-20262365`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0b88fce92504a2f54408d452e6df0ad5cb3a799f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-755/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-242 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-242-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-755/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-755/PR.part-01.diff | 1890／178 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-755/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-755/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `0b88fce92504a2f54408d452e6df0ad5cb3a799f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-755-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0b88fce92504a2f54408d452e6df0ad5cb3a799f
**Review：** PASS

摘要：已讀完整份 diff，並對照 REQ-184 FR-184-06、08、09 與 AC-184-09～26。只做靜態審查，沒有執行測試；測試結果以 CI 與 swe 的 Reply 為準。

核對結果：金鑰與端點由 `key_policy::decide` 單一處決定，依端點來源與 URL 解析後的主機判斷，順序、忽略提示與報錯文字符合條文。`anthropic.rs`、`moda.rs` 已不再自行讀環境變數，以 `rg` 搜尋 crates 也沒有其他產品程式讀取這些金鑰變數。用戶端的解析器保存建立時的端點，會話中途改設定不會把金鑰送到別的主機。D-113 的未信任專案端點檢查仍保留。`setup-token` 在讀取輸入之前就檢查端點。既有測試的改動都有條文依據。`crates/` 以外只改 `docs/usage.md` 與任務筆記，與任務相關。

不影響判定的事項：AC-184-18、AC-184-26 要求的 changelog 尚未寫入檔案，建議文字依派工單放在 `handoff/D-242-swe-20262365.md` 的 Reply，出版 v0.11.0 前須併入 `docs/changelog.md`。`docs/usage.md` 認證來源優先順序那一行仍未列出兩個 `ANTHROPIC_*` 變數，順序只寫在下方新段落，可在之後的文件更新補上。
