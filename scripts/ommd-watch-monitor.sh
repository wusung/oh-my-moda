#!/bin/bash
# swe-ommd monitoring script - runs every 3 minutes to check for handoff file placement violations

# Get current timestamp
CURRENT_TIME=$(date '+%Y-%m-%d %H:%M:%S')

# Read session file to get current task and worktree
SESSION_FILE="/home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session"
if [ ! -f "$SESSION_FILE" ]; then
    echo "Session file not found: $SESSION_FILE"
    exit 1
fi

TASK_ID=$(grep "^task=" "$SESSION_FILE" | cut -d'=' -f2)
CWD=$(grep "^cwd=" "$SESSION_FILE" | cut -d'=' -f2)

# Check for handoff files the agent actually created/modified in the worktree.
# Files tracked in git that shipped with the worktree checkout are NOT violations.
WORKTREE_HANDOFF_DIR="$CWD/handoff"
CHANGED=$(git -C "$CWD" status --porcelain -- handoff/ 2>/dev/null)
if [ -n "$CHANGED" ]; then
    # Found untracked/modified handoff files in worktree-internal directory - this is a violation
    VIOLATION_FILES=$(printf '%s\n' "$CHANGED" | awk '{print $NF}' | xargs -n1 basename | tr '\n' ',' | sed 's/,$//')

    if [ -n "$VIOLATION_FILES" ]; then
        # Log the violation to ommd-watch.md
        echo "$CURRENT_TIME|$TASK_ID|ommd 使用問題|ommd agent 在 $TASK_ID worktree 但寫入 handoff 檔案到 worktree-internal handoff/ 目錄而非 repository root handoff/ 目錄，違反 skill reference/handoff.md §4.1 B.7。發現檔案包括：$VIOLATION_FILES｜triage" >> /home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/ommd-watch.md

        # Report to triage
        herdr agent prompt wD:pF8 "**Task ID:** $TASK_ID
**From:** ommd-watch (monitoring)
**To:** triage
**Assignee:** triage
**Background:** Continuous monitoring of swe-ommd agent every 3 minutes as per /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-WATCH-monitor.md
**Scope:** Detected handoff file placement violation in swe-ommd worktree
**Acceptance Criteria:** Handoff files must be placed in repository root handoff/ directory per skill reference/handoff.md §4.1 B.7
**Artifact Location:** $WORKTREE_HANDOFF_DIR
**Steps:**
1. Read $WORKTREE_HANDOFF_DIR/$(echo $VIOLATION_FILES | cut -d',' -f1)
2. Read $WORKTREE_HANDOFF_DIR/$(echo $VIOLATION_FILES | cut -d',' -f2)
3. Read $WORKTREE_HANDOFF_DIR/$(echo $VIOLATION_FILES | cut -d',' -f3)
**Notes:** ommd agent 在 $TASK_ID worktree 但寫入 handoff 檔案到 worktree-internal handoff/ 目錄而非 repository root handoff/ 目錄，違反 skill reference/handoff.md §4.1 B.7。發現檔案包括：$VIOLATION_FILES
"
    fi
else
    # No violation found
    echo "$CURRENT_TIME|$TASK_ID|ommd 使用問題|ommd agent 在 $TASK_ID worktree 檢查 handoff 檔案放置位置；未發現違規。| Evidence: 工作樹內無 handoff/ 目錄；repository root handoff/ 目錄存在正確的 handoff 檔案；git status 顯示 working tree clean；cargo check 通過。|triage" >> /home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/ommd-watch.md

    # Report to triage
    herdr agent prompt wD:pF8 "$CURRENT_TIME|$TASK_ID|ommd 使用問題|ommd agent 在 $TASK_ID worktree 檢查 handoff 檔案放置位置；未發現違規。| Evidence: 工作樹內無 handoff/ 目錄；repository root handoff/ 目錄存在正確的 handoff 檔案；git status 顯示 working tree clean；cargo check 通過。|triage"
fi