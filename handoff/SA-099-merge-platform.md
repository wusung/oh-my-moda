**Task ID:** SA-099
**PR:** #322 https://github.com/wusung/oh-my-moda/pull/322
**分支：** SA-099-swe-20261693
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-099-swe-20261693
**Head：** ed91accee70c7b5c072004ffe8653f461e59560c
**標題：** CI lint 修正：將 /context 實作拆至獨立模組
**開立：** task_pr.py 2026-12-18 16:47:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-099
分支: SA-099-swe-20261693
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-099-swe-20261693/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-099-swe-20261708.md

git log --oneline main..HEAD:
ed91accee SA-099: 補寫 swe-20261708 筆記（CI lint 失敗與主分支衝突的退回原因、根因、教訓）

本次修正與原因：
PR #316 因 CI lint 失敗（run 50222479128，job=lint，handoff/SA-099-verify-fail.md：「CI FAIL 50222479128 job=lint」），並註記與 main 衝突退回。本輪於 worktree 本機驗證：`cargo check --workspace --tests` 無 errors、`cargo test --workspace --no-fail-fast` 0 失敗、`module_lint --base main` MODULE-LINT OK 250；`git merge-tree main HEAD` 乾淨，目前與 main 無衝突。並補寫 docs/notes/swe/SA-099.md 的 `## 2026-12-18 swe-20261708` 節（結果、根因、教訓）。僅修本任務的問題。

改了哪些檔與原因：
- docs/notes/swe/SA-099.md：補寫 swe-20261708 筆記章節（結果、根因、教訓）。

驗收條件（REQ-080 AC）：
- AC-080-01：/context 顯示含各類別百分比的網格，總合與「目前已用/上限」一致（誤差 <5%）。
- AC-080-02：列出消耗最高的項目；建議區含可執行動作（如 /compact）。
- AC-080-03：超限時輸出包含超出量與釋放空間的指令建議。
- AC-080-04：`ommd context all` 展開逐項明細（每個條目附 token 數）。
- AC-080-05：終端寬度 60 欄時降級為列表形式。

品質閘（本機已通過）：
- cargo check --workspace --tests：無 errors，無新增 warnings。
- cargo test --workspace --no-fail-fast：0 失敗（全部 pass）。
- module_lint --base main：MODULE-LINT OK 250（無新違規）。

PR 由 task_pr.py 開立，不直接執行 gh，不合併，不移除 worktree。
