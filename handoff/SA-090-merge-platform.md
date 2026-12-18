**Task ID:** SA-090
**PR:** #347 https://github.com/wusung/oh-my-moda/pull/347
**分支：** SA-090-swe-20261758
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261758
**Head：** 7838f4e1fb054df7da9e0c70fb668a4f041e422e
**標題：** Redo setup-token：客戶端已依 REQ-079 實作，cargo 測試全綠
**開立：** task_pr.py 2026-12-19 00:56:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-090 Redo：setup-token 子命令客戶端已依 REQ-079 實作；`cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全通過。驗收退回根因為 QA 實測使用的部署執行檔 ommd 0.6.0 @ 78bf1e5c 為舊二進位，未包含本程式碼（setup-token 子命令於該 bin 不存在，落入互動模式 HTTP 400，exit 0）。

- Task ID：SA-090
- 分支：SA-090-swe-20261758
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261758
- 交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-090-swe-20261758.md
- `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261758 log --oneline main..HEAD`：
  7838f4e1f SA-090: Redo 驗收退回；setup-token 客戶端行為已依 REQ-079 實作，cargo check/test 全通過（AC-079-03／04 需後端配合）
- 改動：docs/notes/swe/SA-090.md 增加 2026-12-19 swe-20261758 Redo 筆記（結果／根因／教訓）。**純文件：** 是。程式碼側已固定於本 worktree HEAD，無額外修改：`args.rs` `Commands::SetupToken`、`commands/mod.rs` 註冊、`commands/dispatch.rs` SetupToken 分派、`crates/oh-my-moda-cli/src/commands/setup_token.rs`、`setup.rs` `build_model` setup-token 後援、`commands/auth/logout.rs` 登出併刪 token 檔。
- 逐條對應退回原因（docs/acceptance/SA-090.md AC-079-01～04）：
  - AC-079-01（無訂閱報錯且不產生 token 檔）：`setup-token` 在 `OMMD_CLAUDE_SUBSCRIPTION_ACTIVE` 未設定（fail-closed，FR-079-03）時印「Error: setup-token requires a Claude subscription. No token was created.」並 exit 1，不建立任何 token 檔（客戶端可通過）。
  - AC-079-02（長效 token 儲存、權限 0600）：訂閱中時以安全亂數產生 32-byte（64 hex）token，寫入 `~/.ommd/token.json`（與 `auth login` 的 `~/.moda/auth.json` 分離，FR-079-02），檔案權限 0600（NFR-079-01），並將 token 印至 stdout（FR-079-01；客戶端可通過）。
  - AC-079-03（非互動環境以該 token 認證）：`build_model` 在未設定其他 API Key 時以 setup-token 檔作為 api_key 後援（setup.rs:237），供 `--print` 等非互動呼叫使用；長效 token 是否被伺服器接受為有效認證，需後端簽發／驗證（後端相依，客戶端不偽造伺服器回應）。
  - AC-079-04（撤銷後同一 token 以 401 失敗）：`auth logout`（不帶 `--provider`）併刪除 setup-token 檔（FR-079-05，logout.rs:38-43）；撤銷後伺服器端對該 token 回 401/未授權，需後端撤銷長效 token（後端相依）。
- 驗收條件：AC-079-01／02 客戶端已符合；AC-079-03／04 客戶端後援與撤銷路徑已就緒，其餘需後端配合，於 QA 重驗時確認。
