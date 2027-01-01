**Task ID:** PR-1219-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-178 的 PR #1219（swe 分支 `SA-178-swe-20262993`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 03d17e540473f2d2efed7f63a1639eca8ff1b061
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1219/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-178 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-178-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1219/PR.diff | 743／84 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1219/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1219/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `03d17e540473f2d2efed7f63a1639eca8ff1b061`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1219-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 03d17e540473f2d2efed7f63a1639eca8ff1b061
**Review：** PASS

SA-178 seg2a 實作符合合併單驗收條件：`resolve_memory_dir` 統一解析（`--project` > `OMMD_MEMORY_DIR` > `<HOME>/.claude/projects/<key>/memory`，`--project` 不截斷不雜湊）；長專案鍵 >200 取前 200 + `-` + base36（i32 wrapping `h*31+c`，UTF-16 code unit，非 `[A-Za-z0-9]`→`-`）；新建目錄 0o700、既有目錄權限不變（`create_dir_700` 僅新建設權限）；連出記憶目錄的符號連結讀寫拒絕、帶入略過並寫 stderr 警告，目錄內連結可用；舊/新鍵回退以 `.md` 檔是否存在判斷，不搬移不改名不刪；`memory path` 印絕對路徑不建目錄、`memory list` 不建目錄且 stderr 印 `(auto memory: on|off)`；purge 孤立目錄偵測同時檢查舊鍵與新鍵；`--bare` 與 `settings.bare` 皆停止自動擷取，手動 `ommd memory` 不受影響；scratchpad 專案鍵改用共用 `memory_dir::project_key_for`（Windows hash16 分支不動）。`project_key_for_non_ascii` 測試期待值已改為 6 個 `-`，CI QUICK PASS；merge-guard `handoff/` 已還原至 merge-base，本 PR 無 handoff/ 異動。

無可重現的正確性缺陷、無刪除既有行為、無與任務無關的改動、無憑證（usage.md:4881 的 private-key 僅為文件範例內容，非實際憑證，自動檢查已標註不算問題）、無合併衝突標記、無 crates/ 外 .rs。

**備註：**
- `old_project_key_for` 用 Unicode scalar（`chars()`）而 `project_key_for` 用 UTF-16 code unit；非 BMP 路徑（如 emoji）下舊/新鍵可能不一致，影響 fallback 判斷，屬設計取捨，非本 PR 缺陷。
- `resolve_memory_dir` 本身不讀 `OMMD_MEMORY_DIR`，env 覆寫由 `MemoryTool::dir_from_env` 分層處理；`--project` 與 env 優先序在 CLI 與 agent 端分開實作，延續現有分層設計。
- AC-178-06（autoMemoryDirectory）、AC-178-07（blockReadsOutsideWorkingDirectories）、AC-178-10（MEMORY.md 超限回錯）與 `modified` 欄位、原子寫入等屬 seg2b/seg2c，合併單已標註「還沒做（第 2 段 B、C）」，不在本 PR seg2a 範圍，不列為未達成。
- `i32::MIN` 雜湊尾碼：`unsigned_abs()` 對 `i32::MIN` 不會 panic（回傳 2^31），與合併單筆記及 CC 2.1.358 實測一致；註解「不用 abs()」係指不用 `i32::abs()`。
