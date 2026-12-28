**Task ID:** PR-930-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-309 的 PR #930（swe 分支 `D-309-swe-20262553`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7f38dd73dd349d3b811568f9af367ce14dd1230f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-930/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-309 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-309-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-930/PR.diff | 60／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-930/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-930/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `7f38dd73dd349d3b811568f9af367ce14dd1230f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-930-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7f38dd73dd349d3b811568f9af367ce14dd1230f
**Review：** PASS

判定摘要：PR #930（D-309-swe-20262553）共 4 檔 60+／9−，改動皆圍繞 D-309 三項 Redo 補修：
1. `reset.rs write_settings_file`：暫存檔以 `OpenOptions::mode(mode)` 於 open 時即鎖定與原檔相同權限，消除先建檔後 `chmod` 的權限變寬空窗（0600/0640 不再經過 0644/0664），符合 NFR-067-02 原子寫入且不損毀既有設定。
2. `reset.rs yaml_has_comment`：單引號僅於純量起始位置開啟單引號模式；`don't` 內撇號不再視為分隔符，修正 `don't # 註解` 漏判而誤寫檔案，符合 FR-067-04/05。
3. `docs/usage.md` 第 1863 行：`auto-mode reset` 只動使用者層設定檔（`~/.ommd/settings.*` 優先、`~/.claude/settings.*` 後援）；`--settings` 僅指向使用者層檔案時作為重置目標，managed 與專案層不動，與 FR-067-07 及「reset 只操作使用者設定檔」一致。
4. 新增測試 `t3b_dont_apostrophe_does_not_hide_comment`：含 `#` 註解時偵測出註解、拒絕寫入、檔案不變；無註解時正常重設。

檢查項目：無 crates/ 外不可編譯 `.rs`、無巢狀重複目錄、無備份/暫存檔、無衝突標記、無 scripts/hooks/.claude/.github/AGENTS.md 變更、無資源類路徑、無憑證。REQ-067 已由 Grep 查證為相關需求，本次改動未違背其驗收條件；CI build/test/lint 與 merge-guard 由腳本另判，不在此判定內。

備註：
- `OpenOptions::mode` 於 open 時仍受 process umask 影響：0600/0640 與常見 umask 0022 結果相同；極端 umask 下會更嚴格而不會變寬，非安全問題，可下次修訂對齊。
- `docs/notes/swe/D-309.md` 中「T1–T7」與較早「T1–T8」的測試編號計數差異屬文件小錯，不影響此判定；測試結果（14 passed / 219 passed / cargo check 通過 / module_lint OK 1112）為 PR 自行聲稱，未由本 review 執行。
