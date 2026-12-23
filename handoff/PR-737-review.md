**Task ID:** PR-737-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-200 的 PR #737（swe 分支 `D-200-swe-20262347`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c0b83cc779d9c5dbb3b9a5705a533b1556d7017e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-737/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-200 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-200-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-737/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-737/PR.part-01.diff | 631／138 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-737/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-737/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `c0b83cc779d9c5dbb3b9a5705a533b1556d7017e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-737-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** c0b83cc779d9c5dbb3b9a5705a533b1556d7017e
**Review：** PASS

兩份 diff 已全部讀完，並對照 worktree 的 `bottom_bar.rs`、`layout.rs`、`theme.rs`、`marker.rs`、`terminal_text.rs`、`render.rs` 與 REQ-315。只讀程式碼，沒有執行測試；測試與畫面判讀結果取自 swe 的 Reply。

FR-315-01～05 均有對應實作：顏色數值與規格相同，256 色與 16 色依既有規則降級，`NO_COLOR` 時不加樣式。AC-315-01～04 各有 PTY 測試；AC-315-05 等 SA-335，共用函式 `dialogue::user_message()` 已備妥。

正確性：底部區重畫是先 `ESC[2K` 再寫列，`user_row` 的 `ESC[K` 底色不會被清掉；折行右側留一欄，不會自動換行；控制字元在折行前移除，後續列一律縮排，不能偽裝成 `●` 或核准詢問；`split_at` 的位置都在字元邊界，沒有使用者輸入可觸發的 panic。送給模型的內容與非終端輸出的路徑沒有改動。

範圍：沒有改 scripts／hooks，沒有備份檔或憑證。`marker.rs` 的 `user_message_shown()` 是 FR-315-02 空一列所需。驗收腳本三支同時支援新舊前綴，沒有放寬判定；swe 回報的 `SA-210.sh` #12 與 `SA-100.sh` 舊版 5 項失敗，依其說明在改動前即存在，不列為本任務缺陷。
