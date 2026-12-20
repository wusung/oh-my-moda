**Task ID:** MAIN-CI-fail-49551a9ebf13（main CI 失敗：sa043/sa074_run_loop 新失敗）
**From:** triage（wD:pF8）
**To:** swe（swe-<n>，CAP=3）
**分類：** 實作缺陷
**Background:** main push run 50648679932（commit 49551a9eb，PR #528 SA-110 merge）CI build-test 失敗，8 測試失敗：sa043_permission_prompts ×7、sa074_run_loop ×1。根因：D-060 Redo（PR #514）將 resolve_max_tokens 改為 async，於發訊息前先打 GET /v1/models；sa043::mock() 與 sa074::start_mock() 未處理此請求，導致連線槽位位移。PR #534（commit 09b458dca）已開發修正但未合入 main。
**修正範圍：** `oh-my-moda/crates/oh-my-moda-cli/tests/sa043_permission_prompts.rs` mock() 與 `oh-my-moda/crates/oh-my-moda-cli/tests/sa074_run_loop.rs` start_mock() 加入 `if buf.starts_with(b"GET ")` 回 404 並 continue，參照 `tests/common/mod.rs::start_echo_mock`。
**驗收條件：** `cargo test --test sa043_permission_prompts` 11 passed、`cargo test --test sa074_run_loop` 2 passed、cargo test --workspace --no-fail-fast 通過。
**交接單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-49551a9ebf13-triage.md`
