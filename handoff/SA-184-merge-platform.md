# SA-184 合併交付 — ommd 設定介面改名 `OMMD_*`（REQ-184）

## 基本資訊

| 項目 | 值 |
|------|-----|
| Task ID | SA-184 |
| 分支 | `SA-184-swe-1079`（基於 `a1462765f56cd182b151427425f37fc94b842b29`） |
| Worktree | `/home/ubuntu/Workspace/oh-my-moda-wt/SA-184-swe-1079`（git 根；workspace 在 `oh-my-moda/` 子目錄） |
| Commit | `6c0b076` — `SA-184: ommd 設定介面改名 OMMD_*（REQ-184）` |
| 變更規模 | 103 files changed, +1200 / −453（101 modified + 2 new：`crates/oh-my-moda-config/src/env.rs`、`crates/oh-my-moda-cli/tests/sa184_ommd_naming.rs`） |
| 未做 | 未跑 `cargo test`（依指示由平台批次執行）；未跑 `cargo build`；未 push |

`git log --oneline develop..HEAD`：

```
6c0b076 SA-184: ommd 設定介面改名 OMMD_*（REQ-184）
```

注意：`develop` 已前進到 `2e44922`（其他任務已合入）；本分支基於 `a146276`，未 rebase，由合併流程決定整合方式。

## cargo check 輸出（真實）

執行目錄 `oh-my-moda/`；`cargo check --workspace --all-targets`：

- 首次（修復 `settings.rs` 型別錯誤後）完整執行：`Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.13s`，exit 0
- 修正 sa184 測試檔未使用 import 後再次執行（cached）：`Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.12s`，exit 0

最後一次執行的最後 5 行：

```
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  help: consider removing the dependency on `markdown`
  warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.12s
```

所有 warning 皆為既有的 unused import / unused dependency（`oh-my-moda-agent`、`oh-my-moda-cli`、`oh-my-moda-ui` 既有項目），非本次引入；本次新增的 sa184 測試檔已無 warning。

## 變更內容與原因

### 1. 新名 `OMMD_*` 解析與舊名後備（核心）

- `oh-my-moda-config/src/env.rs`（新增）：`LEGACY_NAMES` 對照表（22 組新名→舊名）、`lookup_env(new)`（新名優先、舊名後備）、`warn_legacy_env_once()` / `warn_claude_settings_once()`（各以 `AtomicBool` 做程序級一次性警告；訊息不含任何設定值）。
- `settings.rs`：`env_or_claude` 改為查 `lookup_env` → `~/.claude/settings.json` `env` 新鍵 → `env` 區塊舊鍵（各自觸發對應一次性警告）；候選路徑加入 `~/.ommd/settings.json|yaml|yml`（user 層，位於 `~/.claude/...` 之前 = 優先）；`~/.claude/settings.json` 被實際讀取時印一次性棄用警告（`is_user_claude_settings` 區分專案層與 user 層相對路徑）；managed 層改吃 `OMMD_MANAGED_SETTINGS_FILE`（舊名後備）；`model.endpoint`／`model.api_key`／`model_name()` 全線走新名解析。
- `anthropic.rs`（model crate，無法依賴 config crate，故就地實作同語意 `legacy_env`＋自有 once latch）：`get_api_key` 順序 = settings `model.api_key` → `OMMD_AUTH_TOKEN` → `OMMD_API_KEY` → 舊名 `ANTHROPIC_AUTH_TOKEN`/`ANTHROPIC_API_KEY` → `MODA_API_KEY`；錯誤訊息只指引 `model.api_key`／`OMMD_AUTH_TOKEN`／`OMMD_API_KEY`。**wire 協議未動**。
- `model_policy.rs`：別名（`OMMD_DEFAULT_*_MODEL`）經 `lookup_env` 解析，舊名 `ANTHROPIC_DEFAULT_*_MODEL` 後備。
- `permission_rules.rs`：`writable_settings_path()` 改吃 `OMMD_SETTINGS_FILE`（舊名後備）；預設可寫設定檔由 `~/.claude/settings.json` 改為 `~/.ommd/settings.json`。
- agent/cli 各消費端改名並經由 `lookup_env` 取值：`loop_.rs`（`OMMD_MAX_ITERATIONS`／`OMMD_NO_PROGRESS_LIMIT`，並新增單元測試涵蓋舊名後備與新名優先）、`history.rs`（`OMMD_HISTORY_BUDGET`）、`agent.rs`（`OMMD_DEBUG`）、`tool/bash.rs`（`OMMD_BASH_TIMEOUT_SECS`）、`tool/memory.rs`（`OMMD_MEMORY_DIR`）、`skills.rs`（`OMMD_SKILL_NAME`／`OMMD_SKILL_DIR`）、`main.rs`（`--help`/`AFTER_LONG_HELP`/`OMMD_NONINTERACTIVE`/`OMMD_REMOTE_*`）、`remote_control.rs`（`OMMD_REMOTE_KEYS`/`OMMD_REMOTE_KEY`/`OMMD_REMOTE_BIND`）、`session.rs`（`OMMD_SESSIONS_DIR`）。

### 2. 測試

- `tests/common/mod.rs`：`with_mock_env()` 清空清單擴充所有舊名（避免開發者 shell 環境觸發後備路徑污染測試）。
- 既有整合測試全數改用新名（行為不變）。
- **新增 `tests/sa184_ommd_naming.rs`**：12 個端對端測試（mock HTTP + 隔離 HOME/cwd），覆蓋 AC-184-01/02/03/04/05/06：新名生效、舊名後備＋恰好一次警告、新舊同設新名優先、`~/.ommd` 優先於 `~/.claude`、`OMMD_SETTINGS_FILE` 最高優先、`OMD_SETTINGS_FILE` 後備＋警告、`OMMD_DEFAULT_SONNET_MODEL` 覆寫與舊名後備、`--help` 與 `no API key configured` 無 `ANTHROPIC_`、wire 協議 `x-api-key`＋`anthropic-version: 2023-06-01`。
  - 實作註記：測試子行程的 cwd 設為獨立空目錄（非 HOME），避免 `./.claude/settings.json`（專案層）與 `~/.claude/settings.json`（user 層）指向同一檔案導致 user 層後備路徑測不到。
- **注意：`cargo test` 尚未執行**（依任務指示）。平台跑測試時若 sa184 有環境相關失敗，請回報，不要逕行改斷言。

### 3. 文件

- `README.md`：新增「相容策略／棄用說明」章節（改名對照表、後備語意＋一次性警告、設定檔優先序、未變更項目）。此為 `docs/`＋`README.md` 中**唯一**允許保留舊名的區段（AC-184-07）。
- `docs/`＋`oh-my-moda/docs/` 全域機械式改名：`ANTHROPIC_*`→`OMMD_*`、`\bOMD_*`→`OMMD_*`（含歷史 QA/測試報告、backlog、REQ 文件共 62 檔）。**副作用**：歷史文件用字已非當時原文（例如當年寫 `OMD_SESSIONS_DIR` 者現顯示 `OMMD_SESSIONS_DIR`）。此為滿足 AC-184-07 的機械改名所必然；若 lead 要求保留歷史原文，需另議（例如加 REQ-184 註記取代改寫）。

### 4. 刻意未改（需 lead 知悉）

- `scripts/hooks/*.sh`、`tasks/coordinator.md`：其中 `ANTHROPIC_BASE_URL=http://127.0.0.1:4000` 是 **harness（Claude Code）moda session 偵測**用途，不是 ommd 的設定介面；改名會使 hooks 全部失效。保留不動。
- `handoff/`（本目錄）歷史任務紀錄未改。
- `.claude/`、`.claude/rules/`、`.claude/settings.json` 未動（OQ-4）。
- wire 協議欄位（`anthropic-version`／`anthropic-beta`／`x-api-key`／`defer_loading`／`tool_reference`）（OQ-5）。
- `MODA_API_KEY`／`MODA_ENDPOINT`（OQ-6）。
- `Cargo.toml` 無任何依賴變更；未新增 crate。
- `./ommd.json` 專案層語意不變（OQ-3）。

## src/ 殘留舊名清單（供 AC-184-05 稽核）

`rg -n 'ANTHROPIC_' src/`（於 `oh-my-moda/` 下）命中皆屬下列類別，無其他殘留：

1. `oh-my-moda-config/src/env.rs`：`LEGACY_NAMES` 對照表、警告文案（功能本體）。
2. `oh-my-moda-config/src/settings.rs`：doc 註解、測試內清除環境變數清單（測試隔離）。
3. `oh-my-moda-model/src/anthropic.rs`：`legacy_env()` 後備實作與 doc 註解。
4. 測試測資：`tests/sa184_ommd_naming.rs`（舊名後備測試）、`tests/common/mod.rs`（清除清單）、`agent/src/loop_.rs`（`OMD_MAX_ITERATIONS` 後備單元測試）。
5. doc 註解中「（legacy `OMD_*`／`ANTHROPIC_*` honored with a warning）」類描述性提及（history.rs、bash.rs、memory.rs、remote_control.rs、session.rs、model_policy.rs、permission_rules.rs、anthropic.rs）。

`--help` 與 `no API key configured` 訊息經 sa184 整合測試斷言不含 `ANTHROPIC_`（待平台跑測驗證）。

驗證指令（平台重跑）：

```
cd oh-my-moda
rg -n 'ANTHROPIC_' .          # 命中應全在上述類別
rg -n 'ANTHROPIC_' ../docs ./docs ../../README.md   # 僅 README「相容策略／棄用說明」段落
```

（REPO ROOT 的 `docs/` 已歸零命中；`README.md` 僅棄用說明段落命中。）

## 驗收條件（AC-184-01～08，逐字自 REQ-184）與狀態

- AC-184-01：僅設 `OMMD_BASE_URL`（新名）啟動 → 請求打到該端點（假端點攔截驗證）；僅設 `ANTHROPIC_BASE_URL`（舊名）→ 仍生效（後備）且 stderr 出現一次性棄用警告；新舊同設時以新名為準。
  → 實作＋`sa184_ommd_naming.rs::{new_name_base_url_honored_and_wire_unchanged, legacy_base_url_falls_back_with_single_warning, new_name_wins_over_legacy}`；待平台執行測試。
- AC-184-02：僅設 `OMMD_AUTH_TOKEN` → 請求帶 `x-api-key`（或 Bearer，依路徑）為該值；`model.api_key` settings 值優先於環境變數。
  → `ommd_auth_token_env_used_for_auth_header`、`ommd_settings_file_preferred_over_claude_settings`（settings api_key 勝環境變數）；待平台執行。
- AC-184-03：`OMMD_DEFAULT_OPUS_MODEL`／`OMMD_DEFAULT_SONNET_MODEL`／`OMMD_DEFAULT_HAIKU_MODEL` 分別覆寫對應別名解析；舊名（`ANTHROPIC_DEFAULT_*_MODEL`／`OMD_*`）後備生效＋一次性警告。
  → `default_sonnet_model_alias_override_and_legacy_fallback`（SONNET 樣本；OPUS/HAIKU 同一 code path：`model_policy::resolve_alias_str` → `lookup_env`）；待平台執行。
- AC-184-04：user 層 `~/.ommd/settings.json` 可被讀取且優先於 `~/.claude/settings.json`；後者降為後備＋一次性棄用警告；`OMMD_SETTINGS_FILE` 顯式路徑優先於所有 user 層設定檔，舊 `OMD_SETTINGS_FILE` 後備＋警告；project 層 `./ommd.json` 維持讀取。
  → `ommd_settings_file_preferred_over_claude_settings`、`claude_settings_fallback_reads_and_warns_once`、`ommd_settings_file_env_wins_over_user_files`、`legacy_omd_settings_file_falls_back_with_warning`；`./ommd.json` 路徑未動。待平台執行。
- AC-184-05：`ommd --help` 與 `no API key configured` 錯誤訊息不含 `ANTHROPIC_`；`rg -n 'ANTHROPIC_' src/` 無殘留（測試 fixture 中作為「舊名後備」測資之處除外，須註明）。
  → `help_output_has_no_anthropic`、`missing_api_key_message_has_no_anthropic`；src/ 殘留全為上列 5 類（含測試 fixture 註明）。待平台執行測試。
- AC-184-06：Wire 協議不變：送出的請求仍帶 `anthropic-version: 2023-06-01` 與既有認證 header（假端點斷言）。
  → 程式碼未改 wire 欄位；`new_name_base_url_honored_and_wire_unchanged` 斷言之。待平台執行。
- AC-184-07：文件驗收：`rg -n 'ANTHROPIC_' docs/ README.md` 僅命中棄用說明段落。
  → 已本地驗證：`docs/`（repo root）與 `oh-my-moda/docs/` 零命中；`README.md` 僅「相容策略／棄用說明」段落命中（棄用說明為唯一允許處）。
- AC-184-08：僅設既有舊名 `OMD_*`（如 `OMD_MAX_ITERATIONS`）→ 後備生效＋stderr 一次性棄用警告（每程序僅一次，不含金鑰值）；`OMD_SETTINGS_FILE` 顯式路徑同後備行為。
  → `OMD_SETTINGS_FILE` 由 `legacy_omd_settings_file_falls_back_with_warning` 覆蓋；`OMD_MAX_ITERATIONS` 由 `loop_.rs::test_max_iterations_legacy_fallback_and_new_name_wins`（單元測試）覆蓋；其餘 `OMD_*` 皆經同一 `lookup_env` 路徑。待平台執行。

## 優先序總表（實作行為）

```
model.endpoint  → settings model.endpoint  >  OMMD_BASE_URL  >  ANTHROPIC_BASE_URL(後備,警告一次)  >  ~/.claude/settings.json env（後備,警告一次）  >  DEFAULT_MODEL_ENDPOINT
認證金鑰        → settings model.api_key  >  OMMD_AUTH_TOKEN / OMMD_API_KEY  >  ANTHROPIC_* (後備,警告一次)  >  MODA_API_KEY（相容）
設定檔（首個可讀生效）→ $OMMD_SETTINGS_FILE (OMMD_SETTINGS_FILE; 舊名 OMD_SETTINGS_FILE 後備) 
                  > ./ommd.json|yaml|yml > ./.claude/settings.json|yaml|yml 
                  > ~/.ommd/settings.json|yaml|yml > ~/.claude/settings.json|yaml|yml（後備＋警告一次）
managed        → $OMMD_MANAGED_SETTINGS_FILE（舊名 OMD_MANAGED_SETTINGS_FILE 後備），否則 /etc/oh-my-moda/managed-settings.json
別名解析        → settings model.name / OMMD_MODEL > OMMD_DEFAULT_{OPUS,SONNET,HAIKU}_MODEL（舊名後備）> 字面值
```

## 風險與待辦交棒

1. **平台需跑 `cargo test --workspace`**：sa184_ommd_naming.rs 為新測試；若 HOME/cwd 假設不符平台環境，先回報再改。
2. sa184 測試中 `claude_settings_fallback_reads_and_warns_once` 依賴「cwd ≠ HOME」才能讓 user 層 `~/.claude/settings.json` 被判定為 user 層（否則會被當專案層 `./.claude/settings.json`）；此行為是設計使然。
3. 歷史文件機械改名（62 檔）不可逆轉地改寫了舊文中的 `OMD_*`／`ANTHROPIC_*` 字樣——若 PM/lead 要求保留歷史原文，需另開任務處理。
4. `~/.ommd/settings.json` 為新 user 層；`~/.claude/settings.json` 內容讀取行為不變、不改名、不刪除，僅加一次性警告。
5. `/permissions`（`permission_rules.rs`）預設可寫路徑由 `~/.claude/settings.json` 改為 `~/.ommd/settings.json`——行為變更，已含於本次 REQ 範圍（OQ-3）。
6. `docs/` 機械改名未觸及 `scripts/hooks/` 與 `tasks/coordinator.md`（理由見「刻意未改」）。
