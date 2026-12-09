#!/bin/bash

# Stuck Tab Detection Script for oh-my-moda
# Implements detection signals from skill reference/handoff.md 原 §7

WORKSPACE="wD"

# Get list of panes in the workspace using jq to parse JSON
echo "Fetching pane list for workspace $WORKSPACE..."
panes_json=$(herdr pane list --workspace $WORKSPACE 2>/dev/null)
if [ $? -ne 0 ]; then
    echo "Error: Failed to get pane list for workspace $WORKSPACE"
    exit 1
fi

# Check if panes_json is valid and has panes
panes_count=$(echo "$panes_json" | jq '.result.panes | length' 2>/dev/null)
if [ $? -ne 0 ] || [ -z "$panes_count" ] || [ "$panes_count" -eq 0 ]; then
    echo "Error: Failed to parse pane list or no panes found"
    exit 1
fi

# Extract pane IDs and tab IDs
# We'll output as TSV: pane_id<tab>tab_id
panes_info=$(echo "$panes_json" | jq -r '.result.panes[] | [.pane_id, .tab_id] | @tsv' 2>/dev/null)
if [ $? -ne 0 ] || [ -z "$panes_info" ]; then
    echo "Error: Failed to extract pane info"
    exit 1
fi

# Get tab list to map tab_id to label
echo "Fetching tab list for workspace $WORKSPACE..."
tabs_json=$(herdr tab list --workspace $WORKSPACE 2>/dev/null)
if [ $? -ne 0 ]; then
    echo "Warning: Failed to get tab list, will not be able to determine tab labels"
    tabs_json='{"result":{"tabs":[]}}'
else
    # Check if tabs_json is valid
    tabs_count=$(echo "$tabs_json" | jq '.result.tabs | length' 2>/dev/null)
    if [ $? -ne 0 ] || [ -z "$tabs_count" ]; then
        echo "Warning: Failed to parse tab list, will not be able to determine tab labels"
        tabs_json='{"result":{"tabs":[]}}'
    fi
fi

# Create an associative array mapping tab_id to label
declare -A tab_label_map
while IFS= read -r line; do
    # Each line is: tab_id<label>tab_label (from @tsv)
    tab_id=$(echo "$line" | cut -f1)
    label=$(echo "$line" | cut -f2-)
    if [ -n "$tab_id" ] && [ -n "$label" ]; then
        tab_label_map["$tab_id"]="$label"
    fi
done < <(echo "$tabs_json" | jq -r '.result.tabs[] | [.tab_id, .label // .terminal_title_stripped // ""] | @tsv' 2>/dev/null)

# Now iterate over each pane
echo "$panes_info" | while IFS=$'\t' read -r pane_id tab_id; do
    label="${tab_label_map[$tab_id]:-unknown}"

    echo "=== Checking pane $pane_id (tab: $tab_id, label: $label) ==="

    # 1. Check for empty pane
    echo "Checking for empty pane..."
    agent_info=$(herdr agent get $pane_id 2>/dev/null)
    if [ $? -ne 0 ] || [ -z "$agent_info" ] || echo "$agent_info" | grep -q "agent_not_found"; then
        echo "  -> EMPTY PANE: Agent not found or agent is null"
    else
        echo "  -> Agent exists"
        # We can also check the status from agent_info if available
        echo "  -> Agent info: $agent_info"
    fi

    # 2. Check for stuck in dialog (status blocked)
    # We need to extract the status from agent_info if it contains status.
    # We don't know the exact format, so we'll look for the word "blocked" in the agent_info.
    if echo "$agent_info" | grep -q -i "blocked"; then
        echo "  -> STUCK IN DIALOG: Status indicates blocked"
    fi

    # 3. Check for loop signal: same tool call repeated consecutively >=3 times with no output
    echo "Checking for loop signal (repeated tool calls)..."
    # We'll get the recent unwrapped agent read
    read_output=$(herdr agent read $pane_id --source recent-unwrapped --lines 60 2>/dev/null)
    if [ $? -eq 0 ] && [ -n "$read_output" ]; then
        # We'll look for repeated lines that are the same and non-empty.
        # We'll remove empty lines and then check for three consecutive identical lines.
        # We'll use awk to record the last two non-empty lines and compare.
        # We'll set a flag if we find three in a row.
        repeated=0
        prev1=""
        prev2=""
        while IFS= read -r line; do
            # Skip empty lines
            if [ -z "$line" ]; then
                continue
            fi
            if [ "$line" = "$prev1" ] && [ "$prev1" = "$prev2" ]; then
                repeated=1
                break
            fi
            prev2="$prev1"
            prev1="$line"
        done <<< "$read_output"
        if [ $repeated -eq 1 ]; then
            echo "  -> LOOP DETECTED: Same tool call repeated consecutively >=3 times"
        else
            echo "  -> No loop detected"
        fi
    else
        echo "  -> Could not read agent output for loop check"
    fi

    # 4. No progress: Working >10 minutes with no deliverable or no dispatch record
    echo "Checking for no progress (>10 minutes with no deliverable)..."
    # We cannot determine the start time of the current task from available agent info.
    # We would need a timestamp of when the agent started working or when the last deliverable was recorded.
    # Since this information is not available in the agent info, we skip this check.
    echo "  -> CANNOT CHECK: Requires timestamp of agent start or last deliverable (not available in agent info)"

    # 5. Overreach: Lead edits file/writes code
    echo "Checking for overreach (lead editing files)..."
    # Check if this pane is a lead pane (label is "lead" or "lead-2")
    if [[ "$label" == "lead" || "$label" == "lead-2" ]]; then
        echo "  -> This is a lead pane ($label), checking for edit/write operations..."
        # Look in the recent agent read output for signs of edit/write tool calls
        if [ -n "$read_output" ]; then
            # We'll look for lines that contain edit or write tool invocations.
            # This is a heuristic: we look for the strings "edit" or "write" in the tool call lines.
            # We assume that tool calls are logged in the agent read output.
            if echo "$read_output" | grep -q -i "\(edit\|write\)"; then
                echo "  -> OVERREACH DETECTED: Found edit/write tool call in recent output"
            else
                echo "  -> No edit/write tool call detected in recent output"
            fi
        else
            echo "  -> Cannot check for edit/write: no recent output available"
        fi
    else
        echo "  -> Not a lead pane (label: $label), skipping overreach check"
    fi

    # 6. Destructive edit: File contains placeholder text or line count abnormal decrease (diff backup, wc -l, rg 'remains unchanged')
    echo "Checking for destructive edit (requires backup comparison)..."
    echo "  -> CANNOT CHECK: Requires backup files for comparison (coordinator responsibility)"
    echo "     For full implementation, coordinator should back up shared files before agent jobs and this script would diff against backups."

    echo ""
done

echo "Detection complete. Please review the output above for any signals."
echo "Note: Some checks are limited by available information from Herdr."