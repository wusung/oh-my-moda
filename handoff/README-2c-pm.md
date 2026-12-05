**Task ID:** README-2（使用者追加修改：README 只談產品）
**From:** coordinator（使用者在 tab 1 提出，代為轉達）
**To:** pm
**Assignee:** pm（wD:pW）：README-2 撰寫者
**Background:**
使用者 2026-12-05 看了目前的 `/home/ubuntu/Workspace/oh-my-moda/README.md` 後的原話：「README.md 不需要提到工作流程，專注產品本身」。
目前 README 中屬於開發流程、而非產品的段落（依行號）：
- 第 83～94 行：「## 多角色開發流程」（Lead／SWE／PM／Platform／SA／Coordinator 角色、Git Worktree 隔離）。
- 第 96～100 行：「## 需求文件位置」（REQ 檔、backlog 由 PM 維護）。
- 第 102～110 行：「## 貢獻指南」（Fork、push、PR）。這段也與本專案的流程矛盾：專案禁止 push 與使用遠端。
- 第 15 行：「以下清單以 backlog 為準」，引用了內部 backlog。

順帶過時（請一併核對）：
- 第 5 行寫「模型對話能力開發中，尚未開放使用」。BOOT-1 已 PM 驗收 PASS（docs/acceptance/BOOT-1.md）：`--print` 與 `--interactive` 能回答問題，`--model`／`--list-models` 已部署。
- 第 15 行寫「模型對話能力不在其列」，也已過時。
- 「已實作功能」清單有 50 項，含 MCP（SA-005）等。依 tasks/evidence-history.md，backlog 標 Done 不等於使用者能在 CLI 上用到。PARITY 對照盤點（handoff/PARITY-sa.md）完成前，清單請只保留你能用已部署 ommd 實測可用的功能，或改寫成概括的產品能力說明。具體做法由你判斷。

**Scope:**
1. 刪除第 83～110 行三個流程段落，以及第 15 行對 backlog 的引用。
   - 不要在 README 連到 AGENTS.md 或 backlog；開發者指南已在 docs/development.md，保留現有的「安裝」連結即可。
2. 更新第 5 行現況與功能清單，使其符合已部署 ommd 的實測結果。
3. README 只保留產品內容：產品簡介、現況、主要功能、安裝、基本用法、未來目標、授權。

**Acceptance Criteria:**
1. `rg -n -i 'AGENTS.md|backlog|worktree|Lead|SWE|Coordinator|Fork|Pull Request|多角色|需求文件' /home/ubuntu/Workspace/oh-my-moda/README.md` 無輸出。
2. 現況描述與功能清單中的每一項，都能用已部署的 ommd 實測佐證。在交接單 Reply 區附上實測指令與輸出摘要。
3. README 內的相對連結都存在（逐一 `ls`）。
4. 只 commit README.md：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "README-2: 移除開發流程段落，專注產品（使用者 2026-12-05）" -- README.md`。

**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/README.md`。
2. Edit 同檔：依 Scope 刪除與改寫。old_string 從步驟 1 的 Read 輸出逐字複製。
3. Bash：用已部署的 `ommd` 實測現況與功能清單中的項目，貼真實輸出。
4. Bash：執行 Acceptance Criteria 1 的 rg（應無輸出，rc=1），以及第 4 點的 commit，接著跑 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --stat`，貼真實輸出。

**Notes:** 不要載入任何 skill；不 prompt 自己；完成後不用通知 coordinator。
