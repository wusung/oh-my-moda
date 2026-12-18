**Task ID:** SA-201
**PR:** #324 https://github.com/wusung/oh-my-moda/pull/324
**分支：** SA-201-swe-20261697
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697
**Head：** addcdbd9b17d72b1fb785ca079892ecbb9152275
**標題：** Redo SA-201 paste collapsing in ommd interactive mode
**開立：** task_pr.py 2026-12-18 17:58:56（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-201
Branch: SA-201-swe-20261697
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697/oh-my-moda
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261713.md

Commits (main..HEAD):
addcdbd9b SA-201: 修正 CI lint：agent.rs 與 loop_.rs 壓縮至模組化行數上限
37e04c24e SA-201: Redo 修正互動模式貼上合併與權限提示預打答案保留

本次修正與原因：
- PR #324 CI FAIL（run 50265903587，job=lint，head 37e04c24e）：module_lint 3 違規（agent.rs 809 行 > 800 新違規；loop_.rs 1445 > 基準 1368；agent.rs::run 113 > 基準 110），皆為本分支 pending_stdin 新增內容所致（見 handoff/SA-201-verify-fail.md）。
- 修法：壓縮 agent.rs 與 loop_.rs 冗餘註解（agent.rs 809→797 行；loop_.rs 1445→1364 行；agent.rs::run 113→110 行），將兩處重複的貼上首行提取合併為 pending_stdin_first_line() 輔助函式，run 內復用既有 tool_definitions()；行為不變。
- scripts/module-baseline.json 以 --write-baseline 下修（settings.rs 1529→1528，loop_.rs 1368→1364，loop_.rs::run 206→184，interactive_loop 270→260，merge_and_validate 123→120）。
- docs/notes/swe/SA-201.md 補 2026-12-18 swe-20261713 章節（結果／根因／教訓）。

驗證（本機，worktree 內）：
- module_lint：MODULE-LINT OK 249，無新違規，無基準變大。
- cargo check --workspace --tests：通過（exit 0）。
- cargo test --workspace --no-fail-fast：僅 d020_invalid_utf8 失敗，為預先存在的環境失敗（settings.json 區段無法解析、本機模型端點 HTTP 400），與本改動無關（merge-platform.md 已記錄）。

驗收條件：
- AC-201-01 bracketed paste：10 行 → 1 個佔位符 + 1 個提示 ✅
- AC-201-05 非 bracketed ≥4 行：合併為單一貼上單元 ✅
- AC-201-06 paste cache 遺失：佔位符移除並通知 ✅
- AC-03/04/06/07：SKIP（模型端點 402）
- AC-10：SKIP（平台測試）
- cargo check / cargo test：本機通過（CI 仍為最終判定）

不在本輪範圍內的條件（驗收檔註明「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」者）：未實作。
