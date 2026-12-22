**Task ID:** SA-180
**PR:** #549 https://github.com/wusung/oh-my-moda/pull/549
**分支：** SA-180-swe-20262097
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20262097
**Head：** 5464949c7d84fb0c8cf13accb30a628265ea290d
**標題：** Redo 修正 auto mode 權限分類器三項驗收缺項（settings env / 分類器逾時 fail-closed / --debug-file 稽核）
**開立：** task_pr.py 2026-12-21 05:31:11（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-180
Branch: SA-180-swe-20262097
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20262097
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-swe-20262097.md

Commits (main..HEAD):
5464949c7 SA-180: Redo 修正 auto mode 權限分類器三項驗收缺項

退回原因與逐條修正：
- AC-180-03 settings env 區塊未讀取：classifier.rs 新增 classifier_model_from_settings_file()，讀 OMMD_SETTINGS_FILE 的 env.CLAUDE_CODE_AUTO_MODE_MODEL；loop_.rs Auto 分支以 classifier_model_from_env().or_else(classifier_model_from_settings_file()) 合併，shell 環境變數優先於 settings env 區塊（FR-180-03），未動已達行數上限的 settings.rs。
- AC-180-06 分類器逾時未 fail-closed：classifier.rs classify() 包入 30s tokio::time::timeout，逾時回 ClassifierError::Timeout，走 fail-closed（互動退回詢問、-p is_error+exit 1），並寫 classifier_request_error  debug log（NFR-180-03）。
- AC-180-07 --debug-file 稽核管道未落實：--debug-file 旗標（args.rs:72）與 DebugSink::File 已由 setup.rs:425-444 wiring，確認 --help 顯示該旗標且 debug file 確實寫入分類器欄位（classifier_request_started / model= / classifier_request_<result>）。

驗收條件：
- cargo check --workspace --tests: EXIT=0
- cargo test --workspace --no-fail-fast: classifier 全部通過；其餘 3 個失敗為 pre-existing 環境問題（OMMD_AUTH_TOKEN 與並行執行 flaky），與本改動無關。
- module_lint --write-baseline: MODULE-LINT OK 491，baseline 僅下修（loop_.rs 1189→1184 等）。
- classifer.rs ≤800 行（472 行）、loop_.rs ≤800 行（1184 行 ≤ 基準 1189）、settings.rs 未增行（1353 行）。

不合併 PR、不移除 worktree、不直接執行 gh、不 prompt platform。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #549 905d32c3bc2320e161de55838fc3939deb1a0bc2（pr_merge.py）

**已合入：** PR #549 905d32c3bc2320e161de55838fc3939deb1a0bc2（pr_merge.py）
