**Task ID:** PR-804-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-187 的 PR #804（swe 分支 `D-187-swe-20262397`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d556a9766771c3cae424c14e262a2d92219ff797
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-187 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-187-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/PR.part-01.diff | 1385／37 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `d556a9766771c3cae424c14e262a2d92219ff797`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-804-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d556a9766771c3cae424c14e262a2d92219ff797
**Review：** FAIL

- D-187｜實作缺陷｜SIGTERM 不再關閉 MCP stdio 伺服器（刪掉 D-036 既有行為）。`active_registry.rs` 的 `trap_term` 由 `main.rs:106`（`proc_privacy::start`）在最早時點安裝 SIGTERM 處理函式；`oh-my-moda-mcp/src/child_registry.rs:174-187` 的 `install_signal` 只在原處置為 `SIG_DFL` 時安裝，因此 Linux 上登記成功後永遠跳過 SIGTERM。重現：設定一個忽略 stdin EOF 與 SIGTERM 的 stdio MCP 伺服器（`oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py stubborn`），啟動互動模式或 `ommd -p`，連線後對 ommd 行程送 `kill -TERM`。修改前：`on_signal` 執行 `shutdown_all`，伺服器被結束。修改後：`cleanup::on_signal` → `on_term` → `SIG_DFL` 後結束，`shutdown_all` 未執行（`atexit` 不因訊號執行），伺服器殘留。

摘要：以上為靜態追蹤結果（本審查只讀，未實跑）。啟動順序已核對：`default.rs:145`／`interactive.rs:88` 的 `register_mcp_tools` 早於 `attach_history` 的 `cleanup::install`，所以修改前 `child_registry` 裝得上 SIGTERM。既有的 `shutdown_test.rs` 直接使用函式庫，不經 ommd 的 `main`，CI 全綠測不到。修正後需補一個經由 ommd 執行檔的 SIGTERM 回歸測試（stubborn 伺服器）。SIGINT、SIGHUP 不受影響。

**備註：**
- `proc_guard.py` 檔頭假設 ommd 的 environ 可讀，本 PR 之後不可讀：argv 不含絕對路徑的常駐 ommd 會成為「無證據」並涵蓋全部路徑，`wt-cleanup.sh`、`tmp_gc.py` 在其存活期間全部 KEEP（偏安全側，但清理停擺），建議交 lead 確認。
- `prune_stale` 會刪掉讀起來無法解析的登記檔：`fail_closed` 寫入的 `unparseable` 標記會被下一個啟動的 ommd 清除；另一個 ommd 在 `fs::write` 截斷與寫入之間讀到空檔時，也會刪掉存活行程的登記。建議以暫存檔加 rename 寫入，且 pid 存活時不刪。
- 以不同 `HOME`／`XDG_STATE_HOME` 啟動的 ommd（例如驗證沙盒）登記在別處，清理腳本讀不到，此時只剩 `proc_guard` 的證據判定。
- `docs/changelog.md` 依規定只由 PM 寫入，本 PR 直接新增「未發布」段。
- `wt_target_gc.py`、`wt_sweommd.py`、`sandbox_gc.py` 未改，PR 說明已列出並待 lead 裁定，本次不列缺陷。
