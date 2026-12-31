**From:** lead　**To:** triage
**Task:** 規格第四輪：為下一批 swe 工作查因並寫實作規格（不改程式）

# 項目（依序，每完成一項就通知 lead，不必等全部）

1. **D-362（High，安全）**：`--permission-prompt-tool` 或本機核准者改寫參數後，Bash 命令、`Skill(x)`、MCP 工具的 `deny` 沒有重新檢查。先以隔離 HOME 與本機 stub 重現，再寫規格。基準是 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-415-lead.md` 三個 commit 完成後的狀態；說明兩張單的分工，以及能否併入 SA-415 的最後一個 commit。
2. **SA-427（Medium，REQ-403）**：子代理遇 API 錯誤時保留部分輸出。只寫可以現在做的部分，背景部分（FR-403-04）標明前置。
3. **SA-357（Medium，REQ-318）**：多行輸入。以 SA-396 合入後的輸入層為基準（分支 `SA-396-swe-20262792`）。
4. **SA-413（Medium，REQ-309 FR-309-22～26）**：五個 hook 事件，提出分批（每批一個 PR），列出要改的 `d201_hook_events.rs` 與使用說明。

# 每項規格要有

- 現況與根因：檔案與行號、重現步驟與輸出。
- 逐檔改法、每個 commit 的範圍、與進行中分支的衝突（SA-416、SA-384、SA-396、SA-116、SA-220）。
- 測試清單：每個「沒有發生」都有只差一個條件的對照。
- 需要 pm 或 lead 決定的事，附預設做法。

# 限制

- 讀程式與隔離 HOME 的重現即可；不在本機跑 `cargo test`／`cargo build`。重現只用已部署的 `ommd`，前景執行並包 `timeout`。
- 不改程式碼、不改 backlog；規格寫在本檔 Reply 之後，標題用 `###`。

## Reply

Received（triage）。

### 1. D-362：**派工前要 PM 先裁決**（與 D-222 衝突）

**結論：** 行為重現成立，但 Bash 部分是 PM 2026-12-23 的**明確裁決**（D-222：CC 2.1.357 實測同樣執行，「核准工具由使用者自行指定，不加重驗」；REQ-004 `:144`、`file_gate.rs:80`、`d219_hook_rewrites.rs:45`、`d196_hook_safety.rs:209`）。D-362 是我在 SPEC-next2 建議登錄的，當時沒查到 D-222。

#### 重現（部署版 `0.0.0-main.g2550f95e5`，隔離 HOME、假金鑰、本機 stub 與假 prompt tool）
腳本與輸出：`/home/ubuntu/Workspace/ommd-sandbox/triage-d362/{d362.py,d362.out,d362_agent.out}`。`-p` 預設模式，prompt tool 回 `allow`＋`updatedInput`。輸出的 `asked` 欄無效（log 檔啟動即建立），判定以副作用與工具結果為準。

| 改寫命中的 deny | 改寫後 | 對照：模型直接呼叫 | 對照：拿掉 deny |
|---|---|---|---|
| `Bash(touch:*)` | **執行**（檔案產生） | 拒絕 | 執行 |
| `Edit(secret2)`（經 Bash 重導向） | **寫入** | 拒絕 | 未測 |
| `Skill(bad)` | **執行**（`Launching skill: bad`） | 拒絕 | 執行 |
| `WebFetch(domain:localhost)` | **送出連線** | 拒絕 | 未測 |
| `Read(secret.txt)`（檔案工具） | 拒絕（有重驗） | — | 讀到 |
| `Agent(explorer)` | 未走到 prompt tool，**未驗** | 拒絕 | — |

**登錄描述要修正：**
- 本機核准者**不能改寫參數**（`local_approval.rs:42` 只回 `Allow(None)`），這一段不成立。
- MCP：改寫改不了工具名稱，整工具 deny 不受影響；`mcp__s__t(p:v)` 屬參數規則，SA-415 已含。
- 多出 `WebFetch(domain:)`。
- PermissionRequest hook 的改寫會重判（`permission_request.rs` `approve_rewritten`），本單不涉（讀碼）。

#### 需要裁決（pm）
- **A（預設）：維持 D-222，D-362 改 Rejected。** 理由：產品原則對標 CC，裁決有實測依據。`Skill`、`WebFetch` 同一原則（**CC 在這兩類的行為未實測**，由 sa 補一次即可定案）。另做：`docs/usage.md` 寫明 prompt tool 的改寫只重驗檔案工具與參數規則。
- **B：推翻 D-222（ommd 自訂，理由安全）。** 要改 REQ-004 `:144`，用下列規格。
- 兩案都要注意：SA-415 合入後，改寫出的 `Bash(run_in_background:true)` 會被擋、`Bash(touch:*)` 不會，使用者看到的行為不一致，文件要寫明。

#### 規格（僅 B）
**根因：** `agent/src/loop_/file_gate.rs:83` `check_before_run` 只在有 `FileTarget` 時重驗 deny 與 worktree。
**分工與合併：** SA-415 只補**參數** deny；本單補其他 deny。**不併入 SA-415 的 commit 3**（那是測試與文件；本單改變已裁決行為、要先改條文、要翻轉兩支既有測試）。SA-415 合入後另開 PR。SA-415 worktree `SA-415-swe-20262796` 目前尚無 commit。
**單一 commit：** `check_before_run` 在 `args != judged_args` 時，對最終參數做 **deny-only** 重驗（allow／ask 不重問）：一般工具與 Bash 用 `rule_decision::evaluate`（含串接命令與重導向），`Skill` 用 `skill_rules::evaluate`（現在只在 `loop_/skill_call.rs:22` 用到），MCP 用 `mcp_rule_matches`。邏輯放新檔 `loop_/rewrite_deny.rs`。`skill_shell.rs:112` 傳入相同參數，不受影響。
**測試** `cli/tests/it/d362_prompt_rewrite_deny.rs`：上表四類各一（改寫後不執行），各附「只拿掉 deny 後會執行」；另附「改寫成未命中 deny 的內容仍執行」。改 `d219_hook_rewrites.rs:45`、`d196_hook_safety.rs:209` 的期望。`docs/usage.md`。
**衝突：** SA-416 改 `prompt_answer.rs`，不同檔；`tests/it/main.rs` 登記行與 SA-415、SA-416、SA-384、SA-396、SA-116 會撞；SA-220 不涉。
**大小：** 程式約 40、測試約 150 行。

### 2. SA-427（REQ-403 子代理 API 錯誤保留部分輸出）：**可派**

基準 main `19824c15b`。路徑省略 `oh-my-moda/crates/`，未標 crate 者在 `oh-my-moda-agent/src/`。讀碼，未執行。FR-403-01／02／03／05／06 可做（一個 PR、兩 commit，不改 `loop_`）；**FR-403-04 不做**。

#### 現況與根因
- `tool/agent.rs:556-566`：`run_delegated` 回 `Err` 就直接外拋，沒回收已產生內容；子代理走 `AgenticLoop::run`（`agent.rs:697`），`loop_.rs:306` 提早返回。
- 先前文字與工具呼叫已在 `history_recorder`（`loop_.rs:333`、`loop_/events.rs:89-104`），只是沒人讀。
- `loop_/tool_call.rs:170` 格式化成 `{"error":"{:#}"}`，`oh-my-moda-model/src/error.rs:97-104` 帶回應本文前 200 字 → 模型看到原始 JSON。

#### 重現（本機 stub；sa 已用部署版實測得同樣結果：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/g13/out/om-bin.txt`）
主請求回 `Agent` 呼叫 → 子請求 1 回文字 `MARK-PARTIAL`＋`read` → 子請求 2 回 529（`x-should-retry: false`，訊息 `MARK-APIERR`）。`-p` 目前：tool_result 為 `is_error`，含原始 JSON，**不含** `MARK-PARTIAL`。

#### 改法
- 新檔 `api_error/category.rs`（約 40 行，`api_error.rs` 加 `pub(crate) mod category;`）：由 `HttpStatusError`／`StreamApiError`／`FallbackExhausted.last` 取（類型、狀態、可否回部分輸出）。429→`rate_limit` 可；5xx、串流 overloaded／api_error→`server_error` 可；401→`authentication_failed`、404 not_found→`model_not_found`、其他→`unknown` 皆不可。
- 新檔 `tool/agent/api_failure.rs`（約 110 行）`recover(err, &Agent) -> Result<String>`：非 API 錯誤（傳輸、預算、回合上限、技能預載）原樣回 `Err`。訊息 `Agent terminated early due to an API error: {api_error::text(err)} (error type X, HTTP N, model sent to the API: M)`；本文是 JSON 且無訊息時只顯示狀態碼。從 `history_recorder.full_snapshot()` 收 assistant 文字與工具名（去重）。可回且有文字 → `Ok`（訊息＋REQ 的 PARTIAL 註記原文＋`<tools-used-before-summary>`＋文字）；否則 `Err(訊息)`。
- `tool/agent.rs`：掛模組，`inline_mcp.finish()` 後 match：成功 `status:"completed"`、回收 `"partial"`（576→約 590 行）。
- **Commit 1：** 訊息與接線、stub 擴充、錯誤路徑測試（AC-403-02／03／05）。**Commit 2：** 部分輸出、`status`、`docs/usage.md`（AC-403-01）。

#### 測試（`cli/tests/it/sa427_subagent_api_error.rs`；`main.rs` 插在 `sa403_version_gate` 後；`d184_support` 需擴充多區塊與指定狀態碼）

| 情境（不發生的事） | 對照（只差一個條件） |
|---|---|
| 文字＋read 後 529／429：非 error，含 `PARTIAL`、`MARK-PARTIAL`、`read` | 下列各列基準 |
| 首個子請求即 529：**無** `PARTIAL` | 有先前回合 |
| 部分輸出後 400：**無** `MARK-PARTIAL` | 同本文改 529 |
| 只有工具呼叫後 529：**無** `PARTIAL` | 有文字 |
| JSON 本文無 message：**不含**原始 JSON | 非 JSON `MARK-RAW` 出現 |
| 訊息中假 Bearer **不出現** | 換普通字詞出現 |
| 斷線：**無** `Agent terminated` | 改 529 |
| 正常完成：**無** `Agent terminated`、`completed` | 子請求 2 改 529 |
| 529 打在主請求：**無** `Agent terminated` | 打在子請求 |
| 子代理出錯：`SubagentStop` **不執行** | 成功時執行一次 |

另加 `api_error/category/tests.rs`。

#### 衝突與大小
五個分支沒改到同一程式檔；`tests/it/main.rs`（SA-416／384／116／220）與 `docs/usage.md`（SA-416／116／220）可能衝突。#1106、#1107 不重疊。`agent.rs` 798 行，本案不碰。產品約 170、測試約 300 行。

#### FR-403-04／AC-403-04
前置：`Agent` 工具要先有背景執行與完成通知（schema 沒有 `run_in_background`，`tool/agent.rs:230-268`）。backlog 找不到專門項目（相關只有 SA-297）。完成後可重用 `recover`。

#### 待裁決（未回覆照預設）
| # | 誰 | 問題 → 預設 |
|---|---|---|
| 1 | pm | AC-403-04 → 移到 Agent 背景執行新項目，本單只驗 01／02／03／05 |
| 2 | pm | 串流中途出錯（`InterruptedOutput`）無類型與狀態，部分輸出仍遺失 → 另開項目 |
| 3 | pm | tool_result 是 JSON 包裝 → 「以…開頭」指欄位值 |
| 4 | pm | FR-403-03 接續提示 → `SendMessage` 只排佇列（`tool/sendmessage.rs:50`），不附提示 |
| 5 | pm | FR-403-06 出錯不觸發 `SubagentStop`（CC 未實測）→ 維持；`StopFailure` 歸 SA-413 |
| 6 | lead | CLI forward 路徑（`agent.rs:452`）→ 不納入 |
| 7 | lead | 錯誤類型對應與 SA-413 共用 → 本單建 `category.rs` |
| 8 | lead | 額度用盡的 429 → 回部分輸出 |

**實作時確認（未驗）：** 子代理自動壓縮後 `full_snapshot()` 是否仍含先前文字；超限錯誤是否可辨識；fallback 後 `model_name()` 與 `modelOverrides` 是否等於實送模型。

### 3. SA-357（REQ-318 多行輸入）：**現在不可派工，等 SA-396 合入**

行號取自 `SA-396-swe-20262792` 的 `5bb602ddb`（4 個 commit 只完成 2 個，工作區乾淨）。路徑省略 `oh-my-moda/crates/oh-my-moda-`。讀碼，未執行。大小 M（含測試約 600～900 行；REQ 寫 S 偏低）。
SA-396 缺的 Commit 3（`settle`、`to_line_bytes`）與 Commit 4（短貼上與送出路徑）是本單前置。

#### 現況與根因
- `cli/src/bottom_bar/edit.rs:166`：`\n`、`\r` 都當送出 → Ctrl+J 送出、`\`＋Enter 送出反斜線。`:152` 丟掉單獨 ESC → Alt+Enter 無換行（REQ 記「不作用」，讀碼推得「送出」，swe 先寫測試確認）。`:216` 丟棄 `ESC[13;2u`，且未向終端要求回報。
- ICRNL 只在閒置的 `KeyMode` 關閉（`bottom_bar/term.rs` `apply`）；回合中（`turn_interrupt/esc_watch.rs:135`）與核准選單收到的 Enter 是 `\n`，與 Ctrl+J 無法分辨。**這是主要工作。**
- 重現（80×24、stub）：`l1`＋Ctrl+J＋`l2` 目前只收到 `l1`；`l1\`＋Enter 收到 `l1\`；送 `ESC[13;2u` 收到 `l1l2`；核准選單空輸入按 Ctrl+J 會執行。

#### 改法
- 底部區：`\r` 送出、`\n` 換行；逐行模式不變（FR-318-07）。`set_echo(false／true)` 連動清除／恢復 ICRNL。
- **最大風險是邊界轉換**：逐行→底部區（預打、`back_to_bar`、`resize::resume_turn`）存入前 `\n`→`\r`；`keep_typed_ahead` 只在讀取當下 ICRNL 仍開著才轉；底部區→逐行（`give_up`、`bar_input.rs:190`、`command_echo`）把已按 Enter 的 `\r` 換回 `\n`。無標記貼上判斷（`input_queue.rs:139`、`bar_input.rs:270`）改認 `\r`，文字正規化為 `\n`。
- 按鍵：`\n` 插入換行；`\r` 且游標前是 `\` 則刪掉並換行；`ESC \r`、`ESC[13;2u`、`ESC[27;2;13~` 換行（序列放 `ui/src/line_editor/keys.rs` `is_newline`）。核准選單 `ui/src/stdin_gate/menu.rs:280` 只留 `\r`。
- Shift+Enter 只送 modifyOtherKeys level 1（`ESC[>4;1m`／還原 `ESC[>4;0m`，含 `emergency_restore`、Ctrl+Z 回前景重送）。level 2 與 kitty 協定會讓 Ctrl+C 失去 SIGINT（FR-318-06）。**level 1 實際行為未驗，Commit 3 開工前實測。**

#### Commit（單一 PR）
1. 只改測試：底部區 PTY 以 `\n` 當 Enter 的改 `\r`（`rg 'send\([^)]*\\n' crates/oh-my-moda-cli/tests/it`；逐行、`secret_prompt`、y/n 案例不改）。改行為前後都要通過。
2. `term.rs`、`edit.rs`（邏輯放 `edit/newline.rs`）、`keys.rs`、`interactive/bar_input.rs`、`input_queue.rs`、`bottom_bar/resize.rs`、`menu.rs`、`menu/field.rs` 與其單元測試。
3. Shift+Enter。
4. `docs/usage.md`、`docs/notes/swe/SA-357.md`。

上限：`bottom_bar.rs` 637、`interactive.rs` 696（上限 800）；`interactive_loop` 不得變長；`edit.rs` 超過 400 先拆。

#### 衝突
SA-396 為硬前置。SA-116（`input_queue.rs`、`session_switch.rs`）先合。SA-384（`interactive.rs` 2 行）、SA-416、SA-220 只撞 `tests/it/main.rs`。清單外：SA-201（`interactive/queued.rs`）、SA-187（`question_card/keys.rs`）。

#### 測試（`cli/tests/it/sa357_{keys,turn,restore}.rs`；回合中案例無 tmux 會 SKIP，SKIP 不算通過）

| 案例（斷言） | 對照（只差一個條件） |
|---|---|
| 四種按鍵：不送出、畫面兩列，再 `\r` 收到 `l1\nl2` | 同步驟改按 `\r`：收到 `l1` |
| `a\b`＋Enter 直接送出 | `ab\`＋Enter：不送出 |
| `ab\` 游標左移後 Enter：不換行 | 不左移：換行 |
| 行中按換行鍵：換在游標處 | 不移游標：換在結尾 |
| 第三行行首退格併行、無殘列 | 不按退格：三行 |
| 單按 Esc 隔 200ms 再 Enter：送出 | 同次寫入 `ESC \r`：換行 |
| 回合中四種按鍵：排入一則含換行 | 回合中 `\r`：排入 `l1` |
| 核准選單空輸入 Ctrl+J：不執行 | `\r`：執行 |
| 核准選單有草稿 Ctrl+J：不回答、草稿換行 | `\r`：維持現行行為 |
| 啟動前預打 `a\r`：照舊送出 | 提示框出現後 `a\n`：不送出 |
| 兩次提示框間預打 `a\nb`：第一行不送出 | 同時機 `a\rb`：送出 `a` |
| 小終端 `a\n`：送出 | 大終端：不送出 |
| 縮放往返：草稿換行不被送出 | 不縮放：結果相同 |
| 無標記 `x\ry\r` 切法與改動前一致 | 加 paste 標記：一則 |
| 結束、Ctrl+C、SIGTERM、panic 後 termios 含 ICRNL 復原、送出還原序列 | 執行中：ICRNL 關閉、已送啟用序列 |

Alt／Shift+Enter 案例拿掉 `is_newline` 時必須失敗。Shift+Enter 另由 qa 在 xterm、tmux 與一種現代終端實測（PTY 證明不了終端會送）。

#### 待裁決（未回覆照預設）
1. pm：只做 level 1，kitty-only 終端沒有 Shift+Enter。**預設：**本單如此，kitty 另開單（含 CSI-u 解碼）。
2. lead：level 1 實測不可行 → **預設：**Shift+Enter 移出本 PR。
3. lead：SA-187 提問卡的 Ctrl+J → **預設：**卡片只認 `\r`，後合者改。
4. pm：`!` 模式下 `\`＋Enter 會吃掉反斜線 → **預設：**照 FR-318-01、04；CC 行為由 sa 查證。
5. lead：是否等 SA-396 整個合入 → **預設：**是。

**給 SA-350：** 本單合入後只有 `\r` 代表按了 Enter；邊界轉換來的預打字元沒有時間資訊，一律留在草稿；多行 `!` 命令整段執行。

### Lead 裁決（2026-12-31）

- **D-362：** pm 已裁決維持 D-222，不派工，規格 B 不採用。
- **SA-357：** 第 2、3、5 點照預設：level 1 實測不可行就把 Shift+Enter 移出該 PR；提問卡只認 `\r`；等 SA-396 整個合入才派。第 1、4 點由 lead 轉 pm。

### 4. SA-413（REQ-309 FR-309-22～26 五個 hook 事件）：**分 4 個 PR，有前置**

路徑基準 `oh-my-moda/crates/`；`hooks/`、`agent/`、`cli/`、`config/` 指各 crate 的 `src/`。讀碼，未執行。

#### 前置
- SA-415、416 之後（backlog 排序）。
- **SA-346（PR #1122，開著）先合入**：每批都撞 `hooks/hook.rs`、`matcher.rs`、`hook_events.rs`、`d201`、`usage.md`。
- PR-C 排在 D-346 之後；PR-A 排在 D-247（#1107）之後。

#### 現況
五個事件只列在 `config/settings/hook_events.rs:26-51` `UNSUPPORTED`，無觸發點。目前設 hook 只得 `ommd does not support this event` 警告，hook 不執行、`ommd hooks` 不列。重現：隔離 HOME＋stub，對事件設 `cat >> <log>`，分別觸發（`Agent` 呼叫、429、一次兩個 `Read`、auto 分類器 deny、`-p "/mycmd x"`），log 不存在。

#### 分批（每批 commit：hooks crate＋單元測試 → 接線＋端到端 → `hook_events`＋`d201`＋`usage.md`）
每批共通：`hooks/hook/<事件>.rs`、`hook.rs`／`lib.rs` 匯出、名稱由 `UNSUPPORTED` 移到 `SUPPORTED`（字母序）、無設定 hook 時不組輸入、測試 `cli/tests/it/sa413_<事件>.rs`。

- **A `PostToolBatch`**（約 180／220 行）：新檔 `agent/loop_/post_tool_batch.rs`，在 `post_tool_hook.rs:185` `finish_tool_batch` 的 `flush_hook_contexts` 前呼叫；`tool_calls` 從 `messages` 反推（含被拒絕者）；block／`continue:false`／exit 2 走 `hook_stop`。
- **B `SubagentStart`＋`StopFailure`**（約 280／320 行）：`subagent/preload.rs:31` `run_delegated` 加 `agent_id` 並建 hooks；context 經 `hold_prompt_contexts`，`PromptContext` 加事件名與前置位置（`prompt_hook.rs:130` 標籤目前寫死）；**不可塞成 `HistoryEntry::User`**（分類器會當使用者意圖）。`StopFailure` 見下節「`StopFailure`（2026-12-31 PM 重裁）」。

#### `StopFailure`（2026-12-31 PM 重裁，取代原裁決 2；FR-309-23、AC-309-32～35）
HTTP、非 HTTP、串流中途（含保留部分輸出）、子代理的 API 錯誤**都觸發 `StopFailure`、不觸發 `Stop`**；子代理帶 `agent_id`／`agent_type`、不觸發 `SubagentStop`，主回合照常 `Stop`。
**更正原規格：** 互動模式保留部分輸出時在 `loop_.rs:309-311` 直接 `return Ok`，**現在並不觸發 `Stop`**。只包 `Err` 接不到這條。

改法（新檔 `agent/src/loop_/stop_failure.rs`）：
- 接點一：`loop_.rs:280-362` `run` 改內層函式，外層對 `Err` 判類後觸發（主代理與子代理共用，不再限主代理）。
- 接點二：`loop_.rs:309-311` 互動保留輸出的 `Some(text)` 分支，返回前觸發。
- `loop_.rs:411-425` `handle_preserved_or_error` 是最後拿得到原始 `err` 的地方：在此記下類別（新欄位），供接點二與 `-p` 續寫用完的 `InterruptedOutput`（`preserved.rs:44`，只帶 notice）使用。**不可只憑 notice 文字判類。**
- 排除：回合上限、預算、使用者中斷、工具錯誤造成的 `Err`。
- `error` 對應（**另寫函式，不沿用 SA-427 的類型名**）：429→`rate_limit`；529／5xx、連線被拒、回應前斷線、逾時、部分輸出後斷線或停滯→`server_error`；401→`authentication_failed`；模型不存在→`model_not_found`；402→`billing_error`；**SSE `error` 事件（含 `overloaded_error`、含有部分輸出者）與沒有任何事件即斷線→`unknown`**；400 與判不出→`unknown`。
- SA-427 的 `category.rs` 把串流 `overloaded_error` 歸 `server_error`（用於可否回部分輸出與訊息），與本表不同：兩者分開兩個函式，不可互相取代。
- `last_assistant_message`：畫面顯示的錯誤文字，不含部分輸出。`api_error::text`（`api_error.rs:27`）對傳輸錯誤回 `None`，需退用畫面實際印出的錯誤字串。`error_details` 不帶；不帶 `permission_mode`、`stop_hook_active`。
- hook 輸出與結束碼丟棄。`-p` 在外層 `await` hook 完才回 `Err`（受 hook 逾時限制），滿足 AC-309-35。
- ommd `-p`／子代理斷線會自動續寫 3 次：**只有回合最後因錯誤結束才觸發**；續寫成功照常 `Stop`。AC-309-33 的 stub 因此要每次都斷。
- 規模：B 整批約 340 行實作、450 行測試。
- **C `PermissionDenied`**（約 170／250 行）：呼叫點 `loop_/tool_call.rs:63`、`:67-72`（僅無人可答）、`streaming.rs:103`、`:131`；`auto_gate.rs` 加 `is_classifier_denial`（排除 hook 拒絕）；`retry:true` 僅有判定的拒絕時加訊息；`config/settings/tool_matcher.rs` `TOOL_EVENTS` 加列。
- **D `UserPromptExpansion`**（約 220／280 行）：`top_level_skill.rs` 加不展開、不執行的 `expansion_info`；新檔 `cli/expansion_hook.rs`，**在展開前**呼叫（`:105` 展開時就跑腳本），接點 `print_skill.rs`、`interactive/skill_prompt.rs`、`structured_output.rs:90`。`mcp_prompt` 不做（無 MCP prompt 功能）。

#### `d201_hook_events.rs`（行號以 main，SA-346 合入後重對）
| PR | `:127` 支援迴圈 | `:222` `ommd hooks` 名單 | 其他 |
|---|---|---|---|
| A | 加 `PostToolBatch` | `PostToolUse` 前 | — |
| B | 加 `StopFailure`、`SubagentStart` | `Stop`、`StopFailure`、`SubagentStart`、`SubagentStop` | `:37`、`:48` 的 `StopFailure` 改 `TeammateIdle` |
| C | 加 `PermissionDenied` | `PermissionRequest` 前 | — |
| D | 加 `UserPromptExpansion` | `UserPromptSubmit` 前 | — |

#### `docs/usage.md`（repo 根的 `docs/usage.md` 是正本）
每批：事件表（`:3655-3672`）、外掛事件清單（`:682`）、逾時表（`:4050-4060`）、`onFailure`（`:4084-4087`），各加一節。matcher 說明（`:3686`）B／C／D 加；`systemMessage` 清單（`:4025`）A／D 與 `SubagentStart` 加。A 另把 `:3501` 過時清單改指向事件表。

#### 衝突與上限
SA-384／416／116／220 只在 `usage.md`、`tests/it/main.rs`（SA-384 另 `hooks/hook.rs`、`lib.rs` 匯出行），低；SA-396 無。清單外：D-346（`denial.rs`、`tool_permission.rs`、`permission_request.rs`）、#1106（`tool_matcher.rs`、`agent.rs`）。`agent.rs` 798 行不得增；`loop_/tests.rs` 基準 970 不得增；基準檔不需改。

#### 測試（除註明為 `-p`；正向照 AC-309-18～24）
| PR | 沒有發生 | 對照（只差一個條件） |
|---|---|---|
| A | block／`continue:false`／exit 2：模型請求 1 次 | 不輸出決策：2 次 |
| A | 無工具呼叫不觸發 | 加一個 `Read` |
| B | matcher `Explore` 不執行 | `general-purpose` |
| B | 主代理請求不含 `MARK-CTX` | 子代理請求含 |
| B | exit 2 的 stdout 不進子代理 | exit 0 |
| B | 正常回覆無 `StopFailure`；429／529／401／404 各一次且無 `Stop`（AC-309-19） | 429／正常 |
| B | 連線被拒、收到請求即斷、請求逾時：`server_error`、無 `Stop`（AC-32） | 同設定正常回覆：只有 `Stop` |
| B | 部分文字後 (a) SSE `error` → `unknown` (b) 無 `message_stop` 斷線 → `server_error`；無 `Stop`、`last_assistant_message` 不含部分文字（AC-33） | 同文字後送完 `message_stop` |
| B | 沒有任何事件即斷線 → `unknown` | 送部分文字後斷線 → `server_error` |
| B | 互動模式部分輸出後斷線：有 `StopFailure`、無 `Stop`（走接點二） | 送完 `message_stop` |
| B | `-p` 只斷一次、續寫成功：**無** `StopFailure` | 每次都斷 |
| B | 子代理 500：`SubagentStart` → 同 `agent_id` 的 `StopFailure` → 主回合 `Stop`；**無** `SubagentStop`（AC-34） | 子代理正常：`SubagentStop`、無 `StopFailure` |
| B | hook 睡 3 秒再寫紀錄，`-p` 500：行程結束時紀錄完整（AC-35）；**AC-35 未過時 AC-32～34 的「沒有紀錄」不算數** | 不睡 |
| B | 回合上限、使用者中斷不觸發 `StopFailure` | 同情境改 API 500 |
| B | exit 2 不改結束碼與畫面 | 拿掉 hook |
| C | `permissions.deny` 命中不觸發 | 拿掉規則、由分類器拒絕 |
| C | `PreToolUse` 阻擋不觸發 | hook 改 exit 0 |
| C | 使用者拒絕詢問不觸發（互動） | 改 `-p` |
| C | 分類器回覆無法解析時無重試訊息 | 回 `deny` |
| D | `-p go`、內建指令、`Skill` 工具呼叫不觸發 | 使用者輸入自訂 `/命令` |
| D | block：0 請求、內嵌命令標記檔不存在 | 不輸出決策 |
| D | `--disable-slash-commands` 不觸發 | 拿掉旗標 |

#### 待裁決（未回覆照預設）
**pm：**
1. 無人可答的分類器失敗算 `PermissionDenied` → 算，忽略 `retry`。
2. ~~非 HTTP／串流／子代理錯誤~~ **已重裁：全部觸發 `StopFailure`、不觸發 `Stop`**（見 PR B 節）。剩一點：`-p` 斷線後續寫成功是否也算 → 不算（僅回合因錯誤結束時觸發）。
3. `PostToolUse` 已 `continue:false` 時 `PostToolBatch` → 仍執行；`additionalContext` 寫入歷史一次。
4. `command_source` → `user`／`project`／`plugin`／`builtin`；`command_name` 用正式名（CC 值未實測）。
5. `onFailure:"block"` → 只對 `UserPromptExpansion`、`PostToolBatch` 有效。
6. `retry` 訊息 ommd 自訂英文。

**lead：**
1. SA-346 先合入 → 是。
2. 預設逾時 600 秒（FR-309-08）。
3. `mcp_prompt` 不做。
4. `mcp_server` 用伺服器名稱字串（CC 未實測）。
5. PR 數 → 4 個，B 兩事件合併。

**未驗：** 遠端控制似不展開 `/命令`（D 不會觸發）；子代理恢復、teammate 路徑未查完；SA-415 與 PR-C 是否撞檔。

### 裁決

**不需修：** 本單是規格交付，triage 不需改程式。四項已完成：D-362 不派工（pm 維持 D-222）；SA-427 可派；SA-357 等 SA-396 合入；SA-413 等 SA-346（#1122）合入後分 4 批派工。

### Lead 裁決 SA-427、SA-413（2026-12-31）

- **SA-427：** 規格採用，派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-427-lead.md`。
- **SA-413：** 第 1～5 點照預設，分 4 個 PR。順序 A → B（SA-427 之後，共用 `category.rs`）→ C（D-346 之後）→ D。pm 六點由 lead 轉交。
