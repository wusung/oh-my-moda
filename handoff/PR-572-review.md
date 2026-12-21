**Task ID:** PR-572-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-067 的 PR #572（swe 分支 `D-067-swe-20262143`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d5d662ce66f17814746a03a00fff9017f91e9100
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-572/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-067 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-067-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-572/PR.diff | 186／24 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-572/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-572/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d5d662ce66f17814746a03a00fff9017f91e9100`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-572-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

D-067：靜態審查通過。classify_tool 新增 ReadOnlyOutsideWorkingDirs 分支（read/glob/grep 目標經 scope::within_working_directories 與 cwd 比較，範圍外貼回正規化路徑；模式與 D-066 classify_file_edit 同一寫法）；decide 的 RuleDecision::Unmatched 分支抽出為純函式 decide_unmatched，Manual/AcceptEdits/Plan 下 ReadOnlyOutsideWorkingDirs 回 Prompt（附目標路徑，與 CC 預設提示文案一致）、ReadOnly 維持 Allow、Auto 維持 Allow（REQ-289 OQ-5：唯讀不限 cwd 放行）、DontAsk 回 Deny、BypassPermissions 回 Allow；deny/ask 規則仍在 Unmatched 之前求值，故「deny 規則在所有模式優先」不變（FR-153-04）。accept_edits_decision 同步補 ReadOnlyOutsideWorkingDirs → Prompt，AcceptEdits 行為與 Manual 對齊。--help PERMISSIONS 段已同步改寫 default/acceptEdits/plan 邊界、auto 維持放行、deny 優先（D-067 AC）。新增測試：decide 矩陣（Manual/AcceptEdits/Plan 範圍外唯讀回 Prompt、Auto 放行、cwd 內唯讀放行）移至 scope/tests.rs，並補 read/glob 範圍內外分類測試；permission/tests.rs 回到 baseline（矩陣測試不再塞入該檔），decide 回到 108 行，符合 module_lint 上限（作者已以 CI 同指令 module_lint.py --base 實測 OK，cargo check/test 0 失敗；此兩項由 CI 腳本另判）。無未命題改動、無 scripts/hooks/.claude/.github/AGENTS.md 觸及、無 .rs 於 crates/ 外、無巢狀重複目錄、無備份暫存檔、無憑證。REQ-153 矩陣（Manual/default、acceptEdits、plan 邊界；deny 優先）與 REQ-289 OQ-5 Lead 裁決（auto 唯讀放行）均滿足。

**Head：** d5d662ce66f17814746a03a00fff9017f91e9100
**Review：** PASS
