# SA-184 合併交付（第 2 版，verify-fail 後重交）— ommd 設定介面改名 `OMMD_*`（REQ-184）

## 基本資訊

| 項目 | 值 |
|------|-----|
| Task ID | SA-184 |
| 分支 | `SA-184-swe-1079` |
| Worktree | `/home/ubuntu/Workspace/oh-my-moda-wt/SA-184-swe-1079`（git 根；workspace 在 `oh-my-moda/` 子目錄） |
| 本次新增 commit | `6aa266a`（merge develop 2e44922 → 解衝突）、`9bae1b6`（merge develop c4e273c，含 D-018） |
| 原始 commit | `6c0b076` — `SA-184: ommd 設定介面改名 OMMD_*（REQ-184）`（103 files, +1200/−453） |
| 未做 | 未跑 `cargo test`（依指示由平台批次執行）；未 push；未合併 develop/main（合併由平台執行） |

分支現況（`git log --oneline develop..HEAD` 真實輸出）：

```
9bae1b6 SA-184: merge develop c4e273c (D-018 + batch report) into SA-184-swe-1079
6aa266a Merge develop into SA-184-swe-1079 (resolve D-018/SA-174 conflicts)
6c0b076 SA-184: ommd 設定介面改名 OMMD_*（REQ-184）
```

本分支已完整含當前 `develop`（c4e273c，含 D-018＋BATCH-20261205-2223 報告），平台再合併應無衝突。

## 本次（verify-fail 後）修正

### 1. 衝突解決（develop 2e44922 → 本分支，commit 6aa266a）

**`crates/oh-my-moda-agent/src/loop_.rs`** — 兩邊同錨點新增測試（新增 vs 新增，非語義相反）：develop 的 REQ-174 fallbackModel 測試模組（`MockOutcome`／`FallbackWorld`／`ScriptedModel`／`fallback_settings`）與 SA-184 的 `test_max_iterations_legacy_fallback_and_new_name_wins`（`OMD_MAX_ITERATIONS` 後備＋新名優先）依序保留，無刪除任一方。

**`crates/oh-my-moda-config/src/settings.rs`（`load_isolated`）** — 清除清單取聯集：
- SA-184 側：`OMMD_SETTINGS_FILE`／`OMMD_MANAGED_SETTINGS_FILE`（新名）、`OMD_SETTINGS_FILE`／`OMD_MANAGED_SETTINGS_FILE`（舊名後備）、`OMMD_MODEL`、`OMMD_DEFAULT_{OPUS,SONNET,HAIKU}_MODEL`
- develop（SA-174 `921aef9`）側：`ANTHROPIC_MODEL`、`ANTHROPIC_DEFAULT_{OPUS,SONNET,HAIKU}_MODEL`
- `saved`／restore 迴圈同步涵蓋全部鍵；doc comment 同步更新。

> 揭露：verify-fail 建議的最小集合僅含新舊 SETTINGS/MANAGED＋ANTHROPIC_* 四個；我額外納入 `OMMD_MODEL` 與 `OMMD_DEFAULT_*_MODEL` 四個新名，理由是改名前的 `load_isolated`（原 3 鍵版本）也未清這些新名，但 SA-184 改名後 `model_name()`／alias 解析會讀它們，外部環境變數同樣會讓測試不具決定性。如認定超範圍，請退回該 4 個新名（restore 邏輯同步退回），不影響 SA-174 行為。

修正過程自身的瑕疵：聯集合併初版多出一個 `}`（`unsafe` 區塊被重複關閉），`cargo check` 報 `error: unexpected closing delimiter: '}'`（exit 101）→ 已移除多出的 `}`（`git add` 前已修正）。

### 2. 第二次合併（c4e273c，commit 9bae1b6）

第一次合併後，`develop` 再前進到 c4e273c（平台／其他 session 推入 D-018 合入 `18414e3`＋批次報告）。D-018 觸及 `loop_.rs`、`main.rs`、`render.rs`、`tests/d018_input_echo.rs`、`tests/sa154_interactive_rendering.rs`，與本分支同檔重疊，直接交給平台合併會重演衝突（verify-fail 明文允許「`2e44922` 或之後」）。故於此合入當前 develop：`ort` 策略自動合併、零衝突。合併後重跑 check（見下）。

### 3. 驗證（真實輸出）

`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-184-swe-1079/oh-my-moda && cargo check --workspace`：

```
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.19s
EXIT=0
```

`cargo check --workspace --all-targets`：

```
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.64s
EXIT=0
```

全部 warning 皆為既有項目（`oh-my-moda-ui` unused dependency、各 crate 既有 unused import），非本次引入。`git status` 乾淨（無未提交變更）。

## 對平台重跑的提醒（本次新增）

1. **AC-184-07「`docs/` 零命中」目前被 develop 帶入的批次報告文件破壞**（非 SA-184 寫入；未擅自改寫，因其為歷史紀錄 verbatim）：
   - `oh-my-moda/docs/qa/SA-174.md:18`（「`load_isolated` 清 ANTHROPIC_* 四變數」）
   - `oh-my-moda/docs/test-reports/SA-174.md:12`（記錄重跑指令含 `env -u ANTHROPIC_MODEL …`）
   - `oh-my-moda/docs/test-reports/D-018.md:11`（同上）
   三檔皆為 develop 的 QA／測試報告原文。請平台／lead 裁決：豁免此三檔，或授權機械改名。
2. **`rg -n 'ANTHROPIC_'` 新命中** `crates/oh-my-moda-cli/tests/d018_input_echo.rs`（D-018 帶入）：第 139 行 `ANTHROPIC_AUTH_TOKEN`、第 291 行 `ANTHROPIC_BASE_URL`、第 23 行註解與第 138 行 `OMD_SESSIONS_DIR`。此測試以舊名跑 mock，依賴 SA-184 後備路徑仍可運作；無 stderr 內容斷言，一次性警告不會造成失敗。若平台要求 src/tests 清零，需 D-018 作者將測試改用新名（超出本次範圍，交 lead 裁決）。
3. **develop 新增的 `load_isolated_with_managed()`**（SA-174/D-018 帶入）仍只存／清 `OMD_SETTINGS_FILE`／`OMD_MANAGED_SETTINGS_FILE` 舊名，未納入 `OMMD_*` 新名，也不清 `OMMD_MANAGED_SETTINGS_FILE`。外層環境若設 `OMMD_SETTINGS_FILE`，該 helper 的隔離會失效（測試可能讀到外部檔案）。舊名後備使其目前可用，未改動；建議後續將其改為雙名清除（與 `load_isolated` 一致）。超出本次範圍，交 lead 裁決。
4. 其餘 `ANTHROPIC_` 命中同前版合併單列舉之 5 類（`env.rs` 對照表與警告文案、`settings.rs` 測試清單／doc 註解、`anthropic.rs` `legacy_env()`、測試 fixture、doc 註解提及）。
5. README「相容策略／棄用說明」為 `README.md` 唯一命中區段（第 87–141 行），不變。

## 驗收條件（AC-184-01～08，逐字自 REQ-184）與狀態

- AC-184-01：僅設 `OMMD_BASE_URL` → 請求打該端點；僅設 `ANTHROPIC_BASE_URL` → 後備＋一次性警告；新舊同設新名優先。→ `sa184_ommd_naming.rs::{new_name_base_url_honored_and_wire_unchanged, legacy_base_url_falls_back_with_single_warning, new_name_wins_over_legacy}`；待平台執行。
- AC-184-02：`OMMD_AUTH_TOKEN`／`OMMD_API_KEY` 認證；`model.api_key` 優先於環境變數。→ `ommd_auth_token_env_used_for_auth_header`、`ommd_settings_file_preferred_over_claude_settings`；待平台執行。
- AC-184-03：`OMMD_DEFAULT_{OPUS,SONNET,HAIKU}_MODEL` 覆寫別名解析；舊名後備＋一次性警告。→ `default_sonnet_model_alias_override_and_legacy_fallback`（OPUS/HAIKU 同一 `model_policy::resolve_alias_str` 路徑）；待平台執行。
- AC-184-04：`~/.ommd/settings.json` 可讀且優先於 `~/.claude/settings.json`；後者後備＋一次性警告；`OMMD_SETTINGS_FILE` 最高優先、`OMD_SETTINGS_FILE` 後備＋警告；`./ommd.json` 不變。→ `ommd_settings_file_preferred_over_claude_settings`、`claude_settings_fallback_reads_and_warns_once`、`ommd_settings_file_env_wins_over_user_files`、`legacy_omd_settings_file_falls_back_with_warning`；待平台執行。
- AC-184-05：`--help`／`no API key configured` 不含 `ANTHROPIC_`；`rg -n 'ANTHROPIC_' src/` 無非例外殘留。→ `help_output_has_no_anthropic`、`missing_api_key_message_has_no_anthropic`；src/ 命中見上「對平台重跑的提醒」第 2、4 項。待平台執行。
- AC-184-06：wire 協議不變（`anthropic-version: 2023-06-01`、既有認證 header）。→ 程式碼未動 wire 欄位；`new_name_base_url_honored_and_wire_unchanged` 斷言之。待平台執行。
- AC-184-07：`rg -n 'ANTHROPIC_' docs/ README.md` 僅命中棄用說明段落。→ **現況不滿足（見上第 1 項）**：`README.md` 僅棄用段命中；`docs/` 新增 3 個 develop 帶入的歷史報告命中（qa/SA-174.md、test-reports/SA-174.md、test-reports/D-018.md），待 lead/平台裁決豁免或改名。
- AC-184-08：既有舊名（如 `OMD_MAX_ITERATIONS`）後備＋stderr 一次性警告（每程序一次、不含金鑰值）；`OMD_SETTINGS_FILE` 同後備。→ `legacy_omd_settings_file_falls_back_with_warning`、`loop_.rs::test_max_iterations_legacy_fallback_and_new_name_wins`（同 commit 內、與 REQ-174 測試並存）；其餘 `OMD_*` 走同一 `lookup_env` 路徑。待平台執行。

平台重跑指令（同 verify-fail 驗收方式）：

```
cd oh-my-moda
env -u ANTHROPIC_MODEL -u ANTHROPIC_DEFAULT_SONNET_MODEL -u ANTHROPIC_DEFAULT_OPUS_MODEL -u ANTHROPIC_DEFAULT_HAIKU_MODEL \
  cargo test --workspace
cargo test --workspace --test sa184_ommd_naming   # 12 個整合測試全綠
rg -n 'ANTHROPIC_' crates/ ../docs ./docs ../../README.md
```

## 變更內容與原因（沿用前版，未變更部分）

### 1. 新名 `OMMD_*` 解析與舊名後備（核心）

- `oh-my-moda-config/src/env.rs`（新增）：`LEGACY_NAMES` 對照表（22 組）、`lookup_env(new)`（新名優先、舊名後備）、`warn_legacy_env_once()`／`warn_claude_settings_once()`（`AtomicBool` 程序級一次性警告；訊息不含設定值）。
- `settings.rs`：`env_or_claude` 改查 `lookup_env`；候選路徑加入 `~/.ommd/settings.json|yaml|yml`（user 層，優先於 `~/.claude/...`）；`~/.claude/settings.json` 實際讀取時印一次性棄用警告（`is_user_claude_settings` 區分專案層／user 層）；managed 層改吃 `OMMD_MANAGED_SETTINGS_FILE`（舊名後備）；`model.endpoint`／`model.api_key`／`model_name()` 全線走新名解析。
- `anthropic.rs`（model crate 就地實作 `legacy_env`＋自有 once latch）：`get_api_key` 順序 = settings `model.api_key` → `OMMD_AUTH_TOKEN` → `OMMD_API_KEY` → 舊名 `ANTHROPIC_AUTH_TOKEN`/`ANTHROPIC_API_KEY` → `MODA_API_KEY`；錯誤訊息只指引 `model.api_key`／`OMMD_AUTH_TOKEN`／`OMMD_API_KEY`。**wire 協議未動**。
- `model_policy.rs`：`OMMD_DEFAULT_*_MODEL` 經 `lookup_env` 解析，舊名後備。
- `permission_rules.rs`：`writable_settings_path()` 改吃 `OMMD_SETTINGS_FILE`（舊名後備）；預設可寫設定檔改為 `~/.ommd/settings.json`。
- agent/cli 消費端改名並經 `lookup_env`：`loop_.rs`（`OMMD_MAX_ITERATIONS`／`OMMD_NO_PROGRESS_LIMIT`＋單元測試）、`history.rs`、`agent.rs`（`OMMD_DEBUG`）、`tool/bash.rs`、`tool/memory.rs`、`skills.rs`、`main.rs`、`remote_control.rs`、`session.rs`。

### 2. 測試

- `tests/common/mod.rs`：`with_mock_env()` 清空清單擴充所有舊名。
- 既有整合測試改用新名（行為不變）。
- **新增 `tests/sa184_ommd_naming.rs`**：12 個端對端測試（mock HTTP＋隔離 HOME/獨立空 cwd），涵蓋 AC-184-01/02/03/04/05/06。cwd 與 HOME 分離以避免 `./.claude/settings.json`（專案層）與 `~/.claude/settings.json`（user 層）同檔。
- **`cargo test` 未執行**（依指示）。平台若遇 sa184 環境相關失敗，先回報再改。

### 3. 文件

- `README.md`：新增「相容策略／棄用說明」章節（對照表 22 列、後備＋一次性警告語意、設定檔優先序、未變更項目）。為 `README.md` 唯一允許保留舊名處。
- `docs/`＋`oh-my-moda/docs/` 全域機械改名（62 檔）。**副作用**：歷史文件用字已非當時原文；若 lead 要求保留歷史原文，需另議（例如另加 REQ-184 註記）。

### 4. 刻意未改

- `scripts/hooks/*.sh`、`tasks/coordinator.md`：`ANTHROPIC_BASE_URL=http://127.0.0.1:4000` 為 harness（Claude Code）moda session 偵測用途，改名會使 hooks 失效。
- `handoff/` 歷史紀錄未改；本次重寫 `SA-184-merge-platform.md` 為例外（任務要求）。
- `.claude/`、`.claude/rules/`、`.claude/settings.json`；wire 協議欄位（OQ-5）；`MODA_API_KEY`／`MODA_ENDPOINT`（OQ-6）；`Cargo.toml` 無依賴變更；`./ommd.json` 專案層語意（OQ-3）。

## 優先序總表（實作行為）

```
model.endpoint  → settings model.endpoint  >  OMMD_BASE_URL  >  ANTHROPIC_BASE_URL(後備,警告一次)  >  ~/.claude/settings.json env（後備,警告一次）  >  DEFAULT_MODEL_ENDPOINT
認證金鑰        → settings model.api_key  >  OMMD_AUTH_TOKEN / OMMD_API_KEY  >  ANTHROPIC_* (後備,警告一次)  >  MODA_API_KEY（相容）
設定檔（首個可讀生效）→ $OMMD_SETTINGS_FILE > ./ommd.json|yaml|yml > ./.claude/settings.json|yaml|yml
                  > ~/.ommd/settings.json|yaml|yml > ~/.claude/settings.json|yaml|yml（後備＋警告一次）
managed        → $OMMD_MANAGED_SETTINGS_FILE（舊名 OMD_MANAGED_SETTINGS_FILE 後備），否則 /etc/oh-my-moda/managed-settings.json
別名解析        → settings model.name / OMMD_MODEL > OMMD_DEFAULT_{OPUS,SONNET,HAIKU}_MODEL（舊名後備）> 字面值
```

## 風險與待裁決事項

1. 平台重跑 `cargo test --workspace`（`env -u ANTHROPIC_*`）；sa184 12 個測試若有環境相關失敗，先回報再改斷言。
2. AC-184-07 例外三檔（develop 歷史報告）＋新 `d018_input_echo.rs` 舊名 fixture——需 lead／平台裁決（豁免或改名）。
3. `load_isolated_with_managed()` 未納入新名清除——建議後續跟進（一行級修改）。
4. 歷史文件機械改名（62 檔）不可逆；若需保留原文另開任務。
5. `~/.ommd/settings.json` 為新 user 層；`~/.claude/settings.json` 讀取行為不變、不改名、不刪除，僅加一次性警告。
6. `/permissions` 預設可寫路徑由 `~/.claude/settings.json` 改為 `~/.ommd/settings.json`（OQ-3 範圍內）。
7. 本分支不合併、不 push；合併由平台批次執行。
