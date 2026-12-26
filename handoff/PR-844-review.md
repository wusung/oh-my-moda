**Task ID:** PR-844-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-220 的 PR #844（swe 分支 `D-220-swe-20262457`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 97982e364af708afee44f6c24b9b21e46c85bdd2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-220 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-220-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/PR.part-02.diff | 2212／123 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `97982e364af708afee44f6c24b9b21e46c85bdd2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-844-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 97982e364af708afee44f6c24b9b21e46c85bdd2
**Review：** FAIL

- D-220｜實作缺陷｜acceptEdits 逐段判定的連結防護有兩個缺口，會不經詢問存取工作目錄外的檔案（前置狀態：工作目錄有 `d/link` 指向目錄外、`e` 不存在）。(1) `<` 讀取未套用 `linked`：allow `Bash(cat *)`、acceptEdits，執行 `mv d e && cat < e/link/f`。`mv` 由 acceptEdits 放行並設 `linked`，但 `oh-my-moda/crates/oh-my-moda-config/src/permission_rules/bash/allow.rs:150` 的 `approve_read` 只傳 `self.moved`；判定時 `e` 不存在，路徑被視為在工作目錄內，結果 Allow，執行時讀到目錄外檔案且沒有 `Read` 規則（違反 FR-153-35；同檔 173 行的 `tee` 有用 `self.moved || self.linked`）。(2) 迴圈未回頭套用 `linked`：acceptEdits、沒有任何規則，執行 `for i in 1 2; do touch e/link/f; mv d e; done`。`allow.rs:52` 只為迴圈預先設定 `moved`（`cd`），`linked` 依文字順序設定（`allow.rs:192-193`），兩段都判為 Allow；第一輪 `touch` 失敗、`mv` 改名，第二輪 `touch` 經連結寫到工作目錄外（違反 `docs/usage.md` 本次新增的「先執行 `mv`、`ln`、帶選項的 `cp` 時，後面的檔案命令仍會詢問」；串接命令在本 PR 之前不會由 acceptEdits 放行）。

以上由靜態追蹤原始碼得出，本輪只讀、未實際執行。修正時建議在 `tests/targets.rs` 的 `moved_links_are_not_followed_silently` 補這兩種寫法。

**備註：**
- `mv`、`ln` 由 allow 規則（例如 `Bash(mv *)`）放行時不會設 `linked`（`allow.rs:181-187` 提前返回），acceptEdits 下後面的檔案命令仍免詢問；修正上述缺陷時一併評估。
