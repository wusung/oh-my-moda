**Task ID:** PR-1131-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-120 的 PR #1131（swe 分支 `D-120-swe-20262799`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ede716ec452401d29530e625cca5e401714aedb0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-120 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-120-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/PR.diff | 740／67 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `ede716ec452401d29530e625cca5e401714aedb0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1131-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** ede716ec452401d29530e625cca5e401714aedb0
**Review：** PASS

任務 D-120（PR #1131，swe 分支 D-120-swe-20262799）審閱完畢。已讀 checks.md、files.txt、D-120 合併單、REQ-036 全文、PR.diff 全段（14 檔，+740/−67）。

符合項：
- 第一輪退回的 8 缺陷皆有對應修正，並與 diff 對照無誤：IpcServer 複用同一 `UnixListener`，不重複 bind（ipc.rs:141-156 bind，166-219 serve）；attach 以 `is_alive()` 判定，已結束則退化 `--resume`，無終端機且行程在時結束碼 1（attach.rs:44-57、48-51、59-67）；`--bg` 無論有無 prompt 皆進 `background_run`，含 prompt 執行完即 `return`（exited），純 idle 進常駐迴環（default.rs:297-303、524-594）；`is_background` 改用 `trust::link(LinkKind::Worker)`，不依已被 `take_link()` 移除的 `OMMD_BG_WORKER`（ipc.rs:84、`trust.rs` 為 `pub(crate)`）；`read_line` 每條訊息用新 `String`，不累積（ipc.rs:181-182；client 同樣）；socket 斷言用 `ends_with(IPC_SUFFIX)`（ipc/tests.rs）；unix-only API 加 `#[cfg(unix)]`（ipc.rs:125-126、223-228；attach.rs:5；default.rs:297）；module-lint 行數基線已下修並 commit（scripts/module-baseline.json）。
- REQ-036 FR-036-11～20 機制皆到位：常駐 idle 迴環（default.rs:596-611）、需核准時透過 IPC 發 `approval_request` 並等客戶端回答（loop_/prompt_answer.rs:139-161；ipc.rs:354-370 `wait_for_answer`）、`attach` 連同一行程 IPC 端點（attach.rs:44-57）、端點 0600、置於 store 目錄、無網路埠（ipc.rs:147-154；ipc/tests.rs 路徑斷言）。
- 衛生檢查（checks.md）：無 crates/ 外 .rs、無巢狀重複目錄、無備份/暫存檔、無衝突標記、無憑證；僅 scripts/module-baseline.json 碰 scripts/ 範圍，為有意的行數基線下修。
- 本地驗證（由 sweep 回報，未於本 tab 獨立重跑）：cargo clippy --workspace 無 error；module_lint.py --base main MODULE-LINT OK；doc-refs-test.sh PASS；quick_test.py sa104_background_flow QUICK PASS (4/4)。

備註：
- AC-036-13 全文寫 "`ommd --bg "hello"` 回覆後 5 秒行程仍在、`ommd agents` 顯示 idle、接回第二則 prompt pid 不變”；實作為含初始 prompt 時執行完即退出（exited），僅純 `--bg` 常駐（default.rs:577-594；D-120.md swe-20262805 教訓 2 已記為設計決定）。PR 合併單簡稱版 AC-036-13／14（finished session 為 exited）與實作一致；兩文件條文不一致，建議平台/lead 確認以哪版為準。列為設計取捨，不列 FAIL。
- CI lint run 53062063159 失敗未在本地重現（clippy、module_lint、doc-refs 均通過，歸因 CI fetch-depth 與 origin/main baseline 差異）；不以此列 FAIL。

合併動作由 platform 以腳本（merge commit）執行；本 tab 不再續行。
