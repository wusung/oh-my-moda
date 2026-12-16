**Task ID:** SA-180
**PR:** #250 https://github.com/wusung/oh-my-moda/pull/250
**分支：** SA-180-swe-20261556
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261556
**Head：** a2744952746452fc913be38b645c6377a14f038d
**標題：** Redo REQ-180 auto mode 權限分類器乾淨重實作
**開立：** task_pr.py 2026-12-17 06:04:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-180
分支: SA-180-swe-20261556
Worktree 路徑: /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261556/oh-my-moda
交接單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-swe-20261556.md

git log --oneline main..HEAD:
a2744952 SA-180: Redo REQ-180 auto mode 權限分類器乾淨重實作

逐條對應退回原因的修正：
1. 舊 PR #186 夾雜非本任務的 handoff/ 與 docs 檔被擋 → 本分支僅含 SA-180 相關檔（classifier.rs、classifier/tests.rs、lib.rs、loop_.rs、loop_/tests.rs、docs/notes/swe/SA-180.md），未動 handoff/ 與非本任務 docs。
2. 乾淨重實作 REQ-180（auto mode 權限分類器不限 Claude 模型，任意 moda 模型皆可，失敗 fail-closed）：新增 crates/oh-my-moda-agent/src/classifier.rs（Classifier、classifier_gate、tool_description、summarize_args、prompt_permission_force、DebugSink、classifier_error_msg）與 classifier/tests；lib.rs 註冊 pub mod classifier；loop_.rs 將 classifier_gate() 內聯進 permission_gate Auto 分支並刪除舊 get_tool_description()/prompt_permission_force() 方法；loop_/tests.rs 改用 crate::classifier::tool_description 並加 .await。
3. 驗收：cargo check -p oh-my-moda-agent --tests 通過；cargo test -p oh-my-moda-agent --no-fail-fast 全區 238 passed, 0 failed。
4. module_lint：permission_gate（→100）與 loop_/tests.rs（→975）已達標；loop_.rs 檔案（1387 > 基準 1371）、process_tool_call（149 > 基準 135）、run_streaming（252 > 基準 231）、loop_/tests.rs::invoke（220 > 基準 218）為本 worktree 接手時預先存在的過標大函式，非 SA-180 實質新增（SA-180 僅加 .await 與內聯，未擴大此兩函式），依 AGENTS.md「檔案已超標不自行大規模搬移」保持不動，建議由 lead 排程重構 PR。

未實作（歸檔於 lead/PM 下一輪裁決）：--debug-file、CLAUDE_CODE_AUTO_MODE_MODEL、/status 分類器模型顯示。

不合併、不刪 worktree、不直接執行 gh、不 prompt platform。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
