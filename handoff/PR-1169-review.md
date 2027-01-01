**Task ID:** PR-1169-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-428 的 PR #1169（swe 分支 `D-428-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 72a3a8c2fc051e6f1d4eb41a9e29d3103a96ee83
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1169/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-428 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-428-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1169/PR.diff | 295／77 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1169/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1169/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `72a3a8c2fc051e6f1d4eb41a9e29d3103a96ee83`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1169-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 72a3a8c2fc051e6f1d4eb41a9e29d3103a96ee83
**Review：** PASS

判定摘要：
PR #1169（D-428，head 72a3a8c2fc）係 `merge main` 解決與 main 的測試註冊衝突，並落實 D-428 防護：資料夾內偽造的 `.git` 不得將記憶導向別的專案。六檔異動皆在任務範圍內；無衝突標記、無備份/暫存檔、無 scripts/hooks/AGENTS.md 異動、無新增憑證、無 crates/ 外的 .rs。

程式正確性：
- `oh-my-moda/crates/oh-my-moda-agent/src/tool/memory.rs`：`memory_root()` 改委派 `oh_my_moda_config::trust::trust_unit(cwd)`。`trust_unit` 僅在 `.git` 為一般檔案時才遵循 `gitdir:`，並要求主 checkout `.git/worktrees/<名>/gitdir` 反向指回該 worktree；符號連結與偽造的 `commondir` 不會跨專案，無 `.git` 時以 `cwd` 為根。與 memory.rs 註解 Rule 1 及 trust/git_root.rs 實作逐項一致（已對照 worktree 版原始碼）。
- 對照：真實 worktree 與 repo 子目錄共用記憶目錄，符合 REQ-178 FR-178-04、AC-178-02／03。
- 新增 `tests/it/d428_forged_gitfile.rs` 4 項測試（偽造 gitdir、竊用 worktree 紀錄、symlink `.git`、真實 worktree 對照）；CI run 53104232855 QUICK PASS，4 項通過。
- `tests/it/main.rs`：衝突標記已移除；d420 與 d428、sa369/sa384/sa415 註冊並存，僅增分隔註解行。

驗收條件：分支與 main 無衝突（checks.md 衝突標記：無）；d428_forged_gitfile QUICK PASS（run 53104232855）。CI run 53075759631 的 d163 失敗位於不同測試檔，與 D-428 改動非同一檔，PR 說明已註明不做原因，不列為本 PR 失敗理由。

REQ 對齊：docs/usage.md 增註 worktree 記憶共享（對應 SA-178／REQ-178 FR-178-04/06）；docs/notes/swe/D-428.md 補 2027-01-01 swe-20262911 筆記（結果／根因／教訓）。

備註：
- 本 tab 僅有 Read/Grep/Glob/Edit 權限，未自行編譯執行；上述 CI 結果引自 PR 說明與自動檢查。
- docs/usage.md:4876「private-key」為預先存在內容，本 diff 僅增第 5155–5159 行，未動到該行，非本 PR 缺陷。
- memory.rs 與 cli/src/memory.rs 的 `project_key_for` 仍人工同步（註解已註明），屬既存設計，本 PR 未改動。
