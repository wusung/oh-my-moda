**Task ID:** D-055
**PR:** #467 https://github.com/wusung/oh-my-moda/pull/467
**分支：** D-055-swe-20261926
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-055-swe-20261926
**Head：** ba1a1f825395c006308f677ac1a2df95edbcbc69
**標題：** D-055: memory write 寫入索引並對齊 CC 格式
**開立：** task_pr.py 2026-12-20 09:21:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-055
**分支：** D-055-swe-20261926
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-055-swe-20261926
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-055-swe-20261926.md

## Commits（git log --oneline main..HEAD）
```
ba1a1f825 D-055: memory write 先寫檔再更新索引、空描述用名稱、CC 索引格式、錯誤 exit≠0
```

## 改動
- `crates/oh-my-moda-cli/src/memory.rs`
  - `write_memory`：先寫記憶檔，成功後才更新 MEMORY.md；內容自帶 frontmatter 時原樣寫入（不再包第二層 frontmatter）。
  - 索引描述：frontmatter description 為空時用 name；`list_memories` 不再把 MEMORY.md 當條目、依名稱排序。
  - `update_memory_index`：既有非空索引逐行 upsert（同名 `](<name>.md)` 原位取代、不重複追加，其他手寫行保留）；索引不存在或為空（舊版 0 byte）時由目錄掃描重建。
  - `list_output`：MEMORY.md 為空時退回掃描輸出。
  - `extract_description` 改為寬鬆解析 YAML（不要求完整 metadata 結構），多行描述壓成單行。
  - 找不到檔案訊息帶名稱：`Memory file not found: <name>`。
- `crates/oh-my-moda-cli/src/commands/memory.rs`：list／read／write／delete 錯誤一律 stderr `Error: …` 並 exit 1。
- `crates/oh-my-moda-cli/tests/memory.rs`：新增 5 個測試；`test_invalid_memory_name` 改為預期 failure（範圍 4）。
- 不在範圍：`--print` 注入 memory（SA-178）。

## 驗收條件
- (a) `d055_write_without_frontmatter_indexes_name`：無 frontmatter 寫入後 MEMORY.md 為 `- [marker](marker.md) — marker`，list 可見
- (b) `d055_write_with_frontmatter_uses_description`：摘要取 frontmatter description，檔內只有一個 frontmatter
- (c) `d055_write_same_name_twice_keeps_one_index_line`：同名寫兩次索引只有一行，手寫行保留
- (d) `d055_read_missing_exits_nonzero`：read 不存在名稱 exit≠0
- (e) `d055_ac_211_01_write_then_list_black_box`：`ommd --project my-project memory write/list` 子程序黑箱（AC-211-01）

## 測試
- `cargo test -p oh-my-moda-cli --test memory`：14 passed; 0 failed
- `cargo check --workspace --tests`：Finished
- `cargo test --workspace --no-fail-fast`：1450 passed、3 failed（皆 `d018_input_echo` PTY 測試，全量負載下 20 秒逾時）；單獨重跑 `cargo test -p oh-my-moda-cli --test d018_input_echo`：4 passed; 0 failed
- `module_lint.py --repo <worktree>`：MODULE-LINT OK 372

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #467 3bdbe3c53b2c64837f32c78004a8daea20a6a726（pr_merge.py）
