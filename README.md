# oh-my-moda (ommd)

**繁體中文** | [English](README.en.md)

oh-my-moda（ommd）是一個終端機 coding agent CLI。目標是**對齊 Claude Code 的功能與操作介面，並讓這套介面可以搭配不同來源的模型**（moda、OpenAI Codex、GitHub Copilot 等）。

> **非官方版本**：ommd 是非官方專案，不是 Anthropic、OpenAI、GitHub、數位發展部或數位產業署的官方產品。

## 專案目標

1. **功能與介面對齊 Claude Code** — 指令參數、互動畫面、斜線命令、`-p` 語意、設定檔位置都以 Claude Code 為準；行為不一致視為缺陷。熟悉 Claude Code 的人可以直接上手。
2. **模型可替換** — 同一套操作介面，依需求選用不同供應商的模型，不因換模型而換工具。

## 模型來源

| 模型來源 | 狀態 | 說明 |
|---|---|---|
| moda AI 算力平台 | ✅ 可用 | 預設來源；`ommd --list-models` 列出可用模型 |
| OpenAI 相容端點（API key） | ⏳ 規劃中 | 優先進行。OpenAI、Google Gemini、xAI、Groq、Mistral、DeepSeek，以及 OpenRouter、LiteLLM 等閘道 |
| 本機模型 | ⏳ 規劃中 | Ollama、LM Studio、vLLM；不需要 API key |
| OpenAI（ChatGPT 訂閱） | ⏳ 規劃中 | 以 ChatGPT 帳號登入；尚不能登入或呼叫 |
| Anthropic（API key） | ⏳ 規劃中 | 不支援 Claude 訂閱登入 |
| Azure、Amazon Bedrock | ⏳ 規劃中 | 先支援 API key，雲端身分登入另行規劃 |
| Google Vertex | ⏳ 規劃中 | 須以雲端身分登入 |
| GitHub Copilot | ⏳ 評估中 | 尚未確定能否支援 |
| Google AI Ultra、SuperGrok、GitLab Duo、Claude 訂閱 | ➖ 不支援 | 條款不允許，或供應商沒有提供第三方 CLI 可用的方式 |

部分供應商的寫程式方案限制可用的工具或禁止自動化，使用前請先確認其條款。

`ommd auth login` 目前只提供 `moda`。可用 `OMMD_BASE_URL` 指向其他 Anthropic 相容端點，但本專案未逐一驗證。各供應商的接入一律採用其條款允許的認證方式；例如 Claude 模型須使用 Anthropic API key，不支援把 Claude 訂閱的 OAuth 憑證用在 ommd。

`ommd import` 的 codex／gemini／cursor 是**匯入設定**功能，不代表可以使用這些供應商的模型。

## 現況

開發階段。已可使用：互動模式、`--print` 一次問答、模型選擇、工具呼叫、權限規則、hooks、MCP、plugin、背景會話、沙箱。各功能與 Claude Code 的對齊程度仍在逐項驗收中，請以實際行為為準；各版的已知限制與安全提醒見 [變更紀錄](docs/changelog.md)。

權限規則與沙箱仍有已知缺口，不要當成唯一的安全防護。處理不信任的專案時，請在容器或虛擬機內執行。

## 開發方式

ommd 由多個 AI agent 分工開發：主 agent 使用 Claude，其他 agent 主要使用 NVIDIA Nemotron 系列模型。初期經由 moda API 呼叫，2026-12-12 起改經 NVIDIA NIM。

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

## 設定檔優先順序

v0.10.0 起，各層設定檔會**合併**：同一個鍵以優先順序較高的檔案為準，權限規則則合併所有檔案。v0.9.0 以前只採用第一個找到的檔案。由高到低：

1. **managed（組織管理層）**：`/etc/oh-my-moda/managed-settings.json`；也可用 `$OMMD_MANAGED_SETTINGS_FILE` 指定，v0.11.0 起只在前者不存在時採用
2. `$OMMD_SETTINGS_FILE` 指定的檔案
3. `./.claude/settings.local.json`
4. `./ommd.json`（或 yaml／yml）
5. `./.claude/settings.json`（或 yaml／yml）
6. `~/.ommd/settings.json`（或 yaml／yml）
7. `~/.claude/settings.json`（或 yaml／yml）

少數設定不是合併，或只接受特定層，見 [使用說明](docs/usage.md)。

認證金鑰的順序：設定檔的 `providers.<id>.apiKey` 或 `model.api_key` → `ommd auth login` 儲存的憑證 → 環境變數 `OMMD_AUTH_TOKEN`、`OMMD_API_KEY`、`MODA_API_KEY`。目前採用的來源可用 `ommd auth status` 查看。

### session 保留期（`cleanupPeriodDays`）

**行為變更**：ommd 每次啟動會在背景靜默刪除超過保留期的 session 逐字稿（`$OMMD_SESSIONS_DIR`，預設 `~/.moda/sessions` 下的 `<uuid>.json`／`<uuid>.messages.jsonl`）與 plan 檔（`permissions.plansDirectory` 下的 `<session-id>-<seq>.md`）。預設保留 **30 天**；既有 session 超過 30 天未使用即會被清除，不再出現在 `--resume`／`--continue`。

```json
{ "cleanupPeriodDays": 3650 }
```

值須為 ≥ 1 的整數；`0`、字串、浮點數會讓啟動失敗（錯誤訊息含鍵名與實際值）。要長期保留請設大值（如 `3650`）。`OMMD_DEBUG=1` 時 stderr 會印一行 sweep 統計。

## 未來目標

除上表的模型來源外：各平台桌面 App、Web 版、雲端執行（agent 在遠端隔離環境跑）、desktop use（操作桌面環境）。IDE 擴充不在規劃內。

## 授權

本專案採用 [MIT 授權條款](LICENSE)。

## 商標與免責聲明

- Claude 與 Claude Code 為 Anthropic 的商標；本專案僅參考其操作方式，與 Anthropic 無關，未經其背書或支援。
- OpenAI Codex、GitHub Copilot、GitLab、xAI、Gemini、Cursor 為各該公司的商標；文中提及僅為說明支援方向或匯入來源，本專案與上述公司無關。
- 本專案與數位發展部、數位產業署無隸屬關係，未經其背書或支援；moda 平台的服務條款、可用模型與額度以 moda 官方公告為準。
- 使用時請自行評估風險；問題請回報至本 repo 的 Issues，勿向 moda 或 Anthropic 客服反映。
