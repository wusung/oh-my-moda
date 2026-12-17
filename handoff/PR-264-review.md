**Task ID:** PR-264-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-088 的 PR #264（swe 分支 `SA-088-swe-20261583`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** eeb3dc84fd3e6aec5a61d0e1c5c3378321ed8dc3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-264/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-088 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-088-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-264/PR.diff | 9／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-264/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-264/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `eeb3dc84fd3e6aec5a61d0e1c5c3378321ed8dc3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-264-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** eeb3dc84fd3e6aec5a61d0e1c5c3378321ed8dc3
**Review：** PASS

SA-088：PR #264（head eeb3dc84fd3e6aec5a61d0e1c5c3378321ed8dc3）僅新增 oh-my-moda/docs/notes/swe/SA-088.md 重做筆記（9 增／0 刪，純文件），符合合併單「純文件：是」；未改程式碼，未碰 scripts／hooks／.claude／.github／AGENTS.md，無巢狀重複目錄、備份暫存檔、衝突標記或憑證。REQ-068 import 子命令 5 條 AC（AC-068-01~05：--dry-run 列出項目且零寫入／exit 0；互動列出偵測來源並輸出摘要；--yes 缺 digest 或錯誤 digest 非零退出且不寫入；重複匯入 Imported: 0, skipped: 1 且既有值保留；import foobar 非零退出並列出 codex, gemini, cursor）已以 cargo check（0 error）、cargo test -p oh-my-moda-cli --test import（4/4）、lib 測試（43/43）與 target/debug/ommd 端到端驗證，workspace 測試僅 sa201/d018 等與本任務無關的既有 pty 時序失敗。根因為實作／部署對不上（驗收二進位建於 78bf1e5c，未編入 import），非原始碼缺陷亦非需求待釐清。判定 PASS，可合入 main。
