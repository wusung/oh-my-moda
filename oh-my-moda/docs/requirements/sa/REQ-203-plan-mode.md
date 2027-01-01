# Plan mode（計畫模式）完整語意：EnterPlanMode／ExitPlanMode／plan 檔案／審批切換

# 功能說明

Claude Code 的 plan mode 讓模型**先研究、後提案、經使用者核准才動手**：在 plan mode 中模型可讀檔、跑探索用 shell（唯讀放行或經 classifier 審視），但**不編輯來源碼**；計畫完成後呼叫 ExitPlanMode 呈上計畫與審批選項，使用者核准後 session 切換到對應權限模式才開始 edit。ommd 目前只有一個粗糙的「Plan」權限模式殼子，與 CC 行為相去甚遠：

1. **plan mode 下所有工具都不執行**——`loop_.rs` 在 plan 模式對**每一個**工具呼叫（含 Read/Glob/Grep）都短路成 `Tool <name> execution planned (not executed due to plan mode)`（`crates/oh-my-moda-agent/src/loop_.rs:728-734` 與 `:956-964` 兩處）。模型連探索都無法進行，只能空想計畫。
2. permission gate 雖有 Plan 分檔（唯讀→Allow、寫入→Prompt；`permission.rs` `decide_plan_mode` 測試），但被上述短路架空。
3. **無 EnterPlanMode／ExitPlanMode 工具**（`permission_rules.rs` 的 KNOWN_TOOLS 名單收錄此二名稱供規則匹配，但 `crates/` 無任何實作）。
4. **無 plan 檔案**（無 `plansDirectory`、無 `~/.claude/plans/` 等價、無 `~/.moda/plans/`）、無審批 UI、無「核准後切換權限模式」。
5. `/plan` slash command 只印一行 `Permission mode would be set to: Plan`，**不改變任何設定**（`slash_commands.rs:241` 註解自承 `For now`）。
6. 無 Shift+Tab 循環、`--permission-mode plan` 旗標（CC 有）；啟用途徑僅 settings `permissions.mode: "plan"`。
7. 無 `plansDirectory`／`showClearContextOnPlanAccept`／`useAutoModeDuringPlan` 對應設定。
8. REQ-002（2025 年初版）把 plan 描述為「acceptEdits 的變體」，與 CC 實際語意不符；REQ-002 FR-002-04／AC-002-06 由本 REQ 細化取代。

【來源：CC permission-modes 文件（What happens in plan mode；Review and approve a plan；Set plan mode as the default；Shift+Tab 循環；`/plan`；approval 選項文字與 session 模式切換）、tools-reference（`EnterPlanMode`（No permission）、`ExitPlanMode`（Yes）列於工具表）、settings-reference 索引（`plansDirectory`「Choose where plan mode writes plan files」、`showClearContextOnPlanAccept`、`useAutoModeDuringPlan`），https://code.claude.com/docs/en/permission-modes、tools-reference、settings-reference（2026-12-06 讀取）；ommd 現況：上列程式碼錨點＋`settings.rs:318 PermissionMode` enum、`permission.rs` Plan 分支】

CC 行為要點（2026-12-06 讀取）：
1. 進入方式：`Shift+Tab` 循環（default → acceptEdits → plan；bypass/auto 插在 plan 之後）、`/plan` 單次前綴、`--permission-mode plan` 啟動、settings `permissions.defaultMode: "plan"`。
2. plan mode 中：讀檔與探索性 shell 可執行（依可用性）：有 bypass 權限的互動終端→不 prompt；有 auto mode 且 `useAutoModeDuringPlan`（預設開）→ classifier 審 shell（critical-path 除外），核准即跑、駁回即擋；兩者皆無 → 非唯讀命令 prompt；**編輯一律擋下**（上述全不成立時例外：有 bypass 的互動終端）。
3. 計畫就緒後 Claude 呈現審批選單：「Yes, and use auto mode」（auto 不可用時改顯示「Yes, auto-accept edits」；session 以 bypass 啟動時顯示「Yes, and switch to BYPASS PERMISSIONS…」）／「Yes, manually approve edits」／「No, keep planning」。
4. **核准即切換權限模式**（auto／acceptEdits／manual／bypass 端視所選選項），之後正常編輯；再按 Shift+Tab 可回 plan。
5. `Ctrl+G` 以預設編輯器開啟 plan 檔直接編輯；`showClearContextOnPlanAccept=true` 時選單多一個「核准並清空規劃上下文」選項。
6. plan 檔位置：`~/.claude/plans/` 或 `plansDirectory` 設定值指定；plan 檔為 session 專屬且豁免 `.claude` 寫入保護。
7. 核准 plan 會順帶為 session 生成標題（除非已命名）。
8. `-p`／SDK／非互動：plan mode 的編輯封鎖**照常生效**。

# 使用者故事

作為使用者（或派工給 ommd 的 lead），我希望模型面對陌生程式庫先產出可審閱的修改計畫、經我核准後才動手，而不是上來就散改、或在只讀規劃時連檔案都讀不了；核准計畫本身就是「開始動手」的開關。

# 功能需求 (FR)

- **FR-203-01（檔案編輯一律擋下，非唯讀 Bash 依權限規則）**：修正 `loop_.rs` plan 分支，依據 CC 2.1.358 實測（結果於 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/D-314/README.md`）：
  - Read-only class 工具（Read／Glob／Grep／Fs 讀操作／唯讀 Bash，依既有 ToolClass 判定）**照常執行**（實測：`ls`、`cat` 正常回傳輸出）。
  - `Write`、`Edit`：`-p` 下一律不執行，`allow` 規則不能略過；互動模式一律詢問（有 allow 規則也詢問），同意後寫入、拒絕則不寫，`deny` 規則仍優先。子代理與 `auto` 可用時相同（互動詢問、`-p` 拒絕，423ed5a78 實測）；遠端控制未實測，維持拒絕（PM 2027-01-01，D-384）（實測：`Cannot write to <路徑> while in plan mode.`，無論有無 `allow` 規則皆相同）。
  - 非唯讀 Bash：`deny` → 拒絕（`Permission to use Bash with command … has been denied.`）；`allow` → 執行（`Bash` 或 `Bash(touch:*)`）；其餘互動時詢問，`-p` 拒絕。實測：`allow Bash` 下 `touch` 成功；`allow Bash`＋`deny Bash(touch:*)` 下被拒絕。
  - MCP 工具：`readOnlyHint: true` 的工具依一般權限規則（`allow` 執行、其餘詢問）；其他 MCP 工具（`readOnlyHint: false` 或未宣告）在 plan mode 一律擋下，`allow` 也不能略過（實測：`Cannot call mcp__box__put while in plan mode.`）。沒有宣告 `readOnlyHint` 的視為非唯讀（未實測，採較嚴格的一邊）。
  - 工具結果文字：`Cannot write to <路徑> while in plan mode.`（寫入工具）、`Cannot call <工具> while in plan mode.`（非寫入工具）。
  - 判斷順序：deny → plan → 詢問（lead 技術裁決），避免「問了又不執行」。
  - `permissions.deny` 存在（settings 可設定 `deny` 與 `allow`）。
  - 適用範圍：`-p` 編輯封鎖已實測（模型輸出為計畫文字，不掛起、不自動退出 plan）；互動主會話與子代理**未實測**，以 pm 裁決為準；remote control 未實測。
  - D-162：ommd 的 `auto`（非 `--permission-prompts none`，後者是自動拒絕，見 REQ-043 P3）。plan 下 `Write` 不執行；非唯讀 Bash 不自動核准，視同 `user`。
- **FR-203-02（EnterPlanMode 工具）**：新增內建工具 `EnterPlanMode`（無參數、無 side effect、免審批）：把 session 切入 plan mode，回傳 plan-mode 使用說明（可讀探索、不可編輯、完成後以 ExitPlanMode 提交）。已在 plan mode 時為冪等 no-op。
- **FR-203-03（ExitPlanMode 工具）**：新增內建工具 `ExitPlanMode(plan: string)`：將 plan 以 markdown 寫入 `<plansDir>/<session-id>-<seq>.md`（預設 `~/.moda/plans/`，可由 settings `permissions.plansDirectory` 覆寫；目錄 0700、檔案 0600）；隨即呈現審批互動（TUI）：顯示 plan 全文＋選單（方向鍵＋Enter，文案英文）：①`accept-auto`（核准並切換 AcceptEdits；bypass 可用時附 `accept-bypass` 變體）②`accept-manual`（核准並切 Manual 逐項核准）③`keep-planning`（不核准；把選項與使用者回饋作為 tool_result 回傳給模型）。hook 可攔截 ExitPlanMode（matcher `ExitPlanMode`，見 OQ-3 裁決）；hook 在 plan 檔寫入**之前**執行。`Ctrl+G` 編輯 plan 不納入本批（見 OQ-2 裁決）。
- **FR-203-04（核准＝模式切換）**：核准後 session permission mode 由 plan 切換為所選模式（FR-203-03 的 ①/②/bypass），立即生效並顯示一行確認；`Plan→X` 切換記入 session log；再次進入 plan 需重新 EnterPlanMode 或 `/plan`。
- **FR-203-05（啟用途徑補齊）**：`/plan` slash command 真正切換 mode（開↔關），不再只印訊息；`--permission-mode plan`（或等價 `--permission-mode=plan`）CLI 旗標；settings `permissions.defaultMode: "plan"`（若 `defaultMode` 已支援 plan 字串則僅驗證可用）。互動模式 `Shift+Tab` 循環**本批不做**（Lead 裁決 2026-12-06，見 OQ-4）；`Shift+Tab` 模式狀態機列後續獨立 REQ。
- **FR-203-06（plan 檔與 scratchpad 豁免）**：當前 session 的 plan 檔（`<plansDir>/<session-id>-<seq>.md`）與本會話 scratchpad（`OMMD_SCRATCHPAD_DIR`／`scratchpad_dir`）為 plan mode 下允許寫入的例外路徑（即使其他路徑全部擋下），且不觸發 REQ-172 類保護路徑警告；scratchpad 解析後指向受保護路徑（例：`.git`）時不豁免，改走 FR-203-01 的 placeholder；非本會話 scratchpad 的寫入一律走 FR-203-01 的 placeholder。
- **FR-203-07（非互動語義）**：`-p` 且 plan mode：編輯封鎖照常生效；模型輸出即計畫文字；ExitPlanMode 不彈 UI，其參數 `plan` 直接作為 `-p` 最終輸出印出（或以 `--output-format json` 包在結果 JSON 中），程序隨後結束——對齊「plan 審批只能在互動端完成」的 CC 語義。`-p` 預設不得因 plan mode 掛起等待輸入。**【PM 修訂 2026-12-20，對標 CC，由 D-065 落地】** 「ExitPlanMode 參數作為 `-p` 最終輸出」一句作廢：CC 2.1.353 在 `-p`／SDK 非互動下不提供 EnterPlanMode／ExitPlanMode（硬呼叫回 is_error `No such tool available: ExitPlanMode. ExitPlanMode is disabled for this session, in subagents as well as here.`）；`-p` 且 plan mode 時，最終輸出＝模型的計畫文字（見 AC-203-06），編輯封鎖照常、不掛起、不自動退出 plan。
- **FR-203-08（設定項）**：settings 新增 `permissions.plansDirectory`（string，預設 `~/.moda/plans`）；`showClearContextOnPlanAccept`（bool，預設 false；**本批不實作**，見 OQ-7 裁決——僅選配記載、AC 不驗；未來獨立 REQ 再議）；`useAutoModeDuringPlan` 不適用（ommd 無 auto classifier）——於文件註明忽略。以上未知鍵維持現行「靜默忽略」並加文件說明（不 fail）。
  - **PM 2027-01-01：** 專案層與 local 層的 `plansDirectory` 解析符號連結後在專案根之外時，忽略並警告，改用預設目錄（使用者層不受限）。plan 檔豁免只適用於預設目錄（`~/.moda/plans/`，雖在受保護的 `.moda` 內仍豁免），以及不在受保護路徑內的自訂目錄。其他受保護路徑寫入維持 REQ-153 AC-153-13（plan 下互動詢問、`-p` 拒絕），與 AC-203-01-c 的差異待 sa 實測 CC 後再裁。**PM 2027-01-01（D-384）：plan 下 `-p` 的拒絕含 `--permission-prompt-tool`：受保護路徑寫入直接拒絕，核准工具不得放行**（安全理由：受保護路徑不得比一般路徑寬）。CC 帶核准工具的行為待 sa 實測。
- **FR-203-09（模式狀態可觀測）**：status line / 啟動 banner / session log 顯示目前 permission mode（含 `plan`）；核准切換時印一行 `plan mode → acceptEdits`。
- **FR-203-10（工具註冊與文件）**：EnterPlanMode／ExitPlanMode 註冊進互動預設工具集（同 REQ-202 的註冊單一化）；**【PM 修訂 2026-12-20】** `-p`／SDK 非互動（含 subagent）不註冊兩工具（對標 CC，見 D-065）；`--help`／docs 列出 plan 模式行為與 `/plan`。

# 非功能需求

- NFR-203-01：plan 檔寫入失敗（磁碟滿／權限）時 ExitPlanMode 回傳錯誤給模型並**不**切換模式，不得靜默吞掉。
- NFR-203-02：plan 模式下的唯讀判定沿用 permission gate 既有 ToolClass 判定，不新增平行判斷邏輯；新增工具時預設歸類為「需 placeholder」。
- NFR-203-03：審批 UI 不得破壞 REQ-200 的渲染契約（spinner 停止、plan 全文渲染、選項可鍵盤選擇）；非 TTY 絕不輸出審批選單控制碼。
- NFR-203-04：`cargo test --workspace` 全綠；新增：plan mode 唯讀放行＋寫入 placeholder 的整合測試、ExitPlanMode 核准後模式切換測試、plan 檔豁免測試、`-p` plan 輸出測試。
- NFR-203-05：不引入新外部依賴；plansDirectory 處理沿用既有路徑展開工具（若有 `~` 展開則一致，否則文件註明不展開）。

# 非目標（本 REQ 不做）

- 不實作 auto mode classifier／`useAutoModeDuringPlan`（ommd 無 classifier；REQ-153 已明示 ommd auto ≠ CC auto）。
- 不實作 EnterWorktree/ExitWorktree（已有 REQ-189）；不做 plan → 自動建 worktree。
- 不複製 CC 審批選單的逐字文案；只對齊語義（核准／持續規劃／模式切換）。
- 不處理「核准後 session 自動命名」（CC 會以 plan 生成 session 標題；ommd 可另立或併入 REQ-056，本 REQ 列 OQ）。
- 不改 REQ-002 文本（由 lead／PM 決定是否回填 REQ-002 標注「由 REQ-203 細化」）。
- 不新增 plan 的多模型協作、plan 版本歷史、plan diff（未來需求另立）。

# 驗收條件（可測試）

- AC-203-01：`settings.permissions.mode=plan` 下，逐條驗證（每條皆須附對照組：同一呼叫在 `default` 模式 + `allow` 時確實會執行並改變檔案，方為有效結論；實測結果於 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/D-314/README.md`）：
  - AC-203-01-a：Read/Glob/Grep 工具正常回傳結果（修正現況 loop_.rs 短路）。對照組：default 模式同樣正常回傳。
  - AC-203-01-b：唯讀 Bash（`ls`、`cat`）直接執行並回傳輸出。對照組：default 模式同樣執行。
  - **PM 裁決（2027-01-01，依 sa 的 CC 2.1.358 實測）：** AC-203-01-c、e 只適用 `-p`。互動模式 plan 下 `Write`／`Edit` 一律詢問（有 allow 規則仍詢問），允許後寫入、拒絕則不寫；取代 D-314 裁決的互動部分（D-384）。
  - AC-203-01-c：`-p` 時 Write/Edit 回傳 `Cannot write to <路徑> while in plan mode.`，**檔案未被修改**（git status 乾淨）。對照組：default 模式 + allow 確實建立／修改檔案。
  - AC-203-01-d：非唯讀 Bash 依權限規則判定：`deny` 拒絕（`Permission to use Bash with command … has been denied.`）、`allow` 執行（`Bash` 或 `Bash(touch:*)`），其餘互動時詢問、`-p` 拒絕；對照組：default 模式 + allow 確實執行。
  - AC-203-01-e：`-p` 且有 `allow` 規則時，Write/Edit 仍不執行（`Cannot write to <路徑> while in plan mode.`，allow 不能略過 plan 檢查）。對照組：default 模式 + 同 `allow` 確實執行。
  - AC-203-01-f：ommd `auto`（D-162）：plan 下 `Write` 不自動核准（`-p` 不執行，互動詢問；PM 2027-01-01）；非唯讀 Bash 不自動核准，視同 `user`（非 `--permission-prompts none`，後者是自動拒絕，見 REQ-043 P3）。對照組：default 模式 + auto 確實執行。
  - AC-203-01-g：`-p` 且 plan mode，編輯封鎖照常生效，最終輸出為模型計畫文字，退出碼 0、不等待輸入、不寫任何來源檔（同 AC-203-06）。
  - AC-203-01-h：MCP 工具：`readOnlyHint: true` 依一般權限規則（`allow` 執行、其餘詢問）；其他 MCP 工具在 plan mode 一律擋下（`Cannot call <工具> while in plan mode.`），`allow` 也不能略過。沒有宣告 `readOnlyHint` 的視為非唯讀（未實測，採較嚴格的一邊）。
- AC-203-02：互動 session 中 `/plan` 進入 plan mode（狀態行顯示 `plan`），再 `/plan` 退出回 Manual；~~非互動 `--print` 呼叫 ExitPlanMode 不阻塞、退出碼 0、stdout 含 plan 全文。~~ **【PM 修訂 2026-12-20】** 非互動部分改為：`--print` 在 plan mode 下不阻塞、退出碼 0、stdout 為計畫文字（同 AC-203-06）；不要求 `-p` 提供或呼叫 ExitPlanMode（CC 在 `-p` 不提供，D-065 負責移除）。
- AC-203-03：模型在 plan 模式下呼叫 ExitPlanMode → TUI 顯示 plan 全文＋審批選項；選「核准並逐項核准」→ mode 變 Manual 且隨後 Edit 呼叫觸發逐次審批；選「繼續規劃」→ mode 維持 plan、模型收到「使用者要求繼續規劃：<回饋>」。
- AC-203-04：審批核准後 `~/.moda/plans/`（或 plansDirectory 設定值）出現 plan 檔、權限 0600、內容為模型提交的 plan 原文；`plansDirectory` 指到唯讀目錄時 ExitPlanMode 失敗且 mode 不變、錯誤進 tool_result。
- AC-203-05：plan 檔豁免——plan mode 下模型以 Write 寫 plan 檔路徑成功、寫同目錄其他檔案被 placeholder 擋下。
- AC-203-06：`-p "規劃 X"`（settings mode=plan）→ 輸出為計畫文字、退出碼 0、不等待輸入、不寫任何來源檔。
- AC-203-07：`--help`／docs 明示 Shift+Tab 未支援（Lead 裁決 2026-12-06：本批不實作，見 OQ-4）；`Shift+Tab` 模式狀態機列後續獨立 REQ。
- AC-203-08：`cargo test --workspace` 全綠；`grep -n "plan" docs/usage.md`（或等效文件）列有 plan mode 使用說明與 REQ-203 連結。
- AC-203-09（回歸）：非 plan 模式（manual/acceptEdits/auto/accept）下，工具執行路徑與 REQ-153 現行測試行為一致（既有 `decide_*` 測試全綠）。

# 開放問題

- **OQ-1【PM 已裁決】** 本 REQ 與 REQ-002 的關係：建議 REQ-002 FR-002-04/AC-002-06 標註「語意由 REQ-203 細化」，不重寫 REQ-002。
- **OQ-2【Lead 已裁決 2026-12-06】** ExitPlanMode 核准選項沿用現有 permission 提示的選單范式——方向鍵＋Enter 的選單（非 y/n 單鍵，選項 ≥3 個時單鍵有歧義）；文案英文（對齊 REQ-202 OQ-5）；顯示 plan 全文與選項（accept-auto／accept-manual／keep-planning，bypass 可用時加 bypass 變體）。**Ctrl+G 不納入本批**——需外部編輯器整合與回寫 plan 檔流程，列後續獨立 REQ，不得為此阻塞或複雜化 FR-203-03。AC-203-03 依此驗收。
- **OQ-3【Lead 已裁決 2026-12-06】** 不新增專用 hook 事件、不改 PreToolUse schema；matcher 即工具名字串 `ExitPlanMode`（`EnterPlanMode` 同理，KNOWN_TOOLS 已含兩者）。`tool_input`＝`{plan: string}`；exit 2／decision block 之語意與既有工具一致——阻擋 ExitPlanMode 並回饋模型；hook 在 plan 檔寫入**之前**執行。
- **OQ-4【Lead 已裁決 2026-12-06】** `Shift+Tab` 循環本批不做。TUI 目前無 mode 狀態機；AC-203-07 取「`--help`／docs 明示未支援」分支；`/plan`、`--permission-mode plan`、settings `permissions.defaultMode: "plan"` 為正式入口。mode 狀態機＋Shift+Tab 循環列後續獨立 REQ，不擋本批其餘 FR。
- **OQ-5【Lead 已裁決 2026-12-06】** plan 檔 retention 跟隨 REQ-176（cleanupPeriodDays）：同一清理週期掃除 plansDirectory 下符合 `<session-id>-<seq>.md` 命名、mtime 逾保留期的檔案；使用者自訂 plansDirectory 亦適用（ommd 建立的檔案，不因路徑自訂而豁免）。已於 REQ-176 新增 FR-176-12 明文化，本 REQ 命名格式與之一致。
- **OQ-6【PM 已裁決】** 核准後是否仿 CC 以 plan 生成 session 標題（依賴 REQ-056）？建議不做。
- **OQ-7【已裁決 2026-12-06，Lead】** `showClearContextOnPlanAccept` 不實作本批。以選配 FR 記載、預設 false、AC 不驗；依賴 session 上下文清空語義（session persistence／compact 一致性）尚未落地，強做會引入不可驗證的行為。後續待該語義成熟獨立立案。

# 相依

- REQ-002（permission modes，本 REQ 細化其 plan 語意）、REQ-153（permission gate／`permission_rules.rs`／ToolClass）、REQ-154（互動渲染）、REQ-200（工具呼叫呈現）、REQ-202（工具註冊單一化，本 REQ 新工具掛同一註冊點）、REQ-172（寫入保護／豁免語義參照）、REQ-176（retention，OQ-5）、REQ-056（session name，OQ-6）、REQ-189（EnterWorktree，互補不重疊）
- 程式錨點：`crates/oh-my-moda-agent/src/loop_.rs:728`、`:956`（plan 短路，需改）；`crates/oh-my-moda-config/src/permission.rs`（`decide_plan_mode` 測試保留、行為保留）；`crates/oh-my-moda-agent/src/slash_commands.rs:238-249`（`/plan` 假切換，需改真切換）；`crates/oh-my-moda-config/src/settings.rs`（PermissionMode::Plan、plansDirectory）；`crates/oh-my-moda-config/src/permission_rules.rs`（KNOWN_TOOLS 已含 enter/exitplanmode）
- 外部文件（2026-12-06 讀取）：permission-modes（plan mode 段、Shift+Tab、審批選項、`/plan`、plansDirectory 參照、保護路徑豁免）、tools-reference（EnterPlanMode／ExitPlanMode 列入工具表）、settings-reference（plansDirectory／showClearContextOnPlanAccept／useAutoModeDuringPlan 索引項）

# 建議里程碑

M2（建議與 REQ-202 agent loop 對齊同批或緊接其後：plan mode 是 FR-202 工作流的 natural checkpoint，且同改註冊點與 loop_.rs）。實際排程由 PM 決定。

# 變更紀錄

- 2026-12-06：初版。來源：CC permission-modes／tools-reference／settings-reference（2026-12-06 讀取）；ommd 現況自測（PermissionMode::Plan 列舉、loop_.rs 全工具短路、permission gate 唯讀放行被架空、/plan 假切換、無 plan 檔案／無 ExitPlanMode 實作）；修正 REQ-002 plan 語意過時描述。
- 2026-12-06：落地 Lead 裁決（handoff/REQ-204-203-lead-rulings.md）：OQ-2（選單范式：方向鍵＋Enter、英文文案 accept-auto／accept-manual／keep-planning＋bypass 變體；Ctrl+G 不納入本批）、OQ-3（matcher＝`ExitPlanMode`，不改 PreToolUse schema，tool_input={plan}，exit 2 語意同既有工具，hook 先於 plan 檔寫入）、OQ-4（Shift+Tab 本批不做，AC-203-07 取 --help/docs 分支）、OQ-5（retention 跟隨 REQ-176，REQ-176 新增 FR-176-12）、OQ-7（showClearContextOnPlanAccept 不實作，選配記載、AC 不驗）；FR-203-03／05／08、AC-203-07 同步更新。OQ-1／OQ-6 已裁決。
- 2026-12-20：PM 修訂（對標 CC；lead 於 rc.11 驗收指出 AC-203-02 與 D-065 方向相反）：FR-203-07「ExitPlanMode 參數作為 -p 最終輸出」作廢、FR-203-10 `-p` 不註冊 EnterPlanMode／ExitPlanMode、AC-203-02 非互動段改為「plan mode 下 -p 不阻塞、exit 0、輸出計畫文字」。依據：sa CC 2.1.353 黑箱實測 /home/ubuntu/Workspace/oh-my-moda/handoff/D-059-sa-cc-exitplanmode.md。實作由 D-065（v0.9.0）負責；SA-203 驗收不以 -p 下 ExitPlanMode 行為判定，AC-203-04 的 plan 檔核准流程以互動（PTY）路徑驗。
- 2026-12-29：D-314 實測 Claude Code 2.1.358 plan mode（lead 補測，結果於 /home/ubuntu/Workspace/oh-my-moda/docs/architecture/D-314/README.md；隔離 HOME、disableAutoMode、--model claude-sonnet-4-5、本機 stub）：Write/Edit 於 plan mode 下一律不執行，允許 `allow` 皆回傳 `Cannot write to <路徑> while in plan mode.`；非唯讀 Bash `deny` 拒絕、`allow Bash`/`Bash(touch:*)` 執行，`allow`＋`deny` 時工具直接移除；唯讀 Bash 直接執行；MCP `readOnlyHint: false` 一律擋下（`Cannot call <工具> while in plan mode.`，`allow` 亦不能略過）、`readOnlyHint: true` 依一般權限規則、未宣告 `readOnlyHint` 視為非唯讀（未實測、採較嚴格一邊）。互動核准與子代理未實測。FR-203-01 與 AC-203-01 已依實際結果重寫，D-162 改用 ommd `auto`。

## plan 模式寫入的 CC 實測（sa 2027-01-01；AC-153-13 與 AC-203-01-c／e 的矛盾，待 PM 裁決）

CC 2.1.358，隔離 HOME、loopback stub、`permissions.disableAutoMode`，畫面頁尾確認為 `plan mode on`。輸出：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/plan-prot/out/`（`cc.txt`、`cc2.txt`、`cc3.txt`）。`Write` 建立新檔：

| 目標 | 互動 plan | `-p` plan |
|---|---|---|
| 一般檔 `a.txt`（有無 `Edit`／`Write` allow 皆同） | **詢問** `Do you want to create …?`，選 `Yes` 後寫入成功 | 不寫：`Cannot write to <路徑> while in plan mode.` |
| `.git/hooks/pre-commit`（有無 allow 皆同） | 詢問；無 allow 時已按 `Yes` 驗證寫入成功 | 不寫：`Claude requested permissions to edit <路徑> which is a sensitive file.` |
| `.claude/settings.json` | 詢問（第 2 選項為本會話允許編輯 `.claude`）；`Yes` 後寫入 | 不寫：`Claude requested permissions to write to <路徑>, but you haven't granted it yet.` |
| `~/.bashrc` | 詢問 | 不寫：`…which is a sensitive file.` |

- 結論：**AC-153-13（互動詢問、`-p` 拒絕）與 CC 一致。** AC-203-01-c、e「檔案未被修改、`allow` 不能略過」只在 `-p` 成立；D-314 的實測是 `-p`。
- 建議改法（預設）：c、e 限定 `-p`；另加互動條：plan 下 `Write`／`Edit` 一律詢問（有 allow 規則仍詢問），允許後寫入、拒絕則不寫。`-p` 受保護路徑的訊息是權限訊息，不是 plan 訊息。
- 未測：`bypassPermissions` 起始的 plan。

### 補測：Edit、子代理、auto 可用時（同版本；`cc4.txt`、`cc7.txt`、`cc8.txt`）

| 情境 | 結果 |
|---|---|
| 互動 plan `Edit`（一般檔、`.git/hooks`） | 詢問 `Do you want to make this edit to …?`，`Yes` 後修改成功 |
| `-p` plan `Edit` | `Cannot write to <路徑> while in plan mode.` |
| 互動 plan，子代理 `Write`（一般檔、受保護） | 詢問，標示 `from the general-purpose agent`，`Yes` 後寫入 |
| `-p` plan，子代理 `Write` | 不寫：`Permission to use Write has been denied…` |
| auto 可用的 plan，一般檔 | 與停用 auto 相同：互動詢問、`-p` 回 plan 訊息；分類器未被呼叫 |
| auto 可用的 plan，`.git/hooks`（互動與 `-p`） | **不詢問，交給分類器**：放行 → **寫入成功**；阻擋 → `Permission for this action was denied by the Claude Code auto mode classifier. Reason: …` |

- auto 需在沙盒中不設 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` 才可用（設了則回 `Auto mode is unavailable…`，互動改為詢問、預設 `No`）。互動首次呼叫分類器前會出現一次性的計費公告。分類器回應由 stub 給定。
- **PM 裁決（2027-01-01）：** 不照 CC，列為安全例外：plan 下受保護路徑不交給分類器，互動詢問、`-p` 拒絕。理由：plan 模式下一般檔案都要詢問，受保護路徑（寫入即可執行，例 `.git/hooks`）不得比較寬鬆。

## CC 2.1.358 實測：plan 模式 `-p` 帶 `--permission-prompt-tool`（sa 2027-01-01，`docs/architecture/SA-203-ppt/`）

`useAutoModeDuringPlan: false`：

| 寫入目標 | 核准工具 `allow` | `deny` | 不帶工具 |
|---|---|---|---|
| 一般檔案 | 呼叫工具，寫入 | 呼叫工具，不寫 | `Cannot write to … while in plan mode.` |
| `.git/hooks/pre-commit`（`Write`、`Bash`） | 呼叫工具，**寫入** | 呼叫工具，不寫 | `… which is a sensitive file.` |
| `.claude/settings.json` | 呼叫工具，**寫入** | 呼叫工具，不寫 | `… you haven't granted it yet.` |

`default` 模式帶工具 `allow`：四項都寫入。

`useAutoModeDuringPlan` 預設（開），本探針分類器不可用：受保護寫入**不呼叫核准工具**，`Auto mode is unavailable`，結束碼 1；一般檔案仍呼叫工具。分類器可用時的行為未量。

D-384（受保護路徑直接拒絕、核准工具不得放行）比 CC 嚴。

**PM 裁決（2027-01-01）：**
- 受保護路徑：維持 D-384 拒絕，記為安全例外。理由：寫入 `.git/hooks`、設定檔可導致執行任意程式或放寬權限，plan 模式下不得由自動核准工具在無人檢視時放行。
- 一般檔案：照 CC，`-p` 帶 `--permission-prompt-tool` 時交核准工具，`allow` 寫入、`deny` 不寫；不帶工具維持拒絕；`allow` 規則仍不能略過（取代 FR-203-01「`-p` 下一律不執行」在帶核准工具時的部分）。追蹤於 D-444。
- 分類器不可用時受保護寫入直接拒絕：與上列一致。

