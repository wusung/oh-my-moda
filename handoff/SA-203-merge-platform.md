**Task ID:** SA-203
**PR:** #510 https://github.com/wusung/oh-my-moda/pull/510
**分支：** SA-203-swe-20261996
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-20261996
**Head：** de0c4085be39b72c375629aa1b86ef36112e84ab
**標題：** Redo /plan 真切換模式、plansDirectory camelCase、ExitPlanMode 方向鍵審批
**開立：** task_pr.py 2026-12-20 15:38:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-203（Redo，rc.11 驗收 FAIL #2、#4＋PM 疑點 3、5）
**分支：** SA-203-swe-20261996
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-20261996
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-203-swe-20261996.md

```
de0c4085b SA-203: Redo /plan 真切換模式＋狀態行顯示模式、plansDirectory camelCase、ExitPlanMode 免寫入閘與方向鍵審批、不 chmod 既有目錄
```

## 逐條對應退回原因

| 退回項 | 根因 | 修正 |
|---|---|---|
| #2（2b／2c／2d）`/plan` 不切換、不能退出 | 互動 REPL 的 `SlashCommandHandler::handle_command` 與 `Agent::handle_slash_command` 兩層都以 `Agent::new` 建暫時 agent，各自帶新的 `PlanModeState` | 兩處暫時 agent 改共用 session 的 `plan_mode`；`/permission-mode` 查詢也改讀它 |
| #2 寫入仍判 Manual | `loop_.rs` `permission_gate` 讀 `settings.permissions.mode` | 改讀 `self.plan_mode.get()`（核准 accept-manual／accept-auto 後立即生效，FR-203-04） |
| #2 狀態行不顯示模式 | `bottom_bar_text` 丟棄 mode；實際使用的 `fixed_bottom_status` 不收 mode | `fixed_bottom_status(mode, n)`：Plan＝`⏸ plan mode on · esc to interrupt N agents (Shift+Tab not supported)`；acceptEdits／auto／bypass／dontAsk 各有標示；Manual 維持原字串 |
| #4（4c）`permissions.plansDirectory` 不生效 | 欄位無 serde rename | `rename = "plansDirectory", alias = "plans_directory"` |
| 疑點 3：ExitPlanMode 先跳 y/n | `classify_tool` 將其歸 Other | 新增 `is_plan_mode_tool`，ExitPlanMode／EnterPlanMode 歸 ReadOnly（deny 規則仍優先）；plan 短路同樣豁免 |
| 疑點 3：審批非方向鍵選單（OQ-2） | 原為 `Select option:` 讀行 | 新模組 `oh-my-moda-ui/src/select_menu.rs`：raw mode、↑/↓＋Enter、數字直選、Ctrl+C 取消；keep-planning 後詢問回饋並放入 tool_result（`User chose to keep planning: <回饋>`，AC-203-03） |
| 疑點 5：強制 chmod 既有目錄 | `ensure_plans_dir` 無條件 `set_permissions(0700)` | 只在不存在時以 `DirBuilder.mode(0700)` 建立；plan 檔以 `OpenOptions.mode(0600)` 建立；既有不可寫目錄 → 寫檔 EACCES → tool_result is_error，模式不變 |

## 驗證
- `cargo check --workspace --tests`：Finished
- `cargo test --workspace --no-fail-fast`：EXIT 0，合計 passed 1664、failed 0
  - 第一次全量跑時 `d018_input_echo` 失敗 1 次（prompt never appeared，10 秒逾時）；單獨重跑 6 次 4 PASS／2 逾時，當時 load average 約 40；屬負載造成的不穩定測試，本次改動未碰啟動路徑。最後一次全量 0 failed。
- `module_lint.py`：MODULE-LINT OK 434（loop_.rs、settings.rs 行數未增）
- 新測試：`crates/oh-my-moda-agent/tests/sa203_redo_plan_toggle.rs`（9 項：SlashCommandHandler／Agent 兩路 `/plan` 開↔關、loop 以 session 模式判定、ExitPlanMode 免閘、camelCase／別名、既有唯讀目錄不 chmod 且失敗模式不變、新目錄 0700／檔 0600、keep-planning 回饋）、`crates/oh-my-moda-cli/tests/sa203_redo_status_mode.rs`、`select_menu/tests.rs`
- 本機驗收腳本 `bash tests/acceptance/SA-203.sh <沙盒> target/debug/ommd 2 4 6`（debug 執行檔由 cargo test 產生）：2a、2d、2e、4a、4b、4c、4e、6a、6b PASS；4f INFO 顯示既有 0500 目錄維持 500、回 Permission denied；4b 審批畫面為 `❯ 1. accept-auto…`，無 y/n 前置提示。
- **2b／2c 腳本判定為 FAIL，但畫面證據顯示行為正確（請 qa 修正擷取）**：狀態行是在「輸入當下」那一個提示列底下印出，所以 `/plan` 後的新狀態行落在 P2 區段。PTY 原始畫面：
  ```
  <<MARK P1>> /plan ⏎
  ⏵⏵ esc to interrupt 0 agents (Shift+Tab not supported)     ← 切換前的狀態行
  Enabled plan mode. Read-only tools run normally; …
  <<MARK P2>> /plan ⏎
  ⏸ plan mode on · esc to interrupt 0 agents (Shift+Tab not supported)   ← plan 模式狀態行
  Exited plan mode. Switched to manual mode.
  ```
  腳本 `S1=grep -m1 '⏵⏵' R1` 抓到的是切換前的狀態行；`M2=grep -m1 -i 'plan mode' R2` 抓到的是新狀態行，而不是回應。建議改成：回應用 `grep -Ei 'enabled plan mode|exited plan mode'`，2b 的狀態行取 R2 中位於第 2 次 `/plan` 回應之前的那一行。依範圍規則，本 PR 不改 qa 的腳本。

## 驗收條件
AC-203-02（互動 `/plan` 開↔關、狀態行含 plan）、AC-203-04（`permissions.plansDirectory` 生效；唯讀目錄失敗、模式不變）、AC-203-03（方向鍵選單、accept-manual 後逐次審批、keep-planning 回饋；下輪驗）。

## 未做（範圍外）
- `--permission-mode` 在 `-p` 不套用：屬 D-057。
- `-p` 仍提供 EnterPlanMode／ExitPlanMode：屬 D-065。
- keep-planning 留 plan 檔：PM 判定符合 FR-203-03，不改。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
