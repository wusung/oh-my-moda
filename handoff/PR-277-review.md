**Task ID:** PR-277-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-098 的 PR #277（swe 分支 `SA-098-swe-20261608`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 599952e7876e7f43f5863034b2c3d334e5b329c1
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-277/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-098 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-098-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-277/PR.diff | 806／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-277/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-277/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `599952e7876e7f43f5863034b2c3d334e5b329c1`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-277-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 599952e7876e7f43f5863034b2c3d334e5b329c1
**Review：** FAIL
- SA-098｜實作缺陷｜scripts/module-baseline.json 將 `interactive.rs::interactive_loop` 基準由 277 下修為 270，但 interactive.rs 未被本 PR 異動；module_lint compare 會以實測 277 > 基準 270 判定新違規（`python3 -I scripts/py/module_lint.py` 回傳 exit 1），違反驗收「LINT_EXIT=0，未引入新違規」。baseline 動作限於 settings.rs 1529→1519，interactive_loop 一項應還原。
- SA-098｜實作缺陷｜`modifier_flags` 將 `meta` 修飾鍵映射到 alt 旗標（crates/oh-my-moda-config/src/settings/keybindings.rs），與 `KeySeq.meta` 文件（cmd／win）及 `cmd|command|super|win` 分支矛盾，導致 `meta+x` 與 `cmd+x` 不等价；應將 `meta` 歸入 meta 旗標分支。
- SA-098｜實作缺陷｜保留鍵僅發警告仍寫入索引（`KeybindingsIndex::build` 命中保留鍵後未 `continue`），違反 FR-078-05／AC-078-04「保留鍵不得被綁定、以保留鍵行為為準」；應略過該綁定並僅保留警告。
- SA-098｜需求待釐清｜AC-078-06 規定 `ctrl+ k`「被解析為 chord 並警告」，實作因 `split_whitespace` 導致該鍵解析失敗（invalid_key、略過），且 `has_plus_space` 警告分支在成功解析後不可達；行為與警告分類與需求不符，請釐清預期並調整。

其餘項目（`$schema`/`$docs`、null 解除綁定、未知 context/area 動作略過並警告、O(1) 雜湊索引、chord 與修飾鍵大小寫不敏感等）與 REQ-078 大致相符。另 `run()` 解析失敗呼叫 `exit(1)` 且訊息稱「已退回預設綁定」而未實際回退，與 NFR-078-02 語意不符，建議一併修正。請於原分支修正後重推，再執行 `cargo check --workspace --tests`、`cargo test --workspace --no-fail-fast` 與 `python3 -I scripts/py/module_lint.py`。
