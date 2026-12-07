#!/bin/bash

# Test plan mode functionality
echo "Testing plan mode functionality..."

# Test /plan command
echo "Testing /plan command:"
timeout 5s /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1171/oh-my-moda/target/debug/ommd --print "/plan" 2>&1

echo ""
echo "Testing EnterPlanMode tool:"
timeout 5s /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1171/oh-my-moda/target/debug/ommd --print "EnterPlanMode" 2>&1

echo ""
echo "Testing ExitPlanMode tool:"
timeout 5s /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1171/oh-my-moda/target/debug/ommd --print "ExitPlanMode {\"plan\": \"This is a test plan for verifying plan mode functionality\"}" 2>&1

echo ""
echo "Testing plan mode with Bash tool (should return planned message):"
timeout 5s /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1171/oh-my-moda/target/debug/ommd --permission-mode plan --print "Bash {\"command\": \"echo 'hello world'\"}" 2>&1

echo ""
echo "Testing plan mode with Read tool (should execute normally):"
timeout 5s /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1171/oh-my-moda/target/debug/ommd --permission-mode plan --print "Read {\"file_path\": \"/home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1171/oh-my-moda/Cargo.toml\", \"limit\": 5}" 2>&1

echo "Test completed"