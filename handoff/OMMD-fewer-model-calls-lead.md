# D-336：ommd 系統提示與工具說明：減少模型呼叫（lead 設計單）

**來源：** 使用者 2026-12-30 指示（chat 轉達），已同意派工。swe 用 NIM（`moda`）。
**狀態：** 已登錄為 D-336。**swe 尚不可開工**，等第一階段的研究文件經 lead 審查通過。

## 做法（使用者 2026-12-30 調整，取代原本「直接派 swe」）

1. **研究（sa）：** 研究 Claude Code 的系統提示與各工具說明，範圍不限於省呼叫的幾點。產出 `oh-my-moda/docs/requirements/sa/STUDY-cc-prompt-guidance.md`，逐項列 Claude Code 指引、ommd 現況、建議改法。交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/STUDY-cc-prompt-guidance-sa.md`。
2. **審查（lead）：** 對照自己 session 可見的內容抽查，確認採用項目，並把本單的「範圍」與「測試」改為引用文件的編號。
3. **實作（swe，NIM）：** 只依審查通過的文件實作，排在當時下一個空出的名額，優先於 SA-365 第 2 批。項目多時分批，省呼叫的項目先做。
4. **驗收（lead）：** 依本單「驗收」。

來源限於執行中的 Claude Code session 可見的內容與官方公開文件；ommd 的文字用自己的寫法。下面的對照表與範圍是 lead 的初稿，供 sa 參考，以研究文件為準。

## 依據

lead 以 `~/.moda/sessions` 近 7 天 530 個會話核對（2026-12-30）：

| 指標 | 數值 |
|---|---|
| 有工具呼叫的回應 | 10,204 |
| 一次回應呼叫多個工具 | 831（8.1%） |
| 整次回應只有 todowrite | 517（todowrite 共 1,063 次） |
| 讀檔有指定 `limit` 時的中位數 | 25 行（1,028 次；另有 1,799 次沒有指定） |
| 含 git 的 bash 呼叫 | 1,452 |
| Edit 失敗 | 314／2,424（13.0%） |

todowrite 至少 120 次失敗，最多的是 `mark_complete` 沒帶 `id`（62 次）與缺少 `operation`（22 次）。

## 對照 Claude Code（使用者 2026-12-30 補充：「參考 claude code 的 promot」）

基準：lead 執行中的 Claude Code session 看得到的系統提示與工具說明。下表是重點摘要，ommd 用自己的文字寫，不照抄。原指示與 Claude Code 衝突時以 Claude Code 為準。

| # | Claude Code 指引（摘要） | ommd 現況 | 改法 |
|---|---|---|---|
| a | 互不相依的工具呼叫全部放在同一次回應；需要前一個結果的才等 | 沒有 | 系統提示新增 |
| b | 有合適的專用工具時，優先於 shell 指令 | 只寫在 read／grep／glob／write／edit 各自的說明，系統提示沒有 | 系統提示新增一句；各工具說明不變 |
| c | Read 預設讀整檔（有單次上限）；已知需要哪一段時才只讀那一段 | 說明有「預設讀整檔」，沒有說何時指定範圍 | 改 read 說明 |
| c2 | 剛編輯過的檔不必重讀來確認，編輯失敗時工具會回報錯誤 | 沒有 | 改 read 說明 |
| d | 資訊足夠就動手；不重推對話中已確認的事，不重新討論使用者已決定的事 | 沒有 | 系統提示新增 |
| e | 待辦工具只用於複雜的多步驟任務 | 只說明功能，沒說何時使用 | 改 todowrite 說明 |

- e 的限制：lead 這個 session 沒有提供待辦工具，看不到它的說明全文；此列依使用者指示的要點，swe 不要宣稱是逐字對照的結果。
- **與原指示的差異：**
  - 原 (4)「git 查詢併成一個指令」：可見的 Claude Code 指引沒有這項要求，git 查詢適用 a（分開呼叫、同一次回應送出）。改為依 a，不要求用 `&&` 串接。
  - 原 (3)「不切 20～30 行小段」：改為 c 的寫法，不寫行數限制。

## 範圍（初稿；研究文件通過後更新）

1. `crates/oh-my-moda-agent/src/core_system_prompt.rs`：在 Proactivity 之前加一段（a、b、d）：

   ```text
   Working efficiently:
   - Send tool calls that do not depend on each other together in one response: file reads,
     searches, and git queries such as status, diff, and log. Wait for a result only when a
     later call needs it.
   - When a dedicated tool fits the job, use it instead of a shell command.
   - Once you know enough to act, act. Do not work out again what the conversation has already
     established, or reopen a decision the user has made.
   ```

   「先確認才能刪除資料或改動共用系統」的既有段落不變，仍然優先。
2. `crates/oh-my-moda-agent/src/tool/read.rs` 的 `description()`（c、c2）：保留既有內容，加上「已知需要哪一段時才指定 offset 與 limit，否則讀整檔」與「剛用 edit 或 write 改過的檔不必重讀來確認，失敗時工具會回報」。
3. `crates/oh-my-moda-agent/src/tool/todo.rs` 的 `description()`（e），改為下列意思（英文）：
   - 只用於複雜的多步驟任務；單一步驟、簡單修改或純問答不要使用。
   - 更新清單的呼叫與下一步的工具呼叫放在同一次回應；一次建立多項時也在同一次回應送出。
   - `operation` 每次都要帶；`mark_complete`、`remove` 要帶 `create` 結果中的 `id`。
   - 同檔 `input_schema` 的四段說明改為英文，意思不變；`required`、`enum` 與執行邏輯都不改。
4. 說明文字與標記不得含內部單號（例如 `REQ-241`）；系統提示既有段落的文字不改。

## 不在範圍

- Edit 錯誤訊息列出各處行號：D-335（PR #1044）已完成。
- todowrite 改為一次更新整份清單、可改為進行中：屬 SA-195。現在一次呼叫只能處理一項，本單只能讓多個呼叫併在同一次回應；todowrite 的呼叫「次數」不一定下降。

## 測試

- `core_system_prompt/tests.rs`：新段落的三點各一個斷言；既有斷言不改。
- `tool/todo/tests.rs`、`tool/read` 的單元測試：說明含上述重點，且不含 `REQ-`。
- 先以 `rg` 找出斷言系統提示或工具說明全文、長度的既有測試（例如 `context` 相關），再改字。

## 驗收（lead 執行，候選版部署後）

- 同一模型、同一批 6 個任務（讀程式回答 2、小修改 2、跨檔修改 2），改前與改後執行檔各跑 3 次；每次用新的沙盒與相同的起始 commit。
- 以 `docs/notes/model-call-stat.py`（由 `/tmp/lead-336p/stat.py` 整理，swe 一併提交）比較：每個任務的回應次數、一次回應多工具的比例、只有 todowrite 的回應數、Edit 失敗率；同時記錄任務是否完成。
- 通過條件：每任務回應次數的中位數下降，一次回應多工具的比例上升，任務完成數與 Edit 失敗率沒有變差。沒有達到就照實回報，不只看文字是否已加上。
- 候選版也含其他改動，報告要列出兩個執行檔的 commit。

## Reply

### D-336

缺陷代號：D-336。標題：ommd 系統提示與工具說明：減少模型呼叫。狀態 Pending、High、負責 lead。設計單：本檔（handoff/OMMD-fewer-model-calls-lead.md）。範圍：互不相依的呼叫（含 git 查詢）同一次回應送出、專用工具優先於 shell、read 預設讀整檔且編輯後不必重讀、資訊足夠就動手、todowrite 只用於複雜多步驟任務；不含 D-335 的 Edit 項目與 SA-195 清單更新；提示文字參考 Claude Code，衝突時以 Claude Code 為準；排在下一個空出的 swe 名額，優先於 SA-365 第 2 批；請勿另派。REQ-237 需由 sa 補對應條文。已登錄至 backlog D-336 列。
