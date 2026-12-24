**Task ID:** PR-717-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-209 的 PR #717（swe 分支 `D-209-swe-20262327`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 14fc32d23e003629e391e09b17bee59553a43c2c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-717/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-209 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-209-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-717/PR.diff | 547／175 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-717/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-717/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `14fc32d23e003629e391e09b17bee59553a43c2c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-717-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 14fc32d23e003629e391e09b17bee59553a43c2c
**Review：** PASS

摘要：完整 diff 已讀完，並對照 worktree 的 `hook.rs`、`http.rs`、`interrupt.rs`、`path_rules/normalize.rs`。本輪只讀碼，沒有執行測試；測試結果以 CI 為準。

L1：有 `args`（含 `[]`）時以 `Command::new` 直接執行，每個元素各為一個參數；只代換 `${CLAUDE_PROJECT_DIR}`，單次掃描，代換後不拆分。沒有 `args` 時仍為 `sh -c`，空白 `command` 照舊略過。符合 FR-311-08 與 AC-311-07 的設定檔部分。

L2、L3：三個事件共用 `run_hook_command()`。型別錯誤（含 `null`）與無法啟動都回傳 `Failed`，不會退回只執行 `command`；PreToolUse 的 `onFailure: "block"` 會擋下。型別錯誤不影響同檔其他設定，警告只含型別與索引，不含內容。

L4、L5：stdin、金鑰移除、程序群組在 `spawn.rs` 共用，心跳與逾時沿用原路徑。決策部分未改動。刪除的測試只有 D-201 的暫時警告，與派工單第 7 點及原檔頭清單一致；程式碼中沒有殘留引用。

非阻擋備註：ommd 不提供 `CLAUDE_PROJECT_DIR` 環境變數，usage.md 已寫明，屬 SA-348 的 FR-311-06。`docs/` 兩個檔案都與任務相關；沒有改到 scripts 或 hooks 設定，也沒有備份檔或憑證。
