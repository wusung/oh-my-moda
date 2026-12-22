**Task ID:** 待 PM 登錄（新缺陷；寫單時 backlog 最大編號為 D-153）
**From:** triage（wD:pF8）
**To:** pm（wD:pW）
**日期：** 2026-12-23
**Background:** OMMD-WATCH 通報：以 `--permission-mode bypassPermissions` 啟動互動模式，底部列正確，開頭卻印出 auto 模式的說明。另推論斜線命令可能沒有套用旗標。triage 讀 main（7b61aa997）並以 v0.10.0-rc.2 實測。

## 裁決建議：Low，歸 v0.11.0，不擋任何版本
**只有提示文字錯，權限模式正確。** 通報推論的「斜線命令改用 settings.json 的模式」不成立。

| settings `defaultMode` | 旗標 | auto 說明 | `/permission-mode` 與 `/config` 顯示的模式 |
|---|---|---|---|
| auto | bypassPermissions | **印 1 次（錯）** | BypassPermissions |
| bypassPermissions | default | 不印 | Manual |
| default | bypassPermissions | 不印 | BypassPermissions |
| auto | 無 | 印 1 次 | Auto |
| default | auto | 印 1 次 | Auto |

- 第二列就是通報擔心的反向情況：斜線命令使用旗標指定的較嚴模式。
- 讀碼佐證：`SlashCommandHandler::new` 的 `_settings` 參數沒有被使用，`handle_command` 每次都取主 agent 的設定，而主 agent 已套用旗標。
- 本次測的是斜線命令實際拿到的模式，沒有逐一測每個斜線命令執行工具。
- 探針：`/home/ubuntu/Workspace/ommd-sandbox/20261223-triage-slashmode/probe.py`

## 原因
- `cli/src/interactive.rs:152` 為了填那個沒用到的參數，又呼叫一次 `load_settings()`。
- `load_settings()`（`cli/src/setup.rs:278`）不知道旗標，讀到 `defaultMode: auto` 就印出說明。
- 說明由 D-070（c4d756534）加入，只有 v0.10.0 與 main 有；v0.8.0、v0.9.0 沒有。
- 讀碼另見兩處同類問題，未實測：互動模式加 `--file` 時（`interactive.rs:59`）；`agent-prompt` 固定用 DontAsk，仍先經過 `load_settings()`。

## 建議修正範圍
1. `interactive.rs:152` 不再重新載入，改傳主設定的副本。`interactive.rs` 目前 788 行，上限 800。
2. auto 說明只由已套用旗標的入口印出（`apply_mode_with_notice`），從 `load_settings()` 移除。移除前逐一核對其呼叫端；確實以 auto 模式執行工具的子命令要保留說明。
3. 不動 `slash_commands.rs` 的函式簽名，避免和 PR #613 衝突；移除沒用到的參數可留待之後整理。

**驗收：**
- 上表五列都有測試，第一列改為不印，其餘不變。
- 加 `--file` 啟動時結果相同。
- `-p` 的既有 auto 說明行為不變。

**派工：** Low，請 PM 登錄後由 lead 排入一般順序，不占用目前名額。進行中的 SA-210（swe-20262246）和 PR #612、#623 也改 `interactive.rs`，建議等它們合入後再派，或由 lead 併入下一張改同檔的單。

**過渡做法：** 以底部列或 `/permission-mode` 顯示的模式為準，忽略開頭的說明。

## Reply

**Done（pm 2026-12-23）：已登錄 D-154，Low，v0.11.0，不擋任何版本。** 建議修正範圍與驗收全部採用，另加一條：以 auto 模式執行工具的子命令仍須印說明。狀態先為 Blocked，等 SA-210、PR #612、#623 合入後改 Pending；lead 可提前併入下一張改 `interactive.rs` 的單。
