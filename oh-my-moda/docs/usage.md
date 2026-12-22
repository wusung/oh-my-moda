# ommd 使用指南

## 計畫模式（Plan Mode）

計畫模式讓模型在修改程式碼前先研究、製定計畫，經使用者核准後才開始編輯。這對應 Claude Code 的 plan mode 語義，完整規格見 [REQ-203-plan-mode](../docs/requirements/sa/REQ-203-plan-mode.md)。

### 進入計畫模式

- `/plan` 斜線命令：在互動 session 中切換開關（plan ↔ manual）。
- `--permission-mode plan` CLI 旗標：啟動時直接進入 plan mode。
- `EnterPlanMode` 內建工具：模型可呼叫進入 plan mode（已在 plan mode 時為冪等 no-op）。

### 計畫模式下的行為

- 唯讀工具（Read / Glob / Grep / Fs 讀操作）照常執行，供模型探索程式庫。
- 寫入工具（Write / Edit / Bash 非唯讀）不執行，回傳結構化 placeholder，引導模型以 `ExitPlanMode` 提交計畫審批。

### 提交計畫與核准

模型準備好後呼叫 `ExitPlanMode(plan)`：

1. 計畫以 markdown 寫入 `~/.moda/plans/<session-id>-<seq>.md`（目錄 0700、檔案 0600）。
2. 可由 `permissions.plansDirectory` 設定項覆寫寫入目錄（預設 `~/.moda/plans`）。
3. 互動 TTY 下顯示審批選單：
   - `accept-auto`：核准並切換到 AcceptEdits 模式。不建議選用，請改選 `accept-manual`：AcceptEdits 可能未經核准就執行命令、寫入工作目錄以外的檔案或刪除檔案（D-134、D-135、D-140）。
   - `accept-manual`：核准並切換到 Manual 模式（逐項核准）。
   - `keep-planning`：不核准，維持 plan mode，將使用者回饋回傳給模型。
4. 核准後 session 權限模式立即切換，後續編輯呼叫走一般權限閘門。

非互動（`-p` / `--print`）下不彈出審批 UI，計畫內容直接作為程序輸出，退出碼 0。

### 設定項

| 設定項 | 類型 | 預設值 | 說明 |
|---|---|---|---|
| `permissions.mode` | string | `"manual"` | 權限模式：manual / plan / accept / auto / ...（不建議使用 accept，原因同上方 `accept-auto`）；`auto` 與 `bypassPermissions` 在專案層設定檔不生效（D-117） |
| `permissions.plansDirectory` | string | `"~/.moda/plans"` | 計畫檔寫入目錄 |

`showClearContextOnPlanAccept` 與 `useAutoModeDuringPlan` 在此批次未實作（見 REQ-203 OQ-7），未知鍵靜默忽略。

### Shift+Tab

`Shift+Tab` 模式循環**本批次不實作**（AC-203-07、OQ-4）。狀態行已明示「Shift+Tab not supported」。計畫模式的正式進入途徑為 `/plan`、`--permission-mode plan`、及 `permissions.mode: "plan"`。

### 相關規格

- [REQ-203-plan-mode](../docs/requirements/sa/REQ-203-plan-mode.md)：計畫模式完整功能需求與驗收條件。

## 專案 `.mcp.json` 伺服器的核准

專案的 `.mcp.json` 會指定要執行的命令，因此每個伺服器都要由使用者核准才會載入。

- **互動模式**：啟動時逐一詢問。回答 `y`／`a`（使用）或其他輸入（不使用）會記在 `~/.ommd.json` 的 `projects.<目前目錄>`，只對該目錄有效。
- **非互動（`-p`）**：不詢問。請先在互動模式回答，或在使用者設定中核准；未核准者不載入，stderr 印一行提示。
- **`ommd mcp list`／`ommd mcp get`**：未核准者顯示 `⏸ Pending approval`，不執行其命令。

| 設定鍵 | 作用 | 可放的位置 |
|---|---|---|
| `enabledMcpjsonServers` | 核准列出的伺服器 | managed 設定、使用者設定（`~/.ommd/settings.json`）、`--settings` |
| `enableAllProjectMcpServers` | `true` 核准所有 `.mcp.json` 伺服器 | 同上 |
| `disabledMcpjsonServers` | 拒絕列出的伺服器，優先於核准 | 任何設定檔，包括專案內的檔案 |

專案內的檔案（`ommd.json`／`ommd.yaml`／`ommd.yml`、`.claude/settings.*`、`.claude/settings.local.json`）只能拒絕、不能核准；其中的核准會被忽略，stderr 印一行說明。先前記在 `.claude/settings.local.json` 的核准不再採用，會重新詢問一次。

`ommd mcp reset-project-choices` 清除目前專案的核准與拒絕紀錄。

核准機制只涵蓋 `.mcp.json`。專案的 hooks 與 statusLine 命令不受此限制，請勿在不信任的專案目錄執行 ommd。
