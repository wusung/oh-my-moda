**Task ID:** PR-710-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-193 的 PR #710（swe 分支 `D-193-swe-20262322`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 09e4e82f41a3040885d260f57a3e37952ae780e0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-710/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-193 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-193-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-710/PR.diff | 647／51 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-710/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-710/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `09e4e82f41a3040885d260f57a3e37952ae780e0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-710-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 09e4e82f41a3040885d260f57a3e37952ae780e0
**Review：** PASS

審查方式：讀完整份 diff、REQ-289（FR-289-05 f-1、f-2，AC-289-09）、上次退回單，以及 worktree 內相關原始碼。review 為唯讀，沒有執行測試，測試結果以 CI 為準。

上次退回的問題已修正。解析端保留 `{`、`}`、`coproc` 的範圍，群組內 `depth > 0`，所以 `a && { b; D=sub; }; rm -rf "$D"/*` 的 `D` 不再記為確定值，目標仍是關鍵路徑。`||`、管線、背景執行、巢狀群組、`time { …; }` 與 `case` 樣式 `fi)` 也逐一對過程式路徑，並有 `tests/groups.rs` 的案例。

f-2 與 f-1 補充的五種變數寫法符合 REQ，`:?` 保護的例外也相符。AC-289-09 屬於 D-193 的單元測試例子都有對應測試；`-c` 腳本屬 D-194，不在本 PR。候選目錄上限 32 個，超過時改為無法得知，結果只會變嚴。`tests/commands.rs` 有 4 個例子改為關鍵路徑，與 f-2 一致。`docs/usage.md` 與任務相關，沒有改到 scripts、hooks。

不擋合併的邊界情況一：群組內重新設定 `HOME` 或 `PWD` 時視為不一定生效，`replace()` 仍代入原本的值。例如 `{ HOME=/; rm -rf "$HOME/usr"; }` 在 main 是關鍵路徑，本 PR 會以原家目錄下的 `usr` 判定，因此可由 allow 規則放行。`if … fi` 內的同樣寫法在 main 就是如此。寫法罕見，建議另案處理：不確定是否重設時，原值與未知值都要判定。

不擋合併的邊界情況二：`export D=sub > /不存在的目錄/x; rm -rf "$D"/*` 的重新導向失敗時，`export` 不會執行，但 `D` 仍被記為 `sub`。建議與上一項一併處理：帶有重新導向的 `export` 不採用其固定文字。

以上兩項由讀程式推得，未實測。
