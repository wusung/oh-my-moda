**Task ID:** SA-201
**PR:** #324 https://github.com/wusung/oh-my-moda/pull/324
**分支：** SA-201-swe-20261697
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697
**Head：** f03fa322cdc2a61cae1a8224cbd00585917f1d2c
**標題：** Redo SA-201 paste collapsing in ommd interactive mode
**開立：** task_pr.py 2026-12-18 20:12:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-201
Branch: SA-201-swe-20261697
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261724.md
Verify-fail: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-verify-fail.md

**純文件：** 是

本次修正與原因：
- PR #324 head d4a8ce11c 僅剩退回「CI FAIL 50288665346：d020_invalid_utf8::non_tty_invalid_utf8_exits_with_explicit_error」（run=50288665346，base=50272222579）。本機再驗：module_lint MODULE-LINT OK 255；cargo check --workspace --tests exit 0；cargo test --workspace --no-fail-fast sa201 4/4（AC-201-01/05/06 全綠）；唯一失敗 d020 為 /home/ubuntu/.ommd/settings.json 區段無法解析＋端點 HTTP 400，屬預先存在環境失敗、與本改動無關，不列為本任務缺陷，故本輪無程式碼修正，僅補 docs/notes/swe/SA-201.md swe-20261724 筆記（結果／根因／教訓）。
- 程式碼與 AC-201-10 pty 測試已於既往 commit 併入（sa201_paste_collapse.rs 4 測試、interactive.rs 原始位元組 stdin 狀態機），本輪無行為改動；只修本任務的阻塞項（d020 環境失敗不屬本任務）。

Commits (main..HEAD):
f03fa322c SA-201: swe-20261724 本機驗證全綠，僅 d020 環境失敗與本任務無關；補筆記
d4a8ce11c SA-201: 對齊 module-baseline.json 與 main 的 settings.rs 行數，補 swe-20261721 修正筆記
f8b22a0c3 Merge branch 'main' into SA-201-swe-20261697
d11cafd61 SA-201: 補入 AC-201-10 pty 貼上合併整合測試並提升 CI 穩定度
addcdbd9b SA-201: 修正 CI lint：agent.rs 與 loop_.rs 壓縮至模組化行數上限
37e04c24e SA-201: Redo 修正互動模式貼上合併與權限提示預打答案保留

本機驗證（worktree 內，合併 main 後）：
- module_lint：MODULE-LINT OK 255（plain）
- cargo check --workspace --tests：exit 0
- cargo test --workspace --no-fail-fast：sa201 4/4 全綠；d020_invalid_utf8 為環境失敗（settings.json 區段無法解析、端點 HTTP 400），與本改動無關

驗收條件：
- AC-201-01 bracketed paste：10 行 → 1 個輸入單元，模型僅收到 1 次且全文不含佔位符（sa201_paste_collapse.rs）。
- AC-201-05 非 bracketed ≥4 行：合併為單一貼上單元，模型僅收到 1 次且含全部 5 行。
- AC-201-06 paste cache 遺失：佔位符移除並印出 paste cache lost 通知；/ 指令路徑下不呼叫模型。
- AC-03/04/06/07：SKIP（模型端點 402）。
- AC-10：SKIP（平台測試）。
- cargo check / cargo test：本機通過（CI 仍為最終判定）。

不在本輪範圍內的條件：未實作。
