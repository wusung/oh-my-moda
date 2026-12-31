# REQ-310：`/compact` 與以模型摘要壓縮對話（手動、自動、上下文超限）

**狀態：** PM 已採用（2026-12-23；OQ-1～3 照建議裁決，「ommd 自訂」項目全部核准）。**任務：** SA-347。
**相關：** REQ-009、REQ-107（由本 REQ 取代）、REQ-094（壓縮視窗設定，本 REQ 訂正）、REQ-080（`/context`）、REQ-199（`/rewind` 的摘要）、REQ-309（`PreCompact`、`SessionStart`）、REQ-010（恢復與會話紀錄）、REQ-155（system prompt 快照）、REQ-182（路徑規則）、REQ-174（備援模型）、REQ-308（排隊訊息）。

# 功能描述
對話變長時，由模型把先前內容寫成摘要，取代較舊的訊息，讓工作在同一個會話接續。使用者可用 `/compact [指示]` 手動執行；接近上下文上限或 API 回報超限時自動執行。

# 使用者故事
作為長時間使用 ommd 的開發者，我希望對話壓縮後仍記得我的要求、改過的檔案與未完成的工作，而且壓縮失敗時不會失去原本的對話。

# 現況（ommd，stub 實跑，2026-12-23）

| 情境 | 結果 |
|---|---|
| `--autocompact 500`，第二回合起 | 較舊的訊息換成一行 `[context compressed: 3 older message(s) (~2022 tokens) summarized]`。沒有摘要請求，先前的要求與工具結果全部消失 |
| 三則使用者訊息後再送一則 | 只剩上述一行、最後一則 assistant 回覆與新訊息 |
| `-c` 恢復，歷史約 55,000 token | **先被 32,000 token 的歷史預算截斷**：最舊的回合直接移除，system prompt 註明 `Earlier conversation truncated`，使用者看不到提示 |
| 預設門檻 50%（固定以 128,000 計，即 64,000） | 以 `-c` 恢復時，上述預算會先截到 32,000，因此歷史達不到門檻 |
| 回合中途，`--autocompact 2000`，五次各約 20,000 字元的工具結果 | 不壓縮；只在回合開始時檢查 |
| API 回報 input token 990,000 | 不壓縮；用量只由字元數估算 |
| API 回 400 `prompt is too long` | 印出原始錯誤，結束碼 1，不壓縮也不重試 |
| `-p "/compact"`、`-p "/compact FOO"` | 當成一般文字送給模型。互動模式顯示 `Unknown command`（PM 實測，D-204） |
| `CLAUDE_CODE_AUTO_COMPACT_WINDOW` | 忽略 |
| 會話紀錄 | 沒有壓縮標記；每次恢復都從完整歷史重新處理 |

# Claude Code 行為（2.1.357，2026-12-23）
來源標示：〔實〕本機 stub 實測；〔文〕官方文件（context-window、model-config、errors、skills、sessions、sub-agents、headless、env-vars）。

## 觸發

| 觸發 | 行為 |
|---|---|
| `/compact`、`/compact <指示>` | 立即壓縮。只有一來一往的對話也可以〔實〕 |
| 送出新訊息前，用量超過門檻 | 先壓縮再送；新訊息原文保留在摘要之後〔實〕 |
| 回合中途，工具結果之後 | 壓縮後繼續同一回合〔實〕 |
| API 回報上下文超限 | 壓縮後重送；回合中途也適用〔實〕 |
| 1M 窗口的門檻 | 用量 970,000 不觸發、990,000 觸發〔實〕；文件寫約 967K |
| 視窗設定 | `/autocompact`、`--autocompact`、`autoCompactWindow`、`CLAUDE_CODE_AUTO_COMPACT_WINDOW`；接受 100K 以上的 token 數或 `auto`〔文〕 |
| 關閉自動 | `autoCompactEnabled: false`、`DISABLE_AUTO_COMPACT=1`；`/compact` 仍可用〔文〕。`DISABLE_COMPACT=1` 兩者都關，`/compact` 回 `/compact isn't available in this environment.`〔實〕 |

未證實：以 stub 設定 100K、200K、500K 視窗並回報超過該值的用量，自動壓縮都沒有觸發，原因不明。視窗設定的效果以文件為準。

## 摘要請求〔實〕
- 使用會話的模型，附相同的 system prompt、工具清單與完整對話，最後加一則 user 訊息。
- 該訊息要求只回純文字 `<summary>`，不得呼叫工具；分九節：主要要求、技術概念、檔案與程式片段、錯誤與修正、問題處理、所有使用者訊息、待辦、目前工作、下一步。使用者說過的安全限制須逐字保留，並記錄已做的檢查與結果。
- `/compact FOO` 在後面加 `Additional Instructions:` 與 `FOO`。`PreCompact` hook 的純文字也加入。
- CLAUDE.md 的 `# Compact instructions` 一節由摘要指示要求模型遵守，不另外擷取。
- 回覆中的 `<analysis>` 不進入後續對話。模型呼叫工具時不執行。

## 壓縮後的下一次請求

| 內容 | 處理 |
|---|---|
| 開頭 | `This session is being continued from a previous conversation that ran out of context…`、用過的工具名稱、摘要、會話紀錄檔路徑〔實〕 |
| 最近的訊息 | 自動壓縮保留尚未回答的新訊息原文；手動壓縮有時保留最後一則 assistant 回覆，條件未查明〔實〕 |
| 專案根目錄 CLAUDE.md、沒有 `paths` 的規則 | 從磁碟重新載入〔實〕 |
| 有 `paths` 的規則、子目錄 CLAUDE.md | 下次用到時載入〔文〕；實測回合中途壓縮後立即附上先前用過的規則 |
| 讀過或改過的檔案 | 只附路徑，註明 `was read or changed before this conversation was summarized`，不附內容〔實〕；最多五個〔文〕 |
| 用過的技能 | 附回全文並註明不要重新執行；每個前 5,000 token，合計 25,000，最近用過的優先〔文；同一行程內壓縮已實測〕。以 `-p -c` 另開行程執行 `/compact` 時沒有附回〔實〕 |
| 技能清單、環境資訊、git 狀態、system prompt | 重新建立〔文；前兩項已實測〕 |
| 執行中的背景命令 | 繼續執行，附提醒：仍在執行、不要重複啟動〔實〕 |
| plan mode 的計畫 | 從磁碟重新載入〔文〕 |
| `SessionStart`（`compact`）hook 的輸出 | 加入〔實〕 |
| 待辦清單 | 文件沒有列出，未測 |

## 畫面〔實〕
- 進行中：`· Compacting conversation… (3s)`，附 `esc to interrupt`。
- 手動完成：`⎿  Compacted (ctrl+o to see full summary)`；Ctrl+O 顯示 `Compact summary` 與全文。
- 自動完成：不留訊息，直接接著回答。
- 壓縮中輸入的訊息會排隊，完成後送出。
- Esc：取消，對話不變，原輸入（`/compact FOO` 或觸發自動壓縮的訊息）回到輸入框。
- 沒有對話：`Error: No messages to compact`，不送請求。
- 選單說明：`Free up context by summarizing the conversation so far`。

## `-p`〔實〕
- `/compact` 成功：stdout 只有一個空行，結束碼 0；`json` 的 `result` 為空字串。
- `/compact` 失敗：錯誤印在 stdout，結束碼仍為 0，`is_error: false`。
- `stream-json`：`status: "compacting"` → `status: null` 加 `compact_result: "success"` → `compact_boundary`（`trigger`、`pre_tokens`、`post_tokens`、`duration_ms`）→ 摘要訊息。

## 失敗〔實〕
下列情況原對話都不變。

| 情況 | 結果 |
|---|---|
| 摘要請求 5xx | 依一般重試設定重試，之後 `Error during compaction: API Error: 500 …` |
| 摘要請求本身超限 | 丟掉最舊的回合再試，共 3 次請求；仍失敗時 `Compaction failed · conversation could not be reduced below the context limit` |
| 回覆是空的，或只有工具呼叫 | `Error during compaction: …`，不執行工具 |
| 回覆沒有 `<summary>` | 重試一次，仍沒有就用全文 |
| 自動壓縮因 5xx 失敗 | `Prompt is too long · automatic compaction failed: <原因>`；`-p` 結束碼 1 |
| 壓縮後重送仍超限 | `Prompt is too long · compacted as far as it can go, but the request is still about 250k tokens, over the 200k context limit`；結束碼 1 |
| 只有一則使用者訊息就超限 | 不壓縮，說明用量主要來自對話內容或 system prompt 與工具；結束碼 1 |
| 連續三次壓縮後很快又滿 | `Autocompact is thrashing: …`，停止；結束碼 1 |
| 關閉自動壓縮後超限 | 互動 `Context limit reached · /compact or /clear to continue`；`-p` 為 `Prompt is too long`，結束碼 1 |
| `PreCompact` 擋下手動壓縮 | `Compaction blocked by PreCompact hook: [<命令>]: <理由>` |
| `PreCompact` 擋下自動壓縮（用量 990,000） | 不送主請求，`Prompt is too long`，結束碼 1 |

## 會話紀錄與恢復
- 原訊息保留在檔案中，後面加一筆 `system`／`compact_boundary`（`trigger`、`preTokens`、`postTokens`、保留訊息的 ID）與一筆 `isCompactSummary: true` 的摘要〔實〕。
- 恢復時使用最後一次的摘要、當時保留的訊息與之後的訊息〔文〕。
- 子代理也會自動壓縮，紀錄寫在自己的檔案〔文〕。

# 功能需求 (FR)

## 指令
- **FR-310-01 `/compact [指示]`：** 互動模式與 `-p` 都支援，列入指令選單與 `/help`。其後全部文字是指示。模型不能透過 skill 工具呼叫。不觸發 `UserPromptSubmit`。
- **FR-310-02 沒有對話：** 顯示 `Error: No messages to compact`，不送請求。
- **FR-310-03 `-p`：** 輸出與結束碼照上節「`-p`」，包含 `stream-json` 的四個事件。

## 自動壓縮
- **FR-310-04 檢查時機：** 每次送出主請求前都檢查，包含回合中途。工具呼叫與結果必須成對，不得在尚缺結果時壓縮。
- **FR-310-05 用量：** 以最近一次回應的 `usage`（輸入、快取讀取、快取寫入與輸出合計）加上之後新增內容的估算值。端點沒有回報用量時全部估算。
- **FR-310-06 窗口：** 使用模型端點回報的上下文窗口（既有 `model_limits`）。查不到時用 128,000，並在 `/context` 註明是假設值。切換模型後用新模型的窗口。
- **FR-310-07 門檻：** 有效視窗是 REQ-094 設定值與模型窗口中較小者；沒有設定時為模型窗口。用量達到 `max(有效視窗 − 33,000, 有效視窗 × 70%)` 時壓縮（公式為 ommd 自訂：減 33,000 對應 CC 在 1M 時的 967K；70% 供小窗口模型使用）。
- **FR-310-08 上下文超限：** 主請求因上下文超限失敗時，壓縮後重送一次。其他 400 錯誤不觸發。
  - **可辨識樣式：** Anthropic／OpenAI 相容格式（`prompt is too long`、`context_length_exceeded`），**加上 LiteLLM／moda 經 NIM 產生的 `ContextWindowExceededError`**，含變體 `litellm.ContextWindowExceededError`、`litellm.BadRequestError: ContextWindowExceededError`、`Nvidia_nimException … maximum context …`。比對不分大小寫。**（moda 平台需要：moda 端點經 LiteLLM→NIM 回此錯誤，CC 只涵蓋 Anthropic／OpenAI；此為對標 CC 既有例外的延伸，記此理由。）**
  - **判斷用截斷前的完整錯誤本文：** 分類必須以完整回應本文比對，或在截斷前先標記錯誤類別再截斷。`crates/oh-my-moda-model/src/error.rs`（`from_response` 只保留前 200 字的 `snippet`）是本缺口的根因——關鍵字可能落在第 200 字之後，不得只在截斷後的 `snippet` 內比對。同一判斷由 `/goal`（`goal/errors.rs`）共用（FR-310-08a）。
- **FR-310-08a `/goal` 共用判斷（SA-347；與 FR-310-08 同批次、可同 PR）：** `/goal`（`crates/oh-my-moda-agent/src/goal/errors.rs` 的 `classify_error`）判斷上下文超限時，使用與 FR-310-08 相同的完整本文與樣式（含上列 LiteLLM 變體），判為**無法恢復**（`Unrecoverable`），不進入 `GOAL_MAX_RETRIES`（3 次）重試。避免關鍵字被截斷後落入暫時性錯誤、每次重試又超限。
- **FR-310-09 反覆壓縮：** 同一回合內連續三次在壓縮後 3 次主請求內又達門檻時，停止並顯示 CC 的 thrashing 訊息，`-p` 結束碼 1。
- **FR-310-10 關閉：** `autoCompactEnabled: false` 與 `DISABLE_AUTO_COMPACT=1` 關閉自動壓縮與 FR-310-08。`DISABLE_COMPACT=1` 另外關閉 `/compact`。

## 摘要請求
- **FR-310-11 內容：** 使用會話目前的模型與端點，附相同的 system prompt、工具清單與對話，最後加摘要指示。指示用 ommd 自己的文字，至少涵蓋 CC 的九節，並要求逐字保留使用者的安全限制、列出所有使用者訊息、記錄檢查結果、遵守專案指示檔中的壓縮指示。
- **FR-310-12 附加指示：** 依序加入 `/compact` 的指示與 `PreCompact` 的純文字輸出（REQ-309 FR-309-20）。
- **FR-310-13 回覆：** 取 `<summary>` 內容，捨棄 `<analysis>` 與 thinking。工具呼叫一律不執行，也不詢問權限。沒有 `<summary>`、空回覆與只有工具呼叫照上節「失敗」處理。
- **FR-310-14 模型：** 設有備援模型時沿用 REQ-174，但略過窗口較小的模型。用量計入會話成本。
  - 只有摘要請求比較窗口；一般請求的備援行為不變。
  - 窗口小於目前模型的條目不送請求、不列為失敗；相等或較大者保留，順序不變。
  - 任一方窗口未知時以 128,000 計算。全部略過時等同沒有備援，回傳主要模型原本的錯誤。

## 壓縮後的內容
- **FR-310-15 組成：** 下一次請求依上節「壓縮後的下一次請求」組成。摘要開頭說明這是接續的對話，並附會話紀錄檔路徑。
- **FR-310-16 保留的訊息：** 自動壓縮逐字保留尚未回答的使用者訊息；回合中途壓縮時，要求模型接續原工作，不要重新開始。手動壓縮摘要全部對話，不保留尾端（ommd 自訂：CC 的保留條件未查明）。
- **FR-310-17 重新載入：** 專案指示檔、沒有 `paths` 的規則、技能清單、環境資訊與 git 狀態從來源重建。system prompt 依 REQ-155 FR-155-02 重建。路徑規則依 REQ-182 FR-182-11 重置。
- **FR-310-18 檔案：** 附最多五個最近讀過或改過的檔案路徑，不附內容。附回內容是獨立的一則訊息，不併入摘要。壓縮後，編輯前必須先讀檔的檢查重新計算（ommd 目前沒有這項檢查，D-338 未做，待 D-338 完成後適用）。
- **FR-310-19 技能：** 附回用過的技能，每個前 5,000 token，合計上限為 25,000 token 與有效視窗五分之一兩者中較小的，最近用過的優先，並註明不要重新執行。這是 ommd 自訂：視窗小的模型不會因為附回內容再次超限。恢復後的會話也適用（ommd 自訂：CC 另開行程時沒有附回，與文件不符）。
- **FR-310-20 待辦與背景工作：** 附上目前的待辦清單（ommd 自訂）、進行中的計畫與執行中的背景命令及子代理。附回內容是獨立的一則訊息，不併入摘要。背景工作不因壓縮而停止。

## Hook
- **FR-310-21 順序：** `PreCompact`（`manual` 或 `auto`，`custom_instructions` 為 `/compact` 的指示或 `null`）→ 摘要 → `SessionStart`（`source: "compact"`）。壓縮失敗、取消或被擋下時不觸發 `SessionStart`。
- **FR-310-22 擋下：** 手動壓縮顯示 REQ-309 的訊息，不送請求。自動壓縮被擋下時保留完整歷史送出主請求，沿用 REQ-309 FR-309-20；為處理超限錯誤而觸發時，該回合以 `Prompt is too long` 失敗。

## 失敗與取消
- **FR-310-23 不失去對話：** 摘要成功並寫入會話紀錄後才取代歷史。任何失敗、取消或程式中斷都保留原對話。不得退回現行「一行說明取代歷史」的做法。
- **FR-310-24 錯誤：** 重試與訊息照上節「失敗」。手動壓縮失敗後可直接繼續對話。
- **FR-310-25 Esc：** 中止摘要請求，對話不變，原輸入放回輸入框。使用者已輸入其他文字時不覆蓋。Ctrl+C 相同。

## 畫面
- **FR-310-26：** 照上節「畫面」。壓縮期間輸入的訊息依 REQ-308 排隊。

## 會話紀錄與恢復
- **FR-310-27 紀錄：** 原訊息不刪除、不改寫。追加 `compact_boundary`（觸發方式、壓縮前後 token 數、耗時、保留的訊息）與摘要。寫到一半中斷時，恢復以前一個完整狀態為準。
- **FR-310-28 恢復：** `-c`、`--resume`、`/resume`、`--fork-session` 使用最後一次的摘要、當時保留的訊息與之後的訊息，不重新產生摘要。畫面重播依 REQ-010。
- **FR-310-29 取消 32,000 token 預算：** 恢復時不再丟棄最舊的回合，訂正 REQ-010 FR-010-08。歷史超過門檻時改由自動壓縮處理。使用者明確設定預算時仍照設定，並在 stderr 說明省略了幾則。**必須與自動壓縮同批或在其後合入。**
- **FR-310-30 子代理：** 子代理以自己的用量與窗口自動壓縮，紀錄寫入自己的檔案，不影響主對話。
  - **紀錄檔：** `<會話目錄>/<id>/subagents/agent-<子代理 uuid>.jsonl`（目錄 0700、檔案 0600；巢狀子代理共用同一目錄）。`--no-session-persistence` 或無法安全建立時只留在記憶體。
  - **清理：** 保留期清理與 `ommd purge` 只刪自己建立的檔案（purge 另移除目錄內的連結本身）；目錄是連結或屬於他人時不進入、不刪除；不認得的檔案保留並列出；刪除失敗要回報，purge 保留會話紀錄。
  - **壓縮時與主對話的差異：** 不把委派內容放進 auto 模式分類器的使用者脈絡；hook 的 `transcript_path` 不變；不改整個程式的壓縮狀態標籤；不送壓縮事件；壓縮後只附回執行中的命令；超限訊息一律 `Prompt is too long`。

# 與既有 REQ 的核對

| REQ | 結果 |
|---|---|
| REQ-009、REQ-107 | 由本 REQ 取代。AC 中 `--autocompact 50000`、`500`、`1000` 低於 CC 的下限，不再作為驗收依據 |
| REQ-094 | 與現行 CC 文件不符：視窗是「多滿時壓縮」，不是「保留多少」；沒有百分比，也不以 `0` 關閉；預設不是 50%；環境變數是 `CLAUDE_CODE_AUTO_COMPACT_WINDOW`，優先於指令與旗標。訂正內容見 OQ-1 |
| REQ-080 | 一致。`/context` 的窗口大小改用 FR-310-06；批次 1 合入後才可建議 `/compact` |
| REQ-199 | FR-199-06 改用本 REQ 的摘要請求，只換範圍；不得使用現行 `autocompact.rs` 的做法。OQ-3 的答案：等批次 1 |
| REQ-309 | 一致。批次 6 的其餘部分由 FR-310-12、FR-310-21、FR-310-22 完成 |
| REQ-010 | FR-010-08 與 CC 不同，由 FR-310-29 訂正。壓縮點的重播規定可沿用 |
| REQ-155、REQ-182 | 一致 |

# 非功能需求 (NFR)
- **NFR-310-01：** 會話紀錄、除錯紀錄與錯誤訊息不得含金鑰。
- **NFR-310-02：** 摘要請求的 system prompt、工具與歷史前綴與前一次主請求相同，以沿用 prompt cache。
- **NFR-310-03：** 壓縮邏輯放獨立模組，不加入 `loop_.rs`；互動、`-p` 與子代理共用同一實作。

# 驗收條件（可測試）
共同條件：隔離 HOME、本機 stub、假金鑰。stub 可設定模型窗口、每次回應的 `usage`、摘要回覆與錯誤，並記錄所有請求。以窗口 200,000 計，門檻為 167,000。

- **AC-310-01（手動）：** 兩輪對話後 `/compact FOO` → 一次摘要請求，含完整對話、相同模型與工具、`FOO`；下一次請求含摘要，不含第一輪原文。`-p` stdout 為空行，結束碼 0。
- **AC-310-02（沒有對話）：** `/compact` → 顯示 `No messages to compact`，請求數 0。
- **AC-310-03（自動，回合開始）：** 前一次回應用量 166,000 → 不壓縮；168,000 → 先摘要再送主請求，新訊息逐字保留。
- **AC-310-04（自動，回合中途）：** 工具呼叫的回應用量 168,000 → 工具結果之後摘要，再繼續同一回合；所有請求的工具呼叫與結果成對。
- **AC-310-05（窗口）：** 端點回報窗口 1,000,000、用量 168,000 → 不壓縮；用量 968,000 → 壓縮。端點沒有回報窗口 → 以 128,000 計，`/context` 註明假設值。
- **AC-310-06（超限）：** 主請求回 400 `prompt is too long` → 摘要後重送並成功；`context_length_exceeded` 相同；其他 400 → 不摘要。以 stub 回各錯誤本文實測，另加兩例：
  - (a) HTTP 400、`type: invalid_request_error`、本文為 LiteLLM 訊息（如 `litellm.ContextWindowExceededError: ... maximum context ...`）→ 判為超限、摘要後重送並成功。
  - (b) 關鍵字在回應本文第 200 字之後（前面填入無關長字串）→ 仍正確分類為超限並壓縮重送（驗證用完整本文或截斷前標記，不受 `snippet` 200 字上限影響）。
- **AC-310-25（FR-310-08a `/goal`，SA-347）：** `/goal` 執行中主請求回上述任一 LiteLLM 超限訊息（含關鍵字在第 200 字之後）→ 判為無法恢復，清除 goal、印 `Goal cleared after an unrecoverable error`，**不進入 3 次重試**。對照：暫時性錯誤（如 HTTP 503）仍依 `GOAL_MAX_RETRIES` 重試。
- **AC-310-07（重送仍超限）：** 摘要後再回 400 → 顯示 `compacted as far as it can go`，結束碼 1，不再重試。
- **AC-310-08（摘要失敗）：** 分別回 500、空內容、只有工具呼叫 → 顯示對應錯誤，工具沒有執行；下一次請求含完整原歷史。
- **AC-310-09（摘要超限）：** 摘要請求一律回超限 → 共 3 次，每次對話較短，最後顯示 `could not be reduced`，原歷史不變。
- **AC-310-10（格式）：** 沒有 `<summary>` → 重試一次後採用全文；含 `<analysis>` → 後續請求不含該段。
- **AC-310-11（重新載入）：** 壓縮前改寫專案指示檔 → 後續請求為新內容。讀過 7 個檔案 → 只列最近 5 個路徑，沒有檔案內容。
- **AC-310-12（技能、待辦、背景）：** 用過一個技能、有待辦、有背景命令 → 三者都出現在後續請求；背景命令仍在執行。技能超過 5,000 token → 只有開頭。
- **AC-310-13（hook）：** `PreCompact` 輸出 `HKTEXT` → 出現在摘要請求；`SessionStart` 收到 `source: "compact"`，其輸出進入後續請求。摘要失敗 → 沒有 `SessionStart`。
- **AC-310-14（hook 擋下）：** exit 2 → 手動顯示擋下訊息、沒有摘要請求；自動則主請求含完整歷史。
- **AC-310-15（Esc）：** 摘要延遲 8 秒，第 3 秒按 Esc → 2 秒內回到輸入狀態，原輸入在輸入框，會話紀錄沒有壓縮標記，下一次請求含完整歷史。手動與自動各測一次。
- **AC-310-16（畫面）：** 進行中顯示 `Compacting conversation`；完成顯示 `Compacted`；Ctrl+O 可看摘要；壓縮中輸入的訊息在完成後送出一次。
- **AC-310-17（恢復）：** 壓縮後離開，以 `-c` 恢復 → 請求含摘要與之後的訊息，沒有新的摘要請求；原訊息仍在會話紀錄。壓縮兩次 → 使用第二次的摘要。
- **AC-310-18（取消預算）：** 歷史 55,000 token、窗口 200,000，`-c` → 請求含第一則訊息，沒有 `Earlier conversation truncated`。設定 `OMMD_HISTORY_BUDGET=10000` → 仍截斷，stderr 說明省略的則數。
- **AC-310-19（中斷）：** 摘要寫入期間終止行程 → 恢復後對話完整，會話紀錄可讀。
- **AC-310-20（反覆壓縮）：** 每次回應用量都是 168,000 → 第三次壓縮後停止，顯示 thrashing 訊息，結束碼 1。
- **AC-310-21（關閉）：** `autoCompactEnabled: false`、`DISABLE_AUTO_COMPACT=1` → 用量 168,000 不壓縮，`/compact` 可用；`DISABLE_COMPACT=1` → `/compact` 顯示無法使用。
- **AC-310-22（stream-json）：** 事件順序與欄位符合 FR-310-03。
- **AC-310-23（子代理）：** 子代理用量達門檻 → 只壓縮子代理的對話，主對話請求不變。
- **AC-310-24（備援模型與成本）：** 主要模型不可用、備援清單依序為小窗口與同窗口模型 → 摘要請求略過小窗口模型；摘要用量計入會話成本。

# 分批建議

| 批次 | 內容 | 前置 |
|---|---|---|
| 1 | `/compact [指示]`、摘要請求、失敗處理、會話紀錄與恢復：FR-310-01～03、11～13、15～17、23、24、27、28 | 無 |
| 2 | 自動壓縮改用摘要、真實用量與窗口、回合中途、取消 32,000 預算：FR-310-04～07、09、10、29 | 批次 1 |
| 3 | 上下文超限後恢復：FR-310-08 | 批次 2 |
| 4 | 互動畫面、Esc、排隊：FR-310-25、26 | 批次 1 |
| 5 | 檔案、技能、待辦、背景工作、子代理、備援模型：FR-310-14、18～20、30 | 批次 2 |
| 6 | hook 銜接：FR-310-21、22 | 批次 1；REQ-309 批次 1 |
| 7 | REQ-094 訂正（OQ-1） | 批次 2 |

- 批次 1 不含專用畫面，但壓縮期間必須能以 Ctrl+C 中止且不失去對話。
- 批次 2 最重要：現行自動壓縮與恢復預算會讓模型失去先前的要求。
- `/rewind` 的摘要選項（REQ-199）可在批次 1 後開始。

# 不做
- 閒置時壓縮（`idleCompaction`）與背景預先摘要（`precomputeCompactionEnabled`）。
- `PostCompact` hook（REQ-309 已列為後續事件）。
- 雲端會話的視窗設定、子代理 frontmatter 的 `autoCompactWindow`、`CLAUDE_AUTOCOMPACT_PCT_OVERRIDE`。
- CC 的 `auto` 對 1M 模型採 400K：這是依 Anthropic 模型調整的值，不適用 moda 端點的模型。

# 開放問題（PM 已裁決，2026-12-23）
- **裁決：** OQ-1 照 CC 移除百分比與 `0`，設定檔舊值照建議處理。OQ-2 四項全部核准。OQ-3 仍送出主請求，由 API 判定。
- **OQ-1：REQ-094 的百分比與 `0` 是否移除？** CC 現在只接受 100K 以上的 token 數或 `auto`。建議照 CC：指令與旗標拒絕百分比、`0` 與低於 100K 的值；`CLAUDE_CODE_AUTO_COMPACT_WINDOW` 低於 100K 時以 100K 計並警告。設定檔中的舊值不讓啟動失敗：百分比改用 `auto` 並警告；`0` 仍視為關閉，並提示改用 `autoCompactEnabled: false`。預設由 50% 改為模型窗口。
- **OQ-2：「ommd 自訂」項目是否核准？** FR-310-07 的門檻公式、FR-310-16 手動壓縮不保留尾端、FR-310-19 恢復後仍附回技能、FR-310-20 附待辦清單。
- **OQ-3：自動壓縮被 hook 擋下、用量又接近窗口上限時，是否仍送出主請求？** CC 實測直接回 `Prompt is too long`。建議仍送出，由 API 判定，與 REQ-309 FR-309-20 一致；真的超限時結果相同。

# 建議里程碑
v0.12.0，依批次順序。

# 變更紀錄
- 2026-12-31：依 `docs/notes/swe/SA-347.md` 批次 5b、5c，補 FR-310-14（備援窗口比較規則）與 FR-310-30（紀錄檔、清理、子代理差異）。
- 2026-12-23：依 PM 裁決（SA-347）FR-310-08 加入 LiteLLM／moda `ContextWindowExceededError` 變體與「用截斷前完整本文判斷」（error.rs 只留 200 字為根因）；AC-310-06 加兩例；新增 FR-310-08a 與 AC-310-25（`/goal` 共用判斷、超限判為無法恢復、不進 3 次重試）。屬 moda 平台需要的對標例外。
- 2026-12-23：初版（SA，SA-347）。
- 2026-12-23：PM 採用，裁決 OQ-1～3。
