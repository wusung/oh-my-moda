**Task ID:** D-094
**PR:** #558 https://github.com/wusung/oh-my-moda/pull/558
**分支：** D-094-swe-20262116
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-094-swe-20262116
**Head：** 7684ea98ee474e162b6a03d077184ba3ca40ff10
**標題：** D-094: deniedMcpServers 支援 serverCommand 陣列與 serverUrl 萬用字元
**開立：** task_pr.py 2026-12-21 07:59:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-094
**分支:** D-094-swe-20262116
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-094-swe-20262116/oh-my-moda
**派工單:** handoff/D-094-swe-20262116.md

## 變更摘要
- crates/oh-my-moda-config/src/denied_mcp.rs：DeniedMcpRule 新增 Command(Vec<String>)，stdio server 以完整命令陣列精確比對（FR-115-11，不比 env）；serverUrl 支援 `*` 萬用字元（FR-115-10：host 不分大小寫、path 分大小寫，port 依 host 是否含 `*`）；\${VAR}/\${VAR:-default} 在 serverUrl 與 serverCommand 比對時展開（AC-115-09，serverName 不展開）；FR-115-08 放行 serverCommand 物件，非字串元素／空陣列仍於載入時報錯（AC-115-06）。
- crates/oh-my-moda-config/src/denied_mcp/tests.rs：補 AC-115-06～09 與 FR-115-10／11 單元測試（共 14 測試）。
- crates/oh-my-moda-cli/src/commands/mcp/config.rs、session_load.rs：hide_and_log 呼叫端傳入完整命令陣列（command + args）。

## 驗收條件（AC-115-06～09）
- serverCommand 以完整命令陣列精確比對 stdio server
- serverUrl 支援 `*` 萬用字元（host 不分大小寫、path 分大小寫，port 視 host 是否含 `*`）
- FR-115-08 放行 serverCommand（其他形狀載入時報錯）
- \${VAR}/\${VAR:-default} 展開，serverName 不展開
- 補測試；cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 通過（非 D-094 相關既有紅燈除外：auth/login 區塊既存失敗）

## 變更檔
`git log --oneline main..HEAD`：
7684ea98e D-094: deniedMcpServers 支援 serverCommand 陣列與 serverUrl 萬用字元

改了哪些檔與原因：上列 4 檔，皆為 deniedMcpServers 比對邏輯及其呼叫端；未動 .github/、scripts/，未整檔格式化。
