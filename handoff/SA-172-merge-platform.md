**Task ID:** SA-172
**PR:** #108 https://github.com/wusung/oh-my-moda/pull/108
**分支：** SA-172-swe-20261302
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20261302
**Head：** 287c7af613d10234bf986529f2c769ac06e738a3
**標題：** SA-172: 修正 module_lint 基準違規（loop_.rs 1372 行->1371 行），追加 swe-20261461 筆記
**開立：** task_pr.py 2026-12-16 13:02:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## SA-172: blockReads/blockWritesOutsideWorkingDirectories (REQ-172) swe-fix re-push (swe-20261461)

- **Task ID:** SA-172
- **Branch:** SA-172-swe-20261302
- **Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20261302
- **Handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-swe-20261461.md (previous: SA-172-swe-20261450.md)
- **Return basis:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-verify-fail.md (CI FAIL run 49711374932 job=lint at head fdc84d69; classification: implementation defect)

### Fix and reason for this round
`crates/oh-my-moda-agent/src/loop_.rs`：REQ-172 `block_decision` 圍欄註解由兩行合為一行，僅行內換行、無行為變更。module_lint.py 基準為棘輪：基準內檔案 `loop_.rs` 由 1371 行變 1372 行即 FAIL，基準只能下修、不可調高；故壓回 1371 行，消除 run 49711374932 的 lint 失敗。`docs/notes/swe/SA-172.md` 追加 `## 2026-12-16 swe-20261461` 筆記（結果／根因／教訓）。

### Local verification (HEAD 287c7af6)
- `module_lint.py`: MODULE-LINT OK 157（loop_.rs 1371 行＝基準）。
- `cargo check --workspace --tests`: Finished, exit 0（僅與本任務無關的預先存在警告）。
- `cargo test --workspace --no-fail-fast`: 全部 test group ok，0 失敗。

Fixes this task's issue only. FR-172-09 blockReads 例外清單之具體路徑盤點屬 Lead 工作，不在本輪實作（PM 已於 2026-12-14 裁決策略）。

### Commits (`git log --oneline main..HEAD`)
287c7af6 SA-172: 修正 module_lint 基準違規（loop_.rs 1372 行->1371 行），追加 swe-20261461 筆記

### Acceptance criteria
AC-172-01～AC-172-14 (see REQ-172 § Acceptance Criteria): reads basic denial + message contains key; writes basic + bypass not effective; any-true-wins; allow rules do not penetrate; settings file write protection (.claude/settings.json, ~/.claude/settings.json, $OMMD_SETTINGS_FILE); repo additionalDirectories not allowed; symlink outside denied; canonicalize failure fail-closed; mock transport zero new requests; when keys unset `cargo test --workspace` all pass; denial messages contain no credentials; managed fail-closed; transcript visible; component boundary (/work/proj2 not under /work/proj).

CI remains the final judgment; this round ends — no merge, no worktree removal, no direct gh; the promoter will open the review tab and merge-guard decides.

**已合入：** PR #108 e300058b5e97103247d0b4772599a392633fd437（pr_merge.py）
