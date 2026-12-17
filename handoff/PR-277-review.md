**Task ID:** PR-277-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-098 的 PR #277（swe 分支 `SA-098-swe-20261608`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 9ab9fdc76b28580a8e4fc6e61df22c8d482cbed0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-277/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-098 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-098-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-277/PR.diff | 847／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-277/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-277/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `9ab9fdc76b28580a8e4fc6e61df22c8d482cbed0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-277-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 9ab9fdc76b28580a8e4fc6e61df22c8d482cbed0
**Review：** PASS

審查摘要：SA-098（PR #277，head 9ab9fdc7）實作 `ommd keybindings` 子命令與 `KeybindingsIndex` 解析/驗證索引，對應 REQ-078。`settings.rs` 將原 `KeybindingsSettings`（HashMap 結構）重構為 `pub mod keybindings;` + re-export，新結構支援 `$schema`/`$docs` 與 `bindings: [{ context, bindings }]`，符合 FR-078-01；全棧未見其他引用舊結構的程式碼，無編譯相容風險（`Deserialize`、`HashMap` import 在 settings.rs 中仍被其他程式碼使用，無未使用匯入）。`commands/keybindings.rs` 的 `run()` 檔案不存在則寫預設範本，存在則解析並逐條列出警告；解析失敗僅 `eprintln!` 並續行，不 `exit(1)`，符合 NFR-078-02；已接線 `app.rs`/`args.rs`/`commands/mod.rs`。`settings/keybindings.rs`：`modifier_flags` 將 `meta` 正確歸入 `meta` 旗標（與 `KeySeq.meta` 一致）；`KeybindingsIndex::build` 命中保留鍵後 `continue`（保留鍵不入索引）；`has_plus_space` 警告在解析成功前發出並正常化為 chord（`ctrl+ k` 可達警告），符合 AC-078-04/06；保留鍵、未知 context/action、重複綁定皆發警告並僅略過該 binding，不使整檔失效（FR-078-05/06，NFR-078-02）；以 `HashMap` 雙層索引達 O(1)（NFR-078-01）。`scripts/module-baseline.json` 僅 `settings.rs` 基準 1529→1519（工具實測值），`interactive_loop` 已還原主線值 277，未調高任何基準，未引入新違規；MODULE-LINT OK 220、exit 0。測試新增 `commands/keybindings/tests.rs` 與 `settings/keybindings/tests.rs`，涵蓋預設範本、警告/entries、重複綁定、保留鍵、未知 context/action、chord 解析、`command:` 動作、大小寫不敏感等。`docs/notes/swe/SA-098.md` 補寫 2026-12-17 swe-20261628 節，敘述結果、根因、教訓。

先前四輪回報的實作缺陷（`modifier_flags` meta 映錯修飾鍵；保留鍵命中後無 `continue` 仍入索引；`ctrl+ k` 的 `has_plus_space` 警告不可達；`run()` 解析失敗仍 `exit(1)`；baseline 誤將未異動的 `interactive_loop` 由 277 下修為 270）皆於本分支已修正。

本機驗收（提交方自行實測）：`cargo check --workspace --tests` EXIT=0；`cargo test --workspace --no-fail-fast` 僅 `sa201_paste_collapse` 環境失敗（與 main 相同，非本任務造成，不在修正範圍）；`python3 -I scripts/py/module_lint.py --base main` exit 0；commit 訊息含 SA-098。

判定：PASS，建議合入 main。
