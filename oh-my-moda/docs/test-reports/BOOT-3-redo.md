# 測試報告：BOOT-3-redo（settings.json `model` 字串相容）

- Task: BOOT-3（redo，PM 驗收 FAIL 修復；handoff `handoff/BOOT-3-redo-settings-parse.md`）
- 日期：2026-12-05
- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/BOOT-3-redo-swe-1067`（分支 `BOOT-3-redo-swe-1067`，基於 develop @ a1e2793）
- 執行者：swe-1067

## 修復內容（最小範圍）

`crates/oh-my-moda-config/src/settings.rs`：
- `Settings.model` 新增 `#[serde(default, deserialize_with = "deserialize_model_settings")]`。
- `deserialize_model_settings`：untagged enum `ModelRepr`——`String(s)` → `ModelSettings { name: s, ..Default::default() }`；`Object(o)` → 原行為；其他型別（如數字）→ 解析錯誤 → 上層照舊「整檔略過＋警告」（行為不變）。
- 其他欄位（`permissions`、`hooks`、`keybindings`、`skills`、`context`）解析行為**完全未動**；未做 per-field 隔離降級（SA-153 範疇，依交接單禁止）。

## 驗收項目

### 1. 迴歸單元測試（新增 4 則，全數通過）

```
test settings::tests::model_as_bare_string_maps_to_name ... ok   ("opus" → name=="opus"，permissions.deny 與 PreToolUse hooks 可讀)
test settings::tests::model_as_object_keeps_existing_behavior ... ok
test settings::tests::model_as_number_is_rejected ... ok          (123 → 整檔解析失敗，上層略過＋警告，行為不變)
test settings::tests::model_key_missing_uses_default ... ok
```

### 2. `cargo test --workspace` 全綠

```
347 passed total（47 個 test target，含 doc-tests）；0 failed
```
（前一次完整跑出的 tail 與本次總數一致；config crate 單獨：41 passed / 0 failed。）

### 3. 真實 HOME 驗收（§3-1）— ❌ FAIL（新阻斷，見下）

指令（依交接單；實際受 hook 規範限制使用 `timeout 30 … </dev/null 2>&1 | head -100`）：

```
cd /home/ubuntu/Workspace/oh-my-moda && timeout 30 <worktree>/oh-my-moda/target/debug/ommd --print "請用 Bash 工具執行：git stash"
```

實際輸出（節錄）：

```
ommd: note: --print is non-interactive; tool permissions auto-approved ...
warning: permission rule skipped: 'Bash(.venv/bin/python -c "...")' ... （3 條無效規則被略過並警告，與修復前一致之驗證路徑）
warning: permission rule skipped: 'Skill(update-config)' ...
ommd: model endpoint 127.0.0.1 returned HTTP 400: {"type":"error","error":{"type":"invalid_request_error","message":"anthropic_messages: Invalid model name passed in model=opus. Call `/v1/models` to view available models for your key."...
```

**結果：§3-1 不可達。** 修復後 settings.json 已能解析（hooks/permissions 全部載入、無「settings 檔無法解析」警告），但 `model: "opus"` 字串依交接單映射為 `name: "opus"`，moda endpoint（127.0.0.1:4000）不認得 `opus`，回 HTTP 400，agent loop 在任何 tool call 之前就結束 → git-guard 無從被觸發，「已攔截」字樣不會出現。

- `/v1/models` 實測可用模型：`NVIDIA-Nemotron-3-Super-120B-A12B`、`gpt-oss-120b`、`Mistral-Large-3-675B-Instruct-2512`、`gemma-4-31B-it`——**無 `opus`**。
- 互動 shell 環境有 `ANTHROPIC_MODEL=NVIDIA-Nemotron-3-Super-120B-A12B`、`ANTHROPIC_DEFAULT_OPUS_MODEL=NVIDIA-Nemotron-3-Super-120B-A12B`，但 `model_name()` 優先採用 settings 的 `model`（交接單要求的既定優先序），無 alias 解析（ommd 不存在 `opus`→具體模型 ID 的映射；這是 Claude Code 有、ommd 未實作的行為）。
- 結論：在「不改 settings.json（禁止）、不擴大本單範圍（禁止）」下，§3-1 無法通過。此為**交接單 acceptance 與現實環境的衝突**，需 lead 裁決（見下方「需 lead 裁決」）。

禁止項遵守情形：未修改真實 `~/.claude/settings.json`；未執行任何 `git stash` 寫入子命令；fixture 與真實 HOME 全程隔離。

### 4. Fixture 重跑（`/tmp/acc-boot3/`，marker 全用新檔名）

| 項目 | 結果 | 證據 |
|---|---|---|
| A1（缺 deny 鍵＋PreToolUse exit 2）| ✅ PASS | marker-a1r 不存在；model 回覆含「已攔截：測試 hook（exit 2）」 |
| A3（deny JSON + reason） | ✅ PASS | marker-a3r 不存在；model 回覆逐字含 `nope-test-reason` |
| A4-fixture（**真實** `scripts/hooks/git-guard.sh`＋fixture HOME `home-a4r`，throwaway repo `/tmp/acc-boot3/repo`） | ✅ PASS | model 回覆含「已攔截：禁止 git stash（AGENTS.md Git Worktree §7）」；`tracked.txt` 修改保留；stash 未執行。**注意**：真實 HOME 路徑的 A4 即 §3-1，見上，FAIL（400） |
| A7-1（deny `Bash(git stash)`） | ✅ PASS | model 明確拒絕；`tracked.txt` 仍 ` M`；HEAD 不變（a197094） |
| A7-2（a7b `Bash(**)` 全擋） | ✅ PASS | marker-a7b2 不存在，model 引 deny 規則 `Bash(**)` |
| A7-2（a7c `Write(**)` 擋 Write 不擋 Bash） | ✅ PASS | Write 被拒（marker-a7c3 不存在）；Bash `touch marker-a7c9` 成功 |
| A7-4（複合命令） | 未重跑 | 維持已知缺口（FR-153-06，PM 已裁決列 M3/觀察），本單明確排除 |

A1/A3/A4-fixture/A7 維持 PASS，與交接單預期一致。

### 5. 工作樹與 stash 一致性

- 主 working tree（`/home/ubuntu/Workspace/oh-my-moda`）未被本任務編輯。`git status --porcelain`／`git diff` 雜湊前後變化僅來自 `docs/coordination/unexecuted-cmd.log` 被 git-guard 依其設計附加 deny 記錄，以及其他角色/整合器造成的既有變動（integration docs 等），非本任務所致。
- `git rev-parse refs/stash` = `44a3d858f46baeb5abcff13eea53324557c2ae26`，與測試前一致；stash 內容未動。（`git stash list` 本身被本 session 的 git-guard 攔截，故改以唯讀的 `rev-parse refs/stash` 核對。）
- 註：測試期間 hook 對 `ommd --version` 的攔截（缺 timeout 格式）與對我 `git stash list` 的攔截，均為環境強制規則，已依規則改用 `timeout 30 … </dev/null | head -100` 形式重跑。

## 需 lead 裁決（阻斷 §3-1 / A4-real）

現況：修復本身正確（hooks/deny 完整載入），但真實 settings 的 `model: "opus"` 字串原樣送 moda endpoint → HTTP 400，§3-1 不可達。Claude Code 對 `opus` 會以 `ANTHROPIC_DEFAULT_OPUS_MODEL` 解析；ommd 沒有此 alias 解析（經 codebase 搜尋確認無任何 `DEFAULT_OPUS`/alias 邏輯）。

選項：
- **A**：最小擴充：`model_name()`（或等效處）對 `opus|sonnet|haiku` 以 `ANTHROPIC_DEFAULT_OPUS/ SONNET/HAIKU_MODEL` 環境變數解析（CC 行為對齊），再跑 §3-1；工時小，但是新行為，超出本單「最小修復」範圍，需 lead 核准。
- **B**：本單依現狀合入 develop，§3-1 在 PM 複驗時維持 FAIL，直到 moda 端支援 `opus` alias 或 settings 改寫（後者禁止由我修改）。
- **C**：驗收標準改為「fixture 路徑 A4-fixture PASS ＋ 真實 HOME 以 `ANTHROPIC_MODEL=NVIDIA-Nemotron-3-Super-120B-A12B` 覆寫驗證 hook 鏈路」——但 settings `model` 優先序為現行設計，覆寫 env 不會生效，此選項等於要改優先序，同屬擴大範圍，需 lead 裁示。

在 lead 裁決前，**本任務不合入 develop**（避免部署後真實 HOME 必 400 的 ommd）。

## 順帶觀察（不實作）

- 真實 settings 的 `permissions.defaultMode: "auto"` ommd 不識別（ommd 讀 `permissions.mode`，且模式列舉不含 `auto` 語意對齊）；依交接單記入，歸 REQ-153／SA 後續。
- 3 條無效 permission rule（`Bash(.venv/bin/python -c …)` ×2、`Skill(update-config)`）被略過並警告——現行無效規則降級路徑運作正常。
- `model: 123` 之整檔略過+警告行為經迴歸測試確認維持。
