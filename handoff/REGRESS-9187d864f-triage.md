**Task ID:** REGRESS-9187d864f（驗收回歸：已驗收功能在部署 9187d864f 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 9187d864f（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-eddb77829.md 中為 PASS 或未列）：D-033 SA-100 SA-117 SA-131。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-9187d864f.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-9187d864f-<swe>` 會自動 cherry-pick 到部署 9187d864f 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

**根因判定：**

部署 9187d864f（PR #512 D-071）與 baseline eddb77829 之間共 3 個 merge：
- SA-073 (d54a00df5 / PR #516)：args.rs max_tokens 驗證，與本次失敗無關
- SA-203 (b2581e467 / PR #510)：`crates/oh-my-moda-agent/src/loop_.rs` 將 `apply_gate()` 與 `should_show_permission_notification()` 的 mode 來源從 `settings.permissions.mode` 改為 `self.plan_mode.get()`；`slash_commands.rs` 將 `/permission-mode` 改為寫入 `plan_mode` 而非 `settings.permissions.mode` → **SA-203 是 SA-117、D-033 失敗的根因**
- D-071 (9187d864f / PR #512)：背景會話 pid 身分核對，與本次失敗無關

**各失敗任務歸屬：**

1. **D-033** (`stream-json` rc=124, `tool calls denied by default`)：`loop_.rs` 用 `self.plan_mode.get()` 做權限閘門，導致 `-p` 非互動模式下工具呼叫被預設拒絕。歸屬：**SA-203（PR #510）**。
2. **SA-117** (`git init` 受理前未被擋)：程式碼確實擋住 git init（`.git` 未建立），但拒絕訊息從 `permission denied...` 變為 `Manual mode: per-call approval required — this call needs approval...`，不含 `denied`/`deny`/`拒`，導致測試腳本 `grep -qi 'denied\|deny\|拒'` 不匹配而誤判 FAIL。歸屬：**SA-203（PR #510）**。
3. **SA-100** (`/usage` Unknown command)：`slash_commands.rs` 未註冊 `/usage`、`/cost`、`/stats` 斜線指令（REQ-081），僅有 CLI 子命令 `ommd usage`，無互動斜線處理。歸屬：**REQ-081 / SA-100 任務**（缺失功能）。
4. **SA-131** (`/mcp` Unknown command)：`slash_commands.rs` 未註冊 `/mcp` 斜線指令（REQ-122/REQ-066），測試註解已標註互動 `/mcp` 選單屬 SA-304。歸屬：**REQ-122 / SA-131 任務**（缺失功能）。

**裁決：**

SA-117 與 D-033 為 SA-203 引入的實作缺陷，需從 main 修正 `loop_.rs`，將權限閘門 mode 來源改回 `settings.permissions.mode`（`plan_mode` 僅供 `/plan` 短路與 `/permission-mode` session 覆蓋使用，不應改變基礎權限閘門）。

SA-100 與 SA-131 為斜線指令未實作（缺失功能），需在 `slash_commands.rs` 新增 `/usage`、`/cost`、`/stats`、`/mcp` 處理。

**後續動作：**

1. 請 rel-pm 登錄 defect（Source=defect，優先度最高（擋部署），依據本單絕對路徑）：`herdr agent prompt wD:pW "請登錄 defect：REGRESS-9187d864f、SA-100/SA-117/SA-131/D-033 在部署 9187d864f 後新失敗、優先度最高（擋部署），依據 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-9187d864f-triage.md"`
2. 派 rel-swe 從 main 開 worktree，修正 `loop_.rs`（SA-117/D-033）與 `slash_commands.rs`（SA-100/SA-131），commit 後以 `task_pr.py open REGRESS-9187d864f` 開 PR。
3. 驗證：在 worktree 內跑 `cargo test --workspace --no-fail-fast`，並重跑 D-033、SA-100、SA-117、SA-131 驗收腳本皆 PASS。

**交接單路徑：** `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-9187d864f-triage.md`（本單）
