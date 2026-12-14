**Task ID:** 由推進器 prompt 指定（「請執行 本檔，Task ID: <ID>」）
**From:** coordinator（流程，依 skill reference/lifecycle.md 原 §4.2 D，使用者 2026-12-04 核准）
**To:** lead
**Assignee:** lead（wD:pT）
**Background:** CMMI PPQA 要求品質稽核獨立於產出者。swe 自測＋自審 QA 不具客觀性（已發生 SA-005／SA-047／SA-057／SA-048-fix 測試或報告造假）。每日 Done 稽核隨機抽 1 個 Done 任務，由非產出者的 lead 獨立核對內容。
**Scope:** 只稽核 prompt 指定的 Task ID；只讀與執行測試，不改程式碼。稽核紀錄是 lead 唯一可自行撰寫的檔案（skill reference/roles.md 原 §8.3 例外）。
**Acceptance Criteria:**
1. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/qa/audit/<ID>.md` 存在並 commit 到 main，最後一行是 `AUDIT PASS` 或 `AUDIT FAIL`
2. FAIL 時：backlog 該列已改 Redo（請 PM 改）、已指派新 swe-N、incidents.md 已記錄
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/qa/audit/<ID>.md`
**Steps:**
1. Bash：`rg -n "^\| <ID> \|" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 找出 REQ 檔名；Read 該 REQ（`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-NNN-*.md`），抄下驗收條件清單。
2. Bash：`fdfind '<ID>.md' /home/ubuntu/Workspace/oh-my-moda --full-path -p 'docs/(test-reports|qa)/'`；Read 找到的測試報告與 QA 報告，記下每條驗收條件「報告宣稱的證據」（測試函式名、指令）。
3. 逐條取得獨立證據，每條一個 Bash 呼叫：
   - 實作存在：`rg -n '<關鍵字>' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates`
   - 報告引用的測試確實存在且有斷言：`rg -n -A15 'fn <測試名>' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates`（無 `assert` 或測的是副本函式＝造假）
   - 測試真的會過：`cd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda && cargo test --workspace <測試名> 2>&1 | tail -15`
4. Write `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/qa/audit/<ID>.md`：
   ```
   # QA 抽審 <ID>（main <hash>；<日期時間>；稽核者 lead）
   | # | 驗收條件 | 報告宣稱 | 獨立證據（指令＋真實輸出摘要） | 判定 |
   |---|---|---|---|---|
   AUDIT PASS   ← 全部 ✅ 才可寫 PASS
   ```
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda add oh-my-moda/docs/qa/audit/<ID>.md && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "QA audit <ID>: PASS|FAIL" -- oh-my-moda/docs/qa/audit/<ID>.md`，貼 `git log -1 --stat`。
6. FAIL：寫 `handoff/<ID>-redo-pm.md` 請 PM 把該列改 Redo（Source 維持），並依 skill reference/handoff.md §4.1 派新 swe-N（附原 Task ID 與稽核檔路徑）；在 `docs/coordination/incidents.md` 加一筆（時間、ID、哪條造假或漏測），只 commit 該檔。
**Notes:** 不要載入任何 skill；不 prompt 自己；所有指令用 Bash tool 實際執行並貼真實輸出。本檔是常設程序，不需回覆 Received。只稽核 backlog 中的 Task ID（如 SA-048），不稽核 commit hash 或稽核檔本身；不要寫入 docs/coordination/qa-sample.log（由 done-audit.sh 專用）。
