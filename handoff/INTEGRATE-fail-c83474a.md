**Task ID:** INTEGRATE-c83474a
**From:** integrate.sh（自動）
**To:** lead
**Background:** develop @ c83474a 整合失敗：cargo test 失敗。main 未變動。包含的任務：SA-047 SA-056
**Scope:** 由 lead 決定修法：派 swe 從 develop 開新分支修正後合入 develop（develop 有新 commit 後推進器自動重跑整合）。develop worktree 只接受 ff 合入，不在裡面 revert／reset。
**Evidence（/home/ubuntu/Workspace/oh-my-moda/docs/coordination/integrate-last.log 最後 40 行）：**
```
test from_pr_restores_most_recently_used ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.02s

     Running tests/instance.rs (/home/ubuntu/Workspace/oh-my-moda/target-integrate/debug/build/oh-my-moda-cli/b7f146827c122ea3/out/instance-b7f146827c122ea3)

running 9 tests
test test_list_instances ... ignored
test test_logs_instance_invalid_pane ... ignored
test test_logs_instance_success ... ignored
test test_restart_instance ... ignored
test test_start_instance_fixed_label ... ignored
test test_start_instance_invalid_label ... ignored
test test_start_instance_swe_label ... ignored
test test_stop_instance_invalid_pane ... ignored
test test_stop_instance_success ... ignored

test result: ok. 0 passed; 0 failed; 9 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/interactive_eof.rs (/home/ubuntu/Workspace/oh-my-moda/target-integrate/debug/build/oh-my-moda-cli/02b1868e38e10fc0/out/interactive_eof-02b1868e38e10fc0)

running 2 tests
test interactive_eof_after_help_exits_zero ... FAILED
test interactive_eof_stdin_null_exits_zero ... ok

failures:

---- interactive_eof_after_help_exits_zero stdout ----

thread 'interactive_eof_after_help_exits_zero' (3732873) panicked at crates/oh-my-moda-cli/tests/interactive_eof.rs:73:5:
expected exit code 0, got exit status: 1
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    interactive_eof_after_help_exits_zero

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

error: test failed, to rerun pass `-p oh-my-moda-cli --test interactive_eof`
```
**Notes:** 不要載入任何 skill；lead 不自己改程式碼（§8.3）；不用通知 coordinator。

## Reply

**不需修：** develop 分支已於 2026-12-07 退役，main 為主幹。此為 develop 上的舊整合失敗，不阻礙 main 部署，無需修復。
**Assign to:** 無（無需動作）
**Handoff file path:** N/A
**Verification:** develop 已退役，main 最新部署（210bfe5db）正常，無需進一步驗證。
