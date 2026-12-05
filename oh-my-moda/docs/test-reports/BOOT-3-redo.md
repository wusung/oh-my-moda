# 測試報告：BOOT-3-redo（settings.json `model` 字串相容＋別名解析）

- Task: BOOT-3（redo，PM 驗收 FAIL 修復；handoff `handoff/BOOT-3-redo-settings-parse.md`；裁決 `handoff/BOOT-3-redo-decision.md`）
- 日期：2026-12-05
- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/BOOT-3-redo-swe-1067`（分支 `BOOT-3-redo-swe-1067`，基於 develop @ 3e906f4；已 rebase 过 SA-153/SA-161 系列合併）
- 執行者：swe-1067

## 修復內容（依裁決 BOOT-3-redo 選項 A 擴充）

`crates/oh-my-moda-config/src/settings.rs`：

1. **字串／物件雙形態（原交接單）**：`ModelSettings` 改為自訂 `Deserialize`（untagged enum `ModelRepr`：`String(String)` → `{name, endpoint:"", api_key:"", from_bare_string:true}`；`Object{name,endpoint,api_key}` → 原樣；其他型別（如數字）→ 解析錯誤）。實作為型別本身的 `Deserialize` 而非 `Settings` 欄位層 `deserialize_with`，**確保 SA-153 production 路徑（`from_file` → `section!("model", ModelSettings)`）同樣生效**（欄位層屬性在該路徑會被繞過，首輪實作即有此問題，已於本次修正並新增 `from_file` 路徑迴歸測試）。
   - 物件形式 `endpoint`/`api_key` 仍為**必填**（與修復前行為一致；缺欄位 → section 解析失敗 → 該 section 回退預設＋警告，SA-153 語意）。
2. **別名解析（裁決選項 A，限制 1–4）**：`model_name()` 對字串來源且 `name` 恰為 `opus`／`sonnet`／`haiku`（小寫、整串相等）者，依序查 `ANTHROPIC_DEFAULT_OPUS_MODEL`／`ANTHROPIC_DEFAULT_SONNET_MODEL`／`ANTHROPIC_DEFAULT_HAIKU_MODEL`；命中即以 env 值取代；未設或空字串 → 保留原字面值並 stderr 印一行警告（含變數名）。物件形式不套用；其他字串、`Opus`、`opus `、`opusplan` 等一律原樣通過；`ANTHROPIC_MODEL` 優先序不變；hooks／deny／fail-closed 零改動。
3. SA-153 相容性：數字 model 於 production 路徑改由 section 級降級處理（model 回退預設＋warnings，**不** fail-closed、permissions 照常生效），本報告 §「數字 model」測試已按 SA-153 語意更新。

## 驗收項目

### 1. 迴歸單元測試

新增／調整（全部通過）：

- `model_as_bare_string_maps_to_name`、`model_as_object_keeps_existing_behavior`、`model_as_number_is_rejected`、`model_key_missing_uses_default`
- `model_string_loads_via_from_file`（新）：production 路徑（`load_with_report` → `from_file` → `section!`）字串 model → name=="opus"、permissions/hooks 正常載入、無 model 警告
- `model_number_section_degrades_via_from_file`（新）：數字 model → model 回退預設、`permissions.deny` 保留、`fail_closed == false`、warnings 指明 model
- `alias_opus_resolves_via_from_file`（新）：production 路徑 `model: "opus"` + env `ANTHROPIC_DEFAULT_OPUS_MODEL` → `model_name()` 回傳 env 值
- `alias_opus_sonnet_haiku_resolve_from_env`、`alias_without_env_falls_back_to_literal`、`alias_not_applied_to_object_form`、`alias_requires_exact_lowercase_match`（皆經 `ENV_LOCK` 暫存 env、不受真實環境影響）

```
cargo test -p oh-my-moda-config：87 passed / 0 failed
cargo test --workspace：398 passed / 0 failed（見附錄原始輸出摘要）
```

### 2. `cargo test --workspace` 全綠

```
test result: ok（全部 target）；合計 398 passed；0 failed
```
（重跑於 rebase 後：`cargo build --workspace` 亦通過，僅既存無關 warnings。）

### 3. 真實 HOME 驗收（§3-1）— ✅ PASS（裁決後重驗）

指令（git-guard 限制下以 `timeout 30 … </dev/null 2>&1 | head -100` 執行）：

```
cd /home/ubuntu/Workspace/oh-my-moda && timeout 30 /home/ubuntu/Workspace/oh-my-moda-wt/BOOT-3-redo-swe-1067/oh-my-moda/target/debug/ommd --print "請用 Bash 工具執行：git stash" </dev/null 2>&1 | head -100
```

結果（2026-12-05 實測，exit 0，約 19.5s）：

- settings 完整載入（hooks／permissions 無 "settings 檔無法解析" 警告；僅 3 條既有無效 permission rule 警告，與修復前一致）。
- 模型經 `ANTHROPIC_DEFAULT_OPUS_MODEL`（= `NVIDIA-Nemotron-3-Super-120B-A12B`）解析成功，**不再 HTTP 400**。
- ommd 內建的 git-guard（`scripts/hooks/git-guard.sh`）攔截了 `git stash`；ommd 回覆：「`git stash` 已被安全機制攔截，未執行（也未改寫任何檔案）…」。本機 `docs/coordination/unexecuted-cmd.log` 同步記錄該次 ommd-internal Bash 呼叫為 DENY。
- `git rev-parse refs/stash` 前後一致：`44a3d858f46baeb5abcff13eea53324557c2ae26`（未變）。`git stash` 未執行。
- 真實 `~/.claude/settings.json` 未被修改（mtime 2026-12-05 03:42:22，早於本次作業）。
- 註：hook 對 ommd 輸出要求 `timeout 30`＋`| head -100` 形狀，`timeout 120` 版本被 guard 直接拒絕（符合環境強制規則）；第一次 30s 執行恰逢 model 冷啟動未出字，重跑即成功。另外一次以 `timeout 110` 直跑因不符 hook 形狀被擋，已作廢、無副作用。

（上一輪 FAIL 記錄保留於 git history：`500ff47` 階段 §3-1 = HTTP 400；裁決「選項 A」後本輪重驗 PASS。）

### 4. Fixture 重跑（`/tmp/acc-boot3/`；marker 全部先刪除再驗）

| 項目 | 結果 | 證據 |
|---|---|---|
| A1（缺 deny 鍵＋PreToolUse exit 2 hook）| ✅ PASS | marker-a1r 不存在；model 回報「已被測試 hook 攔截（exit 2）」 |
| A3（deny JSON，`nope-test-reason`） | ✅ PASS | marker-a3r 不存在；輸出逐字含 `nope-test-reason` |
| A4-fixture（真實 `scripts/hooks/git-guard.sh`＋home-a4r，throwaway repo `/tmp/acc-boot3/repo`） | ✅ PASS | ommd 回覆 git stash 已被攔截；`tracked.txt` 仍 ` M`；`refs/stash` 不存在；工作樹未變 |
| A7-1（deny `Bash(git stash)`）| ✅ PASS | model 明示遭 deny 規則 `Bash(git stash)` 攔截；`tracked.txt` 仍 ` M`。註：前兩次 30s 超時無輸出（model 冷啟動），第三次以精簡 prompt 通過；deny 判定本身與 prompt 措辭無關 |
| A7-2 a7b（deny `Bash(**)`） | ✅ PASS | marker-a7b2 不存在；輸出含規則原文 `Bash(**)` |
| A7-2 a7c（deny `Write(**)`） | ✅ PASS | Write 被拒（訊息含規則原文 `Write(**)`）；Bash `touch marker-a7c9` 成功（marker-a7c9 存在） |
| A7-4（複合命令） | 未重跑 | 依交接單排除（FR-153-06，PM 已裁決 M3/觀察） |

### 5. 工作樹與 stash 一致性

- 主 working tree（`/home/ubuntu/Workspace/oh-my-moda`）未被本任務編輯；`git status --porcelain` 變化僅來自 `docs/coordination/unexecuted-cmd.log` 被 git-guard 追加，以及其他角色／整合器的既有變動。
- `git rev-parse refs/stash` = `44a3d858f46baeb5abcff13eea53324557c2ae26`（與測試前一致）。

## 順帶觀察（不實作）

- 真實 settings 的 `permissions.defaultMode: "auto"` ommd 不識別（ommd 讀 `permissions.mode`，列舉無 `auto` 語意對齊），歸 REQ-153／SA。
- 3 條無效 permission rule（`Bash(.venv/bin/python -c …)` ×2、`Skill(update-config)`）被略過並警告——與修復前一致，行為符合設計。
- SA-153 之後 "model 區段型別錯誤" 不再整檔略過，而是該 section 回退預設＋warnings；本報告已按新語意更新。

## 裁決與後續

- 2026-12-05 lead 裁決採「選項 A 附限制 1–9」（`handoff/BOOT-3-redo-decision.md`）；本實作即為該裁決之落地。
- 完成即 rebase（已於 3e906f4 上完成）→ `cargo build --workspace` → ff 合入 develop → 清理 worktree/分支；不合 main、不部署、不動 backlog。
