**Task ID:** SA-086
**PR:** #213 https://github.com/wusung/oh-my-moda/pull/213
**分支：** SA-086-swe-20261504
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-086-swe-20261504
**Head：** d8327b246ea388ba9942acbd25457536f059e9a4
**標題：** SA-086 MCP subcommand family
**開立：** task_pr.py 2026-12-16 19:18:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-086
**分支：** SA-086-swe-20261504
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-086-swe-20261504（實作在 oh-my-moda/ 子目錄）
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-086-swe-20261504.md
**需求：** REQ-066-mcp-subcommand.md（AC-066-01 ~ AC-066-06）

`git log --oneline main..HEAD`：
d8327b24 SA-086: 修正 mcp add/add-json 對純本地伺服器強制要求 OAuth client-secret

改了哪些檔與原因：
- crates/oh-my-moda-cli/src/commands/mcp/add.rs：`add` 不再對所有傳輸方式無條件解析 OAuth client-secret；純本地伺服器加入不再被要求秘密，只有 `--web`（claude.ai connector 註冊）時才解析。client-secret 不寫入設定檔或日誌（NFR-066-01），讓 `ommd mcp add test-stdio -- node -v` 能完成（AC-066-01）。
- crates/oh-my-moda-cli/src/commands/mcp/add_json.rs：`add-json` 不再強制 client-secret（顯式提供時才驗證；CLI > MCP_CLIENT_SECRET > 互動提示），讓 `echo ... | ommd mcp add-json piped -` 能完成（AC-066-04）。
- oh-my-moda/docs/notes/swe/SA-086.md：swe 筆記（## 2026-12-16 swe-20261504：結果、根因、教訓）。

驗證：
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：通過（exit=0；d018_input_echo.rs 的兩個互動終端測試與 mcp 無關，此次全通過）

驗收條件：AC-066-01（add 後 list 顯示伺服器名稱）、AC-066-02（http transport 寫入設定檔、remove 後 get 回傳「找不到」類錯誤）、AC-066-03（未核准伺服器顯示 ⏸ Pending approval 且 fail-closed 不建立連線）、AC-066-04（add-json 支援 websocket 與 stdin `-` 讀取）、AC-066-05（login --no-browser 印出授權 URL 不開瀏覽器、logout 清除憑證）、AC-066-06（reset-project-choices 清除專案層級核准/拒絕狀態）之程式碼路徑已就緒。本機 cargo build/run 受 CARGO-GATE 擋（swe worktree 僅放行 check／test），執行階段 AC 以 CI 執行檔與 review 最終判定。

**已合入：** PR #213 0541c37d30422aec90cc85aad3e98a14abb073e3（pr_merge.py）
