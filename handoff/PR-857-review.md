**Task ID:** PR-857-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-289 的 PR #857（swe 分支 `D-289-swe-20262462`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c37c582ad07190b8ac7588580224801418482356
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-857/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-289 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-289-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-857/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-857/PR.part-01.diff | 1477／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-857/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-857/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `c37c582ad07190b8ac7588580224801418482356`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-857-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** c37c582ad07190b8ac7588580224801418482356
**Review：** PASS

判定摘要：PR #857（D-289-swe-20262462，head c37c582ad）實作 Bash 命令的寫入目標靜態判定，對應 REQ-189 的 FR-189-24（Bash 寫入檔案，檢查命令中的每一個寫入目標）與 FR-189-25（Bash 中的 git），以及 cd ~/ 展開為 HOME 的靜態目錄。所有退回項目（git bundle create / git diff--output 輸出檔、cd ~/<w1> 展開、mv 來源、setsid/ionice 包裝、env -C/sudo -D 目錄切換、cp -rt 叢集/黏值、cargo fmt 路徑、子殼層目錄還原、git 靠目前目錄的寫入子命令、相對 cd 後的正常寫入、git archive/cargo vendor 輸出路徑、包裝命令目錄僅對被包裝命令生效、cargo install --root/--path）均在合併單「退回項目與修正」中列出，並已透過新增測試（bash_targets/tests.rs 與 worktree_access/tests.rs）覆蓋正反兩面。

`cargo check --workspace--tests` 及 `cargo test --workspace --no-fail-fast`（4808 passed, 0 failed）已在合併單本地驗證列出。本 review 以 Read/Grep/Glob 讀完 checks.md、files.txt、合併單、全部兩段 diff 與 REQ-189 規格，未發現可重現的正確性缺陷、未刪除既有行為、未碰到 scripts/hooks/.claude/.github/AGENTS.md、無備份暫存檔、無合併衝突標記、無憑證，所有 .rs 均在 crates/ 內。

備註：
- bash_targets::write_targets 對變數、命令替換、萬用字元、cd 後無法靜態確定的相對路徑等回傳 Target::Dynamic，由呼叫端 fail-closed 拒絕（write_targets_reason）。這與 FR-189-24「執行時才知道的路徑、腳本內容與 bash -c 的字串不檢查，照常執行」有設計張力，但屬故意的寧過不放安全取捨（模組註解與新增測試皆明示，CI 綠燈），故不列為 FAIL，僅記於此。
- `module_lint.py --base main` 唯一 VIOLATION 為 crates/oh-my-moda-agent/src/tool_render.rs:124（124 > 30），本 PR 未改該檔，非本 PR 問題。
