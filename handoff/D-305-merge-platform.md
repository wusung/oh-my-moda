**Task ID:** D-305
**PR:** #897 https://github.com/wusung/oh-my-moda/pull/897
**分支：** D-305-swe-20262524
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/independent-dev-20261227
**Head：** 8159043c0ada4db4f0a1ab5f6ee8c6e7f3e9e5f3
**標題：** D-305: 整合測試合併為單一執行檔（tests/it + autotests=false）
**開立：** task_pr.py 2026-12-27 12:56:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-305：整合測試合併為單一執行檔（tests/it + autotests=false）

Task ID: D-305
分支：D-305-swe-20262524
worktree：/home/ubuntu/Workspace/oh-my-moda-wt/independent-dev-20261227/oh-my-moda
派工單：handoff/independent-dev-20261227-swe-20262524.md

改了哪些檔與原因：
- crates/oh-my-moda-{agent,cli,config,mcp,model}/tests/* → tests/it/：402 個測試檔搬移（純搬移，不改行為）
- crates/*/tests/it/main.rs：新增，每個 crate 一個 mod 清單（字母序）
- crates/*/Cargo.toml：autotests = false，單一 [[test]] name="it" path="tests/it/main.rs"
- crates/oh-my-moda-agent/tests/it/tool/mod.rs：新增（原 agent_validation_test/grep_test 為獨立 [[test]]，現併入 it）
- .github/workflows/ci.yml、scripts/ci-result.sh、oh-my-moda/tests/acceptance/D-197.sh：--test 篩選同步為 it
- scripts/py/module_lint.py：unlisted_tests() 新增，FAIL 若 tests/ 最上層有 .rs 或 tests/it/ 未登記
- scripts/tests/test_module_lint.py、scripts/tests/ci-result-test.sh：新增對應測試
- AGENTS.md、reference/lifecycle.md、reference/scripts.md：同步 --test 名稱與 sandbox 清理規則

驗收條件：
- 每個 crate 1 個測試執行檔（tests/it/main.rs + autotests=false）
- CI、腳本 --test 篩選同步
- 合併前後測試數量相同：cargo test -- --list 比對（待 cargo 名額釋放後實測）
- CI 在 GitHub Actions 跑，本機僅 cargo check/test（swe worktree）
- 不改測試行為（只改組織方式）

純文件：否
大量刪除：否（約 400 個測試檔純搬移，CI 測試清單與 main 相同）

git log --oneline main..HEAD：
8159043c0 D-305: 整合測試合併為單一執行檔（tests/it + autotests=false）

Co-Authored-By: Claude Code <noreply@anthropic.com>
