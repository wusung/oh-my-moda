# 互動模式工具呼叫與結果呈現（tool call／result rendering）

# 功能說明
互動模式下，ommd 目前**完全不顯示工具呼叫與其結果**：只有權限相關的 stderr 行（且自相矛盾），模型正在執行什麼、執行到哪、結果為何，使用者一無所知。Claude Code 的可觀察行為：每個工具呼叫印一行精簡標頭（`● Bash(<摘要>)`），下方以 `⎿` 縮排顯示結果摘要（前幾行＋截斷標記），模型在工具呼叫之間的說明文字照常顯示，工作中有 spinner 與經過時間；auto／bypass 權限模式下不逐條印權限通知。

【來源：handoff/OMMD-UX-display-sa-lead.md（2026-12-05，使用者原話「ommd 現在出的文字 人類應該是看不懂的」；GitHub issue #4：https://github.com/wusung/oh-my-moda/issues/4）；Claude Code interactive-mode 文件「Ctrl+O transcript viewer 顯示工具使用與執行詳情」（https://code.claude.com/docs/en/interactive-mode，2026-12-05 讀取）；CC TUI 具體字樣（`●`／`⎿`／spinner）依交接單中對 CC 觀察之描述，非文件逐字】

現況實測（2026-12-05，swe-ommd pane wD:pDM，部署 8a95f74）：47 個非空行中 30 行是同一格式的權限通知；每行 `Permission auto-approved (--permission-prompts auto): Execute bash command: <完整指令>：Manual 模式：需逐次核准`——前半稱已自動核准、後半稱需逐次核准（自相矛盾，字串組裝自 `loop_.rs:463` 與 `permission.rs:396` 的 reason 串接）；完整指令原樣印出（2–4 行、含 `cd <絕對路徑>`）；無任何工具結果、模型說明文字、進度指示。

# 使用者故事
作為在互動模式使用 ommd 的使用者，我希望能一眼看出模型正在呼叫哪個工具、輸入摘要是什麼、結果大致為何、還在進行還是已結束，而不是被逐次重複的權限通知淹沒。

# 功能需求 (FR)

- **FR-200-01（工具呼叫單行標頭）**：互動 TTY 下，每次工具呼叫印一行 `● <工具名>(<單行摘要>)`。摘要規範：去除換行（多行指令只取第一個非空行，**不得原樣傾印第二行起的內容**、不做 shell 語義解析、不展開 `~`）；超過 80 字元（或終端寬度餘量，取較小者）以 `…` 截斷；Bash 摘要＝指令首行；Write/Edit＝目標路徑；其他工具＝首個路徑／查詢字串參數，無則僅工具名。`●` 在無 UTF-8 能力終端降級為 `*`（見 OQ-1）。
- **FR-200-02（結果摘要）**：工具回傳後印 `⎿` 縮排區塊：預設顯示輸出前 3 行，其餘以 `… +N lines`（N＝省略行數）收尾；空輸出印 `⎿ (no output)`；`is_error` 顯示前 5 行（含第一行錯誤訊息）。完整輸出僅留在 transcript／tool_result，不重複傾倒到終端。
- **FR-200-03（模型文字不吞）**：模型在工具呼叫之間的說明文字照 REQ-154 現行行為顯示（含 marker 與空行）；工具渲染不得吞掉、改寫或重排模型文字，兩者依時間序交錯輸出。
- **FR-200-04（進度指示）**：工具執行期間（權限決策完成後～結果返回）與等待模型回應期間，顯示 spinner（或等價動態符號）＋經過秒數；結果到達或回答完成時該行消失。這裡指工具自己的 `<工具名> (Ns)` 指示；底部進度列是另一個指示，依 REQ-207 FR-207-05 留到回合結束。重繪 ≤10 Hz；非 TTY 不印。
- **FR-200-05（權限通知最小化，呈現層）**：`--permission-prompts auto`（或 permission mode 為 auto／accept／dontAsk 之自動放行情境）下，**不印任何逐次權限行**；`--permission-prompts user`（需互動核准）維持現行單次 `[y/n]` 提示流程，但提示字串不得再出現「auto-approved … 需逐次核准」式自相矛盾組合，且單一語言（FR-200-06）。**權限決策邏輯（誰核准、是否放行）不變，本條只改呈現。**（現行矛盾字串之缺陷判定與修復歸 lead 缺陷流程，本 REQ 規定其目標行為。）
- **FR-200-06（語言一致）**：本 REQ 新增／更動之使用者可見字串使用單一語言（建議英文，對齊 CC；見 OQ-2）。禁止中英夾雜的同一行字串（如 `Permission auto-approved …：Manual 模式：…`）。
- **FR-200-07（`-p` 不受影響）**：`--print` 及 `--output-format` 系列輸出與現行完全一致（不新增任何標頭／摘要行）；本 REQ 之渲染僅套用於互動 TTY。

# 非功能需求
- NFR-200-01：渲染不得新增任何模型請求；摘要截取為單次 O(n) 掃描；不得引入外部進程。
- NFR-200-02：非 TTY（pipe/redirect）零新增輸出；顏色沿用 REQ-154 的 NO_COLOR／TTY 判定。
- NFR-200-03：截斷不得破壞 UTF-8 字元邊界（以字元為單位計算長度）。
- NFR-200-04：實作維持 render.rs「純文字＋ANSI、無 TUI 框架」路線（REQ-154）；不引入 ratatui 等依賴。
- NFR-200-05：既有測試全綠（`cargo test --workspace`）；新增 pty 整合測試覆蓋 FR-01/02/05/07。

# 非目標（本 REQ 不做）
- 不修復 settings 解析警告（`permission rule not in effect … 語法無法解析`）——該項屬 lead 缺陷裁決範圍（handoff 交辦 lead）。
- 不處理「建議清單每輪重印」——REQ-046（v1）／REQ-198（完整版）範圍。
- 不複製 CC 完整 TUI（框線、主題色、transcript viewer 的 Ctrl+O 檢視器、modal）。
- 不改變 permission 決策結果、不改 `-p` 協定、不新增 slash 命令。
- REQ-154（角色標記／預打輸入）的既有規格不變；本 REQ 僅疊加工具呼叫層。

# 驗收條件（可測試）
- AC-200-01：pty 驅動互動 session，觸發一次 bash 工具（auto 模式）→ 輸出中**恰好一行**符合 `^● Bash(` 的標頭；不含「Manual 模式」字串；不含該指令第二行以後的內容。
- AC-200-02：工具輸出 >10 行時，`⎿` 區塊為前 3 行＋`… +N lines`（N 與實際行數相符）。
- AC-200-03：工具 `is_error` 時，`⎿` 區塊含錯誤前 5 行且含第一行錯誤訊息。
- AC-200-04：工具執行期間畫面出現工具的 `<工具名> (Ns)` 指示；結果印出後該指示消失。底部進度列此時仍在，不算違反（FR-207-05）。
- AC-200-05：模型於兩個工具呼叫之間的說明文字完整出現在輸出中，且出現順序與模型產生順序一致。
- AC-200-06：`--print "<prompt>"` 的 stdout 與本 REQ 落地前逐位元組一致（既有 `--print` 測試維持綠燈）。
- AC-200-07：`--permission-prompts auto` 連續 3 次工具呼叫，送出訊息後的輸出不出現 `auto-approved` 字串（啟動時的安全警告不在此限）；互動核准（prompts=user）路徑仍顯示單次詢問且無矛盾字樣。
- AC-200-08：`cargo test --workspace` 全綠。
- AC-200-09：非 TTY 管道執行互動指令（stdin=pipe）時，輸出不含 `●`／`⎿`／spinner 控制字元。

# 開放問題
- **OQ-1【Lead】** 非 UTF-8 終端的 `●`／`⎿` 降級字元（建議：`*` 與 `|`）；以及非 TTY 偵測沿用 `is_terminal()` 是否足夠。
- **OQ-2【PM】** 新增字串語言：全英文（建議，對齊 CC）或保留中文；現有中文字串（如 `Manual 模式`）是否一併遷移。
- **OQ-3【PM】** 摘要截斷長度：固定 80 字元 vs 依終端寬度動態；以及 Bash 摘要是否折疊 `cd <abs> && ` 前綴（建議不解析、原樣截斷）。
- **OQ-4【Lead】** spinner 實作方式（手寫 ANSI vs 既有依賴）與經過時間顯示格式（`3s`／`00:03`）。
- **OQ-5【PM】** 「建議清單每輪重印」是否併入本批修復（建議：否，REQ-046/198 已涵蓋；本 REQ 保持最小範圍）。

# 相依
- REQ-154（互動渲染層／render.rs／預打輸入）；REQ-153（permission gate／`--permission-prompts`）；REQ-012（`--print` 語義）；REQ-046／REQ-198（建議清單，鄰接但不含）；handoff/OMMD-UX-display-sa-lead.md；GitHub issue #4。
- 現況錨點：`crates/oh-my-moda-agent/src/loop_.rs:463`（auto-approved 行）、`:430-455`（`get_tool_description`）、`crates/oh-my-moda-config/src/permission.rs:396`（矛盾 reason 來源之一）。

# 建議里程碑
M2，最高優先（PM 2026-12-05 裁決：「這個 UX 問題優先修」、「PM 排最前」）。實際排程由 PM 決定。

# 變更紀錄
- 2026-12-05：初版。來源：handoff/OMMD-UX-display-sa-lead.md（使用者原話、issue #4、swe-ommd 實測畫面）；CC 行為依 interactive-mode.md（2026-12-05 讀取）與交接單所載 CC 觀察；範圍刻意最小化（不含 settings 解析警告、建議清單重印）。
- 2026-12-23：釐清 FR-200-04、AC-200-04（工具指示與底部進度列是兩個指示）與 AC-200-07（只檢查送出訊息後的輸出）。依據：PM 對 D-023、SA-200 的裁決。
