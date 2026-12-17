**Task ID:** PR-275-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-096 的 PR #275（swe 分支 `SA-096-swe-20261604`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** df3db30c67bedfbb835eff9c729fccbb2f2d27b3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-275/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-096 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-096-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-275/PR.diff | 345／23 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-275/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-275/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `df3db30c67bedfbb835eff9c729fccbb2f2d27b3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-275-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** df3db30c67bedfbb835eff9c729fccbb2f2d27b3
**Review：** PASS

本 PR（SA-096 / PR #275，REQ-076 statusline）共 9 檔（+345/−23），全部與任務相關。新增 `commands/statusline.rs` 與 `settings/statusline.rs` 及其測試，分別實作 `ommd statusline <描述|delete|clear|remove>` 子命令和 `statusLine` 設定區段（type/command/padding/refreshInterval/hideVimModeIndicator，全部可選、安全預設），符合 FR-076-01 與 FR-076-05；寫入採 JSON round-trip，保留既有鍵且不自動修改無效 JSON，`remove_status_line` 一併移除產生的腳本，符合 AC-076-06；`effective_refresh_interval` 將小於 1 視為 1，符合 NFR-076-04。`app.rs`/`args.rs`/`commands/mod.rs` 註冊 `StatusLine` 子命令與 `run` 分支，未刪除既有子命令（checkpoint、Vim、Usage 等並存）。`docs/notes/swe/SA-096.md` 為本任務 swe 筆記，記錄三次退回（衝突、lint 基準、build 閉合）的結果／根因／教訓，屬任務相關文件。

自動檢查項目皆清：無 scripts／hooks／.claude／.github／AGENTS.md 變更；無資源類／策略面路徑；無備份暫存檔、巢狀重複目錄、衝突標記、憑證；crates/ 以外無 .rs。swe 聲稱本機 `cargo check --workspace--tests` EXIT=0、`cargo test --workspace--no-fail-fast` 全過（67 個 ok、0 失敗）、`module_lint` MODULE-LINT OK 228 未引入新違規，且 worktree 已以本機 main 合併（merge-base = main，Already up to date）；編譯／測試／lint 最終判定由 CI 與 merge-guard 腳本另行執行。

次要觀察，非缺陷，不影響判定：`args.rs` 檔尾遺失換行；unix 下 `set_permissions` 失敗靜默忽略（可能導致產出腳本不可執行）；settings 重寫會重新格式化手寫 JSON。建議於後續 PR 改，不阻合入。
