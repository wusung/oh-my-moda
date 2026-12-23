**Task ID:** SA-252
**PR:** #642 https://github.com/wusung/oh-my-moda/pull/642
**分支：** SA-252-swe-20262252
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-252-swe-20262252
**Head：** 355146bb88825c9fad67de122aeee3711c2a085e
**標題：** Redo 命名偵測支援 JS／TS、Python，縮排改以每層增加量推算
**開立：** task_pr.py 2026-12-23 02:01:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-252（Redo）
**分支:** SA-252-swe-20262252
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-252-swe-20262252
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-252-swe-20262252.md
**Commits（main..HEAD）:**
```
355146bb8 SA-252: Redo 命名偵測支援 JS／TS、Python，縮排改以每層增加量推算
```

## 逐條對應退回原因（docs/acceptance/SA-252.md，2026-12-22 PM 判定）
1. **#2 AC-242-02，JS／Python 偵測為 `naming = unclear`**：新檔 `naming.rs` 支援 Rust `fn`、JS／TS `function` 與類別方法、Python `def`。宣告須在行首，註解內的字樣不計。
2. **#1n AC-242-01，類別方法為主的 2 空格專案誤判為 4 空格**：新檔 `indentation.rs` 改以「比前一個非空行多縮排多少」推算每層寬度。
3. **證據不足或分歧時回 `unclear`（FR-242-03）**：新檔 `votes.rs` 要求候選取得至少三分之二的票。沒有證據的檔案不投票；原本這類檔案會投 Unknown，平手時由 HashMap 順序決定。
4. **測試**：JS 與 Python 的 snake_case、JS camelCase、類別方法為主的 2／4 空格，另加分歧與無證據案例。

## 行為說明
- 單一小寫單字（`add`）同時符合 snake_case 與 camelCase，不再當作 snake_case 的證據；只有這類函式的專案顯示 `unclear`。
- JS／TS 的 PascalCase 函式視為元件或建構函式，不投票。

## 驗證
- `cargo check --workspace --tests` 通過。
- `cargo test --workspace --no-fail-fast` 分成 `--lib --bins --examples`、`--test '*'`、`--doc` 三份執行，全部 exit 0、0 failed。
- `module_lint.py`：MODULE-LINT OK。
- 以本機 debug 執行檔在沙盒跑 `tests/acceptance/SA-252.sh`：1、1n、2、3 全 PASS，exit 0。

## 驗收條件
- AC-242-01（含 1n）：2 空格專案的 system prompt 顯示 `indent = 2 spaces`。
- AC-242-02：snake_case 專案顯示 `naming = snake_case`，camelCase 對照組顯示 `naming = camelCase`。
- AC-242-03：不自動改動既有檔案格式（未改動此行為）。

## 未做
- 箭頭函式與其他語言（Go、Java、Kotlin 等）的專用命名規則：PM 裁決由 lead 決定是否納入，目前沒有納入的決定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #642 1a8bce9d1579ff2bc96e69828da1eb55916ea386（pr_merge.py）
