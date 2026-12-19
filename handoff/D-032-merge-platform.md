**Task ID:** D-032
**PR:** #427 https://github.com/wusung/oh-my-moda/pull/427
**分支：** D-032-swe-20261888
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-032-swe-20261888
**Head：** 735386c8a6f0d109853f05c13d2801535c3e4bb9
**標題：** worktree 隔離只套 linked worktree 與寫入
**開立：** task_pr.py 2026-12-20 03:49:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-032：worktree 隔離只套 linked worktree 與寫入

- **Task ID：** D-032
- **分支：** D-032-swe-20261888
- **Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-032-swe-20261888
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-032-swe-20261888.md

### git log --oneline main..HEAD
```
735386c8a D-032: worktree 隔離只套 linked worktree 與寫入
```

### 改了哪些檔與原因
- `crates/oh-my-moda-agent/src/tool/worktree_access.rs`：`detect_cwd_worktree_root()` 改為 `--git-dir` 與 `--git-common-dir` 正規化後不同（linked worktree）才回傳根，一般 repo 主 working tree 回 None（原本把任何 git repo 當 worktree）；`is_path_allowed()` 讀取直接允許、寫入 worktree 外仍拒絕（D-028 範圍只限寫入，對標 Claude Code）。state 檔路徑不變。
- `crates/oh-my-moda-agent/src/tool/worktree_access/tests.rs`：新增 4 測試（一般 repo fallback=None、linked worktree 回傳根、跨 worktree Write／Bash 寫入被拒且本 worktree 寫入允許、讀取 repo 外 Read／Bash cat 不被拒）；舊 cwd fallback 測試斷言與新規格相反，改寫。
- `crates/oh-my-moda-cli/src/args.rs`、`args/help.rs`、`setup.rs`：`--permission-prompts auto` 說明原寫「NO path isolation」與實際不符，改為如實描述（只在 linked worktree 或 EnterWorktree 狀態下阻擋寫入 worktree 外；讀取不隔離）。

### 驗收條件
- AC-1：一般 git repo cwd，auto -p 以 Read 讀 repo 外檔案成功（D-028.sh 觀察 X）。
- AC-2：cwd 在 linked worktree wtA，Write／Bash 寫入 wtB 仍被拒（1a/1b），本 worktree 寫入正常（1c）。
- AC-3：auto 模式說明文字與實際行為一致。
- AC-4：cargo test 全通過，新增單元測試涵蓋交接單 Scope 第 4 點。

### 本機驗證
- `cargo check --workspace --tests`：通過（只有既有 warning）
- `cargo test -p oh-my-moda-agent --lib worktree_access`：10 passed; 0 failed
- `cargo test --workspace --no-fail-fast`：1291 passed、2 failed（sa201_paste_collapse 兩項 PTY 逾時、輸出空）；單獨重跑該檔 4 passed; 0 failed，與本改動無關

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #427 09e43904b76461cdeaa0a9415775f7e703328cef（pr_merge.py）
