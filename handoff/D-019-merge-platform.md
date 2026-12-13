**Task ID:** D-019
**PR:** #93 https://github.com/wusung/oh-my-moda/pull/93
**分支：** D-019-swe-20261281
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-019-swe-20261281
**Head：** 06e0263d91b042f247e38d589797138e5ec4ac56
**標題：** D-019: 互動模式 Agentic loop 上限 10→1000，加入 --max-turns 旗標
**開立：** task_pr.py 2026-12-13 11:35:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-019 CI lint 修正（重推 PR #93，同一張 PR 更新後重新 review）

## 本次修正與原因
CI `lint` job（run 49039382950）以 `scripts/py/module_lint.py` 檢查模組化上限，D-019 在 `main()` 新增 13 行導致違規：
- `oh-my-moda/crates/oh-my-moda-cli/src/main.rs` 257 → 269 行（基準 257）
- `oh-my-moda/crates/oh-my-moda-cli/src/main.rs::main` 145 → 158 行（基準 145）

修正：
- `crates/oh-my-moda-cli/src/args.rs`：新增 `pub(crate) fn apply_max_turns(print: bool, max_turns: Option<u32>)`，封裝 `--max-turns` 的印模式／互動模式處理（--print 寫入 OMMD_MAX_ITERATIONS；純互動模式傳入 `--max-turns` 則印錯誤並 `exit 2`，行為與原設計不變，REQ-196 OQ-4）。
- `crates/oh-my-moda-cli/src/main.rs`：將上述區塊改為單一呼叫 `apply_max_turns(args.print, args.max_turns)`。

本機以 `module_lint.py` 驗證為 `MODULE-LINT OK 118`（exit 0），未新增違規、未擴大既有違規；main.rs 256 行、main() 145 行，皆回到 `scripts/module-baseline.json` 基準內。本機不編譯，build／test 由 GitHub Actions 判定。

## `git log --oneline main..HEAD`
06e0263d D-019: 修正 CI lint（--max-turns 抽出 args.rs::apply_max_turns）
67e6ca07 D-019: 互動模式 Agentic loop 上限 10→1000，加入 --max-turns 旗標與 graceful wrap-up

## 驗收條件
- 程式碼已修改並 commit（訊息含 Task ID D-019）。
- `module_lint.py` 無違規（MODULE-LINT OK）；build／test 以 GitHub Actions 判定。
- 不合併、不寫測試報告／QA、不移除 worktree。
