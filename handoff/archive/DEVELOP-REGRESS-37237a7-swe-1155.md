**Task ID:** DEVELOP-REGRESS-37237a7（合併後測試沒過，修正）
**From:** 推進器（swe-fix-start.sh，自動）
**To:** swe-1155
**Background:** platform 批次已把 DEVELOP-REGRESS-37237a7 合入 develop，但在 develop 上的 test／驗收沒過：/home/ubuntu/Workspace/oh-my-moda/handoff/DEVELOP-REGRESS-37237a7-verify-fail.md。原 dev-N 交接後已關 tab，由你接手修正。
**分支／worktree（沿用，不另開）：** DEVELOP-REGRESS-37237a7-swe-1134 ／ /home/ubuntu/Workspace/oh-my-moda-wt/DEVELOP-REGRESS-37237a7-swe-1134
**需求釐清結論（PM，有則以此為準）：** （無：失敗分類為實作缺陷，依退回檔修正）
**範圍規則：** 只修本任務的問題；退回檔或驗收檔註明「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件**不實作**，在合併單逐條說明未做的原因。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read /home/ubuntu/Workspace/oh-my-moda/handoff/DEVELOP-REGRESS-37237a7-verify-fail.md，找出失敗項目與建議修正點；Read 原合併單 /home/ubuntu/Workspace/oh-my-moda/handoff/DEVELOP-REGRESS-37237a7-merge-platform.md 的驗收條件。
3. 在 /home/ubuntu/Workspace/oh-my-moda-wt/DEVELOP-REGRESS-37237a7-swe-1134 修正（Edit 前先 Read）；`cd /home/ubuntu/Workspace/oh-my-moda-wt/DEVELOP-REGRESS-37237a7-swe-1134/oh-my-moda && cargo check --workspace 2>&1 | tail -5`，通過後 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/DEVELOP-REGRESS-37237a7-swe-1134 commit -m "DEVELOP-REGRESS-37237a7: <修正說明>" -- <檔案…>`。
4. 用 Write 重寫 /home/ubuntu/Workspace/oh-my-moda/handoff/DEVELOP-REGRESS-37237a7-merge-platform.md（Task ID、分支 DEVELOP-REGRESS-37237a7-swe-1134、worktree /home/ubuntu/Workspace/oh-my-moda-wt/DEVELOP-REGRESS-37237a7-swe-1134、本次修正與原因、cargo check 最後 5 行、`git -C /home/ubuntu/Workspace/oh-my-moda-wt/DEVELOP-REGRESS-37237a7-swe-1134 log --oneline develop..HEAD`、驗收條件）。
5. 寫完合併單本輪結束：不跑 cargo test、不合併、不移除 worktree、不 prompt platform；推進器收單後會關本 tab。
**Notes:** 不要載入任何 skill；不送 coordinator。
