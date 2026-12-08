**Task ID:** SA-205-swe-ommd-session-task-mismatch-defect
**From:** lead
**To:** swe
**Assignee:** swe-1309
**Background:** Implement the pending task SA-205-swe-ommd-session-task-mismatch-defect from backlog.
**Scope:** Complete the implementation of SA-205-swe-ommd-session-task-mismatch-defect as per the backlog description.
**Acceptance Criteria:** 
- cargo check --workspace passes in the swe-1309 worktree
- handoff file written to repository root handoff/ directory (not worktree-internal)
- commit includes Task ID
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-205-swe-ommd-session-task-mismatch-defect-swe-1309.md
**Steps:** 
1. Bash：git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b SA-205-swe-ommd-session-task-mismatch-defect-swe-1309 /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-ommd-session-task-mismatch-defect-swe-1309 main，貼真實輸出
2. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-ommd-session-task-mismatch-defect-swe-1309/oh-my-moda/handoff/SA-205-swe-ommd-session-task-mismatch-defect-swe-1309.md（確認檔案不存在，準備寫入）
3. Write /home/ubuntu/Workspace/oh-my-moda/handoff/SA-205-swe-ommd-session-task-mismatch-defect-swe-1309.md：寫入交接單內容
4. Bash：ls -l /home/ubuntu/Workspace/oh-my-moda/handoff/SA-205-swe-ommd-session-task-mismatch-defect-swe-1309.md，貼真實輸出
5. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-ommd-session-task-mismatch-defect-swe-1309/oh-my-moda && cargo check --workspace 2>&1 | tail -5，貼真實輸出
6. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-ommd-session-task-mismatch-defect-swe-1309/oh-my-moda && git add -A && git commit -m "SA-205-swe-ommd-session-task-mismatch-defect: initial commit" && git log -1 --oneline，貼真實輸出
**Notes:** 
- The swe-1309 instance is created to work on the Pending backlog item.
- After cargo check passes, the swe agent should write the handoff/<TaskID>-merge-platform.md file in the repository root handoff/ directory.
- The swe agent does not run cargo test, does not write test reports/QA, does not merge, does not remove worktree (platform handles batching).