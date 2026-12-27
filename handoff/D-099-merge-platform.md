**Task ID:** D-099
**PR:** #886 https://github.com/wusung/oh-my-moda/pull/886
**分支：** D-099-swe-20262511
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-099-swe-20262511
**Head：** bb001e2a94f34fb75e1391cb3988ee3bb24f2663
**標題：** auto-mode defaults --label 改為不分大小寫前綴比對（D-099）
**開立：** task_pr.py 2026-12-27 07:48:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-099：`ommd auto-mode defaults --label` 從子字串比對改為不分大小寫前綴比對。

## 做法
- `crates/oh-my-moda-cli/src/commands/auto_mode/mod.rs`：`filter_by_label` 比對前去除規則字串與 needle 中的 markdown `**`，以不分大小寫前綴比對（`starts_with`，可跨冒號）；輸出保留 environment/allow/soft_deny/hard_deny 四個類別鍵，沒命中為 `[]`；命中字串原樣輸出。
- `crates/oh-my-moda-cli/src/commands/auto_mode/tests.rs`：補 `filter_by_label` 測試（放子模組檔，不寫進實作檔）：`git`/`GIT` 不命中預設規則；`organization`/`organization: none`/`ORGANIZATION` 命中 `**Organization**: None configured` 並保留 `**`；`security discussion: read` 跨冒號命中；未匹配時各類別為 `[]`；舊格式 `label` 前綴仍命中。
- `docs/notes/swe/D-099.md`：做法與測試結果。

## 測試結果
- `cargo check --workspace --tests`：通過（無錯誤；僅既有 warning）。
- `cargo test -p oh-my-moda-cli --bin ommd commands::auto_mode`：12 passed, 0 failed。
- `python3 -I scripts/py/module_lint.py`：`MODULE-LINT OK 1104`，baseline 未調高。

## 範圍
未動 backlog／changelog；未改 docs/usage.md（未記錄 `--label` 行為）；PR 內不含 handoff/；不合併 PR；不用 amend/rebase/force push。

TASKPR OPEN

**已合入：** PR #886 0e9eb48b4986e4b09269fa0e07fe748238c309d0（pr_merge.py）
