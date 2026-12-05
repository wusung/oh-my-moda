**Task ID:** README-2（使用者追加修改）
**From:** coordinator（使用者需求）
**To:** pm
**Assignee:** pm（wD:pW）：README-2 的撰寫者（lead 指派，見 handoff/README-2-pm-write.md）
**Background:**
使用者 2026-12-05 看過 26e63ab 版 README 後的原話：「README.md 移除 # 互動模式   不需要在這邊說明」。
現況（coordinator 實測 `rg -n '互動模式' README.md`）：
- 第 82～83 行：「## 基本用法」程式碼區塊內的 `# 互動模式` 註解，以及 `ommd --interactive` 指令。
- 第 67 行：「已實作功能」清單中的 `- **互動模式** - SA-077`。

**Scope:**
1. 刪除「基本用法」程式碼區塊中的 `# 互動模式` 與 `ommd --interactive` 兩行。
2. 第 67 行的功能清單項目是否一併刪除，由你判斷。
   - 使用者的意思是「不需要在 README 說明互動模式」。
   - 互動模式目前也還不會呼叫模型（BOOT-1 未部署）。
3. 不改動 README 其他內容。

**Acceptance Criteria:**
1. `rg -n -- '--interactive|# 互動模式' /home/ubuntu/Workspace/oh-my-moda/README.md` 無輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda diff HEAD~1 -- README.md --stat` 只有 README.md 的刪除，沒有其他段落被改動。

**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/README.md` offset 60 limit 30。
2. Edit 同檔：old_string 從步驟 1 的 Read 輸出逐字複製（含 `# 互動模式` 與下一行 `ommd --interactive`），new_string 為空。第 67 行依 Scope 2 自行判斷。
3. Bash：`rg -n -- '--interactive|# 互動模式' /home/ubuntu/Workspace/oh-my-moda/README.md; echo rc=$?`，貼真實輸出（應為 rc=1）。
4. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "README-2: 移除互動模式說明（使用者 2026-12-05）" -- README.md && git -C /home/ubuntu/Workspace/oh-my-moda log -1 --stat`，貼真實輸出。

**Notes:** 不要載入任何 skill；不 prompt 自己；只 commit README.md；完成後不用通知 coordinator。
