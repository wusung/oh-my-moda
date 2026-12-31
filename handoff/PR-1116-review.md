**Task ID:** PR-1116-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-275 的 PR #1116（swe 分支 `D-275-swe-20262719`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 93957854285f5256d6be41af3f1d155d2daa85b7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1116/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-275 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-275-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1116/PR.diff | 862／167 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1116/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1116/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `93957854285f5256d6be41af3f1d155d2daa85b7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1116-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

審查 D-275（PR #1116，head 93957854285f5256d6be41af3f1d155d2daa85b7）：worktree 會話的 Bash 與 git 寫入隔離（REQ-189 FR-189-24、25；AC-189-28、29）。

已讀 PR.diff 全文、REQ-189 對應 FR 與 AC、docs/notes/swe/D-275.md 與 docs/usage.md 更新。改動僅涉 worktree_access 與其測試，無 scripts/hooks/.claude/.github/AGENTS.md 改動，無備份暫存檔、巢狀重複目錄、crates/ 外 .rs 或憑證問題。

實作符合驗收條件：進入的會話 git 不能指向主工作樹或其他 linked worktree（唯讀亦擋）；手動進入的會話可用主工作樹、不可用其他 linked worktree；`cd`、`-C`、`--git-dir`、`--work-tree`、`GIT_DIR`、`GIT_WORK_TREE`、`env -C`、子殼層與固定值變數皆納入判定；`bash -c`/`eval`/命令替換內不判定 git 庫；無法確定時唯讀 git 不擋、寫入 git fail-closed；拒絕訊息寫出目前的 worktree。單元測試（bash_targets、worktree_access）與 CLI 整合測試（d275_）已涵蓋兩種會話與 AC-189-28／29 的全部命令，d249 回歸測試已改以外部腳本執行合併，與 FR-189-25 一致。

**Head：** 93957854285f5256d6be41af3f1d155d2daa85b7
**Review：** PASS
