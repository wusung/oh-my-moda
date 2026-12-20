**Task ID:** SA-203
**PR:** #510 https://github.com/wusung/oh-my-moda/pull/510
**分支：** SA-203-swe-20261996
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-20261996
**Head：** 7bb5cc3c376da16d33991c45728ea10326001a30
**標題：** Redo /plan 真切換模式、plansDirectory camelCase、ExitPlanMode 方向鍵審批
**開立：** task_pr.py 2026-12-20 17:31:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-203（PR #510 與 main 衝突，修正；原內容為 Redo：rc.11 驗收 FAIL #2、#4＋PM 疑點 3、5）
**分支：** SA-203-swe-20261996
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-20261996
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-203-swe-20262022.md

```
7bb5cc3c3 Merge branch 'main' into SA-203-swe-20261996
3bd41c6f9 SA-203: 合入 main 解 loop_.rs permission_gate 衝突（保留 session plan_mode 判定＋SA-117 accept-program 包裝）；筆記
9fdcd37a4 SA-203: 合入 main 解 permission.rs classify_tool 衝突（保留 plan 工具豁免＋D-066 scope 判定）；筆記
49019aafe Merge branch 'main' into SA-203-swe-20261996
ab470792c Merge branch 'main' into SA-203-swe-20261996
02aed07c3 Merge branch 'main' into SA-203-swe-20261996
de0c4085b SA-203: Redo /plan 真切換模式＋狀態行顯示模式、plansDirectory camelCase、ExitPlanMode 免寫入閘與方向鍵審批、不 chmod 既有目錄
```

## 本次修正（swe-20262022）：與 main 衝突
- 退回原因：推進器回報 PR #510（head 9fdcd37a4）與 main 衝突，無法合併。
- `git merge main`（e829b96c8，不 rebase）：唯一衝突在 `oh-my-moda-agent/src/loop_.rs` `permission_gate`。本分支 `apply_gate(self.plan_mode.get(), …)`（FR-203-04：模式以 session plan_mode 為準）；main 的 SA-117 把規則評估包進 `accepted_program_gate::apply(tool_name, tool_args, &cwd, …)`，但 `apply_gate` 仍讀 `settings.permissions.mode`。**兩邊都保留**：`apply_gate` 讀 `self.plan_mode.get()`，規則評估套 SA-117 包裝。解完 `rg settings.permissions.mode loop_.rs` 只剩 `PlanModeState::new(settings.permissions.mode)` 初始化一處。
- 合併期間 main 前進到 213e6545f（SA-039 PR #498，動 agent.rs、tool/agent.rs、forward_subagent.rs），再合入一次（7bb5cc3c3），無衝突；之後 main 只多一筆交接單自動提交（5d505b2f1），未再合併。

## 本次驗證
- `cargo check --workspace --tests`：Finished
- `cargo test --workspace --no-fail-fast`（最終 head）：passed 1698、failed 18，**18 個都是 main 既有失敗**：
  - 前輪已對照的 14 個：cli `d060_max_tokens`（3）、`sa133_unchecked_action`（5）、`sa104_background_flow::bg_session_records_output_and_attach_resumes`（1）、`sa202`（2）、`sa202_interactive_tools`（1）；model `d060_max_tokens`（f_moda_*，2）。
  - main 新增的 D-057 `d057_print_permission_mode`（4）。
  - 在 main e829b96c8 的 `git archive` 乾淨副本跑 cli 這 6 個測試檔：16 個全部同樣失敗（錯誤皆為 `ommd: no model configured, and the list of available models could not be fetched (… missing "data" array)`）。依範圍規則不在本任務修，請 lead 分派。
  - 新合入的 `sa039_forward_subagent_text` 通過。
- `module_lint.py`：MODULE-LINT OK 448

## 前輪（swe-20261996）逐條修正摘要
| 退回項 | 修正 |
|---|---|
| #2 `/plan` 不切換、不能退出 | REPL 兩層暫時 agent 改共用 session 的 `plan_mode`；`/permission-mode` 查詢讀它 |
| #2 寫入仍判 Manual | `permission_gate` 改讀 `self.plan_mode.get()` |
| #2 狀態行不顯示模式 | `fixed_bottom_status(mode, n)`：Plan＝`⏸ plan mode on · …` |
| #4 `permissions.plansDirectory` 不生效 | serde `rename = "plansDirectory", alias = "plans_directory"` |
| 疑點 3：ExitPlanMode 先跳 y/n／非方向鍵 | `is_plan_mode_tool` 歸 ReadOnly；新 `oh-my-moda-ui/src/select_menu.rs` 方向鍵選單；keep-planning 回饋放入 tool_result |
| 疑點 5：強制 chmod 既有目錄 | 只在不存在時 `DirBuilder.mode(0700)` 建立；plan 檔 0600 |

前輪 PTY 證據與驗收腳本 2b／2c 擷取問題說明見前一版 PR 說明（qa 腳本範圍外，本 PR 不改）。

## 驗收條件
AC-203-02（互動 `/plan` 開↔關、狀態行含 plan）、AC-203-03（方向鍵選單、accept-manual 後逐次審批、keep-planning 回饋）、AC-203-04（`permissions.plansDirectory` 生效；唯讀目錄失敗、模式不變）。

## 未做（範圍外）
- `--permission-mode` 在 `-p` 不套用：屬 D-057。
- `-p` 仍提供 EnterPlanMode／ExitPlanMode：屬 D-065。
- keep-planning 留 plan 檔：PM 判定符合 FR-203-03，不改。
- 上列 18 個 main 既有測試失敗：屬 D-060／SA-133／SA-104／SA-202／D-057。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #510 5536e062cbf04b85e1d79585a9d8b92cff700614（pr_merge.py）
