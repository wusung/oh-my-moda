# REQ-219：`ommd session`（相容入口）

**狀態：** 2026-12-22 依 PM 裁決改寫。標「ommd 自訂」的值待 PM 核准。實作在 D-114、D-118 合入後進行。

# 功能描述

`ommd session` 是既有使用者的相容入口。它的子命令與頂層的背景工作階段命令共用同一套實作與儲存，因此能管理 `ommd --bg` 建立的工作階段。行為正本是 REQ-062、REQ-104 與 REQ-036，本檔不重述。

# Claude Code 行為（來源）

官方文件 cli-reference（2026-12-22 擷取）：CC 沒有 `claude session` 群組。對應的是頂層命令 `agents`、`attach`、`logs`、`stop`（別名 `kill`）、`rm`、`respawn`；建立背景工作階段使用 `claude --bg`。

# 現況與問題

現有的 `session` 子命令使用只存在於當次行程記憶體的 `SessionManager`。因此（0.9.0-rc.4 實測）：

- `ommd --bg` 建立的工作階段，`session list` 看不到，`session logs`／`stop`／`rm` 回報 `Session not found`。
- `session create` 印出 ID 且結束碼 0，但行程結束後該工作階段就不存在。
- `session respawn-one` 找不到對象時，結束碼仍為 0。

# 使用者故事

作為已在腳本中使用 `ommd session` 的使用者，我希望它看到並管理的工作階段與頂層命令相同。

# 功能需求 (FR)

- FR-219-01：`ommd session` 保留為相容入口，提供 `list`、`attach`、`logs`、`stop`、`kill`、`rm`、`respawn`。說明文字註明對應的頂層命令。
- FR-219-02：`session list` 先列出背景工作階段，內容與 `ommd agents` 相同；再列出已儲存的對話（維持 D-008 行為）。兩者各有標題。
- FR-219-03：`session attach <id|name>` 等同 `ommd attach`（REQ-062 FR-062-02、REQ-036）。
- FR-219-04：`session logs <id|name>` 等同 `ommd logs`（REQ-062 FR-062-03）。
- FR-219-05：`session stop <id>` 與 `session kill <id>` 等同 `ommd stop`（REQ-062 FR-062-04）。
- FR-219-06：`session rm <id>` 等同 `ommd rm`，包含安全條件與其選項（REQ-062 FR-062-05、REQ-283）。
- FR-219-07：`session respawn [id]` 等同 `ommd respawn`，包含 `--all`（REQ-062 FR-062-06）。
- FR-219-08：**原 `respawn-one` 作廢（2026-12-22，PM 裁決）**，該子命令移除。理由：CC 沒有此命令，`respawn <id>` 已涵蓋。移除後的行為見 FR-219-12。
- FR-219-09：**原 `create` 作廢（2026-12-22，PM 裁決）**，該子命令移除。理由：CC 以 `--bg` 建立，而現有實作建立的工作階段無法保留。移除後的行為見 FR-219-12。
- FR-219-10：「等同」指參數、輸出、結束碼、信任判定（REQ-293 FR-293-16、17）與副作用都相同，且讀寫同一份儲存。日後頂層命令變更時，`session` 不需另外修改。
- FR-219-11：`session` 子命令不得為了執行而啟動模型連線、MCP 伺服器或 hooks；頂層命令本身需要的除外。
- FR-219-12：執行已移除的子命令時，不建立任何工作階段，stdout 為空，結束碼 2，stderr 印出（ommd 自訂）：

  | 命令 | stderr |
  |---|---|
  | `ommd session create …` | `error: 'ommd session create' was removed. Use: ommd --bg "<prompt>"` |
  | `ommd session respawn-one …` | `error: 'ommd session respawn-one' was removed. Use: ommd respawn <id>` |

  後面帶有任何參數時，結果相同。兩者不出現在 `--help`。

# 非功能需求

- NFR-219-01：`session list` 的延遲要求同 NFR-062-01。
- NFR-219-02：找不到工作階段時，錯誤訊息與頂層命令相同（NFR-062-03），結束碼 1。
- NFR-219-03：（併入 FR-219-10）
- NFR-219-04：（併入 FR-219-10）

# 驗收條件（可測試）

使用隔離的 HOME、受信任的資料夾與假模型端點；端點延遲 30 秒回應。「另一個行程」指另外啟動的 `ommd` 命令。

- AC-219-01：`ommd --bg "hello"` 取得 ID 後，由另一個行程執行 `ommd session list` → 結束碼 0，列出該 ID，狀態與 `ommd agents` 相同。有已儲存的對話時也會列出。
- AC-219-02：對同一 ID 執行 `ommd session attach <id>`（PTY）→ 顯示的內容與 `ommd attach <id>` 相同。
- AC-219-03：`ommd session logs <id>` → stdout 與結束碼和 `ommd logs <id>` 相同，工作階段仍在執行。
- AC-219-04：由另一個行程執行 `ommd session stop <id>` → 結束碼 0，背景行程已結束，`ommd agents` 顯示 stopped。以 `session kill` 對另一個工作階段重做，結果相同。
- AC-219-05：對已停止的 ID 執行 `ommd session rm <id>` → 結束碼 0，`ommd agents` 與 `session list` 的背景工作階段都不再列出，對話紀錄保留。行為與 `ommd rm` 相同。（worktree 有未提交變更時的拒絕移到 SA-301 驗收，PM 2026-12-31：main 的 `rm` 尚無此檢查。）
- AC-219-06：`ommd session respawn <id>` → 重新啟動，`ommd agents` 看得到。`ommd session respawn --all` → 結果與 `ommd respawn --all` 相同。
- AC-219-07：`ommd session respawn-one` 與 `ommd session respawn-one abc` → 結束碼 2，stdout 為空，stderr 為 FR-219-12 的文字，沒有工作階段被重啟。
- AC-219-08：`ommd session create` 與 `ommd session create --name x` → 結束碼 2，stdout 為空，stderr 為 FR-219-12 的文字，前後 `ommd agents` 的輸出相同。
- AC-219-09：對不存在的 `zzz` 執行 `session attach`、`logs`、`stop`、`kill`、`rm`、`respawn` → stderr 與結束碼（1）都和對應的頂層命令相同。
- AC-219-10：`ommd session --help` → 列出 FR-219-01 的七個子命令，不含 `create`、`respawn-one`。

# 相容性

- 使用 `session create`、`session respawn-one` 的腳本會失敗，並看到替代命令。
- 找不到對象時，結束碼由部分情況的 0 改為 1，與頂層命令一致。
- 需要更新的既有驗收腳本：`oh-my-moda/tests/acceptance/SA-220.sh`（仍使用 `session create`、`respawn-one`，改用 `ommd --bg` 與 AC-219-07、08）。同目錄的 `SA-062.sh` 已在 2026-12-23 改用頂層命令，不需再改。`D-008.sh`、`SA-176.sh` 使用的 `session list` 行為保留。
- `crates/oh-my-moda-cli/tests/it/session.rs` 斷言舊行為，實作時一併改寫。

# 相依

- REQ-062、REQ-104-background-session-commands、REQ-036（行為正本）、REQ-283、REQ-293。
- D-114、D-118 合入 main；D-008（已儲存對話的列表）。
- 頂層 `ommd respawn --all` 必須可用（REQ-062 FR-062-06；0.9.0-rc.4 回報 unexpected argument）。

# 建議里程碑

M2，在 D-114、D-118 之後。

# 開放問題

無。持久化使用頂層命令的儲存；不提供工作階段逾時選項；與背景工作階段的關係見 FR-219-10。

# 變更紀錄

- 2026-12-31：「相容性」依現行腳本更新（lead 指示，SA-220 派工前）。
- 初版（SA-220）。
- 2026-12-22（SA；PM 裁決）：改為相容入口，與頂層命令共用實作與儲存；FR-219-08、FR-219-09 作廢，AC-219-07、08 改為驗證移除後的行為；AC 全部改為跨行程情境；新增 FR-219-10～12、AC-219-09、10。
