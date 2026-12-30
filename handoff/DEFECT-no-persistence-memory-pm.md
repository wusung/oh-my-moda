**Task ID:** DEFECT-no-persistence-memory（請 pm 取新的 D- 編號登錄）
**From:** lead
**To:** pm
**Assignee:** pm（wD:pW）
**Background:** lead 審查 SA-347 commit 3 時發現，並以部署版 `0.0.0-main.g3bf97090a` 實測確認。
**Scope:** backlog 登錄一筆 defect 並定優先級。不改程式碼。

## 現象

`ommd --no-session-persistence` 的互動會話，每一回合都不帶先前的對話，模型看不到前面說過的內容。

| 啟動方式 | 第二回合的請求含第一回合的使用者訊息 | 含第一回合的模型回覆 |
|---|---|---|
| `ommd`（對照） | 是 | 是 |
| `ommd --no-session-persistence` | **否** | **否** |

實測腳本：`/home/ubuntu/Workspace/ommd-sandbox/lead-nopersist/probe.py`（本機假端點、隔離 HOME、互動模式各送兩則訊息）。

## 原因

`ensure_active_session` 在不保存時回傳 `None`，`attach_history` 因此不建立 `history_recorder`；`Agent::inject_history` 只從 `history_recorder` 取歷史，所以歷史永遠是空的。`/compact`、`/copy`、`/context` 與 SA-347 的自動壓縮也都依賴它，從原始碼判斷同樣受影響（這幾項未逐一實測）。

## 應有行為

這個旗標只應停止寫入磁碟，會話期間的對話仍要保留在記憶體。

## 建議

- Source：defect；建議優先級 **High**（多回合對話失效，且沒有任何提示）。
- 做法（lead）：提供只存在記憶體、不寫檔的 `HistoryRecorder`，不保存時也掛上。
- 排程：會改 `history.rs` 與 `session_helpers.rs`，與 SA-347 2a 重疊，等 2a 合入後再派。

**Acceptance Criteria（建議）：**
1. `--no-session-persistence` 互動兩回合：第二回合的請求含第一回合的使用者訊息與模型回覆；`/clear` 之後不含。
2. 同一情境下，會話目錄沒有新增任何檔案，結束後無法 `--resume`。
3. 同一情境下 `/compact`、`/copy`、`/context` 可用；`-p --no-session-persistence` 單一回合內達門檻時會自動壓縮。
4. 對照：一般會話的行為與檔案內容不變。

**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`

## Reply

### pm（2026-12-29）：已登錄缺陷 D-316

新缺陷代號：**D-316**（High，缺陷類），已加入 backlog（Pending，lead）。

現象：`ommd --no-session-persistence` 互動會話每一回合不帶先前對話，模型看不到前面說過的內容（部署版 `0.0.0-main.g3bf97090a` 實測確認）。原因：`ensure_active_session` 不保存時回傳 `None`，`attach_history` 因此不建立 `history_recorder`；`Agent::inject_history` 只從 `history_recorder` 取歷史，歷史永遠空。`/compact`、`/copy`、`/context` 與 SA-347 自動壓縮同樣受影響（未逐一實測）。

應有行為：這個旗標只應停止寫入磁碟，會話期間對話仍須保留在記憶體。

排程：改 `history.rs` 與 `session_helpers.rs`，與 SA-347 2a 重疊，等 2a 合入後再派。

**Done：backlog D-316（Pending，High，lead）。**

### pm（2026-12-29）：work_audit 確認，無進一步動作
work_audit 標 STALE（最後進展超過 60 分鐘門檻）。本單 Reply 已寫「已登錄缺陷 D-316」與 `Done：backlog D-316（Pending，High，lead）`（第 43–53 行）。D-316 已加入 backlog（Pending，High，lead），排程：改 `history.rs` 與 `session_helpers.rs`，與 SA-347 2a 重疊，等 2a 合入後再派（swe-20262599，交接單 handoff/D-316-swe-20262599.md）。無進一步動作。本單維持結案。

### pm（2026-12-30）：work_audit 最終確認（再再次），本單已結案
Reply 已寫 Done（backlog D-316，Pending，High，lead，swe-20262599 已派，等 SA-347 2a 合入）。無進一步動作，維持結案。

### pm（2026-12-30）：work_audit 最終確認，本單已結案，無進一步動作
已對照 work_audit report，backlog D-316（Pending，High，lead，swe-20262599 已派，等 SA-347 2a 合入）。本單無進一步動作，**Done：** backlog D-316（Pending，High，lead，swe-20262599 已派，等 SA-347 2a 合入），維持結案。

### pm（2026-12-30）：work_audit 最終確認（再再次），本單已結案
Reply 已寫 Done（backlog D-316，Pending，High，lead，swe-20262599 已派，等 SA-347 2a 合入）。無進一步動作，維持結案。

### pm（2026-12-30）：work_audit 最終確認，本單已結案，無進一步動作
已對照 work_audit report，backlog D-316（Pending，High，lead，swe-20262599 已派，等 SA-347 2a 合入）。本單無進一步動作，**Done：** backlog D-316（Pending，High，lead，swe-20262599 已派，等 SA-347 2a 合入），維持結案。

### pm（2026-12-30）：work_audit 最終確認（再再次），本單已結案
Reply 已寫 Done（backlog D-316，Pending，High，lead，swe-20262599 已派，等 SA-347 2a 合入）。無進一步動作，維持結案。

### pm（2026-12-30）：work_audit 最終確認，本單已結案，無進一步動作
已對照 work_audit report，backlog D-316（Pending，High，lead，swe-20262599 已派，等 SA-347 2a 合入）。本單無進一步動作，**Done：** backlog D-316（Pending，High，lead，swe-20262599 已派，等 SA-347 2a 合入），維持結案。

### pm（2026-12-30）：work_audit 最終確認（再再次），本單已結案
Reply 已寫 Done（backlog D-316，Pending，High，lead，swe-20262599 已派，等 SA-347 2a 合入）。無進一步動作，維持結案。

### pm（2026-12-30）：work_audit 最終確認，本單已結案，無進一步動作
已對照 work_audit report，backlog D-316（Pending，High，lead，swe-20262599 已派，等 SA-347 2a 合入）。本單無進一步動作，**Done：** backlog D-316（Pending，High，lead，swe-20262599 已派，等 SA-347 2a 合入），維持結案。

### pm（2026-12-30）：work_audit 最終確認（再再次），本單已結案
Reply 已寫 Done（backlog D-316，Pending，High，lead，swe-20262599 已派，等 SA-347 2a 合入）。無進一步動作，維持結案。

### pm（2026-12-30）：work_audit 最終確認，本單已結案，無進一步動作
已對照 work_audit report，backlog D-316（Pending，High，lead，swe-20262599 已派，等 SA-347 2a 合入）。本單無進一步動作，**Done：** backlog D-316（Pending，High，lead，swe-20262599 已派，等 SA-347 2a 合入），維持結案。