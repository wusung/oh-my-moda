# oh my jet (ommd)

**繁體中文** | [English](README.en.md)

oh my jet（指令是 `ommd`）是用 Rust 寫的終端機 coding agent，目標是**成為 Claude Code 的平替：操作方式相同、執行更省資源，而且模型可以自己選**。

- **照原本的習慣用**：指令參數、斜線命令、權限模式、`-p` 用法和設定檔都以 Claude Code 為準；行為不一致就當成缺陷修正。
- **更輕、更快**：啟動時間不到一半，記憶體約三分之一，第一個請求的大小約四分之一。
- **模型不綁定**：可接 Anthropic 相容端點，更多供應商陸續加入。

> **非官方專案**：與 Anthropic 無關，未經其背書或支援。目前仍在開發階段，尚未涵蓋 Claude Code 的所有功能，見[與 Claude Code 的差異](#與-claude-code-的差異)。

## 效率比較

| 項目 | oh my jet | Claude Code | 差異 |
|---|---|---|---|
| 啟動到送出第一個請求 | **0.23 秒** | 0.53 秒 | 少 57% |
| 連續 30 個工具步驟 | **2.18 秒** | 3.12 秒 | 少 30% |
| 記憶體用量峰值 | **48 MB** | 140 MB | 少 66% |
| 第一個請求的大小 | **13 KB** | 50 KB | 少 74% |

測試方式：2026-12-27 在同一台 Linux 機器上，以 `-p` 執行相同的讀檔、改檔和 Bash 步驟，各跑 7 次取中位數。Claude Code 為 2.1.358，oh my jet 為 commit `14de914c0`。模型換成立即回應的本機測試伺服器，所以量到的只有程式本身的耗時。

- 實際工作的時間大多花在等模型回應，用同一個模型時，**整體完成時間的差距會比上表小很多**。
- 請求較小，部分原因是目前內建的工具比較少。
- 省下的記憶體在同時執行多個 agent 時最有感。

## 快速開始

尚未發布安裝包，請依[開發與建置指南](docs/development.md)從原始碼安裝，再設定模型來源：

```bash
export OMMD_BASE_URL=<Anthropic 相容端點的網址>
export OMMD_API_KEY=<API key>
export OMMD_MODEL=<模型名稱>
```

接著就能照 Claude Code 的方式使用：

```bash
ommd                              # 進入互動模式，/exit 離開
ommd "說明這個專案的架構"            # 帶著第一個問題進入互動模式
ommd -p "請只回答數字：1+1=?"        # 一次問答，答完即結束
ommd -p "列出 TODO" --output-format json
ommd -c                           # 接續這個資料夾最近的對話
ommd --list-models                # 列出端點提供的模型
ommd --help
```

## 從 Claude Code 換過來

| 原本的設定 | 在 oh my jet |
|---|---|
| `~/.claude/settings.json`、`.claude/settings.json`、`.claude/settings.local.json` | 直接讀取；尚未支援的設定鍵不會生效 |
| `.claude/skills/`、`~/.claude/skills/` | 直接讀取，由模型判斷何時使用 |
| `.mcp.json` | 支援本機（stdio）伺服器，首次使用需核准 |
| `CLAUDE.md` | **不會讀取**，請把內容放到 `AGENTS.md` |
| 環境變數 `ANTHROPIC_*` | 改用對應的 `OMMD_*` |

## 與 Claude Code 的差異

| 功能 | 狀態 |
|---|---|
| 讀寫檔案、搜尋、執行指令 | ✅ 可用 |
| 互動模式、`-p`、JSON 輸出、接續對話 | ✅ 可用 |
| 程式碼審查 `/code-review` | ✅ 可用 |
| 權限模式與規則、沙箱 | 🟡 可用，仍有已知缺口 |
| 子代理、技能、MCP、外掛、背景會話 | 🟡 部分功能 |
| Hooks | 🟡 只支援 `PreToolUse`、`Stop`、`Interrupt` |
| 互動輸入的游標移動、輸入歷史、多行輸入、`/` 選單 | ⏳ 開發中或規劃中 |
| `@檔案`、自訂命令 `.claude/commands`、遠端 MCP | ⏳ 規劃中 |
| 背景執行指令、網路搜尋、圖片與 PDF 輸入 | ⏳ 規劃中 |

各版的變更與已知限制見[變更紀錄](docs/changelog.md)。

**安全提醒**：權限規則和沙箱不要當成唯一的防護。處理不信任的專案時，請在容器或虛擬機內執行。

## 模型來源

| 模型來源 | 狀態 | 說明 |
|---|---|---|
| Anthropic 相容端點 | ✅ 可用 | 以 `OMMD_BASE_URL` 指定；各家端點未逐一驗證 |
| OpenAI 相容端點（API key） | ⏳ 規劃中 | 優先進行。OpenAI、Google Gemini、xAI、Groq、Mistral、DeepSeek，以及 OpenRouter、LiteLLM 等閘道 |
| 本機模型 | ⏳ 規劃中 | Ollama、LM Studio、vLLM；不需要 API key |
| OpenAI（ChatGPT 訂閱） | ⏳ 規劃中 | 以 ChatGPT 帳號登入 |
| Anthropic 官方 API（API key） | ⏳ 規劃中 | 不支援 Claude 訂閱登入 |
| Azure、Amazon Bedrock、Google Vertex | ⏳ 規劃中 | Azure 與 Bedrock 先支援 API key；Vertex 須以雲端身分登入 |
| GitHub Copilot | ⏳ 評估中 | 尚未確定能否支援 |
| Claude 訂閱、Google AI Ultra、SuperGrok、GitLab Duo | ➖ 不支援 | 條款不允許，或供應商沒有提供第三方 CLI 可用的方式 |

部分供應商的寫程式方案限制可用的工具或禁止自動化，使用前請先確認其條款。

`ommd import` 的 codex／gemini／cursor 是**匯入設定**，不代表可以使用這些供應商的模型。

## 設定

各層設定檔會**合併**：同一個鍵以優先順序較高的檔案為準，權限規則則合併所有檔案。由高到低：

1. 組織管理層（managed）
2. `$OMMD_SETTINGS_FILE` 指定的檔案
3. `./.claude/settings.local.json`
4. `./ommd.json`
5. `./.claude/settings.json`
6. `~/.ommd/settings.json`
7. `~/.claude/settings.json`

第 4～7 項也接受 yaml／yml。少數設定不合併或只接受特定層，組織管理層的路徑與金鑰順序見[使用說明](docs/usage.md)；目前採用的金鑰來源可用 `ommd auth status` 查看。

**對話紀錄預設只保留 30 天**：超過保留期未使用的對話與計畫檔，會在啟動時自動刪除，無法再接續。要保留更久，請調大這個值（須為 1 以上的整數）：

```json
{ "cleanupPeriodDays": 3650 }
```

## 開發方式

oh my jet 由多個 AI agent 分工開發：主 agent 使用 Claude，其他 agent 主要使用 NVIDIA Nemotron 系列模型。ommd 也已經開始修正自己的程式碼，成果同樣要通過自動測試與審查才會合併。

未來目標還包括桌面 App、Web 版、雲端執行和 desktop use（操作桌面環境）。IDE 擴充不在規劃內。

## 授權

本專案採用 [MIT 授權條款](LICENSE)。

## 商標與免責聲明

- Claude 與 Claude Code 為 Anthropic 的商標；本專案僅參考其操作方式，與 Anthropic 無關，未經其背書或支援。
- 文中提及的其他產品與公司名稱為各該公司的商標，僅用來說明支援方向或匯入來源，本專案與上述公司無關。
- 使用時請自行評估風險；問題請回報至本 repo 的 Issues，勿向 Anthropic 客服反映。
