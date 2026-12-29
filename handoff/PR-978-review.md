**Task ID:** PR-978-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-317 的 PR #978（swe 分支 `D-317-swe-20262619`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a32e156bb4aabd104557e551b1f8a161b71152aa
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-978/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-317 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-317-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-978/PR.diff | 599／56 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-978/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-978/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `a32e156bb4aabd104557e551b1f8a161b71152aa`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-978-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a32e156bb4aabd104557e551b1f8a161b71152aa
**Review：** PASS

全部讀完 12 改檔（599＋／56－）。改動符合 D-317 合併單所述做法：
- `proc_tree.rs` 新增：`parse_stat`（從最後一個 `)` 切欄位，不 panic）、`descendants`（跨群組子孫，排除群組內/ pid 0,1/ ommd 自己）、`alive`（核對 start_time 與非 Z 狀態）、`Tree::capture`（第一個訊號前取快照）、`grow`（輪詢時加入新產生子孫）、`signal`（只對身分相符且存活者送訊號）。
- `proc_group.rs`：`stop_group`/`stop_groups`/`terminate_tree` 統一抽成 `stop_trees`（快照→全群組 SIGTERM→共用 GRACE→每輪 `reap()` 回收子行程避免殭屍→`grow()` 加新子孫→超時送 SIGKILL；子孫由 `Stopping::Drop` 送 SIGKILL）。
- `tasks.rs`：無 runtime 分支改呼叫 `kill_tree_now`（pub(super)）；`cleanup.rs`：`stop_all_registered` 先 capture tree，輪詢 `grow`，超時後 `tree.signal(SIGKILL)`。
- 未改 `signal_stop_all`，已知限制已在筆記與 `docs/usage.md` 註明；非 Linux `proc_tree` 回傳空清單維持現行行為。

測試：proc_tree 7 項、proc_group descendants 6 項（`proc_` 16、`bash` 117 通過）、d317_timeout_orphan 2 項（CI 已顯示 d317_ 2、d217_ 13 通過）。checks.md 自動檢查全部清（無巢狀目錄、備份暫存檔、衝突標記、scripts/hooks/.claude/.github/AGENTS.md 改動、資源路徑、憑證）。

無可重現缺陷、未達成驗收條件、安全或資料遺失問題，不列 FAIL。

備註：
- `signal_stop_all`（訊號處理路徑）維持不變，只對已登記群組送訊號；timeout/setsid 建立的孤兒行程由該路徑不處理，為已知限制並已記錄。
- 非 Linux 平台 `proc_tree` 回傳空清單；Windows `taskkill /T` 不改。
- `Tree::capture` 必須在第一個訊號前呼叫，`stop_all_registered` 與 `stop_trees` 均已符合；Drop 路徑對已結束子孫送 SIGKILL，kill 失敗靜默忽略，無害。
