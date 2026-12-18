**Task ID:** SA-107
**PR:** #329 https://github.com/wusung/oh-my-moda/pull/329
**分支：** SA-107-swe-20261719
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-107-swe-20261719
**Head：** 033d47d8b740d52baea314c6aa66a32134dc04c2
**標題：** SA-107: implement /autocompact automatic context compression
**開立：** task_pr.py 2026-12-18 19:37:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-107: implement /autocompact automatic context compression

Implements REQ-107 / REQ-009: --autocompact CLI option that accepts
tokens:<N>, a bare number, 'auto', or 'disabled'. When context history
tokens reach the threshold, older turns are compressed into a single
summary entry before each model turn, keeping recent turns intact.

Changes:
- New autocompact module in oh-my-moda-agent (parse/compress/apply)
- --autocompact CLI arg wired through load_settings at all call sites
- Hooked into AgenticLoop::run() and run_streaming()
- Unit tests for parsing, token counting, compression, threshold behavior

Verification: cargo check --workspace --tests (clean), cargo test --workspace --no-fail-fast (0 failures)

Co-Authored-By: Claude Code <noreply@anthropic.com>
