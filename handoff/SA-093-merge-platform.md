**Task ID:** SA-093
**PR:** #291 https://github.com/wusung/oh-my-moda/pull/291
**分支：** SA-093-swe-20261647
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20261647
**Head：** 0679bea9d1040e1a98b2c3e2b13c0d04c577a8f5
**標題：** SA-093 實作沙箱執行階段強制（寫入／網路／excludedCommands，清晰錯誤訊息）
**開立：** task_pr.py 2026-12-18 00:32:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-093
**分支:** SA-093-swe-20261647
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20261647/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-093-swe-20261647.md
**git log main..HEAD:**
0679bea9d SA-093: 實作沙箱執行階段強制（寫入／網路／excludedCommands，並回傳含目標與設定鍵的清晰錯誤）

**改動檔與原因：**
- 新增 crates/oh-my-moda-agent/src/tool/sandbox.rs：沙箱執行階段強制（寫入／網路／excludedCommands，純函式軟邊界比對；非 OS 隔離，符合 docs/sandbox-settings-draft.md）。
- 新增 crates/oh-my-moda-agent/src/tool/sandbox/tests.rs：sandbox 單元測試（14 例，全部通過）。
- 修改 crates/oh-my-moda-agent/src/tool/mod.rs：註冊 sandbox 模組（依字母序插入，1 行）。
- 修改 crates/oh-my-moda-agent/src/loop_.rs：在權限閘門 permission_gate 對 Bash 呼叫套用 enforce_sandbox；違規回傳含被拒目標與對應設定鍵的清晰錯誤（FR-073-07、NFR-073-04；+13 行）。

**驗收條件（REQ-073）：**
- sandbox.enabled 為 false 時不攔截，行為等同未啟用（FR-073-08）。
- 寫入家目錄等非工作目錄／暫存目錄／allowWrite 的目標被拒絕；工作目錄內寫入放行（FR-073-01／02）。
- denyWrite 優先於 allowWrite（FR-073-02）。
- 未列入 allowedDomains 的 curl 被拒絕；列入後放行（FR-073-02／03）。
- excludedCommands 列入者不進沙箱，其他命令仍受限（FR-073-04）。
- 錯誤訊息指出被拒目標與對應設定鍵（FR-073-07、NFR-073-04）。
- 本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全部通過（0 失敗）。
