# 測試報告：BOOT-2 ommd 工具迴圈（Read/Edit/Write/Bash）

## 測試環境
- 分支：`BOOT-2-swe-1061`
- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/BOOT-2-swe-1061`
- 基底：`d9a00e7`（develop；本報告撰寫時尚未 commit）
- 日期：2026-12-05

## 實作摘要
1. **Anthropic Messages API 請求翻譯層**（`crates/oh-my-moda-model/src/anthropic.rs`）
   - `AgenticLoop` 產出的 OpenAI 風格訊息陣列（`format_messages_for_openai`）在送出前翻譯為 Anthropic `/v1/messages` 格式：
     - `system` 角色 → 頂層 `system` 參數（多則串接）
     - `assistant` + `tool_calls` → `content` 中的 `tool_use` blocks（`arguments` JSON 字串解析為 `input`；無法解析 → 原樣存入 `_raw_arguments`，不靜默丟棄）
     - `tool` 角色（`tool_call_id`）→ `tool_result` blocks，放在 `user` 訊息內；連續多個 tool results 合併為**一則** user 訊息
     - 非 JSON 字串 prompt 退化為單則 user 訊息（保留 BOOT-1 前的單發行為）
   - `tools` 定義由 OpenAI `{type:"function",function:{name,description,parameters}}` 翻譯為 Anthropic `{name, description, input_schema}`；已含 `input_schema` 者原樣通過。
   - 回應解析不變：text blocks 串接為文字，`tool_use` blocks → `tool_calls`。
2. **`--print` 路徑**（`crates/oh-my-moda-cli/src/main.rs`）：改為 `Agent::run`（Read/Write/Edit/Bash 四工具）；非互動模式無法回答權限詢問，`--permission-prompts` 未指定時預設 `auto` 並於 stderr 註記（可用 `--permission-prompts auto|user|deny` 覆寫）。
3. **互動路徑**：非 slash 輸入由「單發 `generate()`」改為同一個 `Agent::run` 工具迴圈；`/model` 切換改寫 agent 內部模型（`agent.lock()`）。
4. **Edit 工具**（`crates/oh-my-moda-agent/src/tool/edit.rs`）：`old_string` 為空 → 錯誤；**0 次匹配** → `String not found in file: ...`；**多次匹配** → `String not unique in file: '...' occurs N times...`（原本 `replacen(.., 1)` 會靜默只換第一個，屬靜默錯誤，已修正）。錯誤訊息經工具迴圈作為 tool_result 回饋模型，迴圈繼續，不 panic、不靜默成功。
5. **echo mock 修正**（`tests/common/mod.rs`）：user 訊息 content 現為 blocks 陣列（`[{type:"text",text:...}]`），echo mock 改為從 blocks 取文字（原本 `as_str()` 會取到空字串）。

## 自動化測試結果

- `cargo build --workspace`：**通過**（僅既有 unused-dependency warnings；無新增 error）。
- `cargo test --workspace`：**260 passed / 0 failed**（43 個 test-target 全數 ok）。
- 新增 `crates/oh-my-moda-cli/tests/boot2_tool_loop.rs`（4 個測試，全部 TcpListener mock＋暫存目錄，零真實網路）：

| 測試 | 對應 AC | 內容 |
|------|---------|------|
| `ac1_ac4_read_edit_then_final_answer` | AC1 + AC4 | mock 依序回 read → edit → 最終文字；斷言：exit 0、stdout 含最終回答、暫存檔 `hello foo world`→`hello bar world`、≥3 次請求、第 2 次請求 body 含 read 的 `tool_result`（`hello foo world`）、第 3 次 body 含 `tool_result`；stderr 含 `auto-approved` 註記 |
| `ac2_bash_echo_ok` | AC2 | mock 回 `bash(echo ok)` → 最終文字；斷言 exit 0、stdout 含 `ok`、第 2 次請求 body 含 bash 的 `tool_result`（含 `ok`） |
| `ac3_edit_missing_old_string_feeds_error_back` | AC3 | `old_string=definitely_missing_xyz`；斷言 exit 0、檔案未變、第 2 次請求 body 含 `String not found in file`、stderr 無 `panic` |
| `ac3_edit_ambiguous_old_string_feeds_error_back` | AC3 | 檔案含兩個 `foo`；斷言檔案未變、第 2 次請求 body 含 `not unique`、stdout 含模型最終回覆、exit 0 |

- 新增 `tool::edit::tests`（4 個單元測試：唯一匹配成功、missing/ambiguous/empty 皆 Err）：**全過**。
- 既有測試修正（揭露）：
  - `tests/boot1_default_interactive.rs`：原斷言 `messages[0].content` 為**字串**；新 wire format 為 blocks 陣列，改為從 blocks 取 text 再斷言 `1+1`（行為斷言未放寬）。
  - `tests/common/mod.rs`：echo mock 取文字方式同上修正。
  - 其餘既有測試未動。

## AC 對照

| AC | 狀態 | 證據 |
|----|------|------|
| 1. `ommd --print "讀 <暫存檔> 並把 foo 改成 bar"` → 檔案 foo→bar | ⚠️ 邏輯已驗證（mock）、**PM 需於部署後以已部署執行檔＋真實端點實測** | `ac1_ac4_read_edit_then_final_answer`：tool_use 序列 read→edit 後檔案內容變 `hello bar world` |
| 2. `ommd --print "執行 echo ok 並回報結果"` → 輸出含 `ok` | ⚠️ 同上 | `ac2_bash_echo_ok` |
| 3. `old_string` 不存在 → 工具回饋錯誤、迴圈續行、不 panic、不靜默成功 | ✅ | `ac3_*` 兩支整合測試＋edit 單元測試 4 個；錯誤訊息含 `String not found in file` / `not unique`，第 2 次請求 body 實際可見 |
| 4. mock ≥2 次 tool_use 後才給最終回答，ommd 正常結束並印出 | ✅ | `ac1_ac4_read_edit_then_final_answer`（read→edit→final 三回合，exit 0、stdout 含最終回答） |
| 5. `cargo test --workspace` 全綠、`cargo build --workspace` 通過 | ✅ | 260/0、build OK；`rg -i 'master_key|ANTHROPIC_API_KEY' --no-heading` 僅命中變數名/文件引用，無任何金鑰值（唯一 `master_key` 命中為既有 `scripts/quota-watch.sh`，非本任務）；所有測試 mock 於 127.0.0.1、零真實端點 |
| 6. 交付本報告＋QA 報告 | ✅ | 本檔、`docs/qa/BOOT-2.md` |

## 互動路徑驗證
互動非 slash 輸入與 `--print` 走同一條 `Agent::run` 工具迴圈；`boot1_default_interactive::positional_prompt_enters_interactive_and_answers`（stdin pipe 模擬）全綠，證明互動路徑可達且 stdin/exit 行為不變。TTY 實測依交接單為選配，未執行；PM 驗收時以已部署執行檔為準。

## 權限預設決策（需 lead/PM 知悉）
`--print` 為非互動模式，無人可回答權限提問；不設預設會使所有工具呼叫在 `Manual` 模式被拒（PermissionPrompts 預設行為），AC1 必敗。故：未給 `--permission-prompts` 時預設 `Auto`（stderr 註明可用 flag 覆寫）。使用者若需拒絕，可 `--permission-prompts deny`；互動模式不受影響（未加預設，沿用 settings）。此為 Claude Code `--print` 語意對齊（non-interactive 不卡在提示），非權限放寬（Auto 僅適用本次單次呼叫，且列入 stderr）。

## 未做（依交接單範圍）
BOOT-3（PreToolUse/Stop hooks）、stream-json/`--output-format`、BOOT-1b `--model` 行為、SA-125 之外的 `/permissions` 行為——均未動。`ModaModel`（OpenAI chat completions 路徑，非 Anthropic 路徑）維持原樣未加工具翻譯層。

## 已知限制
- 真實端點（如 moda）對 `tool_use` 的支援度由 PM 驗收把關；本倉測試全以 mock 驗證協定層正確性。
- `Agent::run` 仍含既有 `MemoryTool::from_env()` 副作用（寫入 `OMD_MEMORY_DIR` 或預設記憶目錄）；測試皆以 `OMD_MEMORY_DIR` 指向暫存目錄隔離。
