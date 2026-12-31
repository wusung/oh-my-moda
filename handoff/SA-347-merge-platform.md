**Task ID:** SA-347
**PR:** #1067 https://github.com/wusung/oh-my-moda/pull/1067
**分支：** SA-347-swe-20262729
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262729
**Head：** eddb3e8e29e919a903f9703d7176a9d037a6a74b
**標題：** 子代理的對話寫入紀錄檔，並隨會話清理
**開立：** task_pr.py 2026-12-31 10:59:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-347（REQ-310 批次 5b 第 2 部分；接續 PR #1059）
**分支：** SA-347-swe-20262729
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-347-swe-20262729.md

## 結果

PR #1059 讓子代理能壓縮自己的對話，但紀錄只在記憶體。本 PR 把它寫成檔案，並隨會話一起清理。

- 位置：`~/.moda/sessions/<session-id>/subagents/agent-<uuid>.jsonl`，與 Claude Code 相同。子代理再啟動的子代理放在同一個目錄。目錄 0700、檔案 0600。
- `--no-session-persistence` 時不寫檔。目錄是符號連結、屬於他人或無法建立時，改用記憶體，子代理照常執行。
- `-c`、`--resume` 不會載入子代理的紀錄。
- 超過 `cleanupPeriodDays` 或執行 `ommd purge` 時，`tool-results` 與 `subagents` 一起刪除。只刪 ommd 建立的檔案，認不得的檔案保留並列出位置；`subagents` 本身是連結時不進入。

## 位置

- 紀錄檔位置與檔名判斷：`oh-my-moda-agent/src/subagent/transcript.rs`
- 清理：`oh-my-moda-agent/src/tool/output_limit/store.rs`（`OWN_DIRS`、`clear_dir`）與 `store/purge.rs`
- CLI：`oh-my-moda-cli/src/commands/purge/`、`src/session/retention/tool_results.rs`
- 使用說明：`docs/usage.md` 的 `/autocompact` 與 `ommd purge`；筆記：`docs/notes/swe/SA-347.md`

## 審查時修正

第一版清理沒有先確認目錄本身，`subagents` 是連結時會刪掉連結目標裡的檔案。已修正並補測試（`987317bf1`）。

## 測試（GitHub Actions）

`987317bf1`：

- oh-my-moda-agent `--lib` 1520 項（run 52886235043）、oh-my-moda-cli `--lib` 308 項（52886520523）
- oh-my-moda-cli：`sa347_` 82 項（52886760958）、`sa314_` 17 項（52887322201）、`sa089_` 11 項（52887613022）、`sa381_` 28 項（52887872660）、`sa390_` 13 項（52888160496）全部通過

`0ac7041d3`（只更正一行測試預期）：`sa344_` 18 項通過（52888760501）。更正前同一組有 1 項失敗（52887061562），原因是新測試把項目數寫成 `2/2`，實際應為 `1/1`。

`d111_` 第一次 4 項通過、1 項失敗（52888420248）：`ac14_heartbeat_during_slow_tool` 預期兩則心跳，收到三則。該次執行機器很慢，本 PR 沒有改到心跳。重跑結果：5 項全部通過（52889532297）。

## 不在本 PR

摘要備援模型（FR-310-14）、壓縮 hook（FR-310-21、22）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1067 b60509c210f4086777ec0da13a7ec836624416b8（pr_merge.py）
