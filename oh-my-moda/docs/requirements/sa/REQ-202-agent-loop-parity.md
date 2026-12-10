# Agent loop 對齊（agent loop parity：工具組、system prompt、迴圈控制、session 身分、畫面）

# 功能說明

Claude Code 的代理工作迴圈是三階段循環（gather context → take action → verify results），由三個要素支撐：**完整且語意明確的工具組**、**內建 system prompt 工作指引**（專用工具優先於 bash、Explore→Plan→Act→Verify、簡潔回報、先讀後改）、**有界且可觀測的迴圈控制**（max turns、autocompact、session 連續性）。ommd 三者皆缺或不全，導致 swe-ommd 實際行為是「永遠探索、從不動手」：SA-197 任務 31 分鐘、67 個 assistant 步驟、62 次工具呼叫全部是 `grep`／`sed -n`／`cat`，**0 次專用工具、0 個檔案修改**（handoff/SA-197-swe-ommd-stall-lead.md）。同一任務在 Claude Code（moda）上，swe 讀檔後直接 Edit。

本 REQ 依 handoff/CC-AGENTLOOP-sa-pm-lead.md 五個比對面分述「CC 行為＋來源／ommd 現況＋實證／FR／AC」，並納入 coordinator 2026-12-05 23:36–23:40 沙盒實測（部署 8a95f74，`scripts/boot-sandbox.sh` 目錄 `ommd-sandbox/20261205-212732`）。

【來源：handoff/CC-AGENTLOOP-sa-pm-lead.md（使用者原話「讓 sa 去讀 claude code 現在的作法，讓 pm/lead 去對齊這個功能」）；Claude Code 文件 how-claude-code-works（agentic loop 三階段、auto-compaction、max turns 預設無上限）、tools-reference（工具職責分工；macOS/Linux/WSL 預設**不**註冊 Glob/Grep，改由 bash 內建 bfs/ugrep 承擔，可經 `--tools`／`--allowedTools`／settings 或 subagent `tools` 恢復；Bash exit 1 對 grep/rg/find/diff/test 視為良性）、best-practices（auto mode、subagent 委派、先給模型可執行的驗證方式），2026-12-05 讀取；ommd 現況：程式碼行號＋coordinator 沙盒實測如文內；CC system prompt 內文未逐字公開，本 REQ 要求「語意對齊」而非逐字複製】

## 面向 1：工具組與工具選擇

**CC 行為**：提供 Read／Edit／Write／Glob／Grep／Bash／WebFetch／WebSearch／TodoWrite／Task*/Agent/Skill 等；system prompt 與工具描述引導「有專用工具就不用 bash 的 cat/grep/sed/find」；工具描述本身即職責說明（Grep＝內容搜尋、Glob＝檔名搜尋、Read＝讀檔、Edit＝精確字串取代，且要求先 Read）。

**ommd 現況（實證）**
1. **`-p`（print）路徑工具組不完整**：`crates/oh-my-moda-cli/src/main.rs:2003-2006` 只註冊 Read／Write／Edit／Bash（註解 “BOOT-2: wire the tool loop”），無 Fs／Glob／Grep／WebFetch、無 McpTool。coordinator 沙盒實測 `ommd-moda -p "只列出你目前可用的所有工具名稱"` 模型自報：`Agent, bash, create_subagent, edit, get_subagent, list_subagents, multi_tool_parallel, read, terminate_subagent, write`——**grep／glob／fs／webfetch 缺席（與註冊一致）**；`multi_tool_parallel` 在全 repo 零命中，為**模型幻覺**（模型對自己可見工具集不確定的症狀）。
2. **互動路徑註冊完整**：main.rs:2216-2225 註冊 Read/Write/Edit/Bash/Fs/Glob/Grep/WebFetch＋McpTool。但 coordinator 互動模式要求「用 Read 讀、Edit 改、Grep 搜」時，50 秒內只呼叫 `bash pwd`、檔案未改 → **註冊了不等於會用**，缺的是系統提示層的引導。
3. **工具描述極簡、無選擇指引**：`grep.rs`「Search for content matching a regular expression in files.」；`glob.rs`「Find files matching a glob pattern.」；`bash.rs`「A tool for executing bash commands.」。任何一處都沒有「何時用哪個工具」的引導，bash 又是最泛用者，模型自然落到 bash。
4. **無 base system prompt**：`agent.rs` 組裝 system prompt 的三來源為 (a) agent type block（`default` type 僅「You are a helpful AI assistant capable of handling various tasks using available tools.」）、(b) CLAUDE.md 階層、(c) `--append-system-prompt`；三者皆空時 `system_prompt = None`（agent.rs:291）。即 **ommd 預設沒有任何工作流或工具選擇指示**。

**FR-202-01（print 路徑工具組補齊；2026-12-06 修訂，見 REQ-204）**：`-p`／`--print` 路徑註冊的工具集合必須與互動路徑一致，統一由同一函式註冊（建議抽出 `register_default_tools()`，print／interactive／subagent 三處共用），避免再次漂移。**預設註冊集合依 REQ-204 FR-204-02（使用者 2026-12-06 裁決：專用工具預設停用，bash 核心最小集）；完整內建集須 `--tools default`（REQ-204 FR-204-01/04）；本 FR 的「一致性」要求不因預設值改變。** 若有意縮小 print 工具組，必須以顯式 flag（如 `--tools`）表達，不得靜默缺省。
**FR-202-02（base system prompt；2026-12-06 修訂，見 REQ-204）**：所有模式（interactive／`-p`／slash command 路徑）預設注入內建 base system prompt（英文，見 OQ-5），內容至少含：(a) 工具選擇規則——**依實際註冊的工具生成**：預設（REQ-204 最小集）為 bash-first 工作流指引；`--tools default` 時為專用工具優先規則（讀檔用 Read、搜尋內容用 Grep、找檔名用 Glob、修改用 Edit、寫檔用 Write、抓網頁用 WebFetch；bash 僅用於沒有等效專用工具的操作：建置、測試、git、套件管理；禁止以 bash 的 cat/sed/grep/find 取代已註冊的專用工具）；(b) 工作流：先探索→ 計畫 → 小步修改 → 立即驗證（跑測試／檢查指令）→ 回報；(c) 簡潔回報：每步回報一行結果，不傾倒全文；(d) 完成前必須有可複述的驗證證據（跑了什麼指令、輸出為何），未驗證不得宣稱完成；(e) 失敗如實回報（含錯誤輸出），不得臆造成功。base prompt **不得提及未註冊的工具**（REQ-204 FR-204-06）。base prompt 置於 CLAUDE.md 與 `--append-system-prompt` **之前**（append 語意不變，REQ-008 不受影響）。
**FR-202-03（Bash 描述內建引導）**：BashTool 的 description 改為引導式：說明「執行 shell 指令；檔案讀寫/搜尋請優先用 Read/Edit/Write/Glob/Grep；僅在無等效專用工具或使用者明示時使用 bash 處理檔案」。其餘工具描述可加一句「prefer over bash <等價操作>」之對應關係（不改 schema）。
**FR-202-04（送出清單可稽核）**：`OMD_DEBUG=1`（或既有 debug 通道）下，每回合送出模型前於 stderr 印出本次 request 的 tools 名稱清單；print 模式同樣生效。目的：驗收可比對「模型看見的清單」與「註冊清單」一致，且不再出現未註冊工具名。

## 面向 2：system prompt 的工作指引與任務追蹤

**CC 行為**：CC 的 base prompt 明確要求先讀後改、能用專用工具不用 bash、完成前自行驗證；CLAUDE.md 疊加專案指令；多步任務以 TodoWrite/TaskCreate 追蹤進度（Task v2，REQ-195 已涵蓋 ommd 側規格）；回報簡潔。

**ommd 現況**：只有 (a) agent type block、(b) CLAUDE.md、(c) append，無 (d) 內建工作流；`--append-system-prompt` 是使用者自助手段，swe-ommd 啟動腳本未提供 → 行為全靠模型自覺，實測不可靠（面向 1 實證）。

**FR-202-05（工作指引落在 base prompt）**：FR-202-02 的 (a)–(e) 即本面向實作；另：base prompt 須提示「多步任務先以 task 工具建立追蹤清單」（指向 REQ-195 落地後的 TaskCreate；REQ-195 未落地前此句不得成為硬依賴，措辭用條件式）。
**FR-202-06（append 疊加不覆寫）**：`--append-system-prompt` 仍為疊加；若新增 `--system-prompt`（完全覆寫）須在 help 明示與 base prompt 的取代關係（見 OQ-1）；預設行為絕不靜默丟棄 base prompt。

## 面向 3：迴圈控制（max turns／no-progress／autocompact）

**CC 行為**：agentic loop 無內建輪數上限（`--max-turns` 為 opt-in；達上限以 `error_max_turns` 終止）；auto-compaction 在接近 context 上限時自動摘要歷史，長任務不中斷；重複失敗時由模型自行換策略。

**ommd 現況**
1. `loop_.rs`：`DEFAULT_MAX_ITERATIONS = 10`（:60），`OMD_MAX_ITERATIONS` 可覆寫（:80）；no-progress 偵測 `OMD_NO_PROGRESS_LIMIT`（預設 3 次連續相同 name+args 簽名即中止並列 progress 摘要，:87、:101-135，D-005）。**Repeat detection 已存在**，優於無。
2. max-turns 的 `-p` 語義（`error_max_turns`、無最終文字）已由 REQ-196 規格化（issue #2、D-019）——**本 REQ 不重複定義**，相依之。
3. **autocompact 未實作**：`crates/` 僅 `settings.rs:411` 有 `pub autocompact: String` 欄位（解析設定字串），無任何壓縮摘要邏輯；`loop_.rs` 無 compaction。長任務 context 膨脹只能等爆 window 或靠 max-iterations 硬停。
4. session 被污染時（ISSUE-4 固定 UUID），cross-session 歷史注入（`attach_history`）會把別人的對話帶進本次任務（SA-197 實證 6 則無關 user 訊息）——這是迴圈行為失真的另一根源。

**FR-202-07（超限語義文件化＋可觀測）**：`--help` 與文件明示 `OMD_MAX_ITERATIONS`／`OMD_NO_PROGRESS_LIMIT` 語義；no-progress 中止與 max-iterations 中止在 `-p` 輸出中可區分（前者含「no progress detected」與已完成進度清單，後者依 REQ-196 `error_max_turns`）。超限時最終訊息必須含「已完成／未完成」摘要（沿用現有 progress_summary，不得輸出空字串）。
**FR-202-08（autocompact 差距記錄）**：本 REQ 不實作壓縮；於 REQ 內記錄缺口並立 OQ-4 交 PM 裁決是否另立 REQ（建議：另立，工作量大且與 REQ-196 無關）。

## 面向 4：session 身分（--name／-c／--resume／--session-id）

**CC 行為**：`--session-id <uuid>` 指定 session；`--resume <id|name>` 恢復指定 session；`-c`/`--continue` 恢復最近一次；具名 session（`--name`）各自獨立；跨 session 歷史注入正確對應。

**ommd 現況（ISSUE-4，handoff/ISSUE-4-session-resume-defect.md）**：具名 session 全部寫入固定 UUID `00000000-0000-0000-0000-000000000001`（`DEFAULT_SESSION_UUID`，main.rs:22）；`-c` 永遠選不到具名 session；`--name` 多次使用互相覆蓋；`--resume <name>` 語義錯誤。根因為 SA-056 為消除互動測試 flake 而收斂 UUID。**本 REQ 不重複定義修復 FR，直接相依 ISSUE-4**；對本 REQ 的意義：長任務（swe-ommd）的 resume 可靠性與歷史注入正確性皆被 ISSUE-4 阻塞，PM/lead 排程時應一併考量。

## 面向 5：畫面呈現

**ommd 現況**：完全沒有工具呼叫標頭／結果摘要／進度指示（僅矛盾的權限通知行）。**已由 REQ-200 規格化**（● 標頭、`⎿` 結果摘要、spinner、auto 模式不印權限行、`-p` 不受影響）。**本 REQ 不重複定義**，相依 REQ-200。落地後，配合 FR-202-04 的 debug 清單，即可同時回答「模型在做什麼」與「模型看得到哪些工具」。

# 使用者故事

作為 swe-ommd 的派工者（lead／coordinator），我希望 ommd 拿到任務後會先探索、再動手修改、最後驗證並回報証據，而不是無限 grep 同一個 pattern；作為驗收者，我希望能從輸出與 session 記錄判斷模型當下用了哪些工具、是否真的改了檔案。

# 非目標（本 REQ 不做）

- 不實作 autocompact／context 摘要（OQ-4，建議另立 REQ）。
- 不修復 ISSUE-4 的 session UUID 缺陷（有獨立 defect 流程；此處僅相依）。
- 不重複 REQ-196（max-turns 語義）、REQ-195（task tracking）、REQ-200（畫面呈現）之 FR。
- 不複製 CC system prompt 逐字內容（未公開且受版權約束；只做語意對齊）。
- 不新增第三方依賴、不改 permission 決策模型、不改 `-p` wire format／stdout 契約（REQ-012）。
- 不採納「macOS/Linux 預設不註冊 Glob/Grep、改走 bash 內建工具」的 CC 策略（ommd 無 bfs/ugrep 綁定，見 OQ-3）。
- 實作一律由 moda swe 執行（lead 指示：不得派 swe-ommd 改自己）；本 REQ 只定義行為。

# 驗收條件（可測試）

- AC-202-01：`ommd --debug-prompt-tools`（或 OMD_DEBUG=1，依 OQ-1 定案）`-p "hi"` 於 stderr 印出的 tools 名稱清單 **恰好** 等於註冊集合（預設 8＋MCP 組態的交集）；print 與互動路徑清單一致（僅工具集合差異須明示）。
- AC-202-02：`ommd-moda -p "把 <sandbox>/t.txt 內的 alpha 改成 beta，只改一處"`（沙盒）→ 最終檔案已被修改；session 記錄（或 `--debug` 工具日誌）顯示模型呼叫了 Read 與 Edit（或 Write），且 **無** 以 bash 執行 `sed -i`／`cat`／`grep` 完成該修改。
- AC-202-03：base prompt 生效且可疊加：`--append-system-prompt "APPEND_MARKER_XYZ"` 後，送出 API 的 system 訊息同時含 base prompt 標記文字與 `APPEND_MARKER_XYZ`；未給 append 時 system 仍非空（含 base prompt＋（若有）CLAUDE.md）。
- AC-202-04：CLAUDE.md 注入不受影響（回歸 REQ-008）：cwd 有 CLAUDE.md 時，system 訊息含其內容，且位於 base prompt 之後、append 之前。
- AC-202-05：`OMD_MAX_ITERATIONS=2 ommd -p "<需要 >2 步的任務>"` → 依 REQ-196 語義輸出 `error_max_turns`，且 stderr/最終訊息含進度摘要；不得靜默空輸出。
- AC-202-06：`OMD_NO_PROGRESS_LIMIT=2` ＋ 誘發連續相同工具呼叫 → 第 2 次（或第 N 次）中止並列出 progress 清單；訊息含「no progress」。
- AC-202-07：`cargo test --workspace` 全綠；新增測試：print 路徑工具集合斷言、base prompt 注入/疊加順序斷言、no-progress 中止訊息含進度摘要。
- AC-202-08（參考性，lead 驗收參考，不自動化）：以同一份 swe 交接單（如 SA-197 同題）重跑 swe-ommd，觀察其是否在合理步數內完成首次檔案修改；作為本 REQ 成效的實地證據，不作為合併 gate。

# 開放問題

- **OQ-1【Lead】** base prompt 的存放與旗標：內建常數 vs 隨附資源檔；是否新增 `--system-prompt`／`--system-prompt-file` 完全覆寫旗標（建議：新增，對齊 CC；預設仍含 base）；OMD_DEBUG 的確切呈現介面（stderr 行格式）由實作者定，但須可機器解析。
- **OQ-2【Lead】** print 路徑是否補註冊 McpTool 與 Fs／Glob／Grep／WebFetch（建議：全部補齊，註冊邏輯單一化）。
- **OQ-3【PM】** 是否採納 CC 的平台差異化（unix 不註冊 Glob/Grep）——建議否。
- **OQ-4【PM】** autocompact 是否另立 REQ（建議另立，本 REQ 不含）；若併入，影響本 REQ 排程。
- **OQ-5【PM】** base prompt 語言：英文（建議，對齊 CC 與模型訓練分佈）或繁中。
- **OQ-6【Lead】** REQ-195（TaskCreate）落地前，FR-202-05(e) 的條件式提示是否先以「建議使用可用的 task/todo 工具（若有）」措辭落地。

# 相依

- REQ-195（Task/Todo 追蹤，引用不重複）、REQ-196（`-p` max-turns／error_max_turns 語義）、REQ-200（工具呼叫畫面呈現）、REQ-008（CLAUDE.md 注入順序）、REQ-012（`-p` 協定／stdout 契約）、REQ-176（retention；無直接相依）
- ISSUE-4（session UUID 缺陷，handoff/ISSUE-4-session-resume-defect.md）
- handoff/CC-AGENTLOOP-sa-pm-lead.md；handoff/SA-197-swe-ommd-stall-lead.md
- 程式錨點：`main.rs:2003-2006`（print 註冊）、`main.rs:2216-2225`（互動註冊）、`agent.rs`（system_prompt 組裝、register_builtin_agent_types）、`loop_.rs:60/80/87/101-135`（max iterations／no-progress）、`settings.rs:411`（autocompact 僅設定欄位）、`tool/bash.rs`／`grep.rs`／`glob.rs`／`read.rs`（描述字串）
- 外部文件（2026-12-05 讀取）：Claude Code how-claude-code-works（gather→act→verify、auto-compaction）、tools-reference（工具職責、unix 預設不含 Glob/Grep、Bash exit 1 良性表）、best-practices（auto mode、subagent 委派）

# 建議里程碑

M2，建議與 issue #4／REQ-200 同批優先（使用者 2026-12-05：UX 問題優先修；本 REQ 為「ommd 能否勝任 swe 工作」的根因修正）。實際排程由 PM 決定。

# 變更紀錄

- 2026-12-05：初版。來源：handoff/CC-AGENTLOOP-sa-pm-lead.md（含 coordinator 2026-12-05 23:36–23:40 沙盒實測附錄）；SA-197 實證（67 步／62 次唯讀 bash／0 修改）；程式碼靜態確認（print 路徑僅 4 工具、無 base system prompt、no-progress guard 存在、autocompact 未實作）。
- 2026-12-06：依使用者 2026-12-06 裁決（專用工具預設停用、`--tools` 沿用 CC 語意）修訂 FR-202-01／FR-202-02：預設註冊集合改依 REQ-204 FR-204-02（bash 核心最小集），base prompt 改為依實際註冊工具生成。其餘 FR 不變。
