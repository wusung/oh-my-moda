**Task ID:** D-366
**PR:** #1127 https://github.com/wusung/oh-my-moda/pull/1127
**分支：** D-366-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-366-swe-20262775
**Head：** fd471b43fac8cc6c6c38616c145ce2308ac4a569
**標題：** pluginRedirects 目標未安裝時不停用原外掛
**開立：** task_pr.py 2027-01-02 05:33:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-366
**分支:** D-366-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-366-swe-20262775
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-366-swe-20263030.md
**原 PR 說明與測試清單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-366-merge-platform.md

受管理設定的 `pluginRedirects` 指到尚未安裝的外掛時，不再停用原外掛。

- 以前只要執行任何 `ommd plugin` 命令，就會停用原外掛並改用一個不存在的目標，兩邊都無法載入。
- 現在目標要有安裝紀錄而且安裝目錄存在才套用；否則紀錄不變，stderr 印一行警告。
- 舊版已停用的外掛不自動啟用，警告會附上 `ommd plugin enable <名稱>`；啟用後不會再被停用。
- 使用說明的範例改為可安裝的目標。

## 合併 main 後的衝突解決

`git merge main`（不 rebase），兩邊行為都保留：

- `crates/oh-my-moda-cli/src/commands/plugin/state.rs`：保留 main 的 `else push` 分支；`loadable` 已確認目標在 registry 且路徑存在，故 `else` 分支不可達，兩邊行為皆保留且不放寬既有斷言。
- `crates/oh-my-moda-cli/tests/it/main.rs`：保留 main 新增的 `mod d408_subagent_send;`，置於字母序正確位置（`mod d405_hook_if;` 之後，取代 `// d408` 註解）。

`git log --oneline main..HEAD`:

```
fd471b43fa merge: 解決 PR #1127 與 main 的衝突 (state.rs / tests/it/main.rs)
d52f1783ff Merge branch 'TESTLIST-anchors' into D-366-swe-20262775
7647bb97c7 Merge branch 'main' into D-366-swe-20262775
330a323137 Merge branch 'main' into D-366-swe-20262775
8ca5b4c8ea D-366: D-263 對照組的導向目標改為已安裝
9b15c7147d Merge branch 'main' into D-366-swe-20262775
10229d6b2e D-366: pluginRedirects 目標不能載入時不停用原外掛
```

## 驗收條件

- `module_lint.py`：MODULE-LINT OK 1689
- GitHub `oh-my-moda-cli --lib`：318 項 QUICK PASS（run 53201691095）
- GitHub `oh-my-moda-cli d366_`：3 項 QUICK PASS
- GitHub `oh-my-moda-cli d263_`：29 項 QUICK PASS

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1127 c08f2aaaba12e367a01cb44377165464e477d3b5（pr_merge.py）
