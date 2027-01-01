**Task ID:** SA-178
**PR:** #1219 https://github.com/wusung/oh-my-moda/pull/1219
**分支：** SA-178-swe-20262993
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-178-swe-20262993
**Head：** edd2e5e61c132843e5c609b24ba24fedd80541fa
**標題：** SA-178 seg2a：單一記憶目錄解析與 memory path/list/--bare
**開立：** task_pr.py 2027-01-01 23:21:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task ID
SA-178 (seg2a)

## 分支
SA-178-swe-20262993

## Worktree
/home/ubuntu/Workspace/oh-my-moda-wt/SA-178-swe-20262993

## 派件單
handoff/SA-178-seg2a-lead.md（絕對路徑：/home/ubuntu/Workspace/oh-my-moda-wt/SA-178-swe-20262993/handoff/SA-178-seg2a-lead.md）

## commits（main..HEAD，共 11 個，皆為 seg2a 修）
$(git log --oneline main..HEAD)

## 改了哪些檔與原因（merge-base 04a47e9008 → HEAD，共 18 檔）
- `crates/oh-my-moda-agent/src/tool/memory_dir.rs`（新）：`resolve_memory_dir`、`project_key_for`、`old_project_key_for`、`to_base36`、`has_md_files`、`symlink_outside`、`create_dir_700`，單一記憶目錄解析函式供 CLI、memory 工具、protected_paths、block_gate 共用。
- `crates/oh-my-moda-agent/src/tool/memory_dir/tests.rs`（新）：unit tests（project_key_for 編碼、長鍵雜湊、to_base36、symlink_outside、create_dir_700）。
- `crates/oh-my-moda-cli/tests/it/sa178_seg2a_dir.rs`（新）：19 個整合測試（OMD/OMMD 一致性、`--bare` 不捕獲、0o700/既有權限不變、連出連結拒絕、目錄內連結可用、`path`/`list` 不建目錄、`list` stderr 註記、長鍵截斷、`--project` 不截斷、兩 repo 各自目錄、舊名 OMD_）。
- `crates/oh-my-moda-agent/src/tool/mod.rs`：加 `pub mod memory_dir;`。
- `crates/oh-my-moda-agent/src/tool/memory.rs`：`project_key_for`/`memory_dir_for`/`default_project_key` 委派 `memory_dir`；`dir_from_env` 改 `lookup_env` 認 `OMD_`；`write_memory` 用 `create_dir_700`、寫前 `symlink_outside` 檢查；移除本地重複實作。
- `crates/oh-my-moda-cli/src/memory.rs`：`project_key_for` 委派 agent 端；`list_memories` 不建目錄；`write/read/delete` 用 `create_dir_700` + `symlink_outside`；新增 `MemoryCommand::Path`。
- `crates/oh-my-moda-cli/src/commands/memory.rs`：`list` stderr 印 `(auto memory: on|off)`；`Path` 印絕對路徑不建目錄；修正 String 移動語義（E0382）。
- `crates/oh-my-moda-cli/src/commands/purge.rs`：`project_key_for` 用 `memory_dir::project_key_for`；孤立目錄偵測同時檢查舊鍵與新鍵；移除本地重複。
- `crates/oh-my-moda-agent/src/agent.rs`：自動擷取加 `!self.bare && !self.settings.bare` 守衛。
- `crates/oh-my-moda-agent/src/auto_memory.rs`：`load` 用 `resolve_memory_dir`；MEMORY.md 連出連結略過並警告。
- `crates/oh-my-moda-agent/src/loop_/block_gate.rs`：`with_block_context` 用 `resolve_memory_dir`。
- `crates/oh-my-moda-agent/src/loop_/protected_paths.rs`：`protected_session` 用 `resolve_memory_dir`。
- `crates/oh-my-moda-agent/src/scratchpad.rs`：專案鍵用 `project_key_for`；移除本地 `slugify`。
- `crates/oh-my-moda-agent/src/scratchpad/tests.rs`：`slugify` → `project_key`。
- `crates/oh-my-moda-cli/tests/it/main.rs`：加 `mod sa178_seg2a_dir;`（字母序）。
- `docs/usage.md`：補 `memory path`、`list` stderr 註記說明。
- `docs/notes/swe/SA-178.md`：記錄 seg2a 清單、決定、尚未做項目（seg2b/seg2c）。
- `handoff/SA-178-seg2a-lead.md`：寫入 `## Reply` 記錄 commit/check/lint/test 結果。

## 驗收條件（seg2a）
1. `resolve_memory_dir` 統一解析記憶目錄，優先序：`--project` > `OMMD_MEMORY_DIR`（含 `OMD_` 舊名）> `<HOME>/.claude/projects/<key>/memory`；新建目錄 0o700、既有目錄權限不變。
2. 符號連結連出記憶目錄外者：讀寫拒絕、帶入略過並寫 stderr 警告；目錄內連結可用。
3. 專案鍵：≤200 原樣；>200 取前 200 + `-` + base36 雜湊（i32 wrapping h*31+c，i32::MIN 尾碼 zik0zk）；`--project` 不截斷不雜湊。
4. 舊/新鍵回退：新目錄有 .md 用新的；否則舊目錄有 .md 用舊的並警告；兩者皆無用新的；兩邊都有用新的仍警告舊路徑；不搬移、不改名、不刪。
5. `--bare` 停止自動擷取（`!self.bare && !self.settings.bare`）。
6. `memory path` 印絕對路徑、不建目錄；`memory list` 不建目錄、stderr 印 `(auto memory: on|off)`。
7. `purge` 孤立目錄偵測同時檢查舊鍵與新鍵。
8. module_lint 通過（MODULE-LINT OK 1688）；main.rs/lib.rs ≤200 行、其他 .rs ≤800 行、單一函式 ≤100 行、src/ inline tests ≤30 行。

## 測試結果
- GitHub Actions quick_test.py `test oh-my-moda-cli sa178_`：QUICK PASS，19 passed, 0 failed（run 53156679255）。
- 工作樹乾淨，HEAD=f377d55985。
- seg2b/seg2c 仍阻塞中，不在此 PR 處理。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
