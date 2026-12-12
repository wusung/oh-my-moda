**Task ID:** FIX-CI-MAIN-001（合併後測試沒過，修正）
**From:** 推進器（swe-fix-start.sh，自動）
**To:** swe-1409
**Background:** platform 批次驗證 FIX-CI-MAIN-001 沒過（合入 main 前擋下）：/home/ubuntu/Workspace/oh-my-moda/handoff/FIX-CI-MAIN-001-verify-fail.md。原 dev-N 交接後已關 tab，由你接手修正。
**分支／worktree（沿用，不另開）：** FIX-CI-MAIN-001-coord ／ /home/ubuntu/Workspace/oh-my-moda-wt/FIX-CI-MAIN-001-coord
**需求釐清結論（PM，有則以此為準）：** （無：失敗分類為實作缺陷，依退回檔修正）
**範圍規則：** 只修本任務的問題；退回檔或驗收檔註明「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件**不實作**，在合併單逐條說明未做的原因。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read /home/ubuntu/Workspace/oh-my-moda/handoff/FIX-CI-MAIN-001-verify-fail.md，找出失敗項目與建議修正點；Read 原合併單 /home/ubuntu/Workspace/oh-my-moda/handoff/FIX-CI-MAIN-001-merge-platform.md 的驗收條件。
3. 在 /home/ubuntu/Workspace/oh-my-moda-wt/FIX-CI-MAIN-001-coord 修正（一律用 codemod：python3 -I - <<'PY' … Replace(…) …，root=/home/ubuntu/Workspace/oh-my-moda-wt/FIX-CI-MAIN-001-coord，看最後一行 CODEMOD OK；Edit／Write 會被 edit-guard 擋）；`cd /home/ubuntu/Workspace/oh-my-moda-wt/FIX-CI-MAIN-001-coord/oh-my-moda && cargo check --workspace 2>&1 | tail -5`，通過後 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/FIX-CI-MAIN-001-coord commit -m "FIX-CI-MAIN-001: <修正說明>" -- <檔案…>`。
4. 用 codemod 重寫 /home/ubuntu/Workspace/oh-my-moda/handoff/FIX-CI-MAIN-001-merge-platform.md（Create(…, overwrite=True)；Task ID、分支 FIX-CI-MAIN-001-coord、worktree /home/ubuntu/Workspace/oh-my-moda-wt/FIX-CI-MAIN-001-coord、本次修正與原因、cargo check 最後 5 行、`git -C /home/ubuntu/Workspace/oh-my-moda-wt/FIX-CI-MAIN-001-coord log --oneline main..HEAD`、驗收條件）。
5. 寫完合併單本輪結束：不跑 cargo test、不合併、不移除 worktree、不 prompt platform；推進器收單後會關本 tab。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow，流程規則正本：/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/lifecycle.md §1、handoff.md §4.1）；不送 coordinator。
