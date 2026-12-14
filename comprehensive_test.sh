#!/bin/bash

# Comprehensive test for plan mode implementation
echo "=== Comprehensive Plan Mode Test ==="

# Test 1: Check that --permission-mode plan flag is recognized
echo "Test 1: Checking --permission-mode plan flag recognition"
/home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1171/oh-my-moda/target/debug/ommd --permission-mode plan --version >/dev/null 2>&1 && echo "✓ --permission-mode plan flag recognized" || echo "✗ --permission-mode plan flag NOT recognized"

# Test 2: Test /plan slash command
echo ""
echo "Test 2: Testing /plan slash command"
OUTPUT=$(/home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1171/oh-my-moda/target/debug/ommd -p "/plan" --permission-prompts auto 2>/dev/null || true)
if echo "$OUTPUT" | grep -q "Plan mode enabled"; then
    echo "✓ /plan command enables plan mode"
elif echo "$OUTPUT" | grep -q "Plan mode disabled"; then
    echo "✓ /plan command disables plan mode"
else
    echo "✗ /plan command output: $OUTPUT"
fi

# Test 3: Test EnterPlanMode tool
echo ""
echo "Test 3: Testing EnterPlanMode tool"
OUTPUT=$(/home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1171/oh-my-moda/target/debug/ommd -p "EnterPlanMode" --permission-prompts auto 2>/dev/null || true)
if echo "$OUTPUT" | grep -q "Entered plan mode"; then
    echo "✓ EnterPlanMode tool works"
else
    echo "✗ EnterPlanMode tool output: $OUTPUT"
fi

# Test 4: Test ExitPlanMode tool
echo ""
echo "Test 4: Testing ExitPlanMode tool"
OUTPUT=$(/home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1171/oh-my-moda/target/debug/ommd -p 'ExitPlanMode {"plan": "Test plan for verification"}' --permission-prompts auto 2>/dev/null || true)
if echo "$OUTPUT" | grep -q "plan_submitted"; then
    echo "✓ ExitPlanMode tool works"
else
    echo "✗ ExitPlanMode tool output: $OUTPUT"
fi

# Test 5: Test plan mode behavior with Bash tool (should return planned message)
echo ""
echo "Test 5: Testing plan mode with Bash tool (should return planned message)"
OUTPUT=$(/home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1171/oh-my-moda/target/debug/ommd --permission-mode plan -p "Bash {\"command\": \"echo 'hello'\"}" --permission-prompts auto 2>/dev/null || true)
if echo "$OUTPUT" | grep -q "execution planned"; then
    echo "✓ Bash tool correctly returns planned message in plan mode"
elif echo "$OUTPUT" | grep -q "hello"; then
    echo "✗ Bash tool executed despite plan mode (should be blocked)"
else
    echo "? Bash tool output: $OUTPUT"
fi

# Test 6: Test plan mode behavior with Read tool (should execute normally)
echo ""
echo "Test 6: Testing plan mode with Read tool (should execute normally)"
OUTPUT=$(/home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1171/oh-my-moda/target/debug/ommd --permission-mode plan -p "Read {\"file_path\": \"/home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1171/oh-my-moda/Cargo.toml\", \"limit\": 3}" --permission-prompts auto 2>/dev/null || true)
if echo "$OUTPUT" | grep -q "\[workspace\]"; then
    echo "✓ Read tool executes normally in plan mode"
else
    echo "✗ Read tool output in plan mode: $OUTPUT"
fi

# Test 7: Test that plan mode can be toggled off
echo ""
echo "Test 7: Testing plan mode toggle"
OUTPUT1=$(/home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1171/oh-my-moda/target/debug/ommd -p "/plan" --permission-prompts auto 2>/dev/null | head -1)
OUTPUT2=$(/home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1171/oh-my-moda/target/debug/ommd -p "/plan" --permission-prompts auto 2>/dev/null | head -1)
if [[ "$OUTPUT1" != "$OUTPUT2" ]]; then
    echo "✓ /plan command toggles plan mode"
else
    echo "? /plan command outputs: '$OUTPUT1' then '$OUTPUT2'"
fi

echo ""
echo "=== Test Complete ==="