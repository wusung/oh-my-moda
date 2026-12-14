**Task ID:** MAIN-JUNK-79deaf9
**From:** triage (wD:pF8)
**To:** swe-N
**Assignee:** swe-N (to be assigned)
**Background:** PR #5 (batch 1140) merged into main (commit 79deaf9) introduced junk files: a nested oh-my-moda/ directory (full copy of the repository), a backup file loop_.rs.backup, and a duplicate handoff/ directory inside oh-my-moda/. These files are not part of any crate, will not be compiled, and violate repository cleanliness.
**Scope:** Remove the junk files from main tree, ensure no unintended side effects, and submit a clean merge.
**Acceptance Criteria:**
- Junk files removed: oh-my-moda/oh-my-moda/, oh-my-moda/handoff/, oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs.backup
- No other files unintentionally deleted or modified.
- cargo check --workspace passes.
- Commit created with Task ID in message.
- handoff/<TaskID>-merge-platform.md created with required details.
**Artifact Location:**
- Main working tree: /home/ubuntu/Workspace/oh-my-moda
- Worktree to be created: /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-JUNK-79deaf9-swe-ommd/oh-my-moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md to confirm understanding (record hash and line count in response).
2. Create worktree from main with branch MAIN-JUNK-79deaf9-swe-ommd:
   bash /home/ubuntu/Workspace/oh-my-moda/git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b MAIN-JUNK-79deaf9-swe-ommd /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-JUNK-79deaf9-swe-ommd main
3. Change to the new worktree:
   bash cd /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-JUNK-79deaf9-swe-ommd/oh-my-moda
4. Remove junk directories and file:
   bash rm -rf oh-my-moda/oh-my-moda
   bash rm -rf oh-my-moda/handoff
   bash rm -f oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs.backup
5. Verify deletions:
   bash ls -la oh-my-moda/oh-my-moda 2>/dev/null || echo "oh-my-moda/oh-my-moda removed"
   bash ls -la oh-my-moda/handoff 2>/dev/null || echo "oh-my-moda/handoff removed"
   bash ls -la oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs.backup 2>/dev/null || echo "loop_.rs.backup removed"
6. Ensure no other unintended changes:
   bash git status --porcelain
7. Run cargo check to verify build integrity:
   bash cargo check --workspace
8. Commit the changes:
   bash git add -u
   bash git commit -m "MAIN-JUNK-79deaf9: Remove junk files from main tree (nested oh-my-moda, duplicate handoff, backup file)"
9. Create merge platform handoff:
   bash cat > /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-JUNK-79deaf9-merge-platform.md << 'EOF'
**Task ID:** MAIN-JUNK-79deaf9
**Branch:** MAIN-JUNK-79deaf9-swe-ommd
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-JUNK-79deaf9-swe-ommd/oh-my-moda
**cargo check --workspace last 5 lines:**
<last 5 lines of cargo check output>
**git -C <worktree> log --oneline main..HEAD:**
<git log output>
**Changed files and reason:**
- Removed oh-my-moda/oh-my-moda/ (nested repository copy)
- Removed oh-my-moda/handoff/ (duplicate handoff directory)
- Removed oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs.backup (backup file)
**Acceptance criteria:** Junk files removed, cargo check passes, worktree clean.
EOF
   (Replace placeholders with actual outputs from previous steps.)
10. Output the created handoff file path for verification.
**Notes:** Do not load any skill. Do not edit files yourself without Read->Edit workflow. All bash commands must be executed and real output shown in response.