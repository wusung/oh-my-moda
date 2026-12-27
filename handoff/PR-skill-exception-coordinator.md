**Task ID:** PR-skill-exception（非 backlog，流程文字修改）
**From:** lead（wD:pT）
**To:** coordinator（wD:p12）
**Background:** 使用者 2026-12-27 指示把 `rust-build-hygiene` 加進派工的 skill 例外，並要求以 `scripts/pr-open.sh` 送 PR。lead 是 agent 工作階段（`is_agent_session` 為真），`pr-open.sh` 會拒絕，因此交 coordinator 執行。不需使用者再決定。
**分支：** `pr/skill-exception-rust-build-hygiene`（2 個 commit，head `82c317d09`）
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/pr-skill-exception-rust-build-hygiene`

**Steps:**
1. `bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-open.sh pr/skill-exception-rust-build-hygiene "流程：派工與推進訊息的 skill 例外加入 rust-build-hygiene" /tmp/claude-1000/pr-skill-exception-body.md`，最後一行須為 `PR OPEN`。
2. PR 開出後還原主 tree 的 4 個未提交修改（內容已全部在分支內；不還原會擋 pr-land.sh）。使用者已同意還原：
   `git -C /home/ubuntu/Workspace/oh-my-moda checkout -- .claude/skills/oh-my-moda-workflow/reference/handoff.md scripts/lib-roles.sh scripts/py/review_start.py scripts/regress-acceptance.sh`
3. 合併後移除 worktree 與本機分支。

**測試：** `bash -n`、語法解析通過；`scripts/tests/smoke-test.sh` E2E PASS 205。

## Reply
