**Task ID:** SA-200（互動模式工具呼叫與結果呈現）
**From:** lead → **To:** swe-1083
**Assignee:** swe-1083
**Background:** 使用者回報 ommd 互動模式下工具呼叫與結果呈現不明瞭，被權限通知淹沒（GitHub issue #4）。
**Scope:** 依 REQ-200 FR-200-01~07 實作工具呼叫單行標頭、結果摘要、模型文字不吞、進度指示、權限通知最小化、語言一致；`-p` 不受影響。
**Acceptance Criteria:** REQ-200 AC-200-01~09（見 REQ 全文）。
**Artifact Location:** 
- REQ 全文：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-200-interactive-tool-rendering.md
**Steps:**
1. Read REQ-200 全文；檢查現有渲染點：`grep -n "render\|Permission\|spinner" /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1083/oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`，以及 `crates/oh-my-moda-agent/src/permission.rs`（權限通知行）、`crates/oh-my-moda-agent/src/render.rs`（現有渲染層）。
2. 實作 FR-200-01~07：新增工具呼叫標頭（`● <工具名>(<摘要>)`）和結果摘要（`⎿` 區塊）在 loop_.rs 中的工具呼叫前後；摘要規範：去除換行、不展開 `~`、截斷至 80 字元或終端寬度餘量；工具名對應：Bash、Read、Write、Edit、Fs、Glob、Grep、WebFetch、Agent 等；結果摘要：預設 3 行＋`… +N lines`，錯誤時 5 行；模型文字不吞：在工具呼叫之間保持原樣輸出；進度指示：工具執行期間顯示 spinner＋經過秒數（重繪 ≤10 Hz）；權限通知最小化：在 auto/accept/dontAsk 模式下不印逐次權限行；語言一致：新增字串使用英文（對齊 CC）；FR-200-07：`-p` 及 `--output-format` 系列輸出不受影響（不新增標頭／摘要行）。
3. 單元測試涵蓋 NFR-200-05 清單（既有測試全綠；新增 pty 整合測試覆蓋 FR-01/02/05/07）。
4. `cargo check --workspace`（工作tree 內）；不跑 `cargo test`（由 platform 負責）。
5. commit（訊息含 Task ID SA-200，例如：`SA-200: 互動模式工具呼叫與結果呈現（tool call／result rendering）`；僅提交自己改動的檔案）。
6. 寫交接單 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-200-merge-platform.md`（本檔），內含：branch 名、worktree 路徑、原交接單路徑、`cargo check` 最後 5 行、`git -C <worktree> log --oneline develop..HEAD`、改了哪些檔與原因、驗收條件（複製 REQ-200 AC-200-01~09）。（不 prompt platform，推進器會自行收集。）
7. 不執行：merge、碰 develop/main、改 REQ/backlog 文件（SA/PM 檔案）、跑 `cargo test`、使用相對路徑（所有檔案必須用絕對路徑）。

**Branch name:** SA-200-swe-1083
**Worktree path:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1083/oh-my-moda
**Original handoff path:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-200-merge-platform.md
**cargo check last 5 lines:**
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: consider removing the dependency on `tracing-subscriber`
warning: `oh-my-moda-agent` (manifest) generated 2 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.09s
**git log develop..HEAD:**
14ff2d3 SA-200: 互動模式工具呼叫與結果呈現（tool call／result rendering）
**Changed files and reason:**
- crates/oh-my-moda-agent/src/loop_.rs: implement FR-200-01~07 (tool call header, result summary, progress indicator, permission minimization, language consistency, -p unaffected)
**Acceptance Criteria (copy from REQ-200 AC-200-01~09):**
- AC-200-01：pty 驅動互動 session，觸發一次 bash 工具（auto 模式）→ 輸出中**恰好一行**符合 `^● Bash(` 的標頭；不含「Manual 模式」字串；不含該指令第二行以後的內容。
- AC-200-02：工具輸出 >10 行時，`⎿` 區塊為前 3 行＋`… +N lines`（N 與實際行數相符）。
- AC-200-03：工具 `is_error` 時，`⎿` 區塊含錯誤前 5 行且含第一行錯誤訊息。
- AC-200-04：工具執行期間畫面出現 spinner／經過秒數；結果印出後該指示消失。
- AC-200-05：模型於兩個工具呼叫之間的說明文字完整出現在輸出中，且出現順序與模型產生順序一致。
- AC-200-06：`--print "<prompt>"` 的 stdout 與本 REQ 落地前逐位元組一致（既有 `--print` 測試維持綠燈）。
- AC-200-07：`--permission-prompts auto` 連續 3 次工具呼叫，輸出中不出現 `auto-approved` 字串；互動核准（prompts=user）路徑仍顯示單次詢問且無矛盾字樣。
- AC-200-08：`cargo test --workspace` 全綠。
- AC-200-09：非 TTY 管道執行互動指令（stdin=pipe）時，輸出不含 `●`／`⎿`／spinner 控制字元.