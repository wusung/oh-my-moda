**Task ID:** PR-208-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-081 的 PR #208（swe 分支 `SA-081-swe-20261486`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** bb795d5494e3fbba5b1ab401a38e3c806f036926
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-208/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-081 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-081-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-208/PR.diff | 449／189 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-208/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-208/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `bb795d5494e3fbba5b1ab401a38e3c806f036926`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-208-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** bb795d5494e3fbba5b1ab401a38e3c806f036926
**Review：** PASS

SA-081：`--fork-session` 與 `--resume <id|name>` / `--continue` 併用時，將 `app.rs` 四處重複的分叉區塊合併為 `fork_session` 與 `fork_copy_history` 兩個助手；歷史透過 `read_history` 讀取並持久化寫入新會話 `.messages.jsonl`（原僅寫入記憶體緩衝，新會話啟動時讀到空檔，違反 FR-061-03）；`--resume <name>` 唯一命中分支也補上分叉邏輯（原未分叉，違反 FR-061-01）；未搭配 `--resume`/`--continue` 時印出 `Warning: --fork-session has no effect without --resume or --continue` 且不分叉（FR-061-04）。新會話寫入新 `session-id.json` 與新歷史檔，原會話檔案僅被讀取不被改寫（FR-061-02/05）；`SessionStore::default_dir()` 與 `store.messages_path` 目錄一致。新增 `tests/fork_session.rs` 三測分別驗證 AC-061-01（新 ID 與 A+B 歷史）、AC-061-02（原會話不含分叉內容）、AC-061-03（單獨使用警告且不分叉），以本地 mock API 與隔離目錄執行，不碰真端點／憑證。`docs/notes/swe/SA-081.md` 為任務備註；`scripts/module-baseline.json` 僅下修 module-lint 基準（app.rs::async_main 751→585、interactive_loop 289→277），與代碼同一 commit。未碰到 scripts／hooks／.claude／.github／AGENTS.md 策略路徑；無備份／暫存檔、無衝突標記、無憑證；merge 平台單所述 cargo check / cargo test / module_lint / task_guard 均通過。符合 REQ-061 與 AC-061-01／02／03，建議合入 main。
