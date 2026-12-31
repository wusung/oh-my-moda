# REQ-109：Interrupt hook

**狀態：** 已採用（PM，2026-12-23，D-188），OQ-1、OQ-3 已核准；同日依 PM 裁決改兩處，見變更紀錄。初版任務 SA-118。
**相關：** REQ-004（hooks、逾時）、REQ-036／REQ-062（背景工作階段）、REQ-293（資料夾信任）。

# 功能描述
新增 `Interrupt` hook event：當一個進行中的 turn 被中斷時觸發，並在事件 payload 中標明是由「人」、「另一個 session」或「系統」停止。此事件讓自動化流程能區分使用者主動中止、跨 session 的停止操作，以及系統限制／逾時／安全機制造成的中斷，並據此採取不同處置（例如保留 partial diff、通知、清理背景工作或重試）。

# Claude Code 行為（含來源）
**文件（2026-12-23 取得）：** https://code.claude.com/docs/en/hooks 「Interrupt」「Matcher patterns」「Timeouts」；2.1.335 起提供。

| 欄位 | 值 | 時機 |
|---|---|---|
| `source` | `user` | 人停止 turn，或要求沒有說明是誰送的 |
| | `session` | 另一個 session 的 Claude 停止 turn |
| | `system` | hook、plugin、權限檢查或服務停止 turn |
| `reason` | `stop` | Esc、Ctrl+C，或工作中收到停止要求 |
| | `permission_denied` | 拒絕使 turn 結束，包括在權限提示按 Esc |
| | `rewind` | 回到先前訊息，或在 Claude 拒答後編輯提示 |
| | `other` | 其他 |
| `via`（選填） | `terminal` | 來自該 session 自己的終端 |
| | `client` | 來自 app 或服務的要求 |

- `matcher` 比對 `source`。只含英數字、`_`、`-`、空白、`,`、`|` 時是完整比對的清單；含其他字元時是不錨定的正規表示式；`*`、空字串或省略為全部符合。
- 除 `terminalSequence` 外，忽略 hook 的輸出與結束碼。忽略 `async`、`asyncRewake`。
- 預設逾時 30 秒。hook 執行期間可以送出下一句。
- Claude Code 結束中不執行；以 Ctrl+Enter 送出排隊訊息而中斷時也不執行。只限主對話。

**實測（CC 2.1.356，2026-12-23，隔離 HOME、假金鑰、本機 stub）：**

| # | 情境 | 結果 |
|---|---|---|
| I1 | 回應中或 Bash 執行中按 Esc、Ctrl+C | `user`、`stop`、`terminal`；Stop hook 不執行 |
| I2 | 權限提示按 Esc 或選 No | `user`、`permission_denied`、`terminal` |
| I3 | PermissionRequest hook 回 `interrupt: true` | `system`、`permission_denied`，沒有 `via` |
| I4 | PreToolUse hook 回 `continue: false` | 不執行 |
| I5 | `-p` 收到 SIGINT 或 SIGTERM | 不執行 |
| I6 | turn 進行中，從 shell 執行 `claude stop <id>` 停止 `--bg` 工作 | 不執行，工作直接結束 |
| I7 | matcher `user`、`user\|system`、`user, system`、`^us`、`*`、空字串 | 執行 |
| I8 | matcher `us`、`User`、`person`、`session`、`[`（按 Esc） | 不執行 |
| I9 | hook 以 2 結束並寫 stdout、stderr | 中斷照常，畫面不顯示 hook 的輸出或錯誤 |
| I10 | hook 執行 7 秒，期間送出下一句 | 約 2 秒後就送給模型，不等 hook；hook 跑完 |

未測：由另一個 session 的 Claude 停止（`session`）、`rewind`、`client`，以文件為準。

# 現況（ommd）
qa 實測 v0.9.0-rc.9（`docs/acceptance/SA-118.md`）與讀碼：
- `source` 是物件，例如 `{"type":"person","channel":"keyboard"}`；沒有 `reason`、`via`。
- `matcher` 被忽略，每一組 Interrupt hook 都會執行（`interrupt.rs` 的 `run_interrupt`）。
- `ommd stop <id>` 停止 `--bg` 工作時，來源是 `system`／`shutdown`：背景工作 id 與 turn 登記的 session id 對不上，之後的 SIGTERM 先被看到。
- SIGTERM 與 `-p` 的 SIGINT 都會執行 hook；hook 跑完前不處理下一句。

# 使用者故事
作為建置在 oh-my-moda 上的自動化流程維護者，我希望在 turn 被中斷時收到帶有「誰觸發中斷」的 hook 事件，以便在人類按 Esc、另一個 session 停止背景工作、或系統因限制中止時，能分別採取正確的清理、記錄與重試策略，而不是把所有中斷都當成一般失敗。

# 功能需求 (FR)
**事件**
- FR-109-01：提供 hook event `Interrupt`，可在 hooks 設定中註冊，支援 ommd 其他事件已支援的 hook 類型。
- FR-109-02：主對話進行中的 turn 被中斷時觸發，每次中斷恰好一次。正常完成、尚未開始的輸入、子代理自己的結束都不觸發。被中斷的 turn 不執行 Stop hook。
- FR-109-03：payload 的 `source` 是字串 `user`、`session`、`system` 之一；`reason` 是字串 `stop`、`permission_denied`、`rewind`、`other` 之一，兩者必有。`via` 選填，值為 `terminal` 或 `client`，不適用時不輸出該欄位。`hook_event_name`、`session_id`、`cwd`、`scratchpad_dir` 不變。
- FR-109-04：各種中斷的值如下。

| 中斷方式 | `source` | `reason` | `via` | ommd 自訂欄位 |
|---|---|---|---|---|
| 互動模式按 Esc 或 Ctrl+C（SIGINT） | `user` | `stop` | `terminal` | — |
| 權限提示中按 Ctrl+C 而結束 turn | `user` | `permission_denied` | `terminal` | — |
| `ommd stop <id>` 停止互動 session 的 turn，要求方有 `OMMD_SESSION_ID` | `session` | `stop` | — | `ommd_source_session` |
| 同上，要求方沒有 `OMMD_SESSION_ID`（或為空） | `user` | `stop` | — | — |
| `ommd stop`、`ommd respawn` 停止 `--bg` 工作 | 不觸發 | | | |
| 超過 `OMMD_TURN_TIMEOUT_SECS`（含 `-p`） | `system` | `other` | — | `ommd_reason: "timeout"` |
| 日後的權限 hook 以 `interrupt` 結束 turn | `system` | `permission_denied` | — | — |

  - 在權限提示選 `No`／回答 `n`：中斷回合並觸發，`source: "user"`、`reason: "permission_denied"`、`via: "terminal"`（依 REQ-316 AC-316-24；PM 2027-01-01）。
  - `rewind`、`client` 目前沒有對應的操作，不得輸出；保留值域供日後使用。

**ommd 自訂值**
- FR-109-05：`ommd_source_session`（ommd 自訂）是要求方的 session id，取自 `OMMD_SESSION_ID`。只在 `source` 為 `session` 時輸出，不得偽造；取不到時 `source` 為 `user`，不輸出本欄位，也不再使用 `"unknown"`。
- FR-109-06：`ommd_reason`（ommd 自訂）是系統原因，目前只有 `"timeout"`，只在 `source` 為 `system` 時輸出。自訂欄位一律以 `ommd_` 開頭，避免與 CC 日後的欄位相撞。舊值的處置：

| 舊格式 | 新格式 |
|---|---|
| `source.type: "person"` | `source: "user"` |
| `source.channel`（`keyboard`、`signal`） | 移除，改看 `via: "terminal"` |
| `source.type: "session"`、`source.source_session` | `source: "session"`、`ommd_source_session` |
| `source.type: "session"`、`source.source_session: "unknown"` | `source: "user"`，沒有 `ommd_source_session` |
| `source.type: "system"`、`source.reason: "timeout"` | `source: "system"`、`reason: "other"`、`ommd_reason: "timeout"` |
| `source.type: "system"`、`source.reason: "shutdown"` | 不再觸發（FR-109-10） |

**執行**
- FR-109-07：hook 不改變中斷結果，忽略輸出與結束碼。失敗、逾時與非 0 結束碼只寫入 debug log，畫面不顯示（對標 I9）。
- FR-109-08：`ommd hooks`、`docs/usage.md` 列出 `Interrupt`、FR-109-04 的表、JSON 範例、matcher 用法，以及與 Stop 的差異。
- FR-109-09：`matcher` 比對 `source`，規則同 CC（見上）。無效的正規表示式不執行該組，並警告一次。
- FR-109-10：ommd 結束中不執行：
  - 收到 SIGTERM 或 SIGHUP；
  - `-p` 收到 SIGINT；
  - `ommd stop` 或 `ommd respawn` 停止 `--bg` 工作（對標 I6），不論 `<id>` 是背景工作 id、其前綴或 turn 的 session id。不得先送停止要求而觸發 hook。
  - 執行 hook 期間收到這些訊號時，終止 hook 子程序樹並照常結束。
- FR-109-12：預設逾時 30 秒，hook 的 `timeout` 可覆寫（D-112，已實作）。`async`、`asyncRewake` 對本事件無效。
- FR-109-13：互動模式中，hook 執行期間可以送出下一句，不等 hook 結束（對標 I10）。

**相容**
- FR-109-14：不提供舊格式的開關，也不同時輸出兩種格式：`source` 無法同時是字串與物件，而且照 CC 文件寫的 hook 在舊格式下會失效。相容做法：
  - changelog 的不相容變更列出 FR-109-06 的對照表，以及新舊版都能用的寫法：
    `jq -r '.source | if type == "object" then (if .type == "person" then "user" else .type end) else . end'`
  - `matcher` 是完整比對清單，且含 `user`、`session`、`system` 以外的值（例如 `person`）時，載入設定時警告一次，指出該值與可用的值；`person` 另提示改用 `user`。該組其餘的值照常比對。

# 非功能需求
- NFR-109-01：turn 的停止與子程序清理先於 hook 完成，不受 hook 影響。
- NFR-109-02：payload 不含提示、檔案內容、token 或其他敏感內容。
- NFR-109-03：日後只新增欄位，不改既有欄位的型別與值。
- NFR-109-04：`Interrupt` 事件可在 debug log 中以單一類別檢索。

# 驗收條件（可測試）
共同條件：隔離 HOME、本機 stub、假金鑰；hook 把 stdin 寫入檔案；確認 stub 已收到請求才中斷。「值為」指 JSON 欄位完全相等，未列出的 `via`、`ommd_*` 欄位不得存在。

- AC-109-01：互動模式，在回應中與 Bash 執行中各按 Esc、Ctrl+C，共 4 例：hook 各執行 1 次，`source: "user"`、`reason: "stop"`、`via: "terminal"`；Stop hook 執行 0 次。
- AC-109-02：由 `ommd stop` 停止：
  - (a) 另一個 ommd session 停止互動 session 的 turn：hook 執行 1 次，`source: "session"`、`reason: "stop"`，`ommd_source_session` 等於要求方的 session id；
  - (b) 由沒有 `OMMD_SESSION_ID` 的 shell 停止互動 session 的 turn：hook 執行 1 次，`source: "user"`、`reason: "stop"`；
  - (c) turn 進行中的 `--bg` 工作，分別由另一個 ommd session 與 shell，以印出的 id、其前綴、turn 的 session id 停止：hook 執行 0 次，工作狀態為 `stopped`，沒有殘留子程序；每例重複 10 次；
  - (d) 沒有進行中 turn 的 `--bg` 工作：同 (c)，但只用印出的 id 與其前綴（沒有進行中的 turn 就沒有 turn 的 session id；PM 2027-01-01）；
  - (e) 對 turn 進行中的 `--bg` 工作執行 `ommd respawn`：hook 執行 0 次，舊的子程序沒有殘留，工作重新啟動。
- AC-109-03：`OMMD_TURN_TIMEOUT_SECS=4`，互動模式與 `-p` 各一例：`source: "system"`、`reason: "other"`、`ommd_reason: "timeout"`。
- AC-109-04：正常完成的 turn、停在提示列時的 `ommd stop`：hook 都執行 0 次。權限提示回答 `n` 依 FR-109-04 觸發 1 次（PM 2027-01-01）。
- AC-109-05：hook 分別以 1、2 結束，並寫 stdout 與 stderr：turn 維持中斷，子程序已清理，下一句可用，畫面沒有 hook 的輸出或警告；開啟 debug log 時有失敗紀錄。
- AC-109-06：`ommd hooks` 與 `docs/usage.md` 都有 FR-109-04 的值與 JSON 範例，且沒有 `person`、`channel` 的舊格式（遷移說明除外）。
- AC-109-07：按 Esc，matcher 為 `user`、`user|system`、`user, system`、`^us`、`*`、空字串、省略時執行；為 `us`、`User`、`session` 時不執行；為 `[` 時不執行並有一次警告。
- AC-109-08：matcher 為 `person`：載入時警告，內容含 `person` 與 `user`；按 Esc 時不執行。`person|user`：有警告，按 Esc 時執行。
- AC-109-09：turn 進行中送 SIGTERM（互動、`-p`）、SIGHUP（互動）、SIGINT（`-p`）：hook 都執行 0 次，行程結束，沒有殘留子程序。
- AC-109-12：hook 執行 `sleep 7`，按 Esc 後 1 秒送出下一句：stub 在 hook 結束前收到該句，hook 仍跑完。
- AC-109-13：權限提示出現時按 Ctrl+C：`source: "user"`、`reason: "permission_denied"`、`via: "terminal"`，工具沒有執行。
- AC-109-14：FR-109-14 的 `jq` 指令，對舊格式的三種來源與新格式的三種來源都輸出 `user`、`session`、`system`。
- AC-109-15：從 CC 文件複製的範例設定（matcher `user`，`jq -c '{source, reason}'`）不經修改，按 Esc 後輸出 `{"source":"user","reason":"stop"}`。

# 與 Claude Code 的差異
- `ommd_source_session`、`ommd_reason` 是 ommd 自訂欄位，CC 沒有。
- turn 逾時是 ommd 自有功能。

# 不在範圍
- `transcript_path`、`permission_mode`、`prompt_id` 等共用欄位：本 REQ 不定義。ommd 現況（2026-12-31）：部分事件已有 `transcript_path`、`permission_mode`（如 `oh-my-moda-hooks/src/hook/post_tool.rs:129-135`、`hook/user_prompt.rs:139-142`）；`Interrupt` 兩者都沒有（`oh-my-moda-hooks/src/interrupt.rs:95-101`，只有 `source` 相關欄位、`hook_event_name`、`session_id`、`cwd`、`scratchpad_dir`）；`prompt_id` 在 hooks crate 沒有出現。
- `terminalSequence`（REQ-185）。
- 其他事件的 matcher 規則。

# 相依
- REQ-004-hooks（hooks 系統基礎能力）
- REQ-030-hooks（hooks 與系統提示詞／事件整合）
- REQ-003-slash-commands（若以斜線命令或設定檔註冊 hooks 的呈現層）
- 背景／遠端 session 停止語義：REQ-062-background-session-commands、REQ-084-agent-view（如已實作）

# 建議里程碑
開放線 v0.11.0，Medium，M（D-188）。可分兩個 PR：第一個做 payload、matcher、結束中不執行（含停止背景工作）與相容（FR-109-03～10、14）；第二個做 hook 執行期間可送出下一句（FR-109-13）。

# 已裁決（PM，2026-12-23）
- OQ-1：核准 `ommd_source_session`、`ommd_reason`。
- OQ-2：取消。停止 `--bg` 工作不執行 hook，不需要等待上限。
- OQ-3：核准直接改用新格式，不提供開關。

# 已解決的開放問題
- 欄位名稱：CC 已公布，見上表。
- 與 Stop 的順序：被中斷的 turn 不執行 Stop（I1）。
- `system` 的原因分類：CC 只有 `permission_denied` 與 `other`，細節放 `ommd_reason`。
- 停止背景工作：不執行 hook，照 CC 實測 I6（PM，2026-12-23）。

# 變更紀錄
- 2026-12-23：PM 採用（7b6ee35ee）並裁決兩處改照 CC：停止 `--bg` 工作不執行 hook；要求方不明時 `source` 為 `user`。刪除 FR-109-11、AC-109-10，AC-109-11 併入 AC-109-02；編號不重用。
- 2026-12-23：依 CC 現行文件與 2.1.356 實測修訂（SA，D-188）：payload 對齊、matcher、結束中不執行、`ommd stop` 停止背景工作、舊格式對應；FR-109-03～08 改寫，新增 FR-109-09～14、AC-109-07～15。
- 2026-12-05：初版（SA-118）。
- 2026-12-31：「不在範圍」的共用欄位現況已過時，改依 main 程式（SA）。

## CC 2.1.358 實測：`Interrupt` hook 執行中離開或再次中斷（sa 2027-01-01，D-188，`docs/architecture/D-188/`）

hook 為睡 9 秒的命令並攔截 `TERM`。

| 情境 | 結果 |
|---|---|
| 中斷後不動作 | hook 跑完 |
| 中斷後約 2 秒打 `/exit`、按兩次 Ctrl+D、按兩次 Ctrl+C | hook 收到 `TERM`，CC 結束 |
| 第一個 hook 未結束又中斷一次 | 兩個 hook 並行，都跑完 |
| 回應中未中斷直接打 `/exit` | 不觸發 `Interrupt` hook |
