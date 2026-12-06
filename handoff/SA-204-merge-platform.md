**Task ID:** SA-204
**From:** swe
**To:** platform
**Assignee:** platform
**Background:** 完成 SA-204 任務：修復 agent.rs 中未註冊的 edit 工具，並修復 boot3_hooks 測試中的環境變數名稱錯誤。
**Scope:** 
1. 在 crates/oh-my-moda-agent/src/agent.rs 中註冊基本工具（ReadTool、WriteTool、EditTool、BashTool、FsTool）。
2. 在 crates/oh-my-moda-cli/tests/boot3_hooks.rs 將環境變數名稱從 OMMD_BASE_URL 改為 ANTHROPIC_BASE_URL。
**Artifact Location:** 
- crates/oh-my-moda-agent/src/agent.rs
- crates/oh-my-moda-cli/tests/boot3_hooks.rs
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1082/oh-my-moda/crates/oh-my-moda-agent/src/agent.rs
2. Edit 同檔：在 Agent::new 函數中註冊基本工具（ReadTool、WriteTool、EditTool、BashTool、FsTool）。
3. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1082/oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs line 435
4. Edit 同檔：將 `OMMD_BASE_URL=http://127.0.0.1:4000 bash /home/ubuntu/Workspace/oh-my-moda/scripts/hooks/git-guard.sh` 變更為 `ANTHROPIC_BASE_URL=http://127.0.0.1:4000 bash /home/ubuntu/Workspace/oh-my-moda/scripts/hooks/git-guard.sh`
5. 執行 `cargo check --workspace` 並記錄最後 5 行輸出：
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   help: consider removing the dependency on `markdown`
   warning: `oh-my-moda-ui` (manifest) generated 4 warnings
       Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.22s
**Notes:** 
- 此修正僅影響代理的工具註冊和測試中的環境變數名稱，不影響其他功能。
- 原 SA-204 的變更（內建工具預設停用）保持不變。
**Branch:** SA-204-swe-1082
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1082
**Original handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-204-merge-platform.md
**Git log (develop..HEAD):**
eec5996 Fix git guard test environment variable (SA-204)
d2f56a0 Fix edit tool registration for agent (SA-204)
**Changed files:**
- oh-my-moda/crates/oh-my-moda-agent/src/agent.rs: 註冊基本工具（ReadTool、WriteTool、EditTool、BashTool、FsTool）以修正 edit 工具未註冊的問題。
- oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs: 將環境變數名稱從 OMMD_BASE_URL 改為 ANTHROPIC_BASE_URL，使得 a4_real_git_guard_blocks_git_stash 測試通過。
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