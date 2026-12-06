**Task ID:** INTEGRATE-a41b55d
**失敗項目:**
interactive model switching tests fail: interactive_model_fetch_failure_keeps_current_model and interactive_model_list_switch_and_use
**真實輸出:**
---- interactive_model_fetch_failure_keeps_current_model stdout ----

thread 'interactive_model_fetch_failure_keeps_current_model' (1850431) panicked at crates/oh-my-moda-cli/tests/boot1b_model.rs:289:5:
assertion `left == right` failed: model must remain the default 'moda' after a failed /model
  left: Some("NVIDIA-Nemotron-3-Super-120B-A12B")
 right: Some("moda")
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- interactive_model_list_switch_and_use stdout ----

thread 'interactive_model_list_switch_and_use' (1850432) panicked at crates/oh-my-moda-cli/tests/boot1b_model.rs:243:5:
stdout must mark current model, got: "Starting interactive session. Type /help for available commands.\nAvailable models (* = current):\n  moda\n  alpha-model\n  beta-model\nModel switched to beta-model\n2\nGoodbye!\n"

failures:
    interactive_model_fetch_failure_keeps_current_model
    interactive_model_list_switch_and_use

test result: FAILED. 5 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s

error: test failed, to rerun pass `-p oh-my-moda-cli --test boot1b_model`
**建議修正點:**
檢查最近合併的變更對模型切換行為的影響，特別是 oh-my-moda-cli 中的互動模式與模型選擇邏輯。可能需要恢復或修改與模型狀態追蹤相關的代碼，以確保失敗時模型保持為預設 'moda'，且切換後能正確顯示當前模型。