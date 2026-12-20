**Task ID:** PR-538-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 REGRESS-9187d864f 的 PR #538（swe 分支 `REGRESS-9187d864f-rel-swe`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f0e5a5c64dbcb882af83fb05fc13c4d9ebe223d2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-538/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| REGRESS-9187d864f-rel-swe | /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-9187d864f-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-538/PR.diff | 50／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-538/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-538/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f0e5a5c64dbcb882af83fb05fc13c4d9ebe223d2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-538-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** f0e5a5c64dbcb882af83fb05fc13c4d9ebe223d2
**Review：** PASS

判定摘要：
- checks.md 核對：無 crates/ 外的 .rs、無巢狀重複目錄、無備份/暫存檔、無衝突標記，未觸碰 scripts／hooks／.claude／.github／AGENTS.md、無資源／策略路徑、無憑證；唯一新檔 docs/notes/swe/REGRESS-9187d864f.md 為 swe 筆記（.md，不編譯），符合預期。
- REQ-081（/usage /cost /stats）：四個斜線指令已在 slash_commands.rs dispatch 註冊，/cost 與 /stats 共用 handle_usage，get_help 已列出並標 REQ-081；handle_usage 在無 session 歷史時降級為「資料不足」，輸出 $0.0000 估算並標註非帳單依據，符合 NFR-081-03 / NFR-081-02。
- REQ-122 / REQ-066（/mcp）：已註冊 /mcp → handle_mcp，get_help 標 REQ-066 / REQ-122，輸出導向 `ommd mcp get <name>`／`ommd mcp list` 管理面，符合本 PR「註冊缺失斜線指令」的範圍（Server message 欄位屬 mcp 管理頁面本體，非 slash 命令本身）。
- 程式碼正確性：四處 match 臂插入點與現有檔案 context 逐字吻合；新增 `use std::fmt::Write;` 確實被 writeln! 使用；handler 簽名與既有 handler（如 handle_statusline）一致；`agent.settings.model_name()` 確實存在於 oh-my-moda-config。
- D-033/SA-117：swe 筆記已記錄實證（-p 路徑中 plan_mode 與 settings.permissions.mode 恆等，故 loop_.rs 未變更，避免 sa203 回歸），本 PR 未動 loop_.rs，無問題。

無明顯正確性缺陷、未刪除既有行為、無與任務無關的改動，符合 REGRESS-9187d864f-merge-platform.md 所定義驗收範圍。建議 PASS，由 platform 以 merge commit 合併至 main。
