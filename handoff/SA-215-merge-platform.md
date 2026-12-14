**Task ID:** SA-215
**PR:** #116 https://github.com/wusung/oh-my-moda/pull/116
**分支：** SA-215-swe-20261313
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-215-swe-20261313
**Head：** 18aafa497b4f117dfb36e0986c10877b209ab14a
**標題：** SA-215 Agents file (--agents-file) (REQ-213)
**開立：** task_pr.py 2026-12-14 16:15:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-215
**Branch:** SA-215-swe-20261313
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-215-swe-20261313
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-215-swe-20261330.md
**Commits (main..HEAD):**
18aafa49 SA-215: 修正 boot3_hooks a4 hook fixture 改用 POSIX 語法，使 `sh -c` 執行不語法錯誤（修 CI boot3_hooks::a4_real_git_guard_blocks_git_stash 新失敗）
69515a1e Merge branch 'main' into SA-215-swe-20261313
f78d2f71 SA-215: 修正 --print --agents/--agents-file 載入抽出 helper，使 default.rs::run 回到模組化基準（修 CI lint 失敗）
5afe8fc9 SA-215: 實作 Agents file (--agents-file) (REQ-213)

**本次修正與原因:**
PR #116 CI 重驗（run 49206885637）新失敗 `boot3_hooks::a4_real_git_guard_blocks_git_stash`（分類：實作缺陷），阻擋 SA-215 合入 main。
根因：main 併入分支後，`oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs` 的 a4 改為自包含 hook fixture；ommd 以 `sh -c` 執行 hook 命令，fixture 用 bash-only here-string `<<<"$in"`，於 `/bin/sh=dash` 環境拋出 `sh: 2: Syntax error: redirection unexpected`，hook fail-closed 拒絕，tool_result 不含「已攔截」，測試於 `boot3_hooks.rs:558` 斷言失敗。
修正：將 fixture 改為僅用 POSIX 語法的 `printf '%s' "$in" | jq -r ...`；不動模組化基準檔，不新增原始碼檔案；只修本任務 PR 的 CI 阻擋項。
本機驗證：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` EXIT=0（boot3_hooks 10/10 通過）；`scripts/py/module_lint.py` MODULE-LINT OK（exit 0）。build／test 以 CI 為最終判定。

**驗收條件 (REQ-213):**
- AC-213-01: `ommd --agents-file --agents /path/to/file.json --print "test"` 成功載入代理並執行 print。
- AC-213-02: 不存在的檔案路徑顯示 "Failed to read agents file: ..." 錯誤。
- AC-213-03: 無效 JSON 顯示 JSON 解析錯誤。
- AC-213-04: 未指定 `--agents-file` 時 `--agents '[{"name":"direct"}]'` 仍直接載入 JSON 字串。

**未做事項：** 無（僅修 CI 阻擋項；REQ-213 驗收由 CI/review 判定）。

**已合入：** PR #116 59356ebaa911403056311a036d2e2805b8a4e1a0（pr_merge.py）
