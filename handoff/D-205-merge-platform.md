**Task ID:** D-205
**PR:** #903 https://github.com/wusung/oh-my-moda/pull/903
**分支：** D-205-swe-20262530
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-20262530
**Head：** 032b954f08fe6a27a7a61702961a628e89783174
**標題：** 併入 main 解決 PR #903 衝突，重推 task PR
**開立：** task_pr.py 2026-12-27 19:43:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：D-205
分支：D-205-swe-20262530
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-20262530
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-205-swe-20262535.md；失敗退回：/home/ubuntu/Workspace/oh-my-moda/handoff/D-205-verify-fail.md

## 本次修正
本分支 PR #903（head 801fcc835）與 main 衝突，GitHub 無法合併。本輪在 worktree 內執行 `git merge main`（不 rebase／force），自動合併無衝突，產生 merge commit 032b954f0（訊息含 D-205），工作樹乾淨。未改動任何程式碼，僅將 main 併入分支使 PR 能合併；PR #903 以同一張 PR 更新，重新 review。

## git log --oneline main..HEAD
032b954f0 Merge branch 'main' into D-205-swe-20262530
801fcc835 D-205: Redo autocompact notice uses actual removed counts

## 改了哪些檔與原因
D-205 本任務程式碼改動（已在 801fcc835：crates/oh-my-moda-agent/src/autocompact.rs、autocompact/tests.rs、oh-my-moda/crates/oh-my-moda-cli/tests/it/resume.rs、docs/notes/swe/D-205.md）：以實際移除則數與 token 數印出自動壓縮提示，N＝1 時不靜默；token 與移除則數共用同一實際值；恢復後連續兩回合只提示一次。
本輪合併 main 引入的額外檔（不屬 D-205 程式碼）：各 handoff、docs/notes、docs/qa、docs/test-reports、.github/workflows/ci.yml、AGENTS.md、DEPLOYMENTS.md 等，均為 main 既有內容，僅為讓分支與 main 對齊。

## 驗收條件
- cargo check --workspace --tests：通過（僅 warnings，無錯誤）
- cargo test --workspace --no-fail-fast：D-205 相關測試（autocompact、history_injection、resume）皆通過；全 workspace 4 個失敗皆為與 D-205 無關的環境問題（d089_thinking 模型預算、doctor 讀 ~/.claude/settings.json、d106/d115 網路到 Anthropic TLS/重定向），與 D-205 改動無關，且在 main 上同樣存在。

不合併、不直接執行 gh，由推進器開 review tab 審查。

**已合入：** PR #903 d7785c92ad0c7c7fa348d3cc006b2cb2cea3f3cc（pr_merge.py）
