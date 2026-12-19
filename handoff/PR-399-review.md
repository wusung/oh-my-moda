**Task ID:** PR-399-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-251 的 PR #399（swe 分支 `SA-251-swe-20261838`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** fc54e52b70ae6340d785f5591f062ab640b026e1
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-399/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-251 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-251-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-399/PR.diff | 859／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-399/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-399/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `fc54e52b70ae6340d785f5591f062ab640b026e1`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-399-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** fc54e52b70ae6340d785f5591f062ab640b026e1
**Review：** PASS

SA-251（PR #399）判定為 PASS。全部項目已核對：

- 驗收條件：依 REQ-241（FR-241-01/02/03/04、AC-241-01/02/03、NFR-241-01/03）。TodoWrite 工具支援 create/list/mark_complete/remove，三種狀態（Pending/InProgress/Completed）；待辦儲存在 SessionRecord.todos（會話狀態，非外部服務）；core_system_prompt 補入「工作完成時主動建議使用者標記待辦為完成，不單獨標記」的指引（AC-241-03）；ommd todo 子命令已於 mod.rs／args.rs／dispatch.rs 三處接線，非死碼；CLI 與 agent 端 SessionRecord 欄位對齊並初始化為 None。
- 正確性：無 panic/unwrap-on-user-input、無吞掉的錯誤（錯誤皆以 anyhow 傳回給呼叫端）、無刪除既有行為（agent.rs 僅移除 docstring 與空行以符合 800 行上限）。
- 無關改動：無；未碰 scripts／hooks／.claude／.github／AGENTS.md；無備份／暫存檔、無巢狀重複目錄、無 crates/ 外 .rs（僅 docs/notes/swe/SA-251.md 筆記）、無憑證。
- lint：agent.rs 799 行 ≤ 800 行上限（本輪修正）；merge 單報告 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全通過，module-lint OK。

CI 的 build/test/lint/merge-guard 由平台腳本另行判定，不影響本 review 判定。
