**Task ID:** PR-156-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-020 的 PR #156（swe 分支 `D-020-swe-20261387`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 18d43fe9654fbcc7b3b2679ef7b5e9ebe164df46
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-156/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-020 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-020-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-156/PR.diff | 275／108 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-156/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-156/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `18d43fe9654fbcc7b3b2679ef7b5e9ebe164df46`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-156-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 18d43fe9654fbcc7b3b2679ef7b5e9ebe164df46
**Review：** PASS

判定摘要：D-020 核心改動（interactive.rs、新增 line_input.rs 與 line_input/tests.rs、整合測試 tests/d020_invalid_utf8.rs）已逐行核對：TTY 下非法 UTF-8 輸入由 classify 回傳 NextLine::Skip，警告寫入 stderr 後 continue，session 不終止，符合驗收條件第 3 點；非 TTY stdin 與讀取錯誤維持列印 "Error reading input" 並 exit 1，不吞錯誤；EOF 維持 "Goodbye!" 離開。lib.rs 新增 `pub mod line_input;`；line_input.rs 所需 libc 為 workspace 已有依賴，測試用 `#[cfg(test)] mod tests;` 與 RawLine/NextLine 變體在 interactive.rs match 中齊全；scripts/module-baseline.json 互動迴圈基準 298→311 與該檔新增行數一致。其餘改動為 `git merge main` 帶入的 platform 交接單記錄（MAIN-SYNC-FAIL-coordinator、PR-157-done、REBRAND-oh-my-jet-1 merge/verify-fail、SA-175、SA-213）與 module-baseline.json，屬文件紀錄，不含程式碼缺陷、憑證、衝突標記、備份暫存檔或巢狀重複目錄；未發現與任務無關的程式碼改動。requirements/sa 中未找到與 D-020 對應的 REQ 編號，PR 說明亦未引用，故不另核對 REQ。
註：本會話 Bash 不可用，未在本機執行 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`；前述兩項驗收條件以 CI / merge-guard 最終判定為準（背景已說明由腳本判定）。
