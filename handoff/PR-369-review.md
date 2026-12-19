**Task ID:** PR-369-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-118 的 PR #369（swe 分支 `SA-118-swe-20261796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4cad73f857a0c7ff232f545089cf15bb587e959d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-369/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-118 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-118-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-369/PR.diff | 318／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-369/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-369/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `4cad73f857a0c7ff232f545089cf15bb587e959d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-369-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 4cad73f857a0c7ff232f545089cf15bb587e959d
**Review：** PASS

判定摘要：PR #369（SA-118，head 4cad73f857a0c7ff232f545089cf15bb587e959d，commit 4cad73f85 與 f988b6f07 均含 Task ID SA-118）實作 REQ-109 `Interrupt` hook event，並補交 docs/notes/swe/SA-118.md 修正筆記。變更限於 oh-my-moda-hooks crate 與 ommd CLI 的 `hooks` 子命令；未觸碰 scripts／hooks、備份暫存檔、巢狀目錄、crates/ 外的 .rs，亦無憑證或與任務無關的改動。

核對結果：
- REQ-109 / AC-109-06：`Interrupt` 事件註冊機制與 `run_interrupt` 已實作（fail-open，恆回傳 `InterruptDecision::Allow`，失敗僅以 stderr 警告，不阻斷亦不恢復已中斷的 turn，符合 FR-109-07）；payload 含 `hook_event_name`/`session_id`/`cwd`/`source`（person 帶 optional channel、session 帶 source_session 或 "unknown"、system 帶 reason 或 "unknown"，符合 FR-109-03～06），`scratchpad_dir` 與 REQ-197-06(a) 對齊。
- `ommd hooks` 輸出與程式碼文件已列出 `Interrupt` 並說明 person/session/system 語義（AC-109-06 等效說明）；`InterruptSource`/`InterruptDecision` 已從 lib.rs 公開（FR-109-08 型別定義）；hook.rs 文件已將 Interrupt 加入支援事件清單。
- 新增 interrupt/tests.rs 7 個單元測試，覆蓋無註冊鉤子、三種來源 payload、exit 2/非零退出不阻斷、scratchpad_dir 轉發。
- 可編譯性：hook.rs 現有上下文與 diff 吻合；`run_hook_command`、`HOOK_TIMEOUT`、`settings`、`HookOutcome`、`non_empty`、`format_hook_failure` 已改為 pub(crate) 供 interrupt.rs 使用；dispatch.rs 已補 `Commands::Hooks` 分支，match 保持詳盡；settings 欄位皆為 pub，與 merge 單所述本機 check/test/module_lint 通過一致。
- CI lint 失敗項（run 50437952540，job=lint）未給出具體項目，clippy 僅於 CI 執行，本機無法重現；該資訊已落在 SA-118 swe 筆記的根因說明中，不構成本 diff 的實作缺陷，合併後 lint 由合併腳本另行判定。

無實作缺陷，無需釐清需求，建議 PASS，合入 main。
