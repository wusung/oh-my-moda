**Task ID:** PR-1214-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-397 的 PR #1214（swe 分支 `D-397-swe-20262906`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1ebfc537b0cd3ea904710e550d85dc0762a94ab4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1214/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-397 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-397-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1214/PR.diff | 358／24 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1214/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1214/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `1ebfc537b0cd3ea904710e550d85dc0762a94ab4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1214-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 1ebfc537b0cd3ea904710e550d85dc0762a94ab4
**Review：** PASS

本 PR（D-397-swe-20262906，15 檔 +358/-24）核心為背景工作階段紀錄新增 `permission_mode` 欄位、啟動時寫回有效模式，並由 `attach`/`respawn` 在啟動時讀取紀錄值套用（覆蓋 `--permission-mode` 旗標與 `settings.defaultMode`，仍經 `apply_gate`/REQ-173 閘門；無法辨識則警告並回退 Manual，不採更寬鬆模式）。驗收條件均已達成：d397_ 6/6 PASS（run 53278707374）、d181_terminal_text 10/10 PASS、d248_background_worktree 20/20 PASS（head 1ebfc537b0，見 D-397-merge-platform.md）；`grep` 確認無 D397-DEBUG / `debug_log` 殘餘；`module_lint` MODULE-LINT OK；無合併衝突標記、無備份/暫存檔、無 crates/ 外 .rs、本 diff 未新增任何憑證（`docs/usage.md:4922` private-key 為既存內容，非本 PR 引入）。`apply_mode_with_notice` 在 `Absent + 無旗標` 時不呼叫 `apply_permission_mode`，該分支原即為無-op（mode None 直接 return），無行為退步。

**備註：**
- `tests/it/d114_support/mod.rs` 新增未使用變數 `abs`，會拋 rustc `unused_variables` 警告，為遺留，建議清理；不影響編譯與測試，不列為 FAIL。
- 紀錄值 `Unrecognised` 時強制回退 `Manual`，與 D-397 筆記所述「退回旗標或 defaultMode」不完全一致；現有測試未併用 `--permission-mode` 與壞值紀錄，未顯現為缺陷，列為設計取捨／需釐清，不列為 FAIL。
- `follow_log` 新增 10 秒上限，避免附會行程因背景行程長期存活而卡死；長時間作業的 attach 會停止跟隨日誌並續行 `--resume`，日誌可能與子行程交錯，屬設計取捨。
- 互動模式入口在 READO 前寫回背景工作階段紀錄，且 `PlanModeState` 的 `on_change` 會在會話中切換模式時持續寫回；子代理 clone 不攜帶回調，不寫紀錄，與設計一致。
