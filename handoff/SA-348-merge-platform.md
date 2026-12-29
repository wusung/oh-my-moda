**Task ID:** SA-348
**PR:** #948 https://github.com/wusung/oh-my-moda/pull/948
**分支：** SA-348-swe-20262577
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-348-swe-20262577
**Head：** 58a430ca154960f127503d4d272d53883e226904
**標題：** SA-348: 執行外掛附的 hook（批次 1b）
**開立：** task_pr.py 2026-12-29 08:07:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-348
**分支：** SA-348-swe-20262577
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-348-swe-20262577
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-348-swe-20262582.md

**本次變更**
- `eeef0cc70`：`sa134_plugin_install_git::https_and_ssh_install_with_json` 的整段比對補上 `,"hooks":{}`（裁決 10）。產品碼未改。
- `58a430ca1`：merge main（SA-347 合入）。衝突兩處：
  - `crates/oh-my-moda-agent/src/agent.rs`：採 main 的 `self.new_loop(&session_id, &scratchpad)`。
  - `crates/oh-my-moda-cli/tests/it/main.rs`：`sa347_` 與 `sa348_` 模組依字母序並列。
- `crates/oh-my-moda-agent/src/agent/loop_setup.rs`：`new_loop` 補上 `loop_.set_plugin_hooks(self.plugin_hooks())`，使外掛 hook 經 `/compact` 與 `run_prompts` 共用的唯一建立點執行。`new_loop` 是唯一建立點（`remote_control.rs` 無工具，不需要外掛 hook）。

**前次 review FAIL 的裁決**（`handoff/SA-348-verify-fail.md` 第一段）：退回理由不成立（輸入外層還有一層 `hooks`，事件名為 `hooks`），不改 `check.rs`。刪除 d201 端對端測試與加註解已在 `2e926f653`。

**`git log --oneline main..HEAD`**：`58a430ca1`、`eeef0cc70`、`e393da919` 起共 31 個 commit。

**測試（GitHub quick_test，同一分支 `58a430ca1`）**
- `cli sa348_`：53 passed（run 52413324003）
- `cli sa347_`：18 passed（run 52413571984）
- `agent --lib plugin`：69 passed（run 52413817816）
- `agent --lib hooks::check`：22 passed（run 52411971551，於 merge 前的 `eeef0cc70`；merge 只改 agent.rs、loop_setup.rs，`hooks::check` 不受影響）
- `cli sa134_`、`d201_`、`d177_`：6／9／12 passed（run 52409944366／52410591698／52410883238，於 merge 前；merge 後未重跑）

**已知未通過項：`cli plugin` 4 項（quick runner 缺 socat）**
- `d263_plugin_placeholders::validate::manifest_from_plugin_init_passes`
- `d267_plugin_validate::root_manifest_is_checked_with_a_location_warning`
- `d267_plugin_validate::root_manifest_is_ignored_when_the_standard_one_exists`
- `d267_plugin_validate::valid_values_pass_silently`

原因：quick runner 沒有 socat，stderr 多出 `ommd: warning: sandbox unavailable … 找不到 socat` 一行，這 4 項斷言 stderr 為空。run 52411212129 的 stderr 只多出該警告行。同樣 4 項在 PR #948 前一版 `e393da919` 的完整 CI 全部 PASS（該環境有 socat）。依 lead 裁決接受為 quick runner 環境問題，不修改 d263／d267。以完整 CI 判定。

**未做項目**：批次 4（FR-311-14）、`/reload-plugins`、managed 強制啟用外掛；`if` 欄位忽略（警告）；外掛 hook 的 `Interrupt` 只驗證 SIGINT 管道。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #948 9c81bfc58b441aec5611a4818d44b29061f0cc4b（pr_merge.py）
