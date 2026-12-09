# oh-my-moda (ommd)

**繁體中文** | [English](README.en.md)

oh-my-moda（ommd）是連接數位發展部數位產業署（moda）AI 算力平台的 CLI：以與 Claude Code 一致的操作方式，直接使用 moda 提供的模型，在終端機裡完成 coding 任務。

> **非官方版本**：ommd 是非官方專案，不是數位發展部、數位產業署或 Anthropic 的官方產品。

## 為什麼選擇 ommd

- **直接接上 moda AI 算力平台，隨插即用** — 以 moda 既有的平台與憑證運作，安裝後即可呼叫 moda 提供的模型，不需另外接線第三方服務。實測：`ommd --print "請只回答數字：1+1=?"` 輸出 `2`。
- **自由選擇 moda 提供的模型** — `ommd --list-models` 列出目前可用的模型（NVIDIA-Nemotron-3-Super-120B-A12B、gpt-oss-120b、Mistral-Large-3-675B-Instruct-2512、gemma-4-31B-it）；以 `--model <名稱>` 隨時切換，實測 `--model gemma-4-31B-it --print` 正常回覆。
- **熟悉的操作體驗** — 產品原則：以 Claude Code 為對標，不一致之處以 Claude Code 為準（2026-12-05 裁示）。互動式對話、斜線命令、`--print` 一次問答，熟悉 Claude Code 的人可以直接上手。

## 現況

開發階段。目前可用：`--print` 一次問答（BOOT-1 已驗收）、`--interactive` 互動對話、`--model`／`--list-models` 模型選擇。工具迴圈等更多功能開發中。

## 開發方式：以 moda API 自舉

本專案是 moda API 的自舉（bootstrapping）項目：ommd 由多個 AI agent 分工開發，除了主 agent 以外，其餘 agent 都透過 moda API 呼叫模型，也就是用 moda 平台開發 ommd 本身。

- **主 agent**：Claude Opus 5.5。
- **其他 agent**：由 moda API 提供的 NVIDIA-Nemotron-3-Super-120B-A12B 模型處理。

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

## 設定檔讀取順序

設定檔採單一檔案語意：依下列順序，第一個可讀的檔案生效；權限規則由 managed 層優先合併。

1. **managed settings**：`$OMMD_MANAGED_SETTINGS_FILE`；未設則用 `/etc/oh-my-moda/managed-settings.json`（若存在）
2. **`$OMMD_SETTINGS_FILE`**：明確指定路徑時最高優先
3. `./ommd.json`／`./ommd.yaml`／`./ommd.yml`
4. `./.claude/settings.json`（或 yaml／yml）
5. `~/.ommd/settings.json`（或 yaml／yml）：使用者層設定檔
6. `~/.claude/settings.json`（或 yaml／yml）

認證金鑰解析順序：settings `model.api_key` → `OMMD_AUTH_TOKEN`／`OMMD_API_KEY`（環境變數，或 `~/.claude/settings.json` 的 `env` 區塊）→ `MODA_API_KEY`。

## 未來目標

### 對標產品

每個對標產品各自一張矩陣：縱軸是**介面**（從哪裡用），橫軸是**執行位置**（agent 在哪裡跑：本機，或 moda／雲端的遠端環境）。

圖例：✅ 已提供　🚧 進行中　⏳ 規劃中　— 不適用

#### Claude Code（Anthropic）— 目前唯一對標，行為不一致以它為準

| 介面 ＼ 執行位置 | 本機 | 雲端 |
|---|---|---|
| CLI（終端機） | ✅ 已提供 | ⏳ 規劃中 |
| IDE 擴充 | ⏳ 規劃中 | — |
| 桌面 App | ⏳ 規劃中 | ⏳ 規劃中 |
| Web | — | ⏳ 規劃中 |

#### OpenAI Codex（OpenAI）— 資源與 token 足夠時啟動

| 介面 ＼ 執行位置 | 本機 | 雲端 |
|---|---|---|
| CLI（終端機） | ⏳ 規劃中 | ⏳ 規劃中 |
| IDE 擴充 | ⏳ 規劃中 | — |
| 桌面 App | ⏳ 規劃中 | ⏳ 規劃中 |
| Web | — | ⏳ 規劃中 |

#### GitHub Copilot（GitHub／Microsoft）— 資源與 token 足夠時啟動

| 介面 ＼ 執行位置 | 本機 | 雲端 |
|---|---|---|
| CLI（終端機） | ⏳ 規劃中 | ⏳ 規劃中 |
| IDE 擴充 | ⏳ 規劃中 | — |
| 桌面 App | ⏳ 規劃中 | ⏳ 規劃中 |
| Web | — | ⏳ 規劃中 |

#### Google Antigravity（AGY，Google）— 資源與 token 足夠時啟動

| 介面 ＼ 執行位置 | 本機 | 雲端 |
|---|---|---|
| CLI（終端機） | ⏳ 規劃中 | ⏳ 規劃中 |
| IDE 擴充 | ⏳ 規劃中 | — |
| 桌面 App | ⏳ 規劃中 | ⏳ 規劃中 |
| Web | — | ⏳ 規劃中 |

### 能力擴充（不分對標產品）

- **desktop use（電腦操作）**：讓 agent 能操作桌面環境（看畫面、點擊、輸入）。⏳ 規劃中

## 授權

本專案採用 [MIT 授權條款](LICENSE)。

## 商標與免責聲明

- Claude 與 Claude Code 為 Anthropic 的商標；本專案僅參考其操作方式，與 Anthropic 無關，未經其背書或支援。
- OpenAI Codex、GitHub Copilot、Google Antigravity 分屬 OpenAI、GitHub（Microsoft）、Google 的商標；未來目標中提及僅為說明對標方向，本專案與上述公司無關。
- 本專案與數位發展部、數位產業署無隸屬關係，未經其背書或支援；moda 平台的服務條款、可用模型與額度以 moda 官方公告為準。
- 使用時請自行評估風險；問題請回報至本 repo 的 Issues，勿向 moda 或 Anthropic 客服反映。
