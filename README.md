# oh-my-moda (ommd)

oh-my-moda（ommd）是數位發展部數位產業署（moda）的 AI 算力平台 CLI：以與 Claude Code 一致的操作方式，直接連接 moda 提供的模型，在終端機裡完成 coding 任務。

## 為什麼選擇 ommd

- **直接接上 moda AI 算力平台，隨插即用** — 以 moda 既有的平台與憑證運作，安裝後即可呼叫 moda 提供的模型，不需另外接線第三方服務。實測：`ommd --print "請只回答數字：1+1=?"` 輸出 `2`。
- **自由選擇 moda 提供的模型** — `ommd --list-models` 列出目前可用的模型（NVIDIA-Nemotron-3-Super-120B-A12B、gpt-oss-120b、Mistral-Large-3-675B-Instruct-2512、gemma-4-31B-it）；以 `--model <名稱>` 隨時切換，實測 `--model gemma-4-31B-it --print` 正常回覆。
- **熟悉的操作體驗** — 產品原則：以 Claude Code 為對標，不一致之處以 Claude Code 為準（2026-12-05 裁示）。互動式對話、斜線命令、`--print` 一次問答，熟悉 Claude Code 的人可以直接上手。

## 現況

開發階段。目前可用：`--print` 一次問答（BOOT-1 已驗收）、`--interactive` 互動對話、`--model`／`--list-models` 模型選擇。工具迴圈等更多功能開發中。

## 安裝

尚未發布公開安裝包；從原始碼安裝見 [開發與建置指南](docs/development.md)。

## 基本用法

```bash
# 顯示說明
ommd --help

# 顯示版本
ommd --version

# 一次問答：問完即退出
ommd --print "請只回答數字：1+1=?"

# 進入互動模式（/exit 結束）
ommd --interactive

# 列出 moda 提供的模型
ommd --list-models

# 指定模型
ommd --model <模型名稱> --print "你好"
```

## 權限模型（SA-153 / REQ-153）

權限由**兩個正交的軸**共同決定，兩者互不取代：

1. **`permissions.mode`（settings.json）**：決定核准策略矩陣——`manual`（預設，逐次詢問）／`acceptEdits`（自動放行唯讀、檔案編輯與 cwd 內 fs 指令）／`plan`／`auto`／`dontAsk`／`bypassPermissions`。
2. **`--permission-prompts`（CLI）**：決定矩陣判定「需要詢問」時**由誰回答**——`user`（互動詢問，互動模式預設）／`auto`（自動放行）／`deny`（自動拒絕）。**`--print`（非互動）未指定時隱含 `deny`**（對齊 Claude Code `-p`；`--permission-prompts auto` 為明示 opt-in）。

> **⚠️ 警示（已知殘餘風險）**
> - **`--permission-prompts auto` 沒有沙盒／沒有路徑隔離**：auto 會自動核准所有工具呼叫；ommd 沒有 sandbox、沒有 path isolation——cwd 外可讀路徑（含 `~/.config/` 等憑證路徑）**不受保護**。啟動時 stderr 會印出此警語。
> - ommd 的 Bash／Read 工具**沒有 OS 級沙盒**：已放行的呼叫以你的完整使用者權限執行。
> - `sandbox.filesystem.denyRead` 僅為 Phase 1 軟檢查（路徑前綴比對，命中即拒絕該呼叫、標明「軟邊界，非 OS 強制」），不是 OS 強制；且僅在 settings 可正常解析時生效。
> - deny 規則**不做複合命令拆分**（FR-153-06，M3 才實作）：如 `x && git stash` 不受 `Bash(git stash)` 攔截。
> - FR-153-19（OS 級沙盒）已裁決不採納（2026-12-05 PM 裁決）。

### `--permission-prompts` 與 Claude Code 權限模式對照

| ommd | Claude Code 近似對應 | 說明 |
|------|----------------------|------|
| `--permission-prompts user` | CC default（互動詢問） | 未命中規則且矩陣要求詢問時，由使用者逐次核准 |
| `--permission-prompts auto` | CC **bypassPermissions**（**不是** CC 的 auto mode） | 未命中 deny 規則一律放行；**ommd auto ≠ CC auto：ommd 沒有 classifier 安全網**，`deny`／`ask` 規則仍然優先生效。**auto 無沙盒／無路徑隔離**：cwd 外可讀路徑（含 `~/.config/` 憑證路徑）不受保護；啟動時 stderr 會印出警語 |
| `--permission-prompts deny` | CC dontAsk | 不詢問；未明確放行即拒絕 |

### 決策順序

`deny` 規則 > `ask` 規則 > `allow` 規則 > mode 預設行為。

- **deny 規則永遠優先**，即使在 `bypassPermissions` 下也生效。
- **ask 規則**（FR-153-07）：互動環境詢問；非互動環境（含 `--permission-prompts auto`）拒絕。
- **fail-closed**：settings 無法解析時不產生任何 allow 效果；非互動環境一律拒絕，互動環境退回逐次詢問（FR-153-12/15/16）。
- `permissions` 區段型別錯誤視為「存在但未知的 deny」，套用 fail-closed；其他區段照常載入（FR-153-13）。

### 已知限制

- **複合命令（FR-153-06，M3 才實作）**：`Bash` 命令**不**拆分子命令。`Bash(git stash)` 精確規則可被 `cd x && git stash` 繞過——ommd 的 deny 規則**不得**視為複合命令的硬邊界，請勿宣稱與 CC 對齊。
- **Bash 沒有 OS 級沙盒**：已放行的 Bash 呼叫以你的完整使用者權限執行。`sandbox.filesystem.denyRead`（見 [oh-my-moda/docs/sandbox-settings-draft.md](oh-my-moda/docs/sandbox-settings-draft.md)）僅為路徑前綴的**軟邊界**軟檢查（命中即拒絕該呼叫、標明「軟邊界，非 OS 強制」），不是 OS 強制；且僅在 settings 可正常解析時生效。
- `denyInsteadOfPrompting`（REQ-128）不併入本權限矩陣，兩者語意不同，僅互相參照。
- `ommd auto` 沒有 classifier（FR-153-09）；若需 CC auto 的自動判斷能力，目前不提供。

### `--print`（非互動）deny 預設與答案可信度

`--print` 未指定 `--permission-prompts` 時隱含 `deny`：工具呼叫會被拒絕且不詢問，模型仍可能輸出答案，但**答案可能未經工具驗證**——使用者無法僅憑輸出區分「經工具驗證的答案」與「模型臆測」。

- ommd 目前**僅以 stderr 人類可讀文字**呈現拒絕原因（例如 `Permission denied (deny) for tool Bash: …`），消費端僅能字串比對。
- `--output-format json` 的 result envelope（`type`/`subtype`/`is_error`/`result`/`session_id`/`usage` 等）**不含任何 permission／denial 欄位**；`--output-format stream-json` 中被拒的工具呼叫僅以 `is_error: true` 的 `tool_result` 文字呈現，同樣**沒有結構化 denial 欄位**。
- 如需結構化暴露（例如 Claude Code 的 `permission_denials`），屬新功能，另立 REQ 處理，目前不提供。

## 相容策略／棄用說明

2026-12 起，ommd 的環境變數統一改用 `OMMD_*` 前綴。舊名（`ANTHROPIC_*` 與 `OMD_*`）仍**後備可用**，但不再建議使用。

### 改名對照表

| 舊名 | 新名 |
|------|------|
| `ANTHROPIC_BASE_URL` | `OMMD_BASE_URL` |
| `ANTHROPIC_AUTH_TOKEN` | `OMMD_AUTH_TOKEN` |
| `ANTHROPIC_API_KEY` | `OMMD_API_KEY` |
| `ANTHROPIC_MODEL` | `OMMD_MODEL` |
| `ANTHROPIC_DEFAULT_OPUS_MODEL` | `OMMD_DEFAULT_OPUS_MODEL` |
| `ANTHROPIC_DEFAULT_SONNET_MODEL` | `OMMD_DEFAULT_SONNET_MODEL` |
| `ANTHROPIC_DEFAULT_HAIKU_MODEL` | `OMMD_DEFAULT_HAIKU_MODEL` |
| `OMD_SETTINGS_FILE` | `OMMD_SETTINGS_FILE` |
| `OMD_MANAGED_SETTINGS_FILE` | `OMMD_MANAGED_SETTINGS_FILE` |
| `OMD_SESSIONS_DIR` | `OMMD_SESSIONS_DIR` |
| `OMD_HISTORY_BUDGET` | `OMMD_HISTORY_BUDGET` |
| `OMD_MAX_ITERATIONS` | `OMMD_MAX_ITERATIONS` |
| `OMD_NO_PROGRESS_LIMIT` | `OMMD_NO_PROGRESS_LIMIT` |
| `OMD_BASH_TIMEOUT_SECS` | `OMMD_BASH_TIMEOUT_SECS` |
| `OMD_MEMORY_DIR` | `OMMD_MEMORY_DIR` |
| `OMD_NONINTERACTIVE` | `OMMD_NONINTERACTIVE` |
| `OMD_DEBUG` | `OMMD_DEBUG` |
| `OMD_REMOTE_KEY` | `OMMD_REMOTE_KEY` |
| `OMD_REMOTE_KEYS` | `OMMD_REMOTE_KEYS` |
| `OMD_REMOTE_BIND` | `OMMD_REMOTE_BIND` |
| `OMD_SKILL_NAME` | `OMMD_SKILL_NAME` |
| `OMD_SKILL_DIR` | `OMMD_SKILL_DIR` |

### 後備行為與一次性警告

- **新名優先**：新舊同設時以新名為準，舊名被忽略，不印警告。
- **僅設舊名**：ommd 以後備方式套用，並在 **stderr 印出一次性棄用警告**（每程序至多一次）。警告訊息不含任何設定值（金鑰不外洩）。
- 完全未設定金鑰時，錯誤訊息只指引 `model.api_key`／`OMMD_AUTH_TOKEN`／`OMMD_API_KEY`。

### 設定檔位置與優先序

設定檔採單一檔案語意（第一個可讀的檔案生效），權限規則由 managed 層優先合併：

1. **managed settings**：`$OMMD_MANAGED_SETTINGS_FILE`（舊名 `OMD_MANAGED_SETTINGS_FILE` 後備＋一次性警告）；未設則用 `/etc/oh-my-moda/managed-settings.json`（若存在）
2. **`$OMMD_SETTINGS_FILE`**（舊名 `OMD_SETTINGS_FILE` 後備＋一次性警告）—— 明確指定路徑時最高優先
3. `./ommd.json`／`./ommd.yaml`／`./ommd.yml`
4. `./.claude/settings.json`（或 yaml／yml）
5. `~/.ommd/settings.json`（或 yaml／yml）— 使用者層設定檔（新設）
6. `~/.claude/settings.json`（或 yaml／yml）— **棄用後備**：仍會讀取（內容語意不變），讀取時印一次性警告；請遷移至 `~/.ommd/settings.json`

認證金鑰解析順序：settings `model.api_key` → `OMMD_AUTH_TOKEN`／`OMMD_API_KEY`（環境變數，或 `~/.claude/settings.json` 的 `env` 區塊；舊名同樣後備）→ `MODA_API_KEY`（相容用途）。`MODA_*` 變數不屬於本次改名範圍。

### 未變更之項目

- **wire 協議不變**：`anthropic-version: 2023-06-01`、`x-api-key`、`anthropic-beta`、`defer_loading`、`tool_reference` 等欄位照舊。
- `.claude/` 目錄與 Claude Code 專屬設定檔路徑（如 `./.claude/settings.json`）語意不變。
- `MODA_API_KEY`／`MODA_ENDPOINT` 不受影響。

## 未來目標

- **各平台桌面版**：提供桌面應用程式版本
- **Web 版**：瀏覽器即用
- **desktop use（電腦操作）**：讓 agent 能操作桌面環境

## 授權

授權條款待定。
