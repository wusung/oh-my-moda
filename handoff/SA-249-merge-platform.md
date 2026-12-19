**Task ID:** SA-249
**PR:** #390 https://github.com/wusung/oh-my-moda/pull/390
**分支：** SA-249-swe-20261830
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-249-swe-20261830
**Head：** 6b995e2ff26e308ab037892dac23caae168677e2
**標題：** SA-249: REQ-238 環境資訊注入 system prompt 接線測試
**開立：** task_pr.py 2026-12-19 19:03:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要
- Task：SA-249（P0）；REQ：docs/requirements/sa/REQ-238-environment-memory-injection.md
- 分支：SA-249-swe-20261830；commit 6b995e2ff

## 現況核對
- REQ-238 FR-238-01～04（cwd／platform／date／git status）已由 SA-238 實作：`crates/oh-my-moda-agent/src/environment_injection.rs`，接線於 `agent.rs` `system_prompt_parts`；SA-238 backlog Done，PM 驗收 PASS（2026-12-16，docs/acceptance/SA-238.md）。
- FR-238-05（`--exclude-dynamic-system-prompt-sections`）屬 SA-155，backlog 註記「未經 PM 核准不得實作」，本 PR 不實作。

## 改動
- 只改 `crates/oh-my-moda-agent/src/agent/tests.rs`：新增 `system_prompt_sent_to_model_contains_environment_block`，以 CapturingModel 擷取 `agent.run` 實際送出之 system 訊息，驗證含 `## Environment (REQ-238)`、位於 base prompt 之後、cwd 為絕對路徑、platform 含 ARCH、date 為當日（AC-238-01～03 接線層）。
- 不改實作檔。

## 驗證（swe worktree 實跑）
- `cargo check --workspace --tests`：Finished。
- `module_lint.py`：MODULE-LINT OK 307。
- `cargo test --workspace --no-fail-fast`：只有 `d018_input_echo` 的 2 個 PTY 測試失敗（d018_backspace_edits_line、d018_pretyped_input_not_double_echoed）；單獨跑 `cargo test -p oh-my-moda-cli --test d018_input_echo` 兩次都 4/4 通過，判定為高負載下的時序不穩，與本 PR 無關（本 PR 不改 CLI crate）。主 tree 被 cargo-gate 擋，無法在 main 上實跑。CI 為最終判定。

## 請 lead 裁決
- SA-249 與 SA-238 為同一 REQ 重複登錄；本 PR 合入後建議結案 SA-249，FR-238-05 併入 SA-155 排程。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #390 9ed188c1479adae79303392a081c42f352de91b5（pr_merge.py）
