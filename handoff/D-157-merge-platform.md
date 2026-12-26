**Task ID:** D-157
**PR:** #881 https://github.com/wusung/oh-my-moda/pull/881
**分支：** D-157-swe-20262505
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-157-swe-20262505
**Head：** 6fa120f57a994b0be106debb5df0bad8755b501e
**標題：** D-157: 設定檔缺少整個區段時預設值與宣告不符
**開立：** task_pr.py 2026-12-27 05:22:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-157 設定檔缺少整個區段時預設值與宣告不符

### 做法
CheckpointSettings、ContextSettings、PermissionsSettings、SkillsSettings 四個結構改為手寫 `Default`，與 serde 欄位預設（`default = …`）共用同一組函式；整個區段缺少 vs 區段為 `{}` 解析結果完全相同。`worktree` 區段已由 D-152 修好，不在範圍內。`CheckpointSettings.enabled` 註解改為「預設 false」，不改行為。未接上 `auto_load_skills()`（由 lead 決定）。

每個結構補 `default_matches_serde_default` 與 `missing_section_equals_empty_section` 測試（置於對應模組的 `tests.rs`，不寫在實作檔內）。

範圍依 D-152 Reply 裁決 7 清單：
- CheckpointSettings：max_checkpoints（100）、cleanup_period_days（30）、enabled（false，僅修註解）
- ContextSettings：summary_length（30）、preserve_remember（true）
- PermissionsSettings：plans_directory（~/.moda/plans）
- SkillsSettings：auto_load（true，與 serde default 一致）

### 既有行為影響
safe mode 下 managed skills 被捨棄時回到預設，`auto_load` 從 false 改為 true；對應既有測試 `settings::managed_file_tests::safe_mode_drops_managed_skills_keeps_managed_hooks` 的斷言已由 `!s.skills.auto_load` 改為 `s.skills.auto_load`。

### 測試結果（本機）
- cargo test -p oh-my-moda-config --lib：917 passed；0 failed；2 ignored（兩項均為既有略過）。
- python3 -I scripts/py/module_lint.py：MODULE-LINT OK 1102，baseline 未調高。

### Commit
6fa120f57 D-157: 設定檔缺少整個區段時預設值與宣告不符（含 250c45623 程式碼與 4 結構測試）

不含 handoff/；不改 backlog／changelog；不合併 PR；不用 amend/rebase/force push。
TASKPR OPEN

**已合入：** PR #881 5d3d2f65a311563ad7f7cde4fd2f98404498ad26（pr_merge.py）
