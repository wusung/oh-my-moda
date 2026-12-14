**Task ID:** SA-215
**PR:** #116 https://github.com/wusung/oh-my-moda/pull/116
**分支：** SA-215-swe-20261313
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-215-swe-20261313
**Head：** 69515a1e9a586f2ae57a1a1f6c63874b5f87c729
**標題：** SA-215 Agents file (--agents-file) (REQ-213)
**開立：** task_pr.py 2026-12-14 11:39:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-215
**Branch:** SA-215-swe-20261313
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-215-swe-20261313/oh-my-moda
**Commits (main..HEAD):**
69515a1e Merge branch 'main' into SA-215-swe-20261313
f78d2f71 SA-215: 修正 --print --agents/--agents-file 載入抽出 helper，使 default.rs::run 回到模組化基準（修 CI lint 失敗）
5afe8fc9 SA-215: 實作 Agents file (--agents-file) (REQ-213)

**本次修正與原因:**
PR #116 CI lint job=lint（run 49165386324）失敗：`oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs::run` 325 行 > 模組化基準 318 行，擋下合入 main。
修正：將 `--print` 路徑的 `--agents`/`--agents-file` 載入從 `default.rs::run` 抽為獨立 `load_print_agent_types` 函式，並移除一處空白行，使 `run` 從 325 行回到 318 行（等於基準上限，不超過）。行為不變：載入失敗仍以 stderr 警告並繼續啟動（FR-213-04）。另新增 `docs/notes/swe/SA-215.md` 本輪筆記（2026-12-14 swe-20261322，引用 SA-215-verify-fail.md 原失敗項、根因與教訓）。
僅修本任務問題；未動模組化基準檔，未新增原始碼檔案。已以 `scripts/py/module_lint.py` 本地驗證 MODULE-LINT OK（exit 0）。未在本機編譯，build／test 由 CI 判定。

**驗收條件 (REQ-213):**
- AC-213-01: `ommd --agents-file --agents /path/to/file.json --print "test"` 成功載入代理並執行 print。
- AC-213-02: 不存在的檔案路徑顯示 "Failed to read agents file: ..." 錯誤。
- AC-213-03: 無效 JSON 顯示 JSON 解析錯誤。
- AC-213-04: 未指定 `--agents-file` 時 `--agents '[{"name":"direct"}]'` 仍直接載入 JSON 字串。
