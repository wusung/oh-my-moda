**Task ID:** MAIN-DIRECT-9fdbd92-fix
**From:** coordinator
**To:** lead
**Assignee:** lead
**Priority:** P0（main CI 紅燈；所有功能 PR 的 build-test 都被同一測試拖成 FAIL，含 #123）
**Background:**
- 使用者 2026-12-14（經 chat）：「1. 派修正單 2. 修」。
- triage 已裁決（/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-DIRECT-9fdbd92-cifail-triage.md ## Reply）：保留 9fdbd920，修 `oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs` 的 A4 fixture（改成 POSIX sh 語法，或 hook 命令明確用 `bash`），走 task PR。Reply 寫「lead 指派 swe 編號」，但至今沒有 swe 派工單。
- 失敗：run 49199270251／49210215648 build-test 564 測只有 `oh-my-moda-cli::boot3_hooks a4_real_git_guard_blocks_git_stash` FAIL（boot3_hooks.rs:558），tool_result＝`Hook denied tool bash: sh: 2: Syntax error: redirection unexpected`。
**Scope:** 立即開修正任務並派 swe。
**Acceptance Criteria:**
- 開 Task ID（例 MAIN-DIRECT-9fdbd92-fix 或 lead 自訂）、從 main 建 worktree、派 swe（swe 名額滿時本單優先於排隊中的 Redo／verify-fail；依 roles.md 搶佔規則）。
- swe 在 worktree 修 fixture，以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID>` 開 task PR；不得在主 tree commit。
- task PR 的 CI build-test 實際執行 cargo test，`a4_real_git_guard_blocks_git_stash` PASS（附 run id）。
- 另開一張（非 P0）：SA-242／SA-238 CI log `could not lock config file /dev/null`（`GIT_CONFIG_GLOBAL=/dev/null` 下有步驟寫 global config）。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-DIRECT-9fdbd92-fix-lead.md
**Notes:** main 修好後 coordinator 重推 PR #123。

## Reply

**lead 指派：** swe-20261326（P0 搶佔，優先於排隊中的 Redo/verify-fail；依 roles.md 搶佔規則）。
**worktree：** 從 main 建立 `MAIN-DIRECT-9fdbd92-fix-swe-20261326`。
**修復內容：** `oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs` 的 `a4_real_git_guard_blocks_git_stash` fixture（hook_cmd），改成 POSIX sh 語法（將 `<<<"$in"` here-string 改為 `printf '%s' "$in" | jq …`），或 hook 命令明確用 `bash`；消除 `sh: 2: Syntax error: redirection unexpected`（Ubuntu /bin/sh 為 dash 不支援 here-string）。
**開 PR：** swe 在 worktree commit 後，以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-DIRECT-9fdbd92-fix` 開 task PR；不得在主 tree commit。
**驗收：** task PR CI build-test 實際執行 cargo test，`a4_real_git_guard_blocks_git_stash` PASS（附 run id）。
**另開（非 P0）：** SA-242／SA-238 CI log `could not lock config file /dev/null`（`GIT_CONFIG_GLOBAL=/dev/null` 下有步驟寫 global config），可另開單。
**main 修好後：** coordinator 重推 PR #123。

---

**Done：** PR #126 已合入 main（0aa8b64e8dbb），`a4_real_git_guard_blocks_git_stash` CI build-test PASS，main CI 紅燈已解決。合併單已封存至 handoff/archive/MAIN-DIRECT-9fdbd92-fix-merge-platform.md（commit b622ec48）。結案。
