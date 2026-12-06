**Task ID:** INTEGRATE-8cb5941
**From:** integrate.sh（自動）
**To:** triage
**Background:** develop @ 8cb5941 整合失敗：cargo test 失敗（d018_echo_restored_after_session_exit d018_per_key_echo_visible_before_enter d018_pretyped_input_not_double_echoed ）（BATCH-20261207-0120 宣稱 develop @ 8cb5941 已測通過）。main 未變動。包含的任務：D-005 SA-011 SA-203
**Scope:** 由 triage 決定修法（決策權同 lead）：派 swe 從 develop 開新分支修正後合入 develop（develop 有新 commit 後推進器自動重跑整合）。develop worktree 只接受 ff 合入，不在裡面 revert／reset。
**Evidence（/home/ubuntu/Workspace/oh-my-moda/docs/coordination/integrate-last.log 最後 40 行）：**
```
   Doc-tests oh_my_moda_cli

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests oh_my_moda_config

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests oh_my_moda_hooks

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests oh_my_moda_model

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests oh_my_moda_skills

running 1 test
test crates/oh-my-moda-skills/src/lib.rs - (line 21) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

all doctests ran in 0.55s; merged doctests compilation took 0.50s
   Doc-tests oh_my_moda_ui

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: 1 target failed:
    `-p oh-my-moda-cli --test d018_input_echo`
```
**Notes:** 不要載入任何 skill；triage 不自己改程式碼（§8.3）；不用通知 coordinator。
