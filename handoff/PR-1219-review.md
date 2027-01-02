**Task ID:** PR-1219-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-178 的 PR #1219（swe 分支 `SA-178-swe-20262993`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 256dcc8f760de80f1548159b895ce218a2a3f345
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1219/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-178 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-178-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1219/PR.diff | 749／84 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1219/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1219/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `256dcc8f760de80f1548159b895ce218a2a3f345`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1219-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 256dcc8f760de80f1548159b895ce218a2a3f345
**Review：** PASS

SA-178 seg2a 單一任務，八項驗收條件已在 PR.diff 中逐一覆核並全數符合：`resolve_memory_dir` 單一記憶目錄解析器，優先序 `--project` ＞ `OMMD_MEMORY_DIR`（`lookup_env` 含 `OMD_` 舊名）＞ `<HOME>/.claude/projects/<key>/memory`；`create_dir_700` 僅新建目錄設 0o700，既有目錄權限不變；連出記憶目錄的符號連結：`memory` 工具讀寫拒絕、`auto_memory` 會話帶入略過並寫 stderr 警告，目錄內連結仍可用；專案鍵以 UTF-16 代碼單元編碼，≤200 原樣，＞200 取前 200＋`-`＋base36（i32 wrapping h*31+c，i32::MIN 尾碼 zik0zk，不 panic），`--project` 傳入鍵不截斷不雜湊；舊／新鍵回退（新目錄有 .md 用新的；否則舊目錄有 .md 用舊的並警告；兩者皆無用新的；兩邊都有用新的仍警告舊路徑；不搬移、不改名、不刪）；`--bare` 與 `settings.bare` 皆停止自動擷取；`memory path` 印絕對路徑不建目錄，`memory list` 不建目錄且 stderr 印 `(auto memory: on|off)`；purge 孤立目錄偵測同時檢查舊鍵與新鍵。三處專案鍵導出（`ommd memory`、`MemoryTool`、`MEMORY.md` 注入）已共用 `memory_dir` 函式，符合 FR-178-04。REQ-178 seg2a 範圍外的 `sa376_mtls` CI FAIL 已裁決歸 SA-377，不動程式碼，PR 說明與 docs/notes/swe/SA-178.md 筆記已敘明歸屬。

diff 為純 seg2a 範圍：無 scripts／hooks／.claude／.github／AGENTS.md 異動、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 crates/ 外的 .rs；docs/usage.md:4881 的 private-key 樣式命中為既有內容、不在本次 hunks 內，不列為問題。依 merge platform 所載，head 256dcc8f76 已對 `quick_test.py check oh-my-moda-agent` 與 `sa178_seg2a_dir`（11 passed）QUICK PASS，故不以「測試會失敗」作為 FAIL 理由。

**備註：**
- `block_gate.rs` 與 `protected_paths.rs` 的 `memory`／`MemoryTool` 匯入已隨用處移除同步改為 `memory_dir`，無無效引用；此一點已在 diff 內直接可見，非後續補救。
- 未於本次 review 獨立執行 module_lint（MODULE-LINT OK 1688），該判斷交由 CI/lint 腳本；新增 `.rs` 均在行數上限內（memory_dir.rs 184 行；memory_dir/tests.rs 與 sa178_seg2a_dir.rs 為獨立測試檔，非 src/ 內 inline tests）。
- `MemoryTool::dir_from_env` 在本 PR 後已無呼叫者，僅保留定義，可能出現 dead_code 警告，非編譯錯誤，不影響判定。
