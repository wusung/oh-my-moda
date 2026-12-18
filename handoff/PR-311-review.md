**Task ID:** PR-311-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-096 的 PR #311（swe 分支 `SA-096-swe-20261687`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f3ae61876e761d7523ca1f3d52b081eb61b03c1d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-311/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-096 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-096-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-311/PR.diff | 210／174 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-311/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-311/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f3ae61876e761d7523ca1f3d52b081eb61b03c1d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-311-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** f3ae61876e761d7523ca1f3d52b081eb61b03c1d
**Review：** PASS

SA-096（PR #311）審查摘要：
- 編譯缺陷修正：`handle_statusline` 原以 `format!("statusLine：{sl}")` 直接格式化 `serde_json::Value`，而 `Value` 未實作 `std::fmt::Display`，確實會導致 `cargo check --workspace --tests` 編譯失敗；改為 `serde_json::to_string(sl)?` 先序列化為 JSON 字串，正確修正該缺陷（REQ-076）。
- `/statusline` 斜線指令已註冊與實作：不帶參數顯示目前 `statusLine`；`delete|clear|remove` 移除；帶描述則產生 `statusline.sh` 並寫入 `statusLine` 區段（type=command/command/padding/refreshInterval/hideVimModeIndicator），符合 FR-076-05 與 PM 裁決的 MVP（FR-076-01 設定寫入/刪除）。
- 設定檔寫入／腳本產生邏輯從 CLI 命令遷入 `oh_my_moda_config::settings::statusline` 供 CLI 與 `/statusline` 共用，CLI 僅保留參數解析與輸出分派，行為與原實作等值（腳本權限 0o755、JSON round-trip 保留其他鍵、缺失檔為 noop、刪除時同時移除旁站腳本）。
- CLI 與 config 端的測試同步遷移並補充 `remove_status_line_missing_file_is_noop`，測試覆蓋未減少；`tempfile` 已列為 config crate dev-依賴。
- 未碰到 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外的 .rs、憑證；無與任務無關的改動。
- CI 的 build/test/lint/merge-guard 由腳本另行判定；本判定僅就程式碼審查層面給出 PASS。
