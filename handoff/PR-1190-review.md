**Task ID:** PR-1190-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-433 的 PR #1190（swe 分支 `D-433-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e63acae7af0b428421cb7f10953b22139b691cc6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1190/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-433 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-433-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1190/PR.diff | 420／31 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1190/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1190/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `e63acae7af0b428421cb7f10953b22139b691cc6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1190-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e63acae7af0b428421cb7f10953b22139b691cc6
**Review：** PASS

D-433（PR #1190）：以 `git merge main` 併入 main（027e11d260），解決 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 測試清單錨點檔衝突；以 `git checkout main -- handoff/` 還原交接單，`git diff main -- handoff/` 為空，PR diff 不含 handoff/ 與 docs/usage.md 改動，符合「與 main 無衝突、可合併」與 task_guard GUARD PASS 驗收條件。diff 420+/31- 限於 `docs/notes/swe/D-433.md` 筆記與 `oh-my-moda/` 下的 agent/config/cli 源碼及測試；無 crates/ 外的 .rs、無備份暫存檔、無巢狀重複目錄、無衝突標記、無憑證，未改 scripts／hooks/.claude/.github/AGENTS.md。本任務未帶 REQ 編號；範圍限定 SSH、Claude Code 與 ommd 三處憑證位置，其餘服務（AWS/GCP/Azure/Okta/Vault/Terraform/GnuPG）以 `Absent::Skip` 保持不動，由 D-437 處理，未越界。

實作核對：`sandbox/credentials.rs` 的 `CATEGORIES` 改為每個位置指明 `Absent`（PrivateDir/Json/Comment/Store/Skip，漏填無法編譯）；`policy.rs` 新增 `add_credential_placeholders`，將可寫範圍內的憑證位置（不存在時也擋下建立）並列為 `read_only` 與 `marks`，已存在者一併持有；`placeholder.rs` 新增 `Mark::Store`（內容 `{"version":1,"credentials":[]}`，讀取端視為檔案不存在）與 `Mark::PrivateDir`（`.ssh` 為 0o700 空目錄），Mounts 依 mark 擺佔位，佔位保護超出建立它的命令；`config/credentials.rs` 的 `has_store`/`readable_from` 與 `auth/store.rs` 的 `migrate_legacy_store` 以佔位內容辨識，舊憑證庫不被佔位遮蔽。新增 CLI 整合測試 `d433_absent_credentials.rs` 7 項（缺位不可建立、既存保持隱藏不變、僅使用者明列可開放、佔位保護超出建立命令、主機寫入存活、不可寫家目錄不佔位、明列子路徑可寫）、sandbox 佔位權限單測 1 項、config 單測 2 項，並已在 `tests/it/main.rs` 註冊 `d433_absent_credentials`；CI 已於同一 head 顯示 d433_ 整合測試 QUICK PASS（7 項通過、0 失敗），故本 review 不以「測試會失敗」作 FAIL 理由。oh-my-moda-cli d433_ 整合測試 7 項通過、0 失敗的驗收條件達成；scope 限於 SSH、Claude Code 與 ommd 的條件亦達成。

**備註：**
- `main.rs` 合併衝突解析時移除了 `// d422` 註解錨點行（d422 無對應 `mod`，僅為註解，不影響編譯），屬無害的錨點殘屑清理。
- build／test／lint 與 merge-guard 的最終判定由平台腳本執行；本 review 僅以同一 head 已顯示的 QUICK PASS 與 task_guard GUARD PASS 陳述為參考，不覆判 CI 結果。
