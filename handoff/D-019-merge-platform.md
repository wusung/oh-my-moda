**Task ID:** D-019
**PR:** #93 https://github.com/wusung/oh-my-moda/pull/93
**分支：** D-019-swe-20261281
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-019-swe-20261281
**Head：** 67e6ca0705d0b78313a9569681b2704d630abbb5
**標題：** D-019: 互動模式 Agentic loop 上限 10→1000，加入 --max-turns 旗標
**開立：** task_pr.py 2026-12-13 07:18:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-019: 互動模式 Agentic loop 上限 10→1000，加入 --max-turns 旗標

### 變更
- `crates/oh-my-moda-agent/src/loop_.rs`
  - `DEFAULT_MAX_ITERATIONS` 10 → 1000（配合 REQ-196 OQ-1）
  - `max_iterations()` 註解同步更新；`OMMD_MAX_ITERATIONS` 優先、`OMD_MAX_ITERATIONS` 後備＋一次性棄用警告（由 `env::lookup_env` 與 `LEGACY_NAMES` 提供，行為不變）
  - 兩處 `default 10` 註解更新為 `default 1000`
- `crates/oh-my-moda-cli/src/args.rs`
  - 新增 `--max-turns N` clap 旗標（`--help` 揭露）
- `crates/oh-my-moda-cli/src/main.rs`
  - `--print` 模式下 `--max-turns` 寫入 `OMMD_MAX_ITERATIONS` 環境變數
  - 互動模式下傳入 `--max-turns` 則 `exit 2` 並印錯誤訊息，指引使用 `-p` 或 `OMMD_MAX_ITERATIONS`（REQ-196 OQ-4）
- 耗盡時 graceful wrap-up 已在 `run()` 中實作（convergence prompt + 進度摘要 + `error_max_turns` 收尾；`-p` 文字模式 `exit≠0`，json/stream-json 結果非空）

### 驗收
- 程式碼已修改並 commit（訊息含 Task ID D-019）
- 不在本機編譯（build／test 由 GitHub Actions 判定）
- 不合併、不寫測試報告／QA、不移除 worktree
