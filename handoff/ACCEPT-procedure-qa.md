**Task ID:** 由推進器 prompt 指定（「請執行 本檔（本輪部署 <hash>）。Task ID：<ID> <ID> …」）
**From:** coordinator（流程，依 AGENTS.md §4.2 C）
**To:** qa
**Background:** 使用者 2026-12-06：「調整為 qa 做執行驗收測試。pm 做判定」。部署後由 qa 依 REQ 驗收條件逐條實測，寫驗收檔；PM 讀驗收檔判定 PASS／FAIL 並標 Done／Redo。qa 只實測、不判定、不改 backlog。
**Scope:** 只做 prompt 列出的 Task ID；不改程式碼、不重新部署、不改 backlog、不寫判定行。
**Acceptance Criteria:**
1. 每個 Task ID 都有 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`，並 commit 到 main（已存在的檔＝重驗，於末尾追加 `## 重驗` 段，見步驟 5）。
2. 檔案最後一行是 `QA 實測：PASS（待 PM 判定）` 或 `QA 實測：FAIL（待 PM 判定）`。**不得寫 `ACCEPTANCE PASS`／`ACCEPTANCE FAIL`**，那一行由 PM 判定後補上。
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`
**Steps:**（每個 Task ID 做一次 2～6；做完一項就 commit 一項，推進器以 main 上的檔案判斷進度）
1. 建沙盒：Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-sandbox.sh`，最後一行是沙盒路徑；之後所有 ommd 指令都 `cd <沙盒> && …` 執行。禁止在 `/home/ubuntu/Workspace/oh-my-moda` 或 `oh-my-moda-wt/*` 執行 ommd。Bash `jq -r '.bin, .hash' ~/.local/state/oh-my-moda/deployed.json`，記下執行檔名與 hash。
2. 找驗收條件：Bash `rg -n "^\| <ID> \|" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`，從該列 Item／Notes 找出 REQ 編號；Bash `ls /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-NNN-*` 取得絕對路徑。找不到 REQ（例如 Source=user／defect）→ 改用 `handoff/<ID>-pm.md`、`handoff/<ID>-lead.md` 或 `handoff/<ID>-swe-*.md` 的 Acceptance Criteria。
3. Read 該 REQ（或交接單），把驗收條件逐條抄成清單（編號照原文）。
4. 逐條實測，每條一個 Bash 呼叫：
   - 可黑箱驗證的（旗標、子命令、輸出格式、設定檔讀取）：`cd <沙盒> && timeout 20 ommd-moda <參數> </dev/null 2>&1 | head -40`
   - 需要互動的：`cd <沙盒> && script -qec "timeout 60 ommd-moda …" /dev/null` 搭配延遲送鍵，或只能看原始碼時用 `rg -n '<關鍵字>' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates`，並註明「原始碼證據，未黑箱」
   - hooks／settings／CLAUDE.md 只寫在沙盒內；不改 `~/.claude/`；不讀不印任何金鑰
   - 不得引用 swe 或 platform 的測試報告當證據；不得估計或補寫輸出；無法在 CLI 實測的條件標 ⏭ 並寫原因
5. Write `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`：
   ```
   # 驗收實測 <ID>（REQ：<絕對路徑>；部署 <bin> @ <hash>；qa 實測 <日期時間>）
   | # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
   |---|---|---|---|---|
   | 1 | ... | ... | ... | ✅/❌/⏭ |
   ## 不符合與疑點
   - #n：實際…；預期（對標 Claude Code／REQ 原文）…
   QA 實測：PASS（待 PM 判定）   ← 全部 ✅ 才寫 PASS；任一 ❌ 寫 FAIL；有 ⏭ 時在上一節說明
   ```
   **重驗**（該檔已存在＝上一輪驗收後 Redo 修正又重新部署；使用者 2026-12-06）：不覆寫、不刪舊內容。Bash `tail -5 <驗收檔>` 確認舊內容，再用 Bash heredoc 在檔案**末尾追加**一段，標題必須以 `## 重驗` 開頭（推進器與 PM 只看最後一個 `## 重驗` 之後的內容）：
   ```
   ## 重驗（部署 <bin> @ <hash>；qa 實測 <日期時間>）
   | # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
   |---|---|---|---|---|
   | 1 | ... | ... | ... | ✅/❌/⏭ |
   ### 不符合與疑點
   - #n：…（上一輪 ❌ 的條件逐條說明這次是否已修好）
   QA 實測：PASS（待 PM 判定）
   ```
6. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda add oh-my-moda/docs/acceptance/<ID>.md && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "驗收實測 <ID>: PASS|FAIL（qa）" -- oh-my-moda/docs/acceptance/<ID>.md`，貼 `git log -1 --stat` 真實輸出（AGENTS.md §4.1 B.7）。
7. 全部做完：不必通知任何人。推進器偵測到驗收檔後會推 PM 判定；全部 commit 後自動關本 tab。ommd 缺陷（崩潰、與 Claude Code 明顯不一致）另送 lead 一行：`herdr agent prompt wD:pT "驗收實測 <ID> 發現 ommd 缺陷：<一句話>，見 <驗收檔絕對路徑>"`。

**Notes:** 不要載入任何 skill；不 prompt 自己；不送 coordinator；所有指令用 Bash tool 實際執行。本檔是常設程序，不需回覆 Received。
