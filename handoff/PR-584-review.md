**Task ID:** PR-584-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-088 的 PR #584（swe 分支 `D-088-swe-20262167`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 49885c9ca5dea1af0b986b5a40f11b50983d3d08
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-584/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-088 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-088-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-584/PR.diff | 644／159 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-584/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-584/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `49885c9ca5dea1af0b986b5a40f11b50983d3d08`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-584-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 49885c9ca5dea1af0b986b5a40f11b50983d3d08
**Review：** PASS

改動符合 D-088 合併單與 REQ-276 FR-276-11 背景執行契約：`/code-review`／`/review`（含 `ultra`）在互動模式中立即回到提示字元，完成後以 `<task-notification>`（task-id／status／summary／result／usage duration_ms）注入主對話並觸發主模型回應；未知旗標（如 `--fixx`）立即回報而不進背景；審查 task panic 亦轉為 failed 通知，不吞錯誤；第一個參數（target／路徑）不再被丟棄；管線輸入 EOF 時在審查結果交付後才結束。新增 `code_review/background.rs`、`cli/src/interactive/background_review.rs` 與對應 pty/stub 端對端測試；`code_review_command_test.rs` 18 passed；workspace 1967 passed、10 failed 與 main 基準同名既知失敗（sa043 權限提示 7、d18 pty 並行 3），非本 PR 造成。自動檢查：無 crates/ 外 .rs、無巢狀重複目錄、無備份暫存檔、無衝突標記、無 scripts/hooks/.claude/.github/AGENTS.md 改動、無憑證。

未在此 PR 覆蓋（合併單「未涵蓋」已列明，非 regression，不阻礙合入）：`-p` 前景路徑（AC-276-14，本 PR 前即不成立）、背景任務列顯示進行中與耗時（FR-276-11）、非 Unix 平台 stdin poll（通知在下一次輸入後交付）。建議另立缺陷跟進。
