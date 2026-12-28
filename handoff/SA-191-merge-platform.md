**Task ID:** SA-191
**PR:** #939 https://github.com/wusung/oh-my-moda/pull/939
**分支：** SA-191-swe-20262560
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-191-swe-20262560
**Head：** 985b43a476e110dafa3d30777995c39c0fc45df7
**標題：** SA-191: 前景逾時移入背景與 /tasks（第 2 段）
**開立：** task_pr.py 2026-12-29 04:55:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-191 第 2 段：前景逾時移入背景，以及 `/tasks` 檢視與停止。

- Task ID：SA-191（第 2 段，共 3 段）
- 分支：`SA-191-swe-20262560`
- worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-191-swe-20262560`
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-191-swe-20262560.md`、`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-191-seg2-lead.md`、`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-191-verify-fail.md`（lead 裁決 2026-12-29）

## 本次更新

- **CI 修正（只改測試，`985b43a47`）**：PR #939 CI FAIL（run `52379627706`）兩項為測試前提過時，產品程式碼未改。
  - `sa314_bash_output.rs` `timeout_leaves_nothing_behind`：`Env` 加 `CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1`，斷言保留，註解改為「停用背景任務時，逾時照舊停止，沒有殘留」。
  - `sa093_sandbox_fs.rs` `no_process_survives` 第一部分：同上加 `CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1`，第二、三部分不動。
  - 新增 `sa093_sandbox_fs.rs` `migrated_command_leaves_no_process`：`setsid sleep <標記> & sleep <標記>`，`OMMD_BASH_TIMEOUT_SECS=1`；等 `DONE` 後斷言命令仍在執行（確認是移入而非停止），送 SIGTERM 後斷言行程消失。
- 筆記 `docs/notes/swe/SA-191.md` 補第 2 段 CI 修正的結果、根因、教訓。
- 合併 `main`（`34ebfdfd4`）：`docs/usage.md` 衝突，兩節都保留，SA-329（`@路徑`）在前、SA-191 在後。
- 文件修正（`242abbb42`）：「Bash 逾時移入背景與 `/tasks`」標題下加「適用於 v0.12.0 起」；`timeout` 參數說明改為移入背景。

## 改動

- **逾時移入背景**（`tool/bash/migrate.rs`、`proc_group.rs`、`pipes.rs`、`adopt.rs`）：前景超過 `OMMD_BASH_TIMEOUT_SECS` 不送訊號，改移入註冊表；已擷取輸出寫入輸出檔，之後的輸出接著寫（兩串流同鎖切換）。交接順序：開輸出檔 → register → switch_both → adopt → 解除守衛。
- **不移入的情況**：`sleep` 開頭、裸模式、`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1`、註冊表 100 筆全在執行。
- **`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1`**：隱藏 `run_in_background` 參數，模型傳入也忽略。
- **`/tasks`**（`slash_commands/tasks.rs`、`ui/select_menu.rs`）：清單；選單 Esc 關閉、`x` 停止（先確認）、Enter 查看；非 TTY 只印清單；停止原因 `User`；已結束的項目不送訊號。
- **`ui/select_menu.rs`**：`select_with_key`、`read_key_within`（單獨 ESC 50 毫秒；CSI 讀到結尾位元組）。既有 `select`、`read_key` 行為不變。
- **文件**：`docs/usage.md` 新增「Bash 逾時移入背景與 `/tasks`（SA-191）」；`docs/notes/swe/SA-191.md` 補第 2 段紀錄與已知限制。

## G／U 編號 → 測試名

| 編號 | 測試 |
|---|---|
| G1～G7（第 1 段缺補） | `sa191_seg1_gaps`（agent／cli）、`proc_group` 純函式測試 |
| U1 逾時移入、輸出順序 | `sa191_seg2_foreground::u1_timeout_moves_to_background_and_output_stays_ordered` |
| U2 裁決 2 的停止情況 | `sa191_seg2_foreground::u2_blocked_cases_stop_and_keep_timeout_error` |
| U3 `cd` 說明 | `sa191_seg2_foreground::u3_cd_in_moved_command_adds_cwd_note_and_cwd_is_kept` |
| U4 離開後不殘留 | `sa191_seg2_foreground::u4_leaving_stops_moved_command_and_grandchildren`；到期 `migrate::tests::moved_command_expires_with_timeout_reason_and_group_is_gone` |
| U5 Ctrl-C | `sa191_seg2_foreground::u5_cancel_in_foreground_stops_and_cancel_after_move_does_not_affect` |
| U6 `/tasks` | `sa191_seg2_tasks::u6_…`；pty：`cli sa191_seg2_tasks_menu`（Esc、x 停止、x 取消、命令已結束回報未停止、空清單） |
| U7 沙箱不可寫沙箱外 | `cli sa191_seg2_sandbox::u7_sandbox_moved_command_cannot_write_outside`（缺 bwrap／socat 時略過，見下） |
| U8 既有測試 | `sa191_` 與 `--lib bash` 全部通過。`bash_timeout_env_resolution_and_enforcement` 沒有修改，仍通過，因為它用的 `sleep 2` 屬於照舊停止的情況。CI 修正：`timeout_leaves_nothing_behind`、`no_process_survives` 改以停用背景任務固定前提；新增 `migrated_command_leaves_no_process` 驗證移入後的命令不殘留。 |
| U9 停用背景 | `sa191_seg2_foreground::u9_disabled_background_hides_param_and_runs_foreground` |

## 驗證（GitHub；本機未執行 cargo test）

- CI 修正（`985b43a47`）：`test oh-my-moda-cli no_process` 2 passed `52382670327`；`test oh-my-moda-cli timeout_leaves_nothing_behind` 1 passed `52383027072`；`test oh-my-moda-cli sa191_` 11 passed `52383334647`。
- 先前（合併後 head）：`check --github` agent `52378849771`、cli `52379103394`、ui `52379348370` 皆 QUICK PASS。
- `module_lint.py`：OK（基準未調高）。
- 先前（合併前）各組測試：`test oh-my-moda-ui --lib select_menu` 9 passed（`52375606596`）；`test oh-my-moda-agent --lib slash_commands` 20 passed（`52375768676`）；`test oh-my-moda-agent --lib bash` 84 passed（`52377043515`）；`test oh-my-moda-agent sa191_` 20 passed（`52377305163`）；`test oh-my-moda-cli sa191_` 11 passed（`52377629850`）。

## 已知限制

- 前景已擷取超過 `stored`（64 MiB）的部分移入背景後不可還原，輸出檔以 `[N bytes omitted]` 標示（已寫入 `docs/usage.md`）。
- 到期路徑整合測試無法在測試內等 10／30 分鐘；由單元測試以 `Migrate.limit=300ms` 覆蓋。
- pty 測試的終端高度由 harness 固定為 90 列（任務要求 40 列，harness 不在本段範圍）。
- Windows：`read_timed` 無法逾時，單獨 Esc 需要再按一個鍵才取消；pty 測試只在 Linux 執行。
- U7 需要 bwrap 與 socat；quick runner 沒有 socat，測試會略過。**完整 CI 須確認 U7 實際執行，沒有被略過**。
- G2（沙箱背景寫入，cli `sa191_seg1_gaps`）同樣依賴 socat；quick runner 沒有 socat 時會略過。

## 第 2 段範圍外

- FR-191-09（背景子代理移入）：本段不做（沒有適用對象）。
- 回合進行中的 `/tasks`、排程與 goal：屬 SA-121。
- cgroup：屬第 3 段。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #939 ccfb3dc4aebdb777b1f2f1d98a0ffec1ee4bfa32（pr_merge.py）
