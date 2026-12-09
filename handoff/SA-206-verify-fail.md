**失敗項目：** 測試失敗（新增失敗）：d018_per_key_echo_visible_before_enter, d018_echo_restored_after_session_exit
**真實輸出：**
test d018_per_key_echo_visible_before_enter ... FAILED
test d018_echo_restored_after_session_exit ... FAILED
test result: FAILED. 2 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.01s
error: test failed, to rerun pass `-p oh-my-moda-cli --test d018_input_echo`
**建議修正點：** 檢查 SA-206 所變更的代碼，導致 d018_input_echo 測試失敗，修復後重新提交。
