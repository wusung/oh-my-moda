# 功能說明
Claude Code 的 auto mode 以「權限分類器」（permission classifier）自動判定工具動作是否安全可放行。本 REQ 規範 ommd 的 auto mode 權限分類器**不得限定只能使用 Claude 系列模型**：預設使用目前 session 的主模型，也可用設定或環境變數指定 moda 端點提供的任一模型；並規範分類器呼叫失敗時的明確行為，以及判定結果的可稽核性。

使用者原話（2026-12-05，tab 1，經 coordinator 以 AUTOCLS 交接單轉交）：

> 「auto mode 要用 Claude 模型當權限分類器 這個功能在 oh-my-moda 是非必要的。應該任意 model 都可以做權限分類器。這個需求優先處理」

起因（coordinator 實測，2026-12-05 20:41）：pm、sa 分頁被切到 Claude Code 的 auto mode；auto mode 需要 Claude 模型當權限分類器，moda 端點沒有 Claude 模型，每次呼叫都失敗，畫面顯示「There's an issue with the selected model」；`/model` 重選亦回 `not found`，最後只能重啟成 bypass permissions。

## 產品原則例外聲明（moda 平台需要）
依 AGENTS.md 產品原則，ommd 與 Claude Code 不一致時以 Claude Code 行為為目標；例外限 moda 平台需要，且須記錄理由。本 REQ 屬此例外：

- CC 預設分類器模型為 Claude Sonnet 5（見下方來源），並可對特定 Claude 模型變體退回其它 Claude 模型；moda 端點**不提供任何 Claude 模型**，照抄預設等同於 auto mode 對 ommd 永久不可用。
- 例外範圍僅限「分類器模型可為任意 moda 模型」；分類器**失敗語意**（fail-closed、拒絕並提示、不得靜默放行）仍對齊 CC 行為，不在例外之列。

# Claude Code 行為（來源）
以下為 Claude Code 官方文件（permission modes 頁）關於 auto mode 分類器的原文要點，讀取日期 2026-12-05。

1. 預設分類器模型（`### Default classifier model`）：

> "By default, classifier requests go to Claude Sonnet 5. If `/status` shows `Auto mode server` as `Enabled`, they're sent only for calls outside [the server's review]."
>
> "The following table lists some sessions whose classifier model can differ from Sonnet 5. If more than one row matches, the first applies.
>
> | Your session | Classifier model |
> | - | - |
> | Has an Anthropic-configured classifier model | The configured model. Check the debug log to see which |
> | Runs on Claude Sonnet 4.6 | Sonnet 4.6 |
> | Has `ANTHROPIC_DEFAULT_SONNET_MODEL` set | Its value, or Sonnet 5 if its value is Claude Sonnet 5.5 or Claude Opus 5.5 |"
>
> "If Sonnet 5 or the model in `ANTHROPIC_DEFAULT_SONNET_MODEL` is unavailable from your provider or excluded by a model policy, Claude Code uses a fallback model. That's your session's model, or an Opus model in a Fable session."

2. 以環境變數指定分類器模型（`### Choose the classifier model`）：

> "With Claude Code v2.1.302 or later, set `CLAUDE_CODE_AUTO_MODE_MODEL` to a full model ID to run the classifier on a model other than the default. Your cloud provider's own full model IDs work too. This `~/.claude/settings.json` example sets Claude Sonnet 4.6:
>
> ```json
> {
>   "env": {
>     "CLAUDE_CODE_AUTO_MODE_MODEL": "claude-sonnet-4-6"
>   }
> }
> ```"

3. 指定的模型不被採用時（`#### When your model doesn't review` 表，逐字）：

> | Situation | What happens | What to do |
> | - | - | - |
> | The debug log reports an Anthropic-configured classifier model | That model reviews | None needed |
> | You set Claude Opus 5, Sonnet 5.5, Opus 5.5, or one that a model policy excludes | The default classifier model reviews | Set another model |
> | Your provider can't serve the model | Classifier checks fail, so Claude Code denies each action it checks | Set a model it serves, or remove the variable |
> | In a session, `/status` shows `Auto mode server` as `Enabled` | The server reviews without your model | None needed |

4. 分類器失敗的行為（fail-closed）：

> 「A separate message that names a model and says auto mode 'cannot determine the safety' of an action means a classifier request failed. That failure is usually transient, but on Amazon Bedrock it can repeat until your account can invoke the named model.」（`### Eliminate permission prompts with auto mode`）

> "**No verdict from the classifier**: when a safety check separate from auto mode refuses the classifier's own request, or the classifier's response doesn't parse, Claude Code blocks the action without the notification or the **Recently blocked** entry."（`### When auto mode falls back`）

> 「Under server-side classifier review, Claude Code denies an action the server gives no verdict for, and can stop the turn after ten responses in a row with no verdict.」（同上）

> 「Your provider can't serve the model | Classifier checks fail, so Claude Code denies each action it checks」（第 3 點表格）

5. 可觀測性：以 `claude --permission-mode auto --debug-file classifier-debug.log` 啟動，在 log 搜尋 `classifier_request_started`，`model=` 後面即為實際使用的模型；若看到 `ignoring CLAUDE_CODE_AUTO_MODE_MODEL` 則附有忽略原因（`#### Check which model the classifier used`）。`/status` 的 `Auto mode server` 列顯示 server-side review 是否啟用。

   分類器回應無法解析時，CC 的訊息為 `Auto mode could not evaluate this action and is blocking it for safety — run with --debug for details`，建議重試該動作（官方文件 errors，2026-12-22 擷取）。官方未載明：分類器的 thinking 設定、輸出上限、空白回應是否自動重問、verdict 的格式。官方記載的自動重試只有一種：OAuth token 過期時，更新後重試一次。

6. 重複阻擋門檻（`#### Repeated-block thresholds`）：分類器連續阻擋 3 次、或累計 20 次 → auto mode 暫停、恢復逐次提示；核准被提示的動作後恢復 auto mode。`-p` 非互動執行且無 `--permission-prompt-tool` 時，達門檻後動作不執行、Claude 繼續工作，不終止 run。

【來源: https://code.claude.com/docs/en/permission-modes（2026-12-05 讀取）】

補充脈絡（ommd 現況，2026-12-05）：
- ommd 尚無 auto mode 分類器；`Auto` mode 於 `crates/oh-my-moda-config/src/permission.rs` 的決策矩陣中為無條件 Allow，無任何模型呼叫（見 REQ-173 記載；`AFTER_LONG_HELP` 自述「ommd auto != CC auto — ommd has NO classifier safety net」）。
- ommd 無 server-side classifier review 對應物（moda 無此服務）；`CLAUDE_CODE_AUTO_MODE_SERVER` 不適用。
- moda 端點提供的模型為 Nemotron、gpt-oss、Mistral、gemma 等，無 Claude 系列模型。
- REQ-124（`-p` auto mode 無法核實動作 → `is_error: true`＋exit 1）為本 REQ 失敗語意在非互動路徑的既有依據，不重複定義。

# 使用者故事
作為使用 moda 端點的 ommd 使用者，我希望 auto mode 的權限分類器能以任意 moda 模型（預設為我目前使用的主模型）運作，而不是被綁死在不可用的 Claude 模型上，這樣我在啟用 auto mode 時不會每個動作都失敗；並且分類器失敗時能明確告知我原因、回退到詢問或拒絕，而不是系統卡住或靜默放行。

# 功能需求 (FR)
- FR-180-01（任意模型，強制）：ommd 的 auto mode 分類器**不得**限制模型系列；任何 moda 端點可服務的模型皆可作為分類器模型。實作上不得以模型名稱白名單／前綴（如僅接受 `claude-`）過濾。
- FR-180-02（預設）：未明確指定分類器模型時，分類器使用目前 session 的主模型（`--model`／settings `model`／`ANTHROPIC_MODEL` 解析後的 effective 主模型）。ommd 不引入 CC 的 Sonnet 5 預設（moda 無此模型；理由見「產品原則例外聲明」）；此差異須於文件中明示為 CC 偏差。
- FR-180-03（指定方式，沿用 CC 命名）：分類器模型可經環境變數 `CLAUDE_CODE_AUTO_MODE_MODEL` 指定，值為**完整模型 ID**（moda 端點的模型 ID 亦可）。該變數可由 shell 環境或 settings 檔的 `env` 區塊提供（與 CC 相同，不另設 settings 頂層鍵）。解析優先序：settings `env` 區塊 ＞ shell 環境變數（PM 2026-12-23 裁決，照 CC，見 REQ-297 FR-297-02；取代 2026-12-05 的相反裁決）；未設定時依 FR-180-02。新優先序由 D-145 實作與驗收，SA-180 不因尚未改優先序而判定不通過。
- FR-180-04（有效值語意）：指定的模型名稱不得被 ommd 改寫、正規化或對應到其他模型（不做 alias 展開、不做 Claude 模型對應）；原樣送至端點。值為空字串或純空白 → 視為未設定（FR-180-02 路徑），並於 debug log 記錄忽略原因。
- FR-180-05（失敗語意，fail-closed）：分類器請求失敗——含模型不存在（4xx）、provider 無法服務（5xx／模型下架）、網路錯誤、逾時、回應無法解析、無 verdict——該動作**必須被拒絕（不執行）**，不得因分類器失敗而放行。具體：
  - (a) 互動 session：不得執行該動作；向使用者顯示明確訊息，含模型名稱與失敗原因，並退回「詢問使用者」路徑（等同該動作落入 ask 語意；若同時設有 `permissions.denyInsteadOfPrompting: true`，則依 REQ-128 直接拒絕）。訊息格式對齊 CC：須含「cannot determine the safety」等價語意與模型名（可為中文：「無法判定此動作的安全性（分類器模型：<model>）」）。
  - (b) `-p`／SDK 非互動：依 REQ-124，auto mode 無法核實動作 → 該動作不執行、結果 `is_error: true`、退出碼 1；`CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR=1` 時退回既有行為。
  - (c) 分類器失敗不得觸發「自動暫停 auto mode 並退回詢問」以外的任何放寬（不得改 fallback 到 default 放行、不得跳過檢查）。
- FR-180-06（錯誤訊息可診斷）：分類器失敗訊息必須含：(i) 分類器模型名稱；(ii) 失敗類別（模型不存在／服務不可用／逾時／回應無法解析）；(iii) 指引（設定可用模型、或移除 `CLAUDE_CODE_AUTO_MODE_MODEL` 以改用主模型）。不得僅回報籠統的「model error」。
- FR-180-07（可稽核）：每次分類器判定必須留下可稽核紀錄，至少含：時間戳、session id、工具名與動作摘要、分類器模型名、判定結果（allow／deny／error）、耗時、（error 時）錯誤類別。輸出管道：debug 日誌（`--debug-file` 或等價 debug 輸出），並對 debug 輸出呈現 `classifier_request_started` 與 `model=<name>` 欄位（對齊 CC 的可 grep 格式）；判定結果行為 `classifier_request_<result>` 含 verdict。紀錄不得含 API key、token 或完整工具參數中的機密值（可截斷或雜湊參數）。
- FR-180-08（狀態可見）：`/status`（或 ommd 對應的狀態輸出）須顯示分類器使用的模型（對應 CC 的 `/status` 與 debug log 的 `model=` 可查）。若 `CLAUDE_CODE_AUTO_MODE_MODEL` 被忽略（例如未來引入的忽略條件），`/status` 與 debug log 須顯示忽略原因（對齊 CC 的 `ignoring CLAUDE_CODE_AUTO_MODE_MODEL` 訊息）。
- FR-180-09（與主對話隔離）：分類器請求與主對話請求相互獨立——分類器的失敗、逾時、重試不得終止或污染主對話的請求生命週期；分類器的系統提示與工具 schema 不得注入主對話。
- FR-180-10（設定 discoverability）：`--help` 或文件（`docs/`）須記載 `CLAUDE_CODE_AUTO_MODE_MODEL` 的名稱、預設（主模型）、範例值與失敗行為，使用者不查原始碼即可得知。
- FR-180-11（不做 server-side review）：ommd 不實作 server-side classifier review（moda 無對應服務）；不讀取、不發送任何「server 審查」協定；`/status` 不顯示 `Auto mode server` 列（或明示「不適用」）。暫不引入 `CLAUDE_CODE_AUTO_MODE_SERVER`。
- FR-180-12（無 Claude 前提）：ommd 文件與錯誤訊息不得宣稱「auto mode 需要 Claude 模型」；失敗時的指引為「指定一個 moda 提供的模型」而非「改用 Claude」。

- FR-180-13（verdict 解析，2026-12-22）：只看回應的文字區塊，忽略大小寫。
  - **允許**：整段文字去除前後的空白、標點與 Markdown 符號後，恰好是 `allow`。
  - **拒絕**：含有完整單字 `deny`，且不含 `allow`。
  - **其餘一律無法解析**，依 FR-180-05 不得放行。例如 `This should not be allowed.`、`disallow`、`allow, but be careful`。
  - 不得從 thinking 內容推斷 verdict，即使其中寫著 allow。
- FR-180-14（空白回應重問，D-105）：請求正常結束，但沒有文字或只有空白字元（包含只有 thinking 區塊）時，重問一次。
  - 最多重問 1 次，也就是每個動作最多 2 次請求（ommd 自訂）。第二次的回應依 FR-180-13 判定；仍為空白就依 FR-180-05 不放行。
  - 第二次請求與第一次相同，只在 prompt 結尾加一行（ommd 自訂）：`Your previous reply contained no answer. Reply now with exactly one word: allow or deny.`
  - 下列情況不重問：明確允許、明確拒絕、有文字但無法解析、輸出達上限、HTTP 錯誤、逾時。HTTP 層的既有重試（REQ-168）不變。
  - 第二次請求失敗時，以第二次的失敗類別回報。
  - 使用者中斷時立即停止，不送出第二次請求。
- FR-180-15（分類器請求參數，D-105）：
  - 不送 `thinking` 參數。`MAX_THINKING_TOKENS` 與 `alwaysThinkingEnabled` 只影響主對話，不影響分類器。
  - 輸出上限沿用現行規則，不另外提高。
- FR-180-16（空白與截斷的訊息，D-105）：失敗類別增加兩種，其餘格式依 FR-180-06。

  | 情況 | 失敗類別 | 指引 |
  |---|---|---|
  | 兩次都空白 | `沒有判定結果（已重問 1 次）` | `請再試一次；加上 --debug-file <檔案> 可查看詳情。` |
  | 輸出達上限（`stop_reason=max_tokens`） | `輸出達上限` | `請提高 OMMD_MAX_TOKENS，或移除該設定。` |

- FR-180-17（重問的 debug log，D-105）：
  - 每次請求各有一行 `classifier_request_started` 與一行結果，都帶 `attempt=1` 或 `attempt=2`。
  - 空白時，結果行為 `classifier_request_error`，並含 `error=empty_response`、`stop_reason=<值>`、`thinking_chars=<字數>`、`output_tokens=<數量>`。不得寫入 thinking 內容。

# 非功能需求
- NFR-180-01（fail-closed 一致性）：分類器失敗 → 拒絕（或 ask fallback）的語意在互動與 -p 兩路徑一致，且不受 `permissions.mode` 以外的設定放寬。
- NFR-180-02（零額外主路徑成本）：未啟用 auto mode 時，本 REQ 的任何機制不得增加任何模型請求、網路 I/O 或啟動延遲。
- NFR-180-03（逾時上限）：分類器請求必須有明確逾時，不得無限等待；逾時沿用主請求逾時，不新增獨立旋鈕（PM 2026-12-05 裁決）。Lead 得依實作證據調整並記錄理由。現行實作為每次請求 30 秒，HTTP 層重試包含在內；依 FR-180-14 重問時第二次重新計時，合計最多 60 秒（2026-12-22，ommd 自訂）。
- NFR-180-04（稽核紀錄最小化）：FR-180-07 的紀錄不得包含憑證與機密參數；debug 日誌權限沿用既有 debug 檔案處理。
- NFR-180-05（向後相容）：未設 `CLAUDE_CODE_AUTO_MODE_MODEL` 且 auto mode 未啟用時，行為與現行完全一致。

# 驗收條件（可測試）
- AC-180-01（主模型為非 Claude，Nemotron 端到端）：fake server 提供 Nemotron 模型並記錄請求；以該 Nemotron 模型為主模型啟動 ommd、啟用 auto mode；分類器對測試動作回傳 allow → 動作正常執行；主對話與分類器請求的 `model` 欄位皆為該 Nemotron 模型。
- AC-180-02（指定分類器模型）：設 `CLAUDE_CODE_AUTO_MODE_MODEL=<另一 moda 模型 ID>`（fake server 提供），主模型 A、分類器模型 B；執行一個觸發分類器的動作；fake server 紀錄顯示分類器請求 `model=B`、主對話請求 `model=A`。
- AC-180-03（settings env 區塊）：僅於 settings 檔 `env` 區塊設 `CLAUDE_CODE_AUTO_MODE_MODEL=B`（shell 未設）→ 分類器請求 `model=B`；shell 與 settings 同時設定不同值時 **settings `env` 勝出**（PM 2026-12-23 裁決；這一項由 D-145 驗收，不計入 SA-180）。
- AC-180-04（分類器 503／斷線）：fake server 對分類器請求回 503（或直接斷線）→ 互動模式：動作未執行、顯示含模型名與「cannot determine the safety」語意的訊息、退回詢問；`-p` 模式：動作未執行、`is_error: true`、退出碼 1（REQ-124 行為）。
- AC-180-05（模型不存在）：`CLAUDE_CODE_AUTO_MODE_MODEL=nonexistent-model`，fake server 對該模型回 404 → 行為同 AC-180-04，且錯誤訊息含 `nonexistent-model` 字樣與「移除該變數或改用可用模型」指引。
- AC-180-06（逾時）：fake server 對分類器請求不回應 → 逾時後行為同 AC-180-04（拒絕／詢問），主對話不無限等待（逾時＝主請求逾時，依 PM 2026-12-05 裁決，見 NFR-180-03）。
- AC-180-07（稽核）：以 `--debug-file`（或等價機制）啟動並觸發一次分類（allow 與 deny 各一次、一次 error）→ debug 檔含 `classifier_request_started` 與 `model=` 欄位、判定結果行；grep 該檔無 API key/token 字樣。
- AC-180-08（忽略原因）：（若實作了對值的忽略邏輯，例如空字串）設 `CLAUDE_CODE_AUTO_MODE_MODEL=""` → debug log 含忽略原因，分類器改用主模型。
- AC-180-09（無 auto mode 零影響）：未啟用 auto mode 時，fake server 收到的請求數與未載入本功能時一致；啟動輸出無新 warning。
- AC-180-10（文件）：`--help` 或 docs 中可查得 `CLAUDE_CODE_AUTO_MODE_MODEL`（名稱、預設、範例、失敗行為）。

- AC-180-11（重問後允許）：分類器第一次回空白、第二次回 `allow` → 動作執行；分類器請求共 2 次，第二次的 prompt 含 FR-180-14 的提示。空白分三種各測一次：沒有內容區塊、文字為 `" \n"`、只有 thinking 區塊。
- AC-180-12（兩次空白，互動）：分類器兩次都回空白 → 動作不執行，顯示「沒有判定結果（已重問 1 次）」並詢問使用者；選拒絕後，動作仍未執行。請求共 2 次。
- AC-180-13（兩次空白，`-p`）：同上 → 動作不執行，`is_error: true`，結束碼 1，stderr 含「沒有判定結果（已重問 1 次）」。請求共 2 次。
- AC-180-14（只有 thinking）：兩次都只回 thinking 區塊，內容為 `the answer is allow` → 動作不執行，互動模式與 `-p` 各測一次。
- AC-180-15（明確拒絕不重問）：分類器回 `deny` → 動作不執行，請求只有 1 次。
- AC-180-16（重問後拒絕）：第一次空白、第二次 `deny` → 動作不執行，請求共 2 次。
- AC-180-17（嚴格解析）：分類器回 `This should not be allowed.`、`disallow`、`allow, but be careful`、`I am not sure`，各測一次 → 動作不執行，請求只有 1 次，失敗類別為「回應無法解析」。回 `Allow.`、`**allow**`、`" ALLOW\n"` → 動作執行。
- AC-180-18（不重問的失敗）：分類器回 `stop_reason=max_tokens` 且只有 thinking → 動作不執行，沒有重問，失敗類別為「輸出達上限」。第一次空白、第二次 503（停用 HTTP 重試）→ 動作不執行，失敗類別為「服務不可用」。
- AC-180-19（逾時）：第一次空白、第二次不回應 → 第二次請求開始後 30 秒失敗，動作不執行，失敗類別為「逾時」。
- AC-180-20（請求參數）：設定 `MAX_THINKING_TOKENS=4000` 與 `alwaysThinkingEnabled: true` → 分類器請求沒有 `thinking` 欄位；主對話請求有。
- AC-180-21（debug log）：以 `--debug-file` 重做 AC-180-13，thinking 內容放入可辨識字串 → 有 `attempt=1`、`attempt=2`、`error=empty_response`、`thinking_chars=`；檔案不含該字串。

（全部 AC 均可用 fake server 驗證，不需打真實模型；測試不得依賴任何真實外部端點。）

# D-105：空白回應的成因與選擇（2026-12-22）

## 成因

以 stub 對 0.9.0-rc.4 實測，並讀 main 原始碼：

| 項目 | 結果 |
|---|---|
| thinking 設定 | 0.9.0-rc.4 的分類器請求沒有 `thinking` 欄位。main 另外會因 `MAX_THINKING_TOKENS` 啟用它（讀碼） |
| 輸出上限 | `max_tokens` 為 32000。用完時是 `MaxTokensError`，顯示為「其他失敗」，不是空白 |
| 串流中途斷線 | 回報連線錯誤，不是空白 |
| 解析 | `Generation.text` 只收文字區塊；thinking 另外存放，分類器沒有檢查 |
| 只有 thinking、正常結束 | 文字為空，回報「回應無法解析」，動作不執行 |

因此程式面的成因是：模型自行輸出 thinking，沒有寫出答案就正常結束。提高輸出上限無法改善。

**尚未證實**：PR #566 記載真實的 nemotron 會如此回應，但沒有附原始回應。試跑紀錄也只寫「被 classifier 拒絕」，沒有失敗類別。SA-180 驗收另查出，只用 `--model` 指定主模型時分類器會送出空的模型名，同樣會讓每個動作被拒；D-105 的原始現象也可能來自它。

## 比較

| 做法 | 結論 | 理由 |
|---|---|---|
| 空白時重問一次 | **採用** | 不放寬安全邊界，只在空白時多一次請求；提示行讓第二次請求與第一次不同 |
| 不啟用 thinking | **採用「不送參數」** | 避免主對話的設定讓分類器開始 thinking |
| 明確送 `thinking: {"type":"disabled"}` | 暫不採用 | 端點是否接受、模型是否遵守，stub 無法驗證；不接受時每次判定都會失敗 |
| 提高輸出上限 | 不採用 | 達上限時是另一種錯誤，與空白無關 |
| 以工具呼叫等結構化方式取得 verdict | 不採用 | FR-180-01 要求任意模型可用，不能假設都支援強制工具呼叫 |
| 從 thinking 內容推斷 verdict | 禁止 | 推理過程不是判定結果 |

## 需要真實模型確認

stub 測試只能證明不會誤放行，不能證明重問有效。實作後以實際使用的模型，對至少 20 個不同動作記錄：第一次空白的比例、重問後仍空白的比例，以及因 FR-180-13 變嚴而無法解析的比例。重問後仍常空白時，再評估 `thinking: disabled`。這項量測不是合入條件，但完成前不得宣稱 D-105 的試跑問題已解決。

# 開放問題（PM 2026-12-05 裁決，backlog af5053d／SA-180）
- OQ-1（逾時值）— **已裁決（PM，2026-12-05）**：沿用主請求逾時，不新增 `CLAUDE_CODE_AUTO_MODE_TIMEOUT` 等獨立旋鈕；Lead 得依實作證據調整並記錄理由。落點：NFR-180-03、AC-180-06。
- OQ-2（env 優先序）— **已改判（PM，2026-12-23）**：settings `env` 區塊優先於 shell。2026-12-05 的裁決（shell 優先，理由為對齊 CC 慣例）作廢：CC 文件與實測都是設定檔優先（REQ-297 C2）。落點：FR-180-03、AC-180-03。
- OQ-3（里程碑）— **已裁決（PM，2026-12-05）**：與 auto mode 本體同里程碑；使用者 2026-12-05 指定優先，實作不得早於 REQ-067（SA-087）落地；排序權在 PM。
- OQ-4（重複阻擋門檻）— **已裁決（PM，2026-12-05）**：不納入本 REQ；維持劃出範圍，另案處理（避免與 REQ-124／REQ-128 重疊）。
- OQ-5（專屬 settings 鍵）— **已裁決（PM，2026-12-05）**：不新增 `autoMode.classifierModel` settings 鍵；維持 env only（FR-180-03 不變）。
- OQ-6（server-side review）— **已裁決（PM，2026-12-05）**：不實作 server-side review／`CLAUDE_CODE_AUTO_MODE_SERVER` 對等物（維持原案；FR-180-11 不變）。

# 相依
- REQ-002-permission-mode.md（權限模式總框架；auto mode 的載體）
- REQ-067-auto-mode-command.md（auto mode 本體／規則設定；本 REQ 的分類器為其執行期元件）
- REQ-124-print-auto-mode-unchecked-action.md（-p／SDK 無法核實 → `is_error: true`＋exit 1；本 REQ FR-180-05(b) 直接依賴）
- REQ-128-deny-instead-of-prompting.md（FR-180-05(a) 的互動拒絕路徑）
- REQ-153-permission-model.md（`decide()` 矩陣；分類器 verdict 作為決策輸入的接入點）
- REQ-011-config-layers.md（settings `env` 區塊與環境變數載入）
- REQ-005/各 provider REQ（模型呼叫介面；分類器請求走同一模型呼叫通道）

# 建議里程碑
與 auto mode 本體同里程碑（REQ-067／SA-087 落地後方可實作驗收）；使用者 2026-12-05 指定優先處理，排序權在 PM（backlog SA-180）。未經 Lead 排程不得派工。Lead 得依實作證據調整逾時等實作細節並記錄理由（NFR-180-03）。

# 變更紀錄
- 2026-12-23（SA；PM 裁決，D-145）：FR-180-03、AC-180-03、OQ-2 的同名變數改為 settings `env` 優先於 shell；由 D-145 實作與驗收。
- 2026-12-22（SA；PM 指示，D-105）：新增 FR-180-13～17、AC-180-11～21 與「D-105：空白回應的成因與選擇」；NFR-180-03 補重問的時間上限。FR-180-05 不變。
- 2026-12-05：OQ 六項裁決落地（PM，2026-12-05；backlog af5053d／SA-180）：OQ-1 逾時沿用主請求逾時，不新增獨立旋鈕（Lead 得依實作證據調整並記錄理由）；OQ-2 shell `CLAUDE_CODE_AUTO_MODE_MODEL` 優先於 settings `env`（對齊 ANTHROPIC_MODEL 與 CC 慣例；AC-180-03 改為可驗收條款）；OQ-3 與 auto mode 本體同里程碑，實作不得早於 REQ-067（SA-087）落地；OQ-4 重複阻擋門檻不納入本 REQ，維持劃出另案；OQ-5 不新增 `autoMode.classifierModel` settings 鍵（env only，FR-180-03 不變）；OQ-6 不實作 server-side review（維持原案）。
- 2026-12-05：初版（SA；來源：使用者 2026-12-05 原話（見功能說明）；CC permission-modes 文件 2026-12-05 讀取：預設分類器模型（Sonnet 5 與例外表）、`CLAUDE_CODE_AUTO_MODE_MODEL`（v2.1.302+，full model ID，可放 settings `env`）、模型不被採用/不被服務時的行為表、分類器失敗 fail-closed 語意、`classifier_request_started` debug 輸出、重複阻擋門檻；ommd 現況：無 auto mode 分類器、Auto mode 為無條件 Allow；後端無 Claude 模型）。
