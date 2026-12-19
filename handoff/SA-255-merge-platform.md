**Task ID:** SA-255
**PR:** #358 https://github.com/wusung/oh-my-moda/pull/358
**分支：** SA-255-swe-20261778
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-255-swe-20261778
**Head：** aa62a7744bb7b20646ffd9d52234b47e286435bf
**標題：** Redo 修正 ommd 啟動前四行輸出順序（AC-249-01）
**開立：** task_pr.py 2026-12-19 04:54:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-255 Redo：修正 ommd 互動模式啟動前四行輸出順序（AC-249-01）

Task ID: SA-255
分支: SA-255-swe-20261778
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-255-swe-20261778
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-255-swe-20261778.md
Commits (main..HEAD):
aa62a7744 SA-255: Redo 修正啟動前四行輸出順序（warning、Session、版本、Type /help）

修正對應（逐條回應退回原因；docs/acceptance/SA-255.md PM 判定 2026-12-18，ACCEPTANCE FAIL，分類實作缺陷）：
- AC-249-01 ❌（仍失敗）：啟動前三行未含純文字 warning、Session、版本號；第 4 行並非「Type /help for available commands.」。
  修正：crates/oh-my-moda-cli/src/interactive.rs 的 interactive_loop 將啟動輸出重排為 Session（app.rs 建立會話時已印）→ 單行啟動警告（多條合併，避免擠開第 4 行）→ 版本號 →「Type /help for available commands.」。新增 setup::collect_startup_warnings 統一收集 settings/自動授權提示/沙箱不可用警告（各條 once），load_settings 改為薄包裝印出；app.rs、slash handler、remote_control 等其他呼叫點行為不變。
- AC-249-02 ✅：歡迎框標題已採 PRODUCT_NAME，不含「Welcome to Claude Code!」（此分支無須再改）。
- AC-249-03 ✅、AC-249-04 ✅：首兩輪實測已通過，本次未變動。
- AC-249-05 ⏭：pty 線性化無法黑箱斷言列分列；原始碼 welcome::prompt_with_footer 將 footer 置於提示列下一行，維持不變。

驗證：
- cargo check --workspace --tests：通過（最終狀態，Finished，exit 0）
- cargo test --workspace --no-fail-fast：全綠（sa201 兩案為 flaky 計時測試，重跑通過）
- scripts/py/module_lint.py：MODULE-LINT OK 275；baseline 下修 interactive_loop 267→266（scripts/module-baseline.json，同一 commit）
- 本機無法 cargo build：cargo-limit.sh 閘門規定 oh-my-moda-wt/ 僅放行 check/test，執行檔由 CI 產出；tests/acceptance/SA-255.sh 實執交由 QA/CI（CI 為最終判定）。預期首四行：Session → warning → 版本號 →「Type /help for available commands.」

**已合入：** PR #358 ae3b58bbf07807405f166cb419f4bed8a2372e60（pr_merge.py）
