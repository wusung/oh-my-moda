**Task ID:** PR-938-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-333 的 PR #938（swe 分支 `SA-333-swe-20262565`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 90b7ab60d5a2fc10d7ef12b5587636e3c69de0cc
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-938/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-333 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-333-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-938/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-938/PR.part-01.diff | 1694／13 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-938/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-938/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `90b7ab60d5a2fc10d7ef12b5587636e3c69de0cc`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-938-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 90b7ab60d5a2fc10d7ef12b5587636e3c69de0cc
**Review：** PASS

SA-333（PR #938）實作符合 AC-304-02/05/10/11/12、FR-304-13 與 AC-304-21（FR-304-19 B）：`git status` 等唯讀子命令免詢問執行；寫入類子命令（commit、push…）仍詢問；`acceptEdits` 下 `.git/config` 的 read/edit/write/touch/echo > 不自動核准；`auto` 模式 `git status` 不送分類器而 `git commit` 送；Bash 子程序（前景與背景）設定 `GIT_OPTIONAL_LOCKS=0` 且不覆寫既有值；`Read` 路徑規則下，會印出內容的 git 形式依路徑範圍判定，整個 repo 範圍可能重疊規則時詢問。測試以單元（readonly/tests）、端對端（sa333_、d172_）與窮舉 fuzz（sa333_git_fuzz，真實 repo）覆蓋，CI：`--lib readonly` 100/0、sa333_ 8/0、d172_ 21/0、`oh-my-moda-agent --lib bash` 76/0，均綠燈。自動檢查無巢狀目錄、備份/暫存檔、衝突標記、scripts/hooks/.claude/.github/AGENTS.md 改動或憑證；crates/ 外無 .rs 檔。

**備註：**
- AC-304-21 規格原文 `git grep a -- src` 與 FR-304-19 矛盾，lead 於 2026-12-29 裁決：以 FR 為準，`git grep a -- src` 改列詢問、`git grep a -- src/a.rs` 改列放行；程式碼與 `git_reads.rs` 測試一致，僅規格文字由 lead 另行修訂，不列為 FAIL。
- 設計決策已於 docs/notes/swe/SA-333.md 披露：`--` 之前只有 HEAD/HEAD^/HEAD~N 不算整個 repo（標籤與分支名稱算，可能多問為可接受過度詢問）；`--` 之後的 `-x` 一律拒絕；cat-file 與 stash show 的 `--` 之後也拒絕；GIT_ 環境變數僅放行 GIT_AUTHOR_*/GIT_COMMITTER_* 與 GIT_ASKPASS/GIT_EDITOR/GIT_OPTIONAL_LOCKS/GIT_PAGER/GIT_SEQUENCE_EDITOR/GIT_TERMINAL_PROMPT，其餘拒絕。
- 反證 commit `46d25031b` 期間的 2 個測試失敗屬預期，已以 `213562c10` 復原，HEAD 與 `49b4482b0` 相同；該失敗不作為 FAIL 理由（CI 於該 head 已顯示綠燈）。
- `git show --stat HEAD:.env` 等「不印出內容」形式在 deny `Read(./.env)` 下被歸為詢問：因版本引數 `HEAD:.env` 使讀取範圍可能涵蓋 `.env`（可能重疊即不放行），符合 FR-304-19 與 CI 結果，屬設計取捨。
- docs/usage.md 已標示「這不是安全邊界」並指向 Bash 沙箱，符合 FR-304-19 要求。
