**Task ID:** D-060
**PR:** #514 https://github.com/wusung/oh-my-moda/pull/514
**分支：** D-060-swe-20262003
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262003
**Head：** 507a56fa1bf508ec469bb0621d8f83a31f448d9d
**標題：** D-060 Redo: max_tokens 依模型清單上限與 context、critique 恢復 rc.11
**開立：** task_pr.py 2026-12-20 19:31:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-060 Redo 重推：解 main CI 互鎖

本次併入 MAIN-CI-fail-b3edeebdc874 分支（#513，現已合入 main）與 main，用來解 #513／#514 的 CI 互鎖；D-060 實作內容不變。

### merge commits
- 979e95b1b：併入 MAIN-CI-fail-b3edeebdc874-swe-20262007（#513）
- 82341357f、9517608cd、5dbb1ae15：併入 main

### 測試跟進（lead 裁決核准）
- 507a56fa1：`crates/oh-my-moda-cli/tests/d057_print_permission_mode.rs` 的 `start_stub` 對 `GET ` 請求回 404、不佔腳本回覆（比照 boot2_tool_loop.rs）。
- 原因：D-060 讓 ommd 每次請求前先 `GET /v1/models` 取模型上限；d057 是 D-060 分支開出後才進 main 的測試，stub 把該 GET 當成第 1 輪主迴圈請求，吃掉 `write` tool_use，合併後 plan／acceptEdits／auto 3 個測試穩定失敗。只動測試 stub，不改 d057 斷言語意。

### cargo 結果（本機，前景）
- `cargo check --workspace --tests`：Finished
- `cargo test -p oh-my-moda-cli --test d057_print_permission_mode` ×3：`ok. 4 passed`
- `cargo test --workspace --no-fail-fast`：exit 0，1765 passed／0 failed（含 d057／sa104／sa133／sa202／d060）
- 前一輪全量的 d018_input_echo 2 個 PTY 失敗為間歇：單獨重跑 2 次皆 `ok. 4 passed`，本輪全量亦通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #514 904d240601a1518ab29e0932e8f3d8503bcf537d（pr_merge.py）
