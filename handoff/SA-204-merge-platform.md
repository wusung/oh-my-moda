**Task ID:** SA-204（內建工具預設停用）
**From:** lead → **To:** swe-1082
**Assignee:** swe-1082
**Background:** 修復 agent.rs 中未註冊的 edit 工具，導致 boot2_tool_loop 測試失敗。此為 SA-204 任務的後續修正，使得內建工具預設停用功能的代理能正常註冊和使用編輯工具。
**Scope:** 在 crates/oh-my-moda-agent/src/agent.rs 中註冊基本工具（ReadTool、WriteTool、EditTool、BashTool、FsTool），以確保它們在代理工具循環中可用。
**Artifact Location:** 
- 變更的檔案：/home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1082/oh-my-moda/crates/oh-my-moda-agent/src/agent.rs
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1082/oh-my-moda/crates/oh-my-moda-agent/src/agent.rs
2. Edit 同檔：在 Agent::new 函數中註冊基本工具（ReadTool、WriteTool、EditTool、BashTool、FsTool）。
3. 執行 `cargo check --workspace` 並記錄最後 5 行輸出：
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   help: consider removing the dependency on `markdown`
   warning: `oh-my-moda-ui` (manifest) generated 4 warnings
       Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.03s
4. （已執行）驗證：`cargo check --workspace` 無錯誤，僅有警告。
**Notes:** 此修正僅影響代理的工具註冊，不影響其他功能。原 SA-204 的變更（內建工具預設停用）保持不變。
**Branch:** SA-204-swe-1082
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1082
**Original handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-204-merge-platform.md
**Git log (develop..HEAD):**
d2f56a0 Fix edit tool registration for agent (SA-204)
**Changed files:**
- oh-my-moda/crates/oh-my-moda-agent/src/agent.rs: 註冊基本工具（ReadTool、WriteTool、EditTool、BashTool、FsTool）以修正 edit 工具未註冊的問題。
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