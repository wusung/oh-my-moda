**Task ID:** SA-093
**PR:** #291 https://github.com/wusung/oh-my-moda/pull/291
**分支：** SA-093-swe-20261647
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20261647
**Head：** f76c92db6afeb0e7712e9e893953a53f0e1fc83a
**標題：** SA-093 實作沙箱執行階段強制（寫入／網路／excludedCommands，清晰錯誤訊息）
**開立：** task_pr.py 2026-12-18 01:26:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-093
**分支:** SA-093-swe-20261647
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20261647/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-093-swe-20261647.md
**git log main..HEAD:**
f76c92db6 SA-093: 合併 main 後下修 module baseline
107247e0c SA-093: 修正 CI lint 違規（loop_.rs 超基準、permission_gate 超函式行上限）
fac4ec94f Merge branch 'main' into SA-093-swe-20261647

**本次修正與原因：**
PR #291 CI lint 失敗（run 50102209535，job=Lint，合入 main 前擋下）；見 handoff/SA-093-verify-fail.md 原文："CI FAIL 50102209535 job=lint"。module_lint 判定：oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs 1382 行＞基準 1369、fn permission_gate 108 行＞FN_MAX 100（AGENTS.md「程式碼結構：模組化」上限；基準棘輪只能下修，不可調高）。根因：REQ-073 沙箱強制在 loop_.rs::permission_gate 加入 13 行。
修法：將沙箱強制移入 crates/oh-my-moda-agent/src/tool/sandbox::bash_deny_reason，壓縮 permission_gate 內部，使 loop_.rs 回到 1368 行（≤1369 基準）、permission_gate ≤100 行；以 scripts/py/module_lint.py --write-baseline 下修 scripts/module-baseline.json（loop_.rs 1369→1368；agent.rs::run 與 main 基準相等 110，無項目調高）；與 main 解衝突（git merge main，不 rebase）。

**驗收條件（REQ-073）：**
- sandbox.enabled 為 false 時不攔截，行為等同未啟用（FR-073-08）。
- 寫入家目錄等非工作目錄／暫存目錄的目標被拒絕；工作目錄內寫入放行（FR-073-01／02）。
- denyWrite 優先於 allowWrite（FR-073-02）。
- 未列入 allowedDomains 的 curl 被拒絕；列入後放行（FR-073-02／03）。
- excludedCommands 列入者不進沙箱，其他命令仍受限（FR-073-04）。
- 錯誤訊息指出被拒目標與對應設定鍵（FR-073-07、NFR-073-04）。
- 本機 `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 全部通過（0 失敗）；`scripts/py/module_lint.py` 為 MODULE-LINT OK。

**未做：** 無。PTY 測試 d018_input_echo 為既往 flaky（重跑 4/4 通過），與本任務無關，不在此 PR 修正範圍。

**已合入：** PR #291 192f6874684dbb6c5a993a8b538497fadfd9accd（pr_merge.py）
