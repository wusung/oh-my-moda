**Task ID:** PR-305-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-026 的 PR #305（swe 分支 `D-026-swe-20261676`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f69d92fff836078caa4a13faf235c00808c544ce
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-305/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-026 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-026-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-305/PR.diff | 270／21 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-305/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-305/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f69d92fff836078caa4a13faf235c00808c544ce`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-305-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f69d92fff836078caa4a13faf235c00808c544ce
**Review：** PASS

摘要：D-026 三 commit 均為 session 與工作樹 task 對應修正。session 寫入時記錄 `task`（`task_from_cwd`，`#[serde(default)]` 舊資料相容）；`most_recent_for_cwd` 與 `--resume` 同名解析皆經 `task_compatible` 過濾；`load_or_create`（非新建）與 `load_existing` ×2 呼叫 `require_task_match`，不符則 exit(2)，fail-closed。新增 `session_task` 模組並有 10 組測試覆蓋推導、相容性、驗訊與序列化。`async_main` 將 inline 驗證抽為 `require_task_match`／`filter_task_compatible_sessions`／`remote_control_suffix` 輔助函式，回到基準以下；`module-baseline.json` 之 `async_main` 585→571 為基準下修，符合 `module_lint.py` 棘輪規則（未調高、無新增鍵）。無與任務無關改動、無備份/暫存檔、無巢狀重複目錄、無 crates/ 外 .rs、無憑證。REQ-061 為既有 fork-session 註解，與本修正無關；D-026 本身無對應 REQ 需求文件。
