**Task ID:** PR-1219-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-178 的 PR #1219（swe 分支 `SA-178-swe-20262993`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5238b03736654f53aa2400b3d62b06634a667119
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1219/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-178 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-178-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1219/PR.diff | 735／84 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1219/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1219/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `5238b03736654f53aa2400b3d62b06634a667119`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1219-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 5238b03736654f53aa2400b3d62b06634a667119
**Review：** PASS

SA-178（PR #1219，seg2a）17 個檔案、+735/−84 全部讀完，並與 handoff/SA-178-merge-platform.md 的 AC-1～AC-8 及 REQ-178 相關條文（FR-178-04/06/10）交叉核對：

- `resolve_memory_dir` 統一解析記憶目錄：`--project` > 預設導出（`<HOME>/.claude/projects/<key>/memory`）；新建目錄 0o700、既有目錄權限不變（`tool/memory_dir.rs` 417-473、`create_dir_700` 496-520；單元測試 `memory_dir/tests.rs:602-613`）。
- 連出記憶目錄的符號連結：`memory` 工具讀寫拒絕、CLI read/write/delete 與 list 略過並於 stderr 警告、自動帶入略過並警告一行；目錄內連結可用（`symlink_outside` 477-493；`auto_memory.rs` load() 守衛；`tool/memory.rs` write_memory 與 CLI `memory.rs` read/write/delete/list）。
- 專案鍵：≤200 原樣；>200 取前 200 + `-` + base36(i32 wrapping h*31+c)；`--project` 不截斷不雜湊（`project_key_for` 361-382；整合測試長鍵與 240 字元 `--project`）。
- 舊/新鍵回退：新目錄有 .md 用新；舊目錄有 .md 用舊並警告；兩者皆無用新；兩邊都有用新仍警告舊路徑；不搬移、不改名、不刪（`resolve_memory_dir` 445-470）。
- `--bare` 與 `settings.bare` 停止自動擷取，手動 `ommd memory` 不受影響（`agent.rs` 自動擷取條件，diff 新行 701）。
- `memory path` 印一行絕對路徑且不建目錄；`memory list` 不建目錄、stderr 印 `(auto memory: on|off)`（CLI `commands/memory.rs`）。
- `purge` 孤立目錄偵測同時比對舊鍵與新鍵（CLI `commands/purge.rs`）。
- sa178_seg2a_dir 11 個整合測試皆圍繞上述 AC；合併單所稱 CI QUICK PASS（11 passed, 0 failed），本審查未以「測試可能失敗」作 FAIL 理由。
- merge-guard：`handoff/` 相對 merge-base d926e81b3e 無異動；files.txt 亦無 handoff/；無衝突標記、無備份暫存檔、無 crates/ 外 .rs；未動 scripts／hooks／.claude／.github／AGENTS.md。
- docs/usage.md:4881 "private-key" 提示為既存內容（此 PR 改動在 5137 列之後），非本單引入，不列為缺陷。

備註：
- `MemoryTool::dir_from_env`（tool/memory.rs）於事後狀態已無生產程式碼呼叫點（auto_memory、protected_paths 已改呼 `resolve_memory_dir`），`pub(crate)` 未使用可能出現 dead_code 警告，不影響編譯與測試，建議 seg2b 清理或保留為擴展點。
- `resolve_memory_dir` 本身不讀 `OMMD_MEMORY_DIR`/`OMD_`（環境變數僅在 `dir_from_env` 處理）；auto_memory、block_gate、protected_paths 改用 `resolve_memory_dir` 後，設定 `OMMD_MEMORY_DIR` 不會讓這三處的記憶目錄漂移。這與 AC-1 寫出的「--project > OMMD_MEMORY_DIR > 預設」有落差，但 `OMMD_MEMORY_DIR` 已裁決為僅測試用，且未引入可重現錯誤結果，不列為 FAIL，建議 seg2b 統一時補上。
- CI FAIL `sa376_mtls::endpoint_refuses_without_a_client_certificate` 屬 SA-377，非本任務範圍，不計入本判定。

結論：建議 platform 以 merge commit 合併入 main。
