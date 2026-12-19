**Task ID:** SA-090
**PR:** #415 https://github.com/wusung/oh-my-moda/pull/415
**分支：** SA-090-swe-20261877
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261877
**Head：** cd02081240c00d166af30c6238d038a467c94372
**標題：** SA-090 setup-token and auth logout
**開立：** task_pr.py 2026-12-20 02:37:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-090
分支: SA-090-swe-20261877
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261877/oh-my-moda
派工單: handoff/SA-090-redo-lead.md（SA-090 Redo，Medium，lead flow line；backlog line 134 已標 Redo；PM 指派重新派工）
依據: REQ-079-setup-token-command.md（setup-token 子命令）；REQ-064-auth-command（auth 子命令族）

git log --oneline main..HEAD:
cd0208124 SA-090: 補充 setup-token 撤銷單元測試（FR-079-05 / auth logout）

改了哪些檔與原因:
- crates/oh-my-moda-cli/src/commands/setup_token/tests.rs（+30 行；不碰實作檔）：補充 remove_setup_token_file() 單元測試，驗證 auth logout 不帶 provider 時移除長效 token 檔並回傳 1、檔案不存在時視為已撤銷並回傳 0（冪等），符合 FR-079-05 / AC-079-04 客戶端撤銷行為；測試與實作分離（sidecar tests.rs），沿用 SUB_ENV_GUARD ＋ 臨時 HOME 避免 Rust 2024 set_var 跨執行緒競合。

實作現狀（REQ-079；setup-token 子命令與 auth logout 撤銷已依 AGENTS.md 模組化規則實作，PR #220／#246 已併入 main）：
- commands/setup_token.rs：setup-token 子命令（僅 -h/--help），無 Claude 訂閱時回報需訂閱錯誤並 exit 1、不產生任何 token 檔（FR-079-03／AC-079-01）；以安全亂數產生 32-byte 長效 token（NFR-079-02）；儲存於 /home/ubuntu/.ommd/token.json，權限 0600，與 auth login 的 /home/ubuntu/.moda/auth.json 分離（FR-079-02／NFR-079-01）；token 僅印 stdout，不寫入日誌或環境變數（FR-079-01）；load_setup_token() 供 --print 非互動認證後援使用（AC-079-03 客戶端半）。
- commands/auth/logout.rs：auth logout 不帶 provider 時併刪除 setup-token 檔（FR-079-05／AC-079-04 客戶端撤銷）；冪等，已登出狀態回「已是登出狀態」exit 0。
- args.rs Commands::SetupToken（args.rs:478，字母序）、commands/mod.rs（字母序）、commands/dispatch.rs（dispatch.rs:62 分派 commands::setup_token::run()）、setup.rs build_model 以 load_setup_token() 作為 api_key 後援。

驗收條件（REQ-079 AC-079-01～04）:
- AC-079-01 ✅：無訂閱時輸出 Error: setup-token requires a Claude subscription. No token was created.，exit 1，不產生 token 檔（qa 實測 2026-12-19 通過；docs/acceptance/SA-090.md）。
- AC-079-02/03/04：需 Claude 訂閱與後端長效 token 簽發／撤銷（伺服器端 401）；本環境無訂閱無法補驗，非 ommd 實作缺陷，PM 2026-12-19 已釐清，待訂閱環境後補驗。

驗證:
- cargo check --workspace --tests：通過（僅既有警告）。
- cargo test --workspace --no-fail-fast：commands::setup_token 9 測試全過；其餘失敗 d018_input_echo、plugin::install::install_command_exit_one_sets_command_failed 為既知抖動，單獨重跑 pass，與本任務無關。

純文件：否；crates/ 淨增 30 行，非大量刪除。

**已合入：** PR #415 5dcad009125ed58475f740116f4d3a6e3fc451b2（pr_merge.py）
