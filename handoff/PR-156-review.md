**Task ID:** PR-156-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-020 的 PR #156（swe 分支 `D-020-swe-20261387`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 96e2b1691d6c4e9a8dc45c550cf2fc323259154c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-156/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-020 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-020-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-156/PR.diff | 203／14 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-156/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-156/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `96e2b1691d6c4e9a8dc45c550cf2fc323259154c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-156-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 96e2b1691d6c4e9a8dc45c550cf2fc323259154c
**Review：** PASS

審查範圍：PR #156（D-020-swe-20261387）main..HEAD diff，共 6 檔 +203/−14。新增 docs/notes/swe/D-020.md（swe 筆記、與任務相關）；修改 crates/oh-my-moda-cli/src/interactive.rs（read_line 換為 line_input::next_stdin_line，並呼叫 enable_iutf8）、lib.rs（新增 pub mod line_input）；新增 line_input.rs、line_input/tests.rs、tests/d020_invalid_utf8.rs。未動到 scripts／hooks／.claude／.github／AGENTS.md；無 crates/ 外的 .rs、無巢狀重複目錄、無備份暫存檔、無衝突標記、無憑證。

驗收條件：非法 UTF-8 輸入於 TTY 不終止 session，以錯誤提示續行；非 TTY 與讀取錯誤維持 exit 1 並輸出「Error reading input」。interactive.rs 的 classify() 在 TTY 下回傳 NextLine::Skip 並由 invalid_utf8_warning() 寫入 stderr 提示，非 TTY 下轉為 Err(InvalidData) 由 next_stdin_line 列印並 exit 1；read_raw_line 用 ? 傳播 io::Error，InvalidUtf8 回報用 from_utf8_lossy，不會因編碼錯誤 panic；EOF 與讀取錯誤分支行為與既有不變。以上有 unit test 與非 TTY 整合測試覆蓋，符合 D-020 驗收條件第 4 點。cargo check / cargo test / module_lint 由合併腳本另行判定，本審查不重跑；程式碼層面已確認依賴皆存在（libc 為 workspace 依賴、binary 目標為 ommd、render::interactive()/prompt_and_footer 存在、clap 的 --interactive/--prompt-suggestions 存在），無明顯正確性 bug，亦無刪除既有行為或與任務無關的改動。

觀察（不阻礙合入，供平台參考）：合併單宣稱 scripts/module-baseline.json 互動迴圈基準由 311 調為 298，但該檔不在本次 files.txt / PR.diff 內，與本審查範圍無關；合併單括號內「本次未改動 interactive.rs 與 line_input.rs 邏輯」與 diff 不符，但實際行為符合驗收條件，屬合併單敘述不準，非程式缺陷。本 PR 未主張新 REQ 編號，diff 中 REQ-037／FR-154-04／NFR-154-04 僅為既有註解，無需求追蹤缺口。

建議平台以 merge commit 合入 main。
