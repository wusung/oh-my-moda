# D-415 派工規格：第 1、2 批

architect，2027-01-01。設計見同目錄 `design.md`。

**基準：** D-409（`eb91a319b`）與 D-411（`12c959a38`）合入後的 main。模擬合併時，兩者只在 `docs/usage.md` 與 `cli/tests/it/main.rs` 衝突，都是相鄰新增行。

路徑省略 `oh-my-moda/crates/oh-my-moda-` 與 `src/`；測試路徑不省略 `tests/`。整合測試名稱以 `d415_` 開頭。每批先寫測試，確認標「紅」的例子在修正前失敗。

## 與 D-414 的分工

| 項目 | 負責 |
|---|---|
| managed 的型別錯誤、`null`、`[]` 解析成 `available: Some(vec![])`；`allowed_display` 的空清單文字；相關既有測試 | D-414 |
| `Some(vec![])` 的意義：除預設模型外都不允許 | D-415 第 1 批 |
| `[]` 的端對端測試（第 2 批 T17） | 後合入者 |

- D-414 測「只剩預設模型」時，**預設必須由 managed 的 `env.OMMD_MODEL` 提供**。測試沙盒的 `OMMD_MODEL=stub` 是使用者環境變數，D-415 合入後會被擋。
- 兩者都改 `config/settings_env/merge.rs`：D-414 換讀取來源，D-415 在 `Entry` 加一個欄位。
- D-414 目前的工作目錄（尚未提交）只處理 managed；使用者設定檔的 `[]` 仍視同未設。D-415 不依賴這一點。
- 只含保留字的清單（`["default"]`）目前視同未設。建議 D-414 一併改成 `Some(vec![])`，需 pm 確認。

---

## 第 1 批：判斷本身（只改 `config`）

### 1.1 變數來源

**`settings_env/merge.rs`**：`Entry` 加 `pub managed: bool`，在 `Merged::add` 以 `layer == "managed"` 填入。

**`settings_env.rs`** 新增：

```rust
/// `key` 實際採用的值是否由 managed 設定檔的 `env` 提供。新舊名稱的選擇順序與 `lookup` 相同；不印提示。
pub(crate) fn is_managed(key: &str) -> bool
```

`lookup` 與它共用「先新名、再舊名，取第一個非空」的選擇，抽成私有函式，不要複製一份。沒有套用過 `env` 時回 `false`。

**`settings/default_model.rs`** 新增：

```rust
/// 預設模型是否由管理者指定：`OMMD_MODEL` 來自 managed，而且值是別名時，別名變數沒有設定或也來自 managed。
pub(crate) fn is_managed() -> bool
```

別名變數的名稱取自 `model_policy::resolve_alias_str` 內的對應，抽成 `alias_var(name) -> Option<&'static str>` 共用。

### 1.2 清單比對

**`model_policy.rs`**

- 新增 `fn entry_lists(entry, model, mode) -> bool`，供**允許**使用。不是家族別名時與 `entry_matches` 相同；是家族別名時，符合下列任一項才成立：
  - `model == entry`
  - `family_of(model)` 是這個家族
  - 該別名變數 `settings_env::is_managed`，而且 `model` 等於它的值
- `entry_matches` 不改，繼續供**封鎖**使用。
- 新增 `pub(crate) fn is_listed(&self, model) -> bool`；`is_allowed` 改為「沒有被封鎖，而且 `is_listed`」。
- `is_allowed_custom` 的允許部分改用 `entry_lists`。
- `allowed_display` 由 D-414 修改，本單不改。D-414 尚未合入時，U8 不比對訊息文字。

### 1.3 `model_choice.rs`（新檔，`lib.rs` 加一行）

型別見 `design.md` 第 3 節。

**`approve(name)`** 依序：

1. `expanded = resolve_alias_str(name)`。
2. `resolve_provider(self, &expanded)` 失敗 → `Invalid`。
3. 被封鎖 → `Denied`。比對 `name`、`expanded`、供應商後的名稱；屬於 moda 時再加 `wire_model` 的結果，以及各名稱有、無 `moda/` 的寫法，與 `ModelGate::check_builtin` 相同。
4. 不在清單 → `NotListed`。自訂供應商用 `is_allowed_custom`；moda 用 `is_listed(去前綴的名稱)`，有自訂供應商時再接受 `is_listed("moda/<名稱>")`。
5. 通過 → `ApprovedModel { name: expanded }`。

`Denied`、`NotListed` 的內容是呼叫端傳入的 `name`。

**`approve_default()`** 依序：

1. `model.name` 有值 → `approve(model.name)`。
2. 取 `resolve_model()` 為 `base`，交給 D-409 的 `Settings::resolve_default(base)`：
   - `Rerouted { to }` → 直接成立，**不展開別名**。現行改道就是送出條目原文，`d168` 有測試。
   - `Blocked` → `Denied(base)`。
   - `Unchanged` 且 `base` 為空 → `Ok(None)`。
   - `Unchanged` 且 `default_model::is_managed()` → 直接成立。
   - 其餘 → `approve(base)`。

**`refusal_message`**：`Denied`、`NotListed` 沿用 `model_reject_message` 現在的文字，不改字，既有測試有比對；`Invalid` 用原文。

### 1.4 既有函式改由它計算

`settings/provider/policy.rs`：`model_allowed` 改為 `approve(model)` 的結果；`Invalid` 時維持現行的 `model_policy.is_allowed(model)`。`filter_fallbacks` 不改。`settings/model_settings.rs`：`model_reject_message` 改呼叫 `refusal_message`。

`startup_model_error`、`resolved_model` **不改**。

### 1.5 測試

**單元測試 `model_choice/tests.rs`**（不碰環境變數；`settings/tests.rs` 已達基準上限，不可再加）：

| # | 清單 | 名稱 | 結果 | 只差一項的對照 |
|---|---|---|---|---|
| U1 | `["a"]` | `m1` | `NotListed` | `["a","m1"]` → 通過 |
| U2 | `["m1"]`，封鎖 `["m1"]` | `m1` | `Denied` | 封鎖 `["m2"]` → 通過 |
| U3 | `["m1"]`，有自訂供應商 | `moda/m1` | 通過 **紅** | `["m2"]` → `NotListed` |
| U4 | `["moda/m1"]`，有自訂供應商 | `m1` | 通過 **紅** | 沒有自訂供應商 → `NotListed` |
| U5 | `["m1"]`，有 `acme` | `acme/m1` | `NotListed` | `["acme/m1"]` → 通過 |
| U6 | `["a"]`，`modelOverrides: {b: a}` | `b` | `NotListed` | 名稱 `a` → 通過 |
| U7 | 沒有清單，`modelOverrides: {a: m1}`，封鎖 `["m1"]` | `a` | `Denied` **紅** | 封鎖 `["m2"]` → 通過 |
| U8 | `Some(vec![])` | `m1` | `NotListed`，訊息含「只允許預設模型」 | `None` → 通過 |
| U9 | `["opus"]` | `claude-opus-5` | 通過 | `claude-sonnet-5` → `NotListed` |

U7 另以同一組名稱檢查 `ModelGate`，放在 `agent/model_access/tests.rs`，確認兩道判斷一致。

**整合測試 `config/tests/it/d415_origin.rs`**（首行 `isolated!();`；以 `OMMD_MANAGED_SETTINGS_FILE` 指到暫存檔，設好環境變數後呼叫 `settings_env::apply`，再載入 `Settings`）：

| # | 情境 | 結果 | 只差一項的對照 |
|---|---|---|---|
| O1 | 清單 `["opus"]`，**使用者**設 `OMMD_DEFAULT_OPUS_MODEL=m1`，`approve("opus")` | `NotListed` **紅** | 變數改由 managed 的 `env` 提供 → 通過，名稱為 `m1` |
| O2 | 同 O1，`approve("m1")` | `NotListed` **紅** | 同上 → 通過 |
| O3 | 清單 `["a"]`，**使用者**設 `OMMD_MODEL=m1`，`approve_default()` | `NotListed` | 改由 managed 提供 → 通過 |
| O4 | 清單 `["a"]`，managed 設 `OMMD_MODEL=opus`，**使用者**設別名變數為 `m1` | `NotListed` | 別名變數改由 managed 提供 → 通過 |
| O5 | 清單 `["a"]`，managed 設 `ANTHROPIC_MODEL=m1`，使用者設 `OMMD_MODEL=m2` | `NotListed("m2")` | 使用者不設 → 通過，名稱為 `m1` |
| O6 | O3 的使用者情境，加 `enforceAvailableModels: true` | 通過，名稱為 `a` | 不加 → `NotListed` |
| O7 | 清單 `["a"]`，沒有任何 `OMMD_MODEL` | `Ok(None)` | — |
| O8 | 封鎖 `["m1"]`，managed 設 `OMMD_MODEL=m1` | `Denied` | 封鎖 `["m2"]` → 通過 |

`approve_default` 是新函式，沒有「修正前」可跑，O3～O8 不標紅；V1 的紅由第 2 批的整合測試呈現。

### 1.6 完成條件

- 既有測試都不必修改。需要改時先寫進 Reply 並停下。
- `rg 'entry_matches\('` 只剩封鎖端與 `entry_lists` 使用。

---

## 第 2 批：各入口

### 2.1 共用函式

新檔 `cli/setup/default_model.rs`，`setup.rs` 加一行 `mod`：

```rust
/// 即將使用預設模型時呼叫：不合規就印出原因，以結束碼 1 結束，不送請求。
pub(crate) fn default_model_or_exit(settings: &Settings) -> Option<ApprovedModel>
```

模型名稱可能含控制字元，輸出經 `terminal_text::for_stderr`。被拒的是 `OMMD_MODEL` 時，訊息開頭加「OMMD_MODEL 指定的模型不被允許。」，與現有「settings model.name 指定的模型不被允許。」的寫法一致。

### 2.2 逐檔修改

| 檔案與函式 | 改法 |
|---|---|
| `cli/session_agent.rs` `exit_if_unavailable`（A3） | `list_models()` 失敗的分支：先查 `model_reject_message(requested)`，有訊息就印出並以 1 結束；沒有才 `return`。**取得清單成功的分支不改**，`sa035_agent_apply.rs:1085` 比對它的訊息 |
| `cli/session_agent.rs` `apply_agent_to_session`（B1） | 原代理不存在時，`stored_agent_model` 先 `approve`。被拒時，若它不是目前的預設模型就印警告；兩種情形都讓 `final_model` 維持 `None`。供應商已移除的檢查維持在前面 |
| 同一函式結尾（V1） | `final_model` 為 `None` 時改用 `approve_default()`；被拒時回 `Err(訊息)`，呼叫端已會印出並以 1 結束。`Ok(None)` 維持空字串，走現有的「未設定模型」流程 |
| `cli/session_agent.rs` `apply_cli_session_agent`，safe mode 提前返回（V1） | 沒有 `--model` 時改用 `default_model_or_exit` |
| `cli/commands/auto_mode/critique.rs` `run`（B2） | 在「沒有自訂規則」的返回之後：有 `--model` 就 `approve`，被拒印訊息、結束碼 1；沒有就 `default_model_or_exit`。以核准後的名稱建立模型 |
| `cli/remote_control/session.rs` `serve_messages`（B3） | 建立模型之前 `approve_default()`。被拒時，讀到第一則輸入後以 `protocol::write_text`、`write_end(false)` 回覆訊息並返回，不建立 `AgenticLoop`。`Ok(None)` 照現況 |
| `cli/commands/agent_prompt.rs`、`ultrareview.rs`、`forward_subagent.rs`（V1） | 在 `endpoint_trust::exit_if_blocked` 之後呼叫 `default_model_or_exit`；後兩者只在沒有 `--model` 時呼叫。`agent-prompt --json` 不送請求，不檢查 |
| `agent/goal/evaluator.rs` `pick_evaluator`（C1、V2） | 名稱 `NotListed` 時回傳會話模型並寫 debug log。`Denied` 不改，交給 D-411 的把關 |

**不改：** `child_model.rs`、`filter_fallbacks`、`/model`、`--model`，它們已透過 `model_allowed` 取得第 1 批的新規則。`setup.rs` 的啟動守門也不改，理由見 `design.md` 第 4 節。

### 2.3 測試 `cli/tests/it/d415_model_list.rs`

沿用 `d217_support::Sandbox` 與 `d330_support::Stub`。`d411_model_gate.rs` 的 `World` 是該檔私有的，寫一份自己的，不要改那個檔。

- **沙盒一律設 `OMMD_MODEL=stub`，屬於使用者來源。** 清單必須含 `stub`，否則測到的是 `OMMD_MODEL` 被擋，不是目標入口。
- 清單寫在 managed 檔。除另註明外，限制組為 `["stub"]`，對照組為 `["stub","m1"]`；其他條件完全相同。
- 每例斷言：限制組收到 0 個 `m1` 請求，並符合「限制組結果」；對照組收到 `m1`。

| # | 入口 | 限制組結果 | 修正前 |
|---|---|---|---|
| T1 | `--agent a1`（模型 `m1`），模型清單回 500 | 結束碼 1 | **紅**，已重現 |
| T2 | 代理檔刪除後 `--continue` | 改用 `stub`，恰一行警告，結束碼 0 | **紅**，已重現 |
| T3 | `auto-mode critique --model m1` | 結束碼 1 | **紅**，已重現 |
| T4 | `auto-mode critique`，`OMMD_MODEL=m1` | 結束碼 1 | **紅**，已重現 |
| T5 | `--remote-control`，`OMMD_MODEL=m1` | 用戶端看到「不在 availableModels」；伺服器仍接受下一條連線 | **紅**，封鎖端已重現，允許清單是讀碼 |
| T6 | `-p`，`OMMD_MODEL=m1` | 結束碼 1 | **紅**，已重現 |
| T7 | `-p`，使用者設定檔 `env.OMMD_MODEL=m1` | 結束碼 1 | **紅**，已重現 |
| T8 | `agent-prompt`、`forward-subagent`，`OMMD_MODEL=m1`，各一例 | 結束碼 1 | **紅**，讀碼 |
| T9 | `ultrareview`，`OMMD_MODEL=m1`，專案為有未提交改動的 git repo | 結束碼 1 | **紅**，讀碼 |
| T10 | Agent 工具 `model: "opus"`，使用者設別名變數為 `m1`；限制組清單 `["stub","opus"]`，對照組再加 `m1` | 子代理用 `stub`，恰一行警告 | **紅**，讀碼 |
| T11 | `/goal`，`OMMD_DEFAULT_HAIKU_MODEL=m1` | 評估請求用 `stub` | **紅**，讀碼 |

T2 先在沒有清單時建立會話，那一次本來就會送出 `m1`；只計算之後的請求。T8 的 `agent-prompt` 走 `/chat/completions`，moda 端改用 `Stub::chat`。

**對照條件不是清單的例子：**

| # | 情境 | 結果 | 只差一項的對照 |
|---|---|---|---|
| T12 | 清單 `["stub"]`，`OMMD_MODEL=m1` 由 **managed** 的 `env` 提供 | 主對話與子代理都送出 `m1` | 改由使用者設定檔提供 → 結束碼 1 **紅** |
| T13 | 清單 `["opus"]`，`--model opus`，別名變數 `m1` 由**使用者**提供 | 結束碼 1 **紅**，已重現 | 改由 managed 提供 → 送出 `m1` |
| T14 | 清單 `["stub"]`，`OMMD_MODEL=m1`，加 `--model stub` | 送出 `stub` | 不加 `--model` → 結束碼 1 **紅** |
| T15 | T6 的限制組，加 `enforceAvailableModels: true` | 送出 `stub` 並警告 | 不加 → 結束碼 1 **紅** |
| T16 | 有自訂供應商，`fallbackModel: ["moda/m1"]`，`stub` 回 529，清單 `["stub","m1"]` | 改由 `m1` 回答 **紅**，讀碼 | 清單 `["stub"]` → 沒有 `m1` 請求 |
| T17 | 清單 `[]`，managed 提供 `OMMD_MODEL=m1` | 送出 `m1` | 改由使用者提供 → 結束碼 1 **紅** |

另加一例：managed 為 `{}`、`OMMD_MODEL=m1` 時照常送出 `m1`（FR-175-14）。

T12 的子代理是必要條件：沿用會話模型時不可重新核准。

### 2.4 要修改的既有測試

只有這兩處與裁決抵觸，其他失敗先停下回報：

| 測試 | 原因 | 改法 |
|---|---|---|
| `d409_denied_models.rs` `d409_without_enforcement_only_the_denial_applies` | 斷言清單外的使用者 `OMMD_MODEL` 可用 | `OMMD_MODEL` 改由 managed 的 `env` 提供，斷言不變 |
| `d168_managed_enforce.rs` 第 1 例 | 清單 `["haiku"]`，`OMMD_MODEL=moda` 由使用者提供，斷言送出 `moda` | 該例的 managed 內容加 `"env": {"OMMD_MODEL": "moda"}`；仍斷言恰一條忽略警告 |

### 2.5 完成條件

- 以 `rg 'resolved_model\(\)|model_name\(\)'` 列出所有使用處，在 Reply 逐一標明「已核准」「只供顯示」或「未決定」。
- 使用說明（標「v0.12.0 起，尚未出版」）：清單也限制 `OMMD_MODEL` 與別名變數；管理者要允許清單外的預設模型，或使用 `[]` 時，在 managed 的 `env` 設 `OMMD_MODEL`。
- 做法記在 `docs/notes/swe/D-415.md`。
- 呼叫位置檢查若已合入，更新 `callsites.json` 中 `critique.rs` 與 `host_tools.rs` 的理由。

---

## 已知的行為變化

- `-p "/context"`、`-p "/mcp"` 在 `OMMD_MODEL` 被拒時也會以 1 結束，因為代理在這些指令之前就套用。與現在代理模型不合規時相同，本單不處理。
- `critique --model opus` 改為送出展開後的名稱；以前送出 `opus` 原文。

## 未驗證

- 規格依程式與兩個分支的 diff 撰寫，沒有編譯。
- 標「讀碼」的例子沒有實測；實作時若修正前就是綠的，先停下回報。
- T9 的對照組要讓審查流程真的送出請求，所需的專案內容沒有試過。
