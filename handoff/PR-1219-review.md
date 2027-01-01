**Task ID:** PR-1219-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-178 的 PR #1219（swe 分支 `SA-178-swe-20262993`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c485877e1a0515d448f3c276f8127a0c0b8c12c7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1219/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-178 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-178-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1219/PR.diff | 721／84 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1219/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1219/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `c485877e1a0515d448f3c276f8127a0c0b8c12c7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1219-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** c485877e1a0515d448f3c276f8127a0c0b8c12c7
**Review：** FAIL

全單一任務 SA-178。diff 17 檔（721＋／84－）全部讀完；與 REQ-178（FR-178-04/06/10、AC-178-01/03/12）及 seg2a 驗收條件 1～6、8 對應核對。checks.md 自動項目對本 diff 無新增問題：docs/usage.md:4881 "private-key" 為既存內容（本 diff 動於 ~5137 列），未由本 PR 引入；無 crates/ 外非編譯 .rs、無巢狀重複目錄、無備份暫存檔、無衝突標記、無 scripts／hooks/.claude/.github/AGENTS.md 變動；handoff/ 已無異動，merge-guard 問題已修正；CI 所列 sa376_mtls 失敗歸 SA-377，非本任務範圍。

可重現缺陷，判 FAIL：

- SA-178｜實作缺陷｜`create_dir_700`（oh-my-moda/crates/oh-my-moda-agent/src/tool/memory_dir.rs:500-503）會無條件把**既有**目錄權限改為 0700：`std::fs::set_permissions(dir, 0o700)` 在 `builder.create(dir)?` 之後不加「是否新建」判斷直接執行，違反 seg2a AC-1「新建目錄 0o700、既有目錄權限不變」以及 PR 決定「不用 ensure_dir_700」。狀態：既存 0755 記憶目錄；輸入：對該目錄執行 `memory write`（CLI 走 cli/memory.rs `write_memory`，agent 走 tool/memory.rs `write_memory`，兩者皆呼叫 `create_dir_700`）→ 結果：目錄權限被改為 0700。自測試 `new_dir_is_0700_existing_unchanged`（oh-my-moda/crates/oh-my-moda-cli/tests/it/sa178_seg2a_dir.rs:1006-1024）斷言既有目錄 0755 保持不變，與此實作矛盾。

**備註：**
- docs/usage.md:4881 的 "private-key" 疑似憑證：第 4881 列未於本 diff 觸碰，屬既存檔案內容，非本 PR 引入；建議 platform 另行確認是否清理，不列為本 PR FAIL 理由。
- `create_dir_700` 修正方向：僅在確認為新建目錄時才 set_permissions 0o700，既有目錄不碰。
- `symlink_outside` 僅做路徑字串 `starts_with` 比對，未先解析 memory_dir 自身的符號連結（如 ~/.claude 本身為連結），極端情況可能誤判；建議 seg2b 保護規則一併審視，不列為本 PR 缺陷。
- cli `memory write` 未讀取 OMMD_MEMORY_DIR（僅 agent 端 `dir_from_env` 認舊名），seg2a 對 OMMD_MEMORY_DIR 與既有目錄權限行為在 CLI 端缺乏直接測試覆蓋；建議補針對 agent 端 MemoryTool 的測試。
