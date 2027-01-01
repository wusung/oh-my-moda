**Task ID:** PR-1173-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-426 的 PR #1173（swe 分支 `D-426-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2f1bbe3e05420fa3187fa34027af5a888ac0593f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1173/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-426 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-426-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1173/PR.diff | 125／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1173/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1173/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2f1bbe3e05420fa3187fa34027af5a888ac0593f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1173-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2f1bbe3e05420fa3187fa34027af5a888ac0593f
**Review：** PASS

判定說明：D-426 只修正 PR #1173 與 main 的合併衝突（main 作為合併提交第二父，分支與目前 main 乾淨合併），並將 `~/.local/state/ommd/worktrees`、`settings` 兩個狀態目錄的沙箱佔位從預設 `Mark::Json`（佔位成內容為 `{}` 的一般檔，主機端寫入失敗）改為 `Mark::Dir`（唯讀目錄掛載，空目錄於最後一個持有者離開時刪除、有檔案則保留），與 `policy.rs`/`mounts.rs` `read_only` 行為一致，符合 REQ-189 FR-189-17（`$HOME/.local/state/ommd/worktrees`，沙箱內一律唯讀）。新增單元測試三則（d426_state_directories_are_held_as_directories、d426_missing_parents_are_removed_afterwards、d426_only_a_leftover_placeholder_file_is_removed）與整合測試 d426_sandbox_state_dirs（無 bwrap 時 SKIPPED），並在 `main.rs` 依字母序註冊模組。`docs/notes/swe/D-426.md` 僅為合併衝突修正筆記，不影響建置。未見明顯正確性 bug、刪除既有行為、與任務無關的改動、scripts/hooks 變更、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、或憑證。符合驗收條件（CI 已顯示 d426_ QUICK PASS）。

備註：
- CI 結果未能在本會話獨立重跑（無網路/建置工具權限），以驗收條件所載 GitHub Actions run 53076374572 的 QUICK PASS 聲明為準；若該 run 實際非綠燈，應由合併腳本在 merge-guard 時攔截。
- `d426_sandbox_state_dirs` 依賴真實 bwrap，無法使用時會印出 SKIPPED，不算阻塞。
