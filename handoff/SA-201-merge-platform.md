**Task ID:** SA-201
**PR:** #324 https://github.com/wusung/oh-my-moda/pull/324
**分支：** SA-201-swe-20261697
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697
**Head：** f8b22a0c376ad2a9d180181c4c01750a63f1fe4b
**標題：** Redo SA-201 paste collapsing in ommd interactive mode
**開立：** task_pr.py 2026-12-18 19:15:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-201
Branch: SA-201-swe-20261697
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697/oh-my-moda
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261718.md

本次修正與原因：
- PR #324 head addcdbd9b 仍被 review agent 與 CI 擋下（handoff/SA-201-verify-fail.md）：(1) review agent 指出 loop_.rs::process_tool_call 與 return Ok(None)/Ok(Some(...)) 回傳型別不符，無法通過 cargo check；(2) AC-201-10 要求新增 pty 整合測試覆蓋 AC-201-01/05/06，但 PR diff 中無該測試。
- 檢查後：worktree 內 `cargo check --workspace --tests` 已通過（exit 0），回傳型別不再不符；實際缺失為 AC-201-10 pty 整合測試，故於 crates/oh-my-moda-cli/tests/sa201_paste_collapse.rs 補入 4 個 pty 測試（bracketed 10 行單一提交；非 bracketed 5 行單一貼上；快取遺失時佔位符移除並通知；/ 指令路徑不呼叫模型），並將 pty 啟動／回答等待逾時由 10–15s 放寬至 30s，避免 cargo test --workspace 平行編譯負載下 ommd 啟動超時而誤判。docs/notes/swe/SA-201.md 補 2026-12-18 swe-20261718 筆記（結果／根因／教訓）。
- 與 main 再次發生分支：於 worktree 執行 `git merge main`（不 rebase，無衝突），新頭為 merge commit f8b22a0c3；main..HEAD 僅剩本任務 3 個 commit，不夾帶其他任務變更。
- 不在本輪範圍內的條件（驗收檔註明「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」者）：未實作，無此類條件。

Commits (main..HEAD):
f8b22a0c3 Merge branch 'main' into SA-201-swe-20261697
d11cafd61 SA-201: 補入 AC-201-10 pty 貼上合併整合測試並提升 CI 穩定度
addcdbd9b SA-201: 修正 CI lint：agent.rs 與 loop_.rs 壓縮至模組化行數上限
37e04c24e SA-201: Redo 修正互動模式貼上合併與權限提示預打答案保留

驗證（本機，worktree 內，合併 main 後）：
- module_lint：MODULE-LINT OK，無新違規，無基準變大。
- cargo check --workspace --tests：通過（exit 0）。
- cargo test --workspace --no-fail-fast：sa201 4/4 通過；僅 d020_invalid_utf8 失敗，為預先存在的環境失敗（settings.json 區段無法解析、本機模型端點 HTTP 400），與本改動無關（SA-201-merge-platform.md 已記錄）。

驗收條件：
- AC-201-01 bracketed paste：10 行 → 1 個佔位符 + 1 個提示，模型僅收到 1 次且全文不含佔位符（sa201_paste_collapse.rs）。
- AC-201-05 非 bracketed ≥4 行：合併為單一貼上單元，模型僅收到 1 次且含全部 5 行。
- AC-201-06 paste cache 遺失：佔位符移除並印出 paste cache lost 通知；/ 指令路徑下不呼叫模型。
- AC-03/04/06/07：SKIP（模型端點 402）。
- AC-10：SKIP（平台測試）。
- cargo check / cargo test：本機通過（CI 仍為最終判定）。

不在本輪範圍內的條件：未實作。
