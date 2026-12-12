# SA-184 合併交付（第 3 版，verify-fail #2 後重交）— ommd 設定介面改名 `OMMD_*`（REQ-184）

## 基本資訊

| 項目 | 值 |
|------|-----|
| Task ID | SA-184 |
| 分支 | `SA-184-swe-1079`（已含當前 develop `0e581e4`） |
| Worktree | `/home/ubuntu/Workspace/oh-my-moda-wt/SA-184-swe-1079`（git 根；workspace 在 `oh-my-moda/` 子目錄） |
| 測試 | **12 → 11**：sa184_ommd_naming 實測 11 個測試（verify-fail #2 已更正前版 12 個之誤） |
| 未做 | 未跑 `cargo test`（依指示由平台批次執行）；未 push；未合併 develop/main（合併由平台執行） |

`git log --oneline develop..HEAD` 真實輸出：

```
42a57b2 SA-184: fix OMMD_MODEL env path to expand bare-string aliases
cf113ab SA-184: merge develop 0e581e4 (BOOT-4 no-op report, docs only)
9bae1b6 SA-184: merge develop c4e273c (D-018 + batch report) into SA-184-swe-1079
6aa266a Merge develop into SA-184-swe-1079 (resolve D-018/SA-174 conflicts)
6c0b076 SA-184: ommd 設定介面改名 OMMD_*（REQ-184）
```

## 本次修正（verify-fail #2）

### 根因（platform 已定位，dev 覆核確認屬實）

`model_name()` 的 env 路徑（`OMMD_MODEL`）未經 `resolve_alias_str`：
`env_or_claude("OMMD_MODEL")` 取得字面值 `sonnet` 後直接進 `model_policy.resolve_default(...)`；
policy 在非 enforce 下回 `Unchanged`，於是 request body 送出 `"model":"sonnet"`。
`resolve_alias_str`（`model_policy.rs:59`）本身正確，但只被 settings 檔別名路徑與 policy 內部使用。
失敗測試：`sa184_ommd_naming::default_sonnet_model_alias_override_and_legacy_fallback`（AC-184-03）。

### 修法（commit `42a57b2`，僅 `settings.rs`，+15/−3）

- 新增 `default_env_model_base()`：`OMMD_MODEL`（含 `~/.claude/settings.json` env 後備）解析後，
  以 `model_policy::resolve_alias_str` 展開裸字串別名。展開順序與 `model_policy::entry_matches`
  的「別名先展開、policy 再作用於展開後的值」一致；與 settings 檔路徑 `resolve_model_alias`
  同語意（lookup_env，含舊名後備與一次性警告）。
- 三個 Default 路徑呼叫點同步改用，行為一致：
  1. `load_with_report` 的 FR-175-07 reroute 警告（原行 ~748）
  2. `model_name()`（原行 ~859）
  3. `startup_model_error()`（原行 ~902）
- 未改動：測試斷言、`resolve_default`／`entry_matches` 語意、`--model` CLI 旗標行為（明確指定一律字面值，不展開）。
- 未設對應 `OMMD_DEFAULT_*_MODEL` 時保留字面值（與 `resolve_model_alias` 行為一致）。
- `git diff` 確認無新增任何 `ANTHROPIC_` 參照（lead 裁決：本次交付不得新增）。

推演驗證（未跑 cargo test，依指示）：`OMMD_MODEL=sonnet` + `OMMD_DEFAULT_SONNET_MODEL=test-sonnet-alias-id`
→ base=`test-sonnet-alias-id` → `resolve_default` Unchanged → body 送出 `test-sonnet-alias-id`。
舊名後備路徑：`ANTHROPIC_DEFAULT_SONNET_MODEL` → `lookup_env` 後備命中＋一次性警告 → `legacy-sonnet-alias-id`。
**需平台實跑 `sa184_ommd_naming` 全數確認。**

### check 輸出（真實）

```
$ cargo check --workspace
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.61s
EXIT=0
$ cargo check --workspace --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.71s
EXIT=0
```

warning 皆為既有（`oh-my-moda-ui` manifest、既有 unused import），非本次引入。

## 前版合併（recap，細節見 git log）

- `6aa266a`：解 2e44922 衝突（`loop_.rs` 雙測試依序保留；`load_isolated` 清單取聯集：
  新舊 `OMMD_*`/`OMD_*`＋`ANTHROPIC_MODEL`/`ANTHROPIC_DEFAULT_*_MODEL`；移除合併多餘 `}`）。
- `9bae1b6`：合入當時 develop `c4e273c`（D-018＋批次報告；ort 自動合併、零衝突），避免平台重演衝突。
- `cf113ab`：合入 `0e581e4`（BOOT-4 no-op 三驗，純 docs）。
- 聯集清單中 `OMMD_MODEL`＋`OMMD_DEFAULT_*_MODEL` 四個新名為 SA-184 自行擴充（超出 verify-fail #1 最小集，
  理由：避免外部環境變數使測試不具決定性），前版已揭露，平台複核無異議（verify-fail #2 明文記載「聯集清單…無異議」）。

## 驗收狀態（AC-184-01～08）

| AC | 狀態 |
|----|------|
| 01（base url 新名／舊名後備／新名優先） | 測試通過（batch 2238：通過） |
| 02（auth header／settings api_key 優先） | 通過（batch 2238） |
| 03（DEFAULT_*_MODEL 覆寫＋舊名後備） | **本次修復**，待平台重跑確認 |
| 04（~/.ommd 優先／~/.claude 後備／OMMD_SETTINGS_FILE 最高優先） | 通過（batch 2238） |
| 05（--help／錯誤訊息無 ANTHROPIC_；src 殘留 audit） | 通過（batch 2238）；新增 fixture 命中 d018_input_echo.rs 見下 |
| 06（wire 協議不變） | 通過（batch 2238） |
| 07（docs/README 無 ANTHROPIC_） | **Lead 裁決（2026-12-05）**：`docs/qa/SA-174.md`、`docs/test-reports/SA-174.md`、`docs/test-reports/D-018.md` 三檔為 develop 帶入之歷史文件，**豁免、不得修改**；本交付無新增 ANTHROPIC_ 參照。`README.md` 僅「相容策略／棄用說明」段命中，維持。 |
| 08（舊名後備＋一次性警告；OMD_*） | legacy 半段前次未及驗證（AC-03 前半段失敗中斷）；本次修後待平台重跑 |

## 平台重跑指令（verify-fail #2 驗收方式）

```
cd oh-my-moda
env -u ANTHROPIC_MODEL -u ANTHROPIC_DEFAULT_SONNET_MODEL -u ANTHROPIC_DEFAULT_OPUS_MODEL -u ANTHROPIC_DEFAULT_HAIKU_MODEL \
  cargo test --workspace
cargo test --workspace --test sa184_ommd_naming   # 需全綠（11 個）
```

## 遺留事項（未處理，交平台／lead）

1. `crates/oh-my-moda-cli/tests/d018_input_echo.rs`（develop 帶入，非本次新增）：第 139 行 `ANTHROPIC_AUTH_TOKEN`、第 291 行 `ANTHROPIC_BASE_URL`、第 23/138 行 `OMD_SESSIONS_DIR`——以舊名跑 mock，依賴後備路徑；無 stderr 內容斷言，不影響斷言。是否改用新名交 lead 裁決（本次未改）。
2. `load_isolated_with_managed()`（SA-174/D-018 帶入）仍只存／清 `OMD_SETTINGS_FILE`／`OMD_MANAGED_SETTINGS_FILE`，未納入 `OMMD_*` 新名；外層若設 `OMMD_SETTINGS_FILE` 則隔離失效。建議後續改為雙名清除（與 `load_isolated` 一致）。
3. `cargo test` 未執行（依指示）；sa184 修復正確性以平台重跑為準。
4. 歷史文件機械改名（62 檔）不可逆；若需保留原文另開任務。
5. 本分支不 push、不合併；合併由平台批次執行。
