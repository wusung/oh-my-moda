#!/usr/bin/env python3 -I
# Comprehensive test for plan mode implementation
import sys
import os
import subprocess

def main():
    print("=== Comprehensive Plan Mode Test ===")

    # Determine the binary to test: from environment or default
    # In original script, they used a hardcoded path based on SA-203-swe-1171.
    # We'll assume the binary is ommd in PATH or given by first argument?
    # The original script used: /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1171/oh-my-moda/target/debug/ommd
    # Since we are in a worktree, we can just use "ommd" (should be in PATH via dev env)
    BIN = "ommd"

    def run_ommd(args, input_text=None, timeout_sec=10):
        """Run ommd with args, optionally feed stdin, capture combined stdout+stderr, limited to last output."""
        try:
            proc = subprocess.Popen(
                [BIN] + args,
                stdin=subprocess.PIPE if input_text is not None else subprocess.DEVNULL,
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                text=True,
            )
            if input_text is not None:
                stdout, _ = proc.communicate(input=input_text, timeout=timeout_sec)
            else:
                stdout, _ = proc.communicate(timeout=timeout_sec)
            return stdout, proc.returncode
        except subprocess.TimeoutExpired as e:
            stdout = e.stdout or ""
            return stdout, 124
        except Exception as e:
            return str(e), 1

    # Test 1: Check that --permission-mode plan flag is recognized
    print("")
    print("Test 1: Checking --permission-mode plan flag recognition")
    out, rc = run_ommd(["--permission-mode", "plan", "--version"])
    if rc != 2:
        print("✓ --permission-mode plan flag recognized")
    else:
        print("✗ --permission-mode plan flag NOT recognized")

    # Test 2: Test /plan slash command
    print("")
    print("Test 2: Testing /plan slash command")
    out, rc = run_ommd(["-p", "/plan", "--permission-prompts", "auto"])
    if "Plan mode enabled" in out or "Plan mode disabled" in out:
        print("✓ /plan command enables/disables plan mode")
    else:
        print(f"✗ /plan command output: {out.strip()}")

    # Test 3: Test EnterPlanMode tool
    print("")
    print("Test 3: Testing EnterPlanMode tool")
    out, rc = run_ommd(["-p", "EnterPlanMode", "--permission-prompts", "auto"])
    if "Entered plan mode" in out:
        print("✓ EnterPlanMode tool works")
    else:
        print(f"✗ EnterPlanMode tool output: {out.strip()}")

    # Test 4: Test ExitPlanMode tool
    print("")
    print("Test 4: Testing ExitPlanMode tool")
    out, rc = run_ommd(["-p", 'ExitPlanMode {"plan": "Test plan for verification"}', "--permission-prompts", "auto"])
    if "plan_submitted" in out:
        print("✓ ExitPlanMode tool works")
    else:
        print(f"✗ ExitPlanMode tool output: {out.strip()}")

    # Test 5: Test plan mode behavior with Bash tool (should return planned message)
    print("")
    print("Test 5: Testing plan mode with Bash tool (should return planned message)")
    out, rc = run_ommd(["--permission-mode", "plan", "-p", "Bash {\"command\": \"echo 'hello'\"}", "--permission-prompts", "auto"])
    if "execution planned" in out:
        print("✓ Bash tool correctly returns planned message in plan mode")
    elif "hello" in out:
        print("✗ Bash tool executed despite plan mode (should be blocked)")
    else:
        print(f"? Bash tool output: {out.strip()}")

    # Test 6: Test plan mode behavior with Read tool (should execute normally)
    print("")
    print("Test 6: Testing plan mode with Read tool (should execute normally)")
    out, rc = run_ommd(["--permission-mode", "plan", "-p", "Read {\"file_path\": \"/home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167/oh-my-moda/Cargo.toml\", \"limit\": 3}", "--permission-prompts", "auto"])
    if "[workspace]" in out:
        print("✓ Read tool executes normally in plan mode")
    else:
        print(f"✗ Read tool output in plan mode: {out.strip()}")

    # Test 7: Test that plan mode can be toggled off
    print("")
    print("Test 7: Testing plan mode toggle")
    out1, rc1 = run_ommd(["-p", "/plan", "--permission-prompts", "auto"])
    out2, rc2 = run_ommd(["-p", "/plan", "--permission-prompts", "auto"])
    if out1.strip() != out2.strip():
        print("✓ /plan command toggles plan mode")
    else:
        print(f"? /plan command outputs: '{out1.strip()}' then '{out2.strip()}'")

    print("")
    print("=== Test Complete ===")

if __name__ == "__main__":
    main()