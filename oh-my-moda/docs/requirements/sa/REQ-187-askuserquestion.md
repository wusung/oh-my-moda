# 功能說明

Claude Code 提供內建 **`AskUserQuestion` 工具**：模型在需要決策或釐清時，向使用者提出**複選題形式的選擇題**；使用者以選項作答，或以輸入的方式自填（`Other` 列／輸入框附註）。問題預設永久等待不逾時；使用者不回答時，Claude 會阻塞於該回合。

Claude Code 行為要點（【來源: https://code.claude.com/docs/en/tools-reference（2026-12-05 讀取）】）：

- 權限：`Permission required: No`（與 Read/Grep/Glob 同類）。
- 回答方式：選選項，或透過 `Other` 列／notes 欄位自行輸入。
- **題目逾時**：`askUserQuestionTimeout` 設定（`60s`／`5m`／`10m`；亦可自 `/config` 的 **Question auto-continue timeout** 列設定）可讓無人回答的問題逾時自動結束：題目關閉、自動提交使用者已勾選的選項，並告知模型使用者可能不在鍵盤前，模型可自行判斷繼續並於稍後再問。最後 20 秒顯示倒數；任意鍵按下即重設計時；終端視窗聚焦時倒數不計時。
- **例外**：background session、screen reader mode、Remote Control 連線中的 session，`AskUserQuestion` 問題一律等待回答（逾時不生效）；逾時僅適用 AskUserQuestion 的選擇題。
- settings 位置：`askUserQuestionTimeout` 為 **User 或 managed** scope（`~/.claude/settings.json` 或 managed settings），不含 project/local【來源: https://code.claude.com/docs/en/settings-reference（2026-12-05 讀取）】。

ommd 現況：`permission_rules.rs` 的 `KNOWN_TOOLS` 已保留 `askuserquestion` token，但**無此工具、無 TUI 問題卡、無逾時機制**；`-p`（非互動）模式沒有回答問題的管道。

**2026-12-31 更新（上段為初版狀態）：** main 仍沒有此工具；第 1 段在分支 `SA-187-swe-20262780`（PR #1106，`cc17f7d53`），尚未合入。第 1 段未做：`askUserQuestionTimeout`、子代理提問、notes、選項預覽；`-p` 一律不提供，有 `--permission-prompt-tool` 時也不提供（與 CC 的差距）。

本 REQ 規格化 ommd 對齊：內建 `AskUserQuestion` 工具、TUI 互動問題卡、`askUserQuestionTimeout` 逾時自動繼續。

# 使用者故事

作為 ommd 使用者，當 ommd 在執行中需要我做選擇（例如「要跑哪組測試？」「用 A 還是 B 方案？」）時，我希望直接在終端用方向鍵／數字選擇回答，而不是模型自行猜測；若我暫時離開，我希望題目在設定的逾時後用已選項繼續，不會讓 session 永遠卡住。

# 功能需求 (FR)

- FR-187-01（工具定義）：新增內建 `AskUserQuestion` 工具（`crates/oh-my-moda-agent/src/tool/askuserquestion.rs`）。輸入 schema（對齊 CC 可觀察行為；確切欄位名見 OQ-1）：`questions`（1..N 題），每題：`question`（題幹）、`header`（短標籤，建議 ≤12 字元）、`options`（2–4 個；各 `label`＋`description`）、`multiSelect`（bool，預設 false）。單次呼叫可含多題，全部回答後一次回傳。
- FR-187-02（TUI 呈現）：問題卡顯示：header 標籤、題幹、選項清單（編號＋label＋description）、multiSelect 模式的已選標記、`Other`（自填）列、optional notes 欄位。鍵盤操作：↑/↓ 移動、數字鍵直選、Space 切換（multiSelect）、Enter 確認；任意鍵重設逾時倒數（見 FR-187-05）。
- FR-187-03（結果格式）：`tool_result` 為純文字，不是 JSON，格式照 CC 2.1.357 實測（`docs/architecture/SA-187/cc-2.1.357-screens.txt`）：`Your questions have been answered: "<題目>"="<答案>", …. You can now continue with these answers in mind.`；有自填文字時為 `The user answered: …. Read the answers carefully — …`；沒有任何答案時為 `The user did not answer the questions.`。多選依選項順序以 `, ` 連接，自填在最後；沒作答的題目不列出。
- FR-187-04（Other／notes）：每題固定提供 `Other` 入口；選擇後進入自由輸入。notes 只在有選項 preview 時出現（CC 2.1.358 實測）；本 REQ 不做 preview，故不提供 notes（PM 2027-01-01）。
- FR-187-05（逾時自動繼續）：未設定 `askUserQuestionTimeout` → 永久等待。設定且為 `60s`／`5m`／`10m` → 自題目出現起計時；最後 20 秒顯示倒數；任意鍵重設；終端聚焦時倒數暫停（依終端送出的焦點事件；收不到事件就照常倒數，不需偵測支援與否、不另寫 log，PM 2027-01-01）；逾時 → 以已勾選選項自動提交，結果為純文字、`is_error: false`，無 `timed_out` 欄位：`No response after <時間> — the user may be away from keyboard. Proceed using your best judgment …`；有已選項時另起段 `Before going idle the user had selected: "<題>"="<選項>".`（照 CC 2.1.358，全文見末節）。
- FR-187-06（scope）：`askUserQuestionTimeout` 僅接受 user 層（ommd 對應的 user settings 檔）、`--settings` 與 managed 層（優先序 managed＞`--settings`＞user；值 `60s`／`5m`／`10m`／`never`）；project／local 層出現此鍵 → 忽略並 log 一筆；值不在白名單 → 忽略並 log（見 OQ-6）。
- FR-187-07（例外情境）：background session／screen reader mode／Remote Control（ommd 未支援者）→ 逾時不生效、問題永久等待；ommd v1 無此模式時以 TUI 單一路徑實作 FR-187-05。
- FR-187-08（非互動模式）：`-p` 沒有權限詢問承接者（permission host，如 `--permission-prompt-tool`）時不提供此工具；模型硬呼叫時回 `No such tool available`。有承接者時 CC 會提供（https://code.claude.com/docs/en/hooks ，2026-12-31 讀取），ommd 尚未支援。`--interactive` 但 stdin 或 stdout 不是終端時，工具回錯誤 `AskUserQuestion requires an interactive terminal`。
- FR-187-09（權限）：`AskUserQuestion` 免權限提示（read 類語意）；`KNOWN_TOOLS` 既有 `askuserquestion` 保留；`deny` 規則可整體停用（REQ-116／REQ-153 語意一致）。
- FR-187-10（subagent）：子代理不提供此工具，即使 `tools` 欄位列出也移除（https://code.claude.com/docs/en/sub-agents 「Available tools」，2026-12-31 讀取）。
- FR-187-13（輸入檢查）：`header`、`description` 必須是字串，空白可接受（CC 是否接受：未查到實測）；題目與選項 `label` 不得空白。`multiSelect` 省略時為 `false`，不是布林時回錯誤（依 CC 2.1.357 參數定義 `docs/architecture/SA-187/cc-2.1.357-schema.json` 的 `boolean`）。
- FR-187-11（hooks）：`PreToolUse` matcher 可匹配 `AskUserQuestion`（沿用現有 hook 機制，無新事件）；`Notification`（REQ-185）v1 不新增 question 類型（見 OQ-5）。
- FR-187-12（中斷語意）：問題卡顯示中收到 Esc/Ctrl-C → 對齊 ommd 現行中斷語意（預設中止當前 turn；確切 mapping 見 OQ-3），不得讓 session 卡死或進入不可恢復狀態。

# 非功能需求

- NFR-187-01：不破壞對話流——pending 問題期間，渲染不閃爍、不遺失已輸入內容；答完後 TUI 狀態（status line、計畫等）完整恢復。
- NFR-187-02：無障礙——選項清單全鍵盤可操作；多行題幹換行正確；視窗過小時可滾動。
- NFR-187-03：效能——問題卡渲染 < 16ms；倒數計時不引入額外輪詢執行緒風暴（沿用 TUI event loop）。
- NFR-187-04：不新增重依賴——沿用現有 TUI 棧（ratatui/crossterm 或 ommd 現用元件）。
- NFR-187-05：逾時預設關閉——未設定 `askUserQuestionTimeout` 時行為與永久等待一致（fail-safe，不擅自替使用者作答）。

# 非目標（本 REQ 不做）

- 結構化輸入（日期、檔案選擇器、數字步進）；選項 `preview`（並排預覽 mockup/code，見 OQ-2）；圖片選項。
- MCP elicitation（屬 MCP REQ-005 範圍）；`AskUserQuestion` 以外的互動式問題形態。
- 問題歷史回看、問題持久化跨 session。
- `-p` 模式的自動回答策略（如預設答案檔）——不做；`-p` 一律回 error result。

# 驗收條件（可測試）

- AC-187-01：模型呼叫 `AskUserQuestion`（2 題，其一 multiSelect 3 選項）→ TUI 顯示問題卡；以鍵盤完成作答 → 模型收到 FR-187-03 的純文字，含兩題題目與所選 label，多選題的多個 label 以 `, ` 連接。
- AC-187-02：未設定 `askUserQuestionTimeout` → 等待 ≥120 秒問題仍存在且未自動作答。
- AC-187-03：user 層設 `"askUserQuestionTimeout": "60s"` → 20 秒倒數於最後 20 秒顯示；按任意鍵重設倒數；60 秒無輸入 → 以「已勾選項」自動提交，tool_result 為 FR-187-05 的純文字（有已選時含 `had selected` 段）；回合繼續（模型收到結果）。`--settings` 設定同樣生效。
- AC-187-04：project 層設 `askUserQuestionTimeout` → 設定被忽略並寫入 debug log；行為同未設定（永久等待）。
- AC-187-05：無效值（`"askUserQuestionTimeout": "7x"`）→ 忽略＋log；行為同未設定。
- AC-187-06：`-p`（無 `--permission-prompt-tool`）→ 請求的 `tools` 不含 `AskUserQuestion`（對照：互動模式含有）；模型硬呼叫 → `No such tool available`，30 秒內結束、無 panic。
- AC-187-07：`permission.deny` 加入 `AskUserQuestion` → 呼叫被拒（沿用 deny 路徑）；未 deny → 無 permission prompt。
- AC-187-08：選 `Other` 並輸入自由文字 → `tool_result` 以 `The user answered:` 開頭且含該文字。notes 尚未實作，做到時補驗。
- AC-187-09：子代理的請求 `tools` 不含 `AskUserQuestion`（對照：主會話含有）；子代理定義的 `tools` 明列它時仍不含。
- AC-187-12：`header`、`description` 為空字串 → 問題卡照常顯示；`multiSelect: "true"` → 回錯誤、不顯示問題卡（對照：`true` 顯示多選）。
- AC-187-10：問題卡連續出現 3 次（多輪）→ 每次皆可正常作答；前次 pending 狀態不殘留（計時器、焦點）。
- AC-187-11：`OMD_DEBUG` 開啟時，逾時自動提交寫出一行 log（含題數、已選數）；無金鑰/題目內容以外的敏感資料。

# 開放問題

- OQ-1（已解決）：工具說明與參數定義逐字照 CC 2.1.357（`docs/architecture/SA-187/cc-2.1.357-schema.json`）。
- OQ-2【PM】：選項 `preview` 欄位（並排預覽）是否納入 v1？建議排除（TUI 寬度與實作成本）。
- OQ-3【Lead】：問題卡期間 Esc / Ctrl-C / Ctrl-C×2 的語意——建議對齊 ommd 現行中斷語意（Esc＝中止當前工具並回到輸入、Ctrl-C 沿用現行）；待 Lead 裁決。
- OQ-4（已裁決，lead）：子代理不提供此工具，見 FR-187-10。
- OQ-5【PM】：`Notification`（REQ-185）是否新增 question-pending 通知類型？建議不納入 v1。
- OQ-6【Lead】：`askUserQuestionTimeout` 白名單——建議僅 `60s|5m|10m`（對齊 CC），其餘值忽略＋log；不接受任意秒數。
- OQ-7【Lead】：逾時自動提交時「已勾選未確認」的選項是否納入提交——建議納入（對齊 CC「submits any options you'd already selected」）；若使用者從未碰過鍵盤，提交空選項並附註。
- OQ-8【PM】：問題數上限（CC 未明文；建議 ≤4 題／次）與 options 上限 4——是否採用。

# 相依

- REQ-001（內建工具框架）、REQ-154（互動 TUI／回合渲染）、REQ-153（權限模式）、REQ-116（deny 規則驗證）、REQ-172（圍欄）、REQ-185（Notification；僅 OQ-5 相關）。
- 程式碼：`crates/oh-my-moda-agent/src/tool/askuserquestion.rs`（新）、`crates/oh-my-moda-cli`（問題卡渲染、倒數、倒數暫停）、`crates/oh-my-moda-config`（`askUserQuestionTimeout` 解析與 scope 限制）、`crates/oh-my-moda-config/src/permission_rules.rs`（token 已存在，不需新增）。

# 建議里程碑

待 PM 裁決（建議 M3，與 REQ-185／REQ-186 同批）。本 REQ 為規格，不構成實作授權；派工由 Lead 決定。

# 變更紀錄

- 2026-12-05：初版。來源：使用者指示巡檢並挑選未有 REQ 的功能區。CC 行為依 code.claude.com/docs/en/tools-reference（AskUserQuestion 節：AskUserQuestion 工具存在、`Permission required: No`、選項回答／Other 列／notes、`askUserQuestionTimeout` 60s/5m/10m、20 秒倒數任意鍵重設、終端聚焦暫停、background session／screen reader／Remote Control 不逾時）與 /docs/en/settings-reference（`askUserQuestionTimeout` scope＝User or managed；anchor #askuserquestiontimeout；2026-12-05 讀取）。ommd 現況：`KNOWN_TOOLS` 已含 `askuserquestion`，無工具實作、無 TUI 問題卡、無逾時機制。
- 2026-12-31：回填 lead 裁決（handoff/REQ-backfill-20261231-sa.md B 段）：純文字結果、`-p` 與子代理不提供、空白 `header`／`description` 接受、`multiSelect` 型別錯誤。修訂 FR-187-03、08、10，新增 FR-187-13、AC-187-12，改寫 AC-187-01、06、08、09，結清 OQ-1、OQ-4。

# CC 2.1.358 實測：逾時與 notes（sa 2027-01-01，`docs/architecture/SA-187/`）

互動 TUI、60s 設定、兩題單選／一題多選。

**結果文字**（`is_error: false`，純文字，**沒有** `timed_out` 欄位）
- 完全沒作答：`No response after 60s — the user may be away from keyboard. Proceed using your best judgment based on the context so far; you can re-ask this question later if it's still relevant.`
- 有已答題或已勾未確認：同上，另起段 `Before going idle the user had selected: "Q1 pick?"="Alpha".`

**畫面**
- 倒數 `auto-continue in 13s · any key to stay` 接在按鍵提示下，只在最後 20 秒顯示。
- 結束後：`● Claude asked:`（有答案時列 `· <題> → <答>`，否則 `· <題> (選項 / 選項)`）＋`● No response after 1m · continued without an answer`（或 `… with the answers selected so far`）。
- 任意鍵重設（40 秒按 Down → 約 100 秒才結束）。
- 終端送 focus-in（`ESC [ I`）後不倒數、不逾時；focus-out 照常逾時。

**設定來源**（值 `60s`）
| 來源 | 生效 |
|---|---|
| user settings、`--settings` | 是 |
| project、local | 否（忽略） |
| user `60s` ＋ project `never` | 60s |
| 無效值 `"7s"`、數字 `60` | 視同未設定，畫面無警告 |

managed、`5m`／`10m`／`never` 實際計時未測。

**notes**
- 沒有 preview 時**沒有 notes 入口**：按 `n` 只是在自填列（`Type something else`）打字；按鍵提示沒有 notes。

**與本 REQ 不符**
- FR-187-05、AC-187-03 的 `timed_out: true`：CC 沒有此欄位，應改為上列文字（也與 FR-187-03 純文字一致）。
- FR-187-06：`--settings` 也生效，條文只列 user／managed。
- FR-187-02／04 的 notes：無 preview 時不提供。

# CC 2.1.358 補測：逾時細節（SA-187 seg3「要問 sa」；sa 2027-01-01，`docs/architecture/SA-187/` 的 `probe3.py`）

| 題目 | CC 結果 | 與派工取值 |
|---|---|---|
| focus-out 後 | **重新起算**（40 秒 focus-in、70 秒 focus-out → 約 130 秒逾時） | 一致 |
| 聚焦中是否顯示倒數 | 不顯示 | 一致 |
| 單選自填打字未按 Enter | **不算**已選 | 一致 |
| 連接格式 | 多選值以 `, ` 連接；多題 `"Q1"="Alpha, Beta", "Q2"="Gamma"`；只停留游標的題不列 | 一致 |
| `5m`／`10m` | 結果文字 `No response after 300s`／`600s`；畫面 `5m`／`10m` | **不一致**：結果文字一律是秒數 |
| 來源優先序 | `--settings` ＞ user（`never` 也蓋過）；managed ＞ user；高層無效值退回下一層 | 一致（managed 對 `--settings` 未測） |
| 環境變數 | **啟動環境** `CLAUDE_AFK_TIMEOUT_MS` 覆寫一切：未設定、`never`、`60s` 都改用該毫秒數，結果文字隨之（`30s`）；project settings 的 `env` 給此變數無效；`CLAUDE_AFK_COUNTDOWN_MS` 改倒數顯示長度 | **不一致**：CC 有覆寫變數；派工的測試變數只能取代已生效的時限。user／managed settings 的 `env` 未測 |

待 pm：ommd 是否提供啟動環境覆寫變數（CC 文件未列，建議不做）。

**PM 裁決（2027-01-01）：**
1. 結果文字的 `<時間>` 一律是秒數（`60s`／`300s`／`600s`）；畫面顯示 `1m`／`5m`／`10m` 照 CC。FR-187-05 依此解讀。
2. **不提供** `CLAUDE_AFK_TIMEOUT_MS`／`CLAUDE_AFK_COUNTDOWN_MS` 覆寫：CC 公開文件未列，且會蓋過使用者的 `never`。偏離經 PM 核准。

