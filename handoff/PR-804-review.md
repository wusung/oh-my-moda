**Task ID:** PR-804-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-187 的 PR #804（swe 分支 `D-187-swe-20262397`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ddb51dfbe714be96ecd0184ca29840f65471885b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-187 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-187-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/PR.part-01.diff | 1370／37 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `ddb51dfbe714be96ecd0184ca29840f65471885b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-804-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** ddb51dfbe714be96ecd0184ca29840f65471885b
**Review：** PASS

D-187 的 PM 驗收（執行中 ommd 的 cwd／exe 由登記保護、讀不到登記即不刪、fd 限制寫入 usage 與 changelog、R6 測試）已在 diff 中落實。前一輪指出的 cwd 登記過期，已由 EnterWorktree、ExitWorktree、`--worktree` 三個切換點改寫登記處理。更早一輪指出的 `wt_target_gc.py`、`sandbox_gc.py`、`wt_sweommd.py`，在目前 main 上已接入 `proc_guard`（讀不到且有證據涵蓋即保留）。本次只做靜態審查，未執行任何測試。

**備註：**
- `proc_guard` 的證據是啟動時快照，上述三支腳本不讀 ommd 登記；以絕對路徑啟動後再 EnterWorktree 的 ommd，其 worktree 仍可能不被涵蓋。屬 lead 2026-12-24 排除範圍與 PR-796 review 已接受的殘餘風險，建議 coordinator 讓這三支腳本也併讀 `ommd_active.py`。
- `active_registry.rs` 的 `prune_stale` 會把內容無法解析的檔案當殘檔刪除，包括存活行程的 `fail_closed` 標記；另一個 ommd 啟動時若剛好讀到 `fs::write` 截斷中的空檔，也會刪掉該登記。發生條件是寫入失敗或極短的競態，建議只在 pid 不存活時刪除，改寫採暫存檔加 rename。
- `ommd_active.py` 的 `entries()` 在 `listdir` 與讀檔之間遇到 ommd 正常結束（檔案消失）會整輪失敗關閉；建議忽略 `FileNotFoundError`。
- R7 只有 `rewrite_entry` 單元測試，沒有驗證 `cwd_observer` 接線的端對端測試。
- `docs/usage.md` 的登記路徑只寫 `~/.local/state`，未提 `XDG_STATE_HOME`。
- `d235_worktree_state.rs` 的斷言由 `home/.local/state` 不存在縮小為 `home/.local/state/ommd` 不存在。
- `docs/changelog.md` 由 swe 寫入（依 PM 裁定），屬 `pr_policy.py` 的策略面路徑，需由使用者在 GitHub 合併。
