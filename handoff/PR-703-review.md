**Task ID:** PR-703-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-195 的 PR #703（swe 分支 `D-195-swe-20262318`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** bb3c36a9bd4f673bd3f9ccae7ccc17c22b7140d8
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-703/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-195 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-195-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-703/PR.diff | 539／62 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-703/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-703/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `bb3c36a9bd4f673bd3f9ccae7ccc17c22b7140d8`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-703-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** bb3c36a9bd4f673bd3f9ccae7ccc17c22b7140d8
**Review：** PASS

摘要：已讀完整份 diff，並對照 REQ-207 的 FR-207-15、AC-207-16 與 swe 交接單。以讀碼判定，本輪未執行測試。

符合需求：名稱只由 `bottom_bar/divider.rs` 畫在上分隔線右端，總寬、`…` 截斷與控制字元過濾皆符合條文；`input_prompt()` 固定為 `❯ `，逐行模式只印提示符與輸入。`/clear`、`/resume` 都經 `Switch::activate` 更新名稱，再由 `show_prompt()` 重畫；縮放與工作中由 `compose()` 重算。`render::prompt()` 刪除後已無呼叫端。

與任務相關的附帶改動：啟動接續時顯示已存名稱、`wrapped_rows()` 逐字計算重排列數、`D-022.sh` 1c 恢復 FAIL 分支。`scripts/module-baseline.json` 只把 `render.rs` 由 57 下修為 56，未放寬檢查。

未驗項目（不擋合併）：main 沒有 `/rename`（SA-115 為 Pending），AC-207-16 的 `/rename 測試名稱` 無法驗，需由 lead／PM 決定是否改由 SA-115 驗收。

部署注意：PR 說明載明 `scripts/py/ommd_screen.py` 的判讀更新合入前不得部署，否則閒置會被判為 `working`；該腳本依交接單由 coordinator 修改，不在本 PR。

既有問題（非本 PR 造成）：終端標題直接輸出未過濾的會話名稱，例如 `session_switch.rs:82`，建議另開一單。
