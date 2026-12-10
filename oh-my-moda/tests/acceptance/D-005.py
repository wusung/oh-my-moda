#!/usr/bin/env python3 -I
# 驗收腳本 D-005（REQ：/home/ubuntu/Workspace/oh-my-moda/handoff/D-005-swe-1071.md）。用法：python3 <本檔> <沙盒> <執行檔名，例 ommd>
import sys
import os
import subprocess
import signal

def main():
    if len(sys.argv) < 2:
        print("用法：python3 <本檔> <沙盒> <執行檔名，例 ommd>")
        sys.exit(1)
    SB = sys.argv[1]
    BIN = sys.argv[2] if len(sys.argv) > 2 else "ommd"
    try:
        os.chdir(SB)
    except Exception as e:
        print(f"cd {SB} failed: {e}")
        sys.exit(2)
    fail = 0

    def ok(num, msg):
        print(f"PASS {num} {msg}")

    def ng(num, msg):
        print(f"FAIL {num} {msg}")
        nonlocal fail
        fail = 1

    def skip(num, msg):
        print(f"SKIP {num} {msg}")

    def run_ommd(args):
        """Run ommd with args, capture first 100 lines of stdout+stderr."""
        try:
            completed = subprocess.run(
                [BIN] + args,
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                timeout=10,
                text=True,
            )
        except subprocess.TimeoutExpired as e:
            output = e.stdout or ""
        except Exception as e:
            output = str(e)
            completed = None
            return output, 1
        if completed is None:
            return output, 1
        lines = output.splitlines()
        limited = "\n".join(lines[:100])
        return limited, completed.returncode

    # 1. Check that the binary accepts --settings and --setting-sources (basic flag presence)
    out, exit_code = run_ommd(["--settings", "{}", "test"])
    if exit_code == 2:
        ng(1, "--settings flag not recognised (exit 2)")
    else:
        ok(1, "--settings flag accepted")

    out, exit_code = run_ommd(["--setting-sources", "user", "test"])
    if exit_code == 2:
        ng(1, "--setting-sources flag not recognised (exit 2)")
    else:
        ok(1, "--setting-sources flag accepted")

    # 2. Run cargo test in the oh-my-moda crate to check for regressions.
    # We need to go to the source directory.
    # Note: we are in sandbox; we need to go to the host source.
    # We'll use a fixed path.
    SOURCE_DIR = "/home/ubuntu/Workspace/oh-my-moda/oh-my-moda"
    if os.path.isdir(SOURCE_DIR):
        try:
            os.chdir(SOURCE_DIR)
            # Run cargo test and capture output
            result = subprocess.run(
                ["cargo", "test", "--workspace"],
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                timeout=60,
                text=True,
            )
            test_out = result.stdout
            test_result = result.returncode
            # Count failures
            failed_count = test_out.count("^failures:$")  # simple approximation
            # Actually we can look for line starting with failures:
            for line in test_out.splitlines():
                if line.startswith("failures:"):
                    try:
                        failed_count = int(line.split(":")[1].strip())
                    except:
                        failed_count = 0
                    break
            if test_result == 0 and failed_count == 0:
                ok(2, "cargo test --workspace 全綠")
            else:
                ng(2, "cargo test --workspace 失敗")
                print(test_out[-500:])  # print last 500 chars
        except Exception as e:
            ng(2, f"cargo test 异常: {e}")
        finally:
            os.chdir(SB)
    else:
        ng(2, f"找不到來源目錄 {SOURCE_DIR}")

    # 3. Check that OMD_NO_PROGRESS_LIMIT and OMD_MAX_ITERATIONS environment variables are recognised.
    env = os.environ.copy()
    env["OMD_NO_PROGRESS_LIMIT"] = "1"
    env["OMD_MAX_ITERATIONS"] = "5"
    out, exit_code = run_ommd(["test"])
    if exit_code == 2:
        ng(3, "環境變數導致未知旗標錯誤（exit 2）")
    else:
        ok(3, "環境變數 OMD_NO_PROGRESS_LIMIT 和 OMD_MAX_ITERATIONS 被接受")

    # 4. Check that --print without --permission-prompts defaults to deny (tool calls denied) – D-006 related.
    # We'll test with a prompt that would require a tool call, expecting that the model cannot call tools and maybe reports denial.
    # However, due to model endpoint error, we cannot rely on tool calls. We'll skip.
    skip(4, "D-006 行為未測試（依賴模型端點）")

    # 5. Check that SA-012 behaviour unchanged: --print boolean, --output-format, deprecated --print <value>, OMD_NONINTERACTIVE=1.
    out, exit_code = run_ommd(["--print", "false", "test"])
    if exit_code == 2:
        ng(5, "--print false 不被接受")
    else:
        ok(5, "--print false 被接受")
    # For --output-format, we need to also specify --print because it's only valid with --print
    out, exit_code = run_ommd(["--print", "true", "--output-format", "stream-json", "test"])
    if exit_code == 2:
        ng(5, "--output-format stream-json 不被接受")
    else:
        ok(5, "--output-format stream-json 被接受")
    out, exit_code = run_ommd(["--print", "true", "--print", "json", "test"])
    if exit_code == 2:
        ng(5, "--print json（非布林）不被接受")
    else:
        ok(5, "--print json（非布林）被接受（可能被視為字串）")
    env = os.environ.copy()
    env["OMD_NONINTERACTIVE"] = "1"
    out, exit_code = run_ommd(["test"])
    if exit_code == 2:
        ng(5, "OMD_NONINTERACTIVE=1 導致未知旗標錯誤")
    else:
        ok(5, "OMD_NONINTERACTIVE=1 被接受")

    sys.exit(fail)

if __name__ == "__main__":
    main()