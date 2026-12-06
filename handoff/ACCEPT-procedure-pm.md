**Task ID:** 由推進器 prompt 指定（「請執行 本檔，Task ID: <ID>」）
**From:** coordinator（流程，依 AGENTS.md §4.2 C，使用者 2026-12-04 核准）
**To:** pm
**Assignee:** pm（wD:pW）
**Background:** CMMI RD SP3.5「確認需求」：swe 自測＋platform 部署只證明「做了東西」，不證明「做對了」。PM 是需求擁有者，部署後以 REQ 驗收條件實測，PASS 才可標 Done。
**Scope:** 只驗收 prompt 指定的那一個 Task ID；不改程式碼、不重新部署。
**Acceptance Criteria:**
1. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md` 存在並 commit 到 main，最後一行是 `ACCEPTANCE PASS` 或 `ACCEPTANCE FAIL`
2. backlog 該列狀態：PASS → `Done`；FAIL → `Redo`
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`
**Steps:**
1. Bash：`rg -n "^\| <ID> \|" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`，從該列 Item／Notes 找出 REQ 檔名（REQ-NNN-*.md）；再 Bash：`ls /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-NNN-*` 取得絕對路徑。找不到 REQ（例如 Source=user 的任務）→ 改用 `handoff/<ID>-pm.md` 或 `handoff/<ID>-lead.md` 的 Acceptance Criteria。
2. Read 步驟 1 的 REQ 檔，把「驗收條件／Acceptance Criteria」逐條抄成清單（編號照原文）。
3. Bash：`jq -r '.bin, .hash' ~/.local/state/oh-my-moda/deployed.json` 取得已部署執行檔名與 hash。逐條驗證，每條一個 Bash 呼叫：
   - 可黑箱驗證的（旗標、子命令、輸出格式、設定檔讀取）：`timeout 20 ~/.cargo/bin/<bin> <參數> </dev/null 2>&1 | head -40`（hook 強制 timeout＋head，不得背景執行）
   - 需呼叫模型或互動才能驗的：改用 main 原始碼證據 `rg -n '<關鍵字>' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates`，並註明「原始碼證據，未黑箱」
   - 不得引用 swe 的測試報告當證據；不得估計或補寫輸出
4. Write `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`：
   ```
   # 驗收 <ID>（REQ 檔：<絕對路徑>；部署 <bin> @ <hash>；<日期時間>）
   | # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 判定 |
   |---|---|---|---|---|
   | 1 | ... | ... | ... | ✅/❌ |
   ACCEPTANCE PASS   ← 全部 ✅ 才可寫 PASS，任一 ❌ 寫 ACCEPTANCE FAIL
   ```
5. Read backlog 該列 → Edit 狀態欄：PASS 改 `Done`，FAIL 改 `Redo` 並在 Notes 加「驗收 FAIL：條件 #n，見 docs/acceptance/<ID>.md」（old_string 從 Read 輸出逐字複製）。
6. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda add oh-my-moda/docs/acceptance/<ID>.md && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "Accept <ID>: PASS|FAIL" -- oh-my-moda/docs/acceptance/<ID>.md oh-my-moda/docs/requirements/backlog.md`，貼 `git log -1 --stat` 真實輸出（AGENTS.md §4.1 B.7）。
7. Bash：`herdr agent prompt wD:pT "驗收 <ID>：ACCEPTANCE PASS|FAIL，見 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md"`，貼回傳 JSON。FAIL 時 lead 需重新派工。
**Notes:** 不要載入任何 skill；不 prompt 自己；所有指令用 Bash tool 實際執行。本檔是常設程序，不需回覆 Received；每次只處理 prompt 指定的 Task ID。
