**Task ID:** PR-759-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-194-main 的 PR #759（swe 分支 `D-194-main-swe-20262332`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e9b00bb77735410b518c57a97461fd324a96a723
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-194-main | /home/ubuntu/Workspace/oh-my-moda/handoff/D-194-main-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/PR.part-02.diff | 2316／172 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `e9b00bb77735410b518c57a97461fd324a96a723`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-759-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e9b00bb77735410b518c57a97461fd324a96a723
**Review：** FAIL

- D-194-main｜實作缺陷｜寫在 `sudo`、`env -i`、`env -u` 前面的變數設定，會被當成內層腳本一定看得到，因此漏判關鍵路徑。例：`D=sub sudo sh -c 'rm -rf "$D"/*'`、`D=sub env -i sh -c 'rm -rf "$D"/*'`。`sudo` 預設清除環境變數（`env -i` 一定清除），內層的 `$D` 是空的，實際執行 `rm -rf /*`，前者還是以 root 執行。原因：`protected/wrapper.rs:57` 先把命令前面的 `D=sub` 放進 `env.assigned`，`:79` 遇到 `sudo`／`env -i` 時只設 `cleared`，沒有處理先前的 `assigned`；`vars/inherit.rs:33-49` 清除 `known` 之後，又把全部 `assigned` 以確定值加回。結果 `$D` 換成 `sub`，只得到 `UnknownRemoval`，有 `Bash(sudo *)`、`Bash(env *)` 或 `Bash` 的 allow 規則時會直接放行。等價的 `export D=sub; sudo sh -c 'rm -rf "$D"/*'` 已有測試要求為關鍵路徑（`tests/inline.rs` 的 `only_exported_variables_reach_the_script`），交接單做法 2 也要求無法確定時當成未知；usage.md 的已知限制沒有列出這種寫法。

建議修正：在 `unwrap` 設定 `cleared` 時，把之前累積的 `env.assigned` 改為未知（不採用固定文字），只有寫在 `sudo`、`env` 之後的 `NAME=value` 才算確定。`inline.rs` 的 `scripts` 合併外層 `env` 與 `more` 時有相同的順序問題（例：`D=sub xargs sudo sh -c '…'`、`env D=sub find . -exec sudo sh -c '…' \;`），`more.cleared` 時外層的 `assigned` 也要一併處理。設定值本身是危險路徑時（例：`D=/ sudo -E sh -c 'rm -rf "$D"'`）仍須為關鍵路徑，不能只是丟掉設定。補上這些寫法的測試，並保留 `sudo D=sub sh -c '…'`、`env -i D=sub sh -c '…'` 不是關鍵路徑的案例。

其餘核對：diff 三個檔案全部讀完。前兩輪的問題（引數沒有計入總量、三種巢狀相乘造成堆疊溢位）從程式碼看已修正：展開前先扣除總量，腳本、相接的指令與群組共用總深度 40。沒有發現與任務無關的改動、備份檔或憑證；docs 兩檔屬於本任務。以上依讀碼判定，本 tab 不能執行命令，沒有實際跑測試或重現。

合併單 `handoff/D-194-main-merge-platform.md` 不存在，驗收條件改以 `handoff/D-194-merge-platform.md`、`handoff/D-194-swe-20262332.md`、`handoff/D-194-swe-20262375.md` 與 REQ-289 核對。
