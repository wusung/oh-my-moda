**Task ID:** SA-303
**PR:** #490 https://github.com/wusung/oh-my-moda/pull/490
**分支：** SA-303-swe-20261953
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953
**Head：** 7a6e5c5d1e353f057a113fcf626a0d76cac2f1b5
**標題：** SA-303: 互動輸入改為 raw-mode 行編輯器（REQ-285）
**開立：** task_pr.py 2026-12-21 00:42:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-303
分支: SA-303-swe-20261953
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953
Head: 7a6e5c5d1 (merge commit, HEAD..main 已合併)

## 本次修正（merge main 解三檔衝突，重推 PR #490）

依退回檔 handoff/SA-303-verify-fail.md，在分支執行 `git merge main`（不 rebase／force），衝突 3 檔均以 Edit 工具解決：
- oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs：保留 REQ-285 raw-mode 行編輯器，併入 main PromptSigint（提示列 Ctrl+C）與 drain_available_stdin 貼上爆發偵測；兩機制不互搶 stdin（raw 路徑 ISIG 已關，turn_interrupt raw 時不另起 Esc 監看器）。
- oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate.rs：保留 main 新增的 take_pending_bytes（select_menu 逐鍵讀取選單所需）。
- scripts/module-baseline.json：取 main 版後以 module_lint.py --write-baseline 僅下修（interactive_loop 237→222），與主線一致不會調高基準。

驗證（本機）：
- cargo check --workspace --tests：通過。
- python3 -I scripts/py/module_lint.py：MODULE-LINT OK 489；baseline 僅下修。
- cargo test --workspace --no-fail-fast：3 個目標失敗（oh-my-moda-agent --lib auth 3＋loop_ 1、auth_status 3、sa074_run_loop ac016_01 1），皆在 detached main 上重現，非本單造成；範圍規則不擴大，未修。詳見筆記 docs/notes/swe/SA-303.md。

### 驗收條件
REQ-285 AC-285-01～11（對照表見前一輪說明，未變）。

本輪僅重推觸發新 CI 與重審，不合併、不移除 worktree、不直接執行 gh。
