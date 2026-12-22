**Task ID:** D-034
**PR:** #439 https://github.com/wusung/oh-my-moda/pull/439
**分支：** D-034-swe-20261901
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-034-swe-20261901
**Head：** 0e824db9b39547cafe63c702855ea2bf8bcc52fa
**標題：** worktree 隔離只擋寫入其他 linked worktree
**開立：** task_pr.py 2026-12-20 05:33:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-034
**分支：** D-034-swe-20261901（從 main 09e43904b，含 PR #427／D-032）
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-034-swe-20261901
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-034-swe-20261901.md；範圍正本 /home/ubuntu/Workspace/oh-my-moda/handoff/D-034-lead.md

## git log main..HEAD
```
0e824db9b D-034: worktree 隔離只擋寫入同一 repo 的其他 linked worktree
```

## 改檔與原因
- `crates/oh-my-moda-agent/src/tool/worktree_access.rs`：`is_path_allowed` 規則 4 由「寫 worktree 外一律拒絕」改為「目標落在同一 repo 其他 linked worktree 才拒絕」。新增 `canonicalize_target`（不存在的檔用最深既存祖先 canonicalize，防 `..`／symlink 繞過）、`list_worktree_roots`（`git worktree list --porcelain`）、`in_other_linked_worktree`（包含目標的最深根若非主 tree 且非目前 worktree 才拒）。規則 2 改以實體路徑比對。`.worktreeinclude`、state 檔行為不變；拒絕訊息前綴 `worktree isolation blocks access` 不變（D-028.sh 依賴）。
- `crates/oh-my-moda-cli/src/args.rs`、`args/help.rs`、`setup.rs`：auto 模式說明改為「Path isolation only blocks writes into other linked worktrees of the same repository」。
- `crates/oh-my-moda-agent/src/tool/worktree_access/tests.rs`：新增 2 個測試。

## AC 對應
- AC-1（寫主 tree handoff/ 成功）：`test_write_main_tree_and_tmp_allowed`（cwd=wtA 寫 repo/handoff/new.md、repo/README、Bash `echo > repo/h.md` 皆允許）。
- AC-2（寫 wtB 仍拒、本 worktree 正常）：既有 `test_linked_worktree_cross_write_denied`（Write／Bash 寫 wtB 拒、寫 wtA 允許）＋新增 `test_cross_write_bypass_denied`（`wtA/../wtB/x`、相對 `../wtB/sub/new.txt`、wtA 內指向 wtB 的 symlink 皆拒）。
- AC-3（說明與行為一致）：三處說明文字同步改寫。
- AC-4：寫 /tmp 與 repo 外允許（`test_write_main_tree_and_tmp_allowed`）；worktree_access 12/12 通過。

## 本機驗證
- `cargo check --workspace --tests`：Finished，exit 0。
- `cargo test --workspace --no-fail-fast`：2 個 target 失敗，皆與本單無關：
  - `tool::todo::tests::create_then_list_returns_pending_item`：D-039 既有 env 競態；`--test-threads=1` 重跑 6/6 通過。
  - `commands::plugin::install::tests::install_command_exit_one_sets_command_failed`：全量並行負載下偶發；單獨重跑 `commands::plugin::install` 9/9 通過。
- `python3 -I scripts/py/module_lint.py`：`MODULE-LINT OK 335`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #439 1ef6489f2fef0dcf25a905492998feaa18abc598（pr_merge.py）
