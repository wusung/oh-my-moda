**Task ID:** FIX-odda
**From:** coordinator
**To:** sa
**Assignee:** sa（wD:p18）
**Background:** repo 內有拼錯的目錄 `/home/ubuntu/Workspace/oh-my-moda/oh-my-odda/`（35 檔，2026-12-03 12:11 起被寫入），以及第三份副本 `/home/ubuntu/Workspace/oh-my-moda/docs/requirements/sa/`（5 檔）。唯一正確的 REQ 位置是 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/`（scripts/lib-roles.sh 的 SA_DIR）。coordinator 比對結果：
- 只在 odda：`REQ-017-debug.md`，以及 `oh-my-odda/handoff/` 下 SA-017-debug.md、SA-031-io-format.md、SA-034-max-budget.md、SA-037-file.md
- odda 版較新（12-03 12:11）、正確位置較舊（12-02 21:30）：REQ-001,002,003,005,006,007,008,009,010,011,030,031,034,037
- 正確位置較新：README.md、REQ-033、REQ-036、REQ-038（odda 版丟棄）
- REQ-032 兩邊同時間但內容不同
**Scope:** 把 odda 與根目錄 docs/requirements/sa 的內容整併進正確位置，然後刪除兩個錯誤位置。只動文件，不動程式碼。在主 working tree 直接操作（文件整併，非 swe 任務）。
**Acceptance Criteria:**
1. `git -C /home/ubuntu/Workspace/oh-my-moda ls-files oh-my-odda docs/requirements/sa | wc -l` 輸出 0
2. `rg -l 'oh-my-odda' /home/ubuntu/Workspace/oh-my-moda --glob '!docs/coordination/*' --glob '!handoff/FIX-odda-sa.md'` 無輸出
3. 每份 REQ 在正確位置只有一份，內容為兩版中較完整者；README 總表涵蓋所有 REQ
**Steps:**
1. Bash：`cd /home/ubuntu/Workspace/oh-my-moda && for f in REQ-001-builtin-tools REQ-002-permission-mode REQ-003-slash-commands REQ-005-mcp REQ-006-subagents REQ-007-skills REQ-008-memory REQ-009-context-compaction REQ-010-session-resume REQ-011-config-layers REQ-030-hooks REQ-031-io-format REQ-032-debug-file REQ-034-max-budget REQ-037-file; do echo "== $f"; diff <(cat oh-my-moda/docs/requirements/sa/$f.md) <(cat oh-my-odda/docs/requirements/sa/$f.md) | head -30; done`，貼輸出摘要
2. 逐檔判斷：odda 版若只是較完整（多章節、修正亂碼）→ Bash `cp oh-my-odda/docs/requirements/sa/<f>.md oh-my-moda/docs/requirements/sa/<f>.md`；若兩版各有獨有內容 → Read 兩版後用 Edit 合併到正確位置。每檔在回覆列出「採用 odda／保留原版／合併」與理由一句
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda mv oh-my-odda/docs/requirements/sa/REQ-017-debug.md oh-my-moda/docs/requirements/sa/REQ-017-debug.md`；並 `git mv oh-my-odda/handoff/<4 檔> handoff/`（目標已存在則先 diff，保留較新者）
4. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda ls-files docs/requirements/sa`，逐檔與正確位置 diff，有獨有內容就合併，之後 `git rm -r docs/requirements/sa`
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda rm -r oh-my-odda`；Read README.md 確認總表含 REQ-017 等所有 REQ，缺則 Edit 補列
6. Bash：跑 Acceptance Criteria 1、2 的指令，貼真實輸出；`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "SA: 整併 oh-my-odda 與根目錄 docs/requirements/sa 至 oh-my-moda/docs/requirements/sa，移除錯誤目錄"`，貼 `git log -1 --stat | tail -5`
7. Bash：`herdr agent prompt wD:pW "REQ 檔整併完成（FIX-odda），唯一位置 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/，commit <hash>"`，貼回傳 JSON
**Notes:** 路徑一律絕對路徑；不要 prompt 自己；不要載入任何 skill；每步都是真的 tool 呼叫並貼真實輸出（AGENTS.md §4.1）。之後寫 REQ 只能寫入 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/`；寫入含 `oh-my-odda` 的路徑會被 hook 擋下。
