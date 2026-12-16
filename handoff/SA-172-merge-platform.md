**Task ID:** SA-172
**PR:** #108 https://github.com/wusung/oh-my-moda/pull/108
**分支：** SA-172-swe-20261302
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20261302
**Head：** fdc84d69e15a1ec4d744c46ab51a83c6e6d195f6
**標題：** SA-172: blockReads/blockWritesOutsideWorkingDirectories 編譯缺陷修正、合入 main 並重推（REQ-172）
**開立：** task_pr.py 2026-12-16 11:36:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## SA-172: blockReads/blockWritesOutsideWorkingDirectories (REQ-172) swe-fix re-push (swe-20261450)

- **Task ID:** SA-172
- **Branch:** SA-172-swe-20261302
- **Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20261302
- **Handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-swe-20261450.md (previous: SA-172-swe-20261403.md)
- **Return basis:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-verify-fail.md (CI FAIL run 49146450045 / 49157423371, review agent FAIL; classification: implementation defect)

### Fix and reason for this round
1. `crates/oh-my-moda-config/src/block.rs` `block_decision_with_config`: `resolve_target(...)` (`Result<PathBuf, String>`) inside an `Option<String>` function now uses `match` instead of `?`; `cargo build --workspace` compiles.
2. `crates/oh-my-moda-config/src/block/tests.rs` `unset_no_change`: match arms unified to `json_args()` returning `Value`.
3. Branch vs main divergence: merged current main via `git merge main` (no rebase; 614 commits, automatic merge, no conflicts), keeping REQ-172 `block_decision` working-directory fence and REQ-197-02 `scratchpad_allow` exemption coexisting.
4. Added `docs/notes/swe/SA-172.md` swe-20261450 note (result / root cause / lesson).

### Local verification (HEAD fdc84d69, main merged)
- `cargo check --workspace --tests`: Finished, no error (only pre-existing warnings unrelated to this task).
- `cargo test --workspace --no-fail-fast`: 62 test groups all ok, 0 failures.

Fixes this task's issues only. FR-172-09 blockReads exception list was decided by PM on 2026-12-14; concrete path inventory is Lead work, not in this round.

### Commits (`git log --oneline main..HEAD`)
fdc84d69 SA-172: 與 main 合併並解決衝突，備妥 swe-20261450 重推（保留 REQ-172 block_decision 圍欄與 REQ-197-02 scratchpad 豁免；block.rs／block/tests.rs 型別缺陷已修正，追加重推筆記）
602719ce SA-172: 與 main 合併並解決 loop_.rs 權限閘門衝突（保留 REQ-172 block_decision 圍欄與 REQ-197-02 scratchpad 豁免），追加 swe-20261403 重推筆記
eb6c4798 SA-172: 合入 main 並解決 loop_.rs 權限閘門衝突（保留 REQ-172 block_decision 圍欄與 REQ-197-02 scratchpad 豁免）
61dc2574 SA-172: block.rs／block/tests.rs 型別缺陷已在 520b0e02 修正並經本機 cargo check／test 驗證，追加 swe-20261375 重推筆記
520b0e02 SA-172: 修正 block.rs／block/tests.rs 剩餘編譯錯誤（本機 cargo check／test 通過）
defbfe03 SA-172: 移除 block.rs 不必要的 &mut cast（lints 相容性修正）
5fb83094 SA-172: 修正 block.rs 與 block/tests.rs 型別缺陷（cargo build --workspace 無法編譯）
cd503747 SA-172: 記錄 swe-20261304 修正筆記（CI build 失敗待 CI 判定）
8a25af1b SA-172: 實作 blockReads/blockWritesOutsideWorkingDirectories working-directory 圍欄（REQ-172）

### Acceptance criteria
AC-172-01～AC-172-14 (see REQ-172 § Acceptance Criteria): reads basic denial + message contains key; writes basic + bypass not effective; any-true-wins; allow rules do not penetrate; settings file write protection (.claude/settings.json, ~/.claude/settings.json, $OMMD_SETTINGS_FILE); repo additionalDirectories not allowed; symlink outside denied; canonicalize failure fail-closed; mock transport zero new requests; when keys unset `cargo test --workspace` all pass; denial messages contain no credentials; managed fail-closed; transcript visible; component boundary (/work/proj2 not under /work/proj).

CI remains the final judgment; this round ends — no merge, no worktree removal, no direct gh; the promoter will open the review tab and merge-guard decides.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
