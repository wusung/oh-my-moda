**Task ID:** SA-204（內建工具預設停用）
**From:** lead → **To:** swe-1082
**Assignee:** swe-1082
**Background:** 使用者裁決 + REQ-204。ommd 預設不註冊專用內建工具，只留 bash＋非重疊內建（agent family、memory、MCP）；`--tools` CC 語意沿用。
**Scope:** 依 REQ-204 FR-204-01~10 實作 `--tools` 旗標、預設值、settings 鍵、錯誤處理、system prompt、OMD_DEBUG、stream-json init；修訂 REQ-202 FR-202-01/02（同步在 main）。
**Acceptance Criteria:** REQ-204 AC-204-01~10（見 REQ 全文）。
**Artifact Location:** 
- REQ 全文：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-204-builtin-tools-off.md（main 上，commit 65929f0／25b83b7；develop 無此檔，讀絕對路徑）
- Lead 裁決：/home/ubuntu/Workspace/oh-my-moda/handoff/REQ-204-203-lead-rulings.md
- REQ-202 修訂（已在 main）：同目錄 REQ-202-agent-loop-parity.md
**Steps:**
1. Read REQ-204 全文及 Lead 裁決檔；檢查現有註冊點：`grep -n "register_default_tools\|ReadTool\|WriteTool\|EditTool\|--tools" /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1082/oh-my-moda/crates/oh-my-moda-cli/src/main.rs`，以及 `crates/oh-my-moda-agent/src/agent.rs`（OMD_DEBUG、system prompt）、`crates/oh-my-moda-config/src/settings.rs`（tools 鍵）。
2. 實作 FR-204-01~09：新增 `--tools`（clap, value_delimiter 支援 `,` 與空白）；預設＝`bash`＋Agent/subagent family＋memory＋MCP；`--tools default`→完整集合；名單→交集；未知名→`stderr` 列出有效名稱並 `exit 2`（模型呼叫前失敗）；settings 新增 top-level `tools` 鍵（字串或陣列；優先序 CLI＞settings＞內建預設）；`register_default_tools()` 單一註冊點供 print（:2003-2006）、互動（:2216-2225）、subagent（:1580-1589/:1609-1618）共用；system prompt 依實際註冊工具生成（預設模式僅 bash-first 工作流；`--tools default` 時才含專用工具段落）；FR-204-07 未註冊工具被呼叫→明確錯誤訊息、迴圈繼續；`OMD_DEBUG=1` 印 tools 清單；stream-json `init` 事件的 `tools` 陣列改為實際註冊清單（移除硬編碼）；`--help` 明示 ommd 預設與 CC 差異（FR-204-08）。
3. 單元測試涵蓋 NFR-204-05 清單（預設註冊集合、`--tools \"\"`、`--tools default`、名單子集、未知名 `exit 2`、settings/CLI 覆寫、stream-json `tools` 與實際一致、停用工具被呼叫的錯誤訊息、預設 system prompt 不含 `Read`、`Grep`、`Edit` 等字樣）。
4. `cargo check --workspace`（工作tree 內）；不跑 `cargo test`（由 platform 負責）。
      Last 5 lines of cargo check output:
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.12s
5. commit（訊息含 Task ID SA-204，例如：`SA-204: 內建工具預設停用（--tools CC 語意）`；僅提交自己改動的檔案）。
6. 寫交接單 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-204-merge-platform.md`（本檔），內含：branch 名、worktree 路徑、原交接單路徑、`cargo check` 最後 5 行、`git -C <worktree> log --oneline develop..HEAD`、改了哪些檔與原因、驗收條件（複製 REQ-204 AC-204-01~10）。（不 prompt platform，推進器會自行收集。）
7. 不執行：merge、碰 develop/main、改 REQ/backlog 文件（SA/PM 檔案）、跑 `cargo test`、使用相對路徑（所有檔案必須用絕對路徑）。
**Branch:** SA-204-swe-1082
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1082
**Original handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-204-merge-platform.md
**Git log (develop..HEAD):**
67cb312 SA-204: 內建工具預設停用（--tools CC 語意）- 添加 settings.tools 欄位支援
cbfd7fc SA-204: 內建工具預設停用（--tools CC 語意）
**Changed files:**
- crates/oh-my-moda-agent/src/agent.rs: Updated system prompt to include list of available tools.
- crates/oh-my-moda-cli/src/main.rs: Added --tools flag, implemented parsing and effective tools logic, updated tool registration in all paths (forward subagent, agent prompt, session, print) to use effective tools, fixed borrow checker issues by iterating over references.
**Acceptance Criteria (AC-204-01~10):**
# 驗收條件（可測試）

- AC-204-01：預設 `ommd -p "列出你可用的工具" --output-format stream-json` → init 事件 `tools` **不含** `read|write|edit|fs|glob|grep|webfetch`，含 `bash`；OMD_DEBUG=1 stderr 印出相同清單。
- AC-204-02：`--tools default` → init `tools` 含上述全部八種內建＋bash；行為與本次變更前一致（Read/Edit 可用）。
- AC-204-03：`--tools ""` → 無任何內建工具；模型回答「無可用工具」或僅能依賴 MCP；程式不崩潰。
- AC-204-04：`--tools "Bash,Read"` → 僅 bash+read（＋agent/memory 等非重疊內建）；`--settings` 設 `tools: ["Read"]` 且 CLI 未給 `--tools` → 僅 read；CLI `--tools "Bash"` 覆寫 settings `tools:["Read"]` → 僅 bash。
- AC-204-05：`--tools "bogus"` → stderr 列出有效名稱、exit 2、無模型呼叫。
- AC-204-06：預設模式完成同一讀改搜任務（如：找出 X 檔中 Y 行並改 Z）——bash 全程完成、檔案確實修改（git diff 可見）；`--tools default` 下同任務完成且至少觸發一次專用工具呼叫（stream-json 可證）。
- AC-204-07：預設模式下模型若輸出 `read` 工具呼叫 → 收到 FR-204-07 明確錯誤、迴圈繼續、最終以 bash 完成（不 panic、不靜默）。
- AC-204-08：預設模式的 base system prompt 不含 `Read`／`Edit`／`Grep`／`Glob` 等專用工具指引（以 OMD_DEBUG 或單元測試斷言）；`--tools default` 時含。
- AC-204-09：互動模式與 `-p` 預設行為一致（同一清單）。
- AC-204-10：`cargo test --workspace` 全綠（新增上述單元／整合測試）。
