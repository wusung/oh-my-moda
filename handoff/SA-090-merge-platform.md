**Task ID:** SA-090
**PR:** #265 https://github.com/wusung/oh-my-moda/pull/265
**分支：** SA-090-swe-20261585
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261585
**Head：** 306f0d2a0e8371d11081c9acb3fbff27c6cbd663
**標題：** SA-090 Redo：setup-token 驗收客戶端行為驗證通過，無程式缺陷
**開立：** task_pr.py 2026-12-17 11:14:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-090 Redo（驗收失敗退回，swe-20261585）

**Task ID:** SA-090
**分支:** SA-090-swe-20261585
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261585
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-090-swe-20261585.md
**REQ:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-079-setup-token-command.md
**驗收文件:** /home/ubuntu/Workspace/oh-my-moda/docs/acceptance/SA-090.md；驗收腳本 oh-my-moda/tests/acceptance/SA-090.sh

**git log --oneline main..HEAD:**
306f0d2a SA-090: Redo 驗收退回，客戶端行為已在沙箱逐條驗證通過，無程式缺陷需修復

## 退回原因（逐條對照，原文摘錄自 docs/acceptance/SA-090.md PM 判定 2026-12-17）

- AC-079-01 ❌：`setup-token` 子命令不存在，落入互動模式（HTTP 400），exit 0；未輸出需訂閱錯誤，亦未產生 token 檔案。原文："setup-token 子命令不存在……未實作 FR-079-01～05 與 AC-079-01～04"。
- AC-079-02 ❌：未產生/儲存長效 token 檔案；子命令未實作；無 0600 權限可驗證。
- AC-079-03 ❌：前提「設定長效 token 後」未達成，無法驗證非互動認證。
- AC-079-04 ❌：`auth logout` 子命令不存在，無法撤銷 token，亦未驗證 401。

QA 兩輪實測（2026-12-16、2026-12-17）皆 FAIL，PM 歸類為「實作缺陷」，ACCEPTANCE FAIL。

## 本 Redo 做了什麼（逐條對應退回原因）

程式碼層面：本 worktree（main 後綫，HEAD 已含 PR #220 bdf2bf0e 與 PR #246 b9a97635dafd）已實作全部客戶端契約，無程式缺陷，故本 Redo **無程式碼修改**，僅追加筆記：

- `crates/oh-my-moda-cli/src/commands/setup_token.rs`：`ommd setup-token` 子命令；未訂閱（`OMMD_CLAUDE_SUBSCRIPTION_ACTIVE` 未設）回 `setup-token requires a Claude subscription. No token was created.`，exit 1，不建立任何 token 檔（AC-079-01）；訂閱時以安全亂數產生 32-byte token，寫入 `~/.ommd/token.json` 權限 0600（與 `auth login` 的 `~/.ommd/.credentials.json` 分離，FR-079-02 / NFR-079-01），並將 token 印至 stdout（AC-079-02）。
- `crates/oh-my-moda-cli/src/setup.rs` `build_model()`：未設定其他 API Key 時以 `setup_token::load_setup_token()` 作為 api_key 後援，供 `--print` 非互動認證使用（AC-079-03 客戶端半；伺服器端驗證為後端相依，見下）。
- `crates/oh-my-moda-cli/src/commands/auth/logout.rs`：`auth logout` 清除憑證並併刪除 setup-token 檔，重複執行冪等、exit 0（AC-079-04 客戶端撤銷半；伺服器端 401 為後端相依，見下）。
- 分派：`args.rs` `Commands::SetupToken`、`commands/mod.rs`、`app.rs` `run_command` 均已註冊。
- 測試：`commands::setup_token/tests.rs` 8 單元測試全通過。

沙箱客戶端驗證（`HOME=$SB`，本機 `target/debug/ommd`，對腳本 oh-my-moda/tests/acceptance/SA-090.sh 的客戶端可驗證部分）：
1. 無訂閱 `setup-token`：輸出含 `subscription`，exit=1，`~/.ommd/token.json` 不存在 → **pass**。
2. 有訂閱 `setup-token`：印出 64-char hex token，`~/.ommd/token.json` 權限 `600` → **pass**。
3. `auth logout`：輸出 `已登出全部提供者`，exit=0，`~/.ommd/token.json` 被刪除；再次執行回 `已是登出狀態`、exit=0 → **pass**（本地撤銷）。

驗收條件對照：
- AC-079-01：客戶端 pass（需訂閱錯誤、exit≠0、不產生 token 檔）。
- AC-079-02：客戶端 pass（`~/.ommd/token.json`，權限 600）。
- AC-079-03：`--print` 以 setup-token 作為 api_key 後援（setup.rs:build_model），伺服器端 token 簽發／驗證為後端相依。
- AC-079-04：`auth logout` 併刪除 token 檔（客戶端 pass），伺服器端撤銷後 401 為後端相依。

## 相依說明（不實作，於 PR 說明註明）

AC-079-03 的伺服器端 long-lived token 簽發／驗證與 AC-079-04 的撤銷後 401，須 moda 後端配合，客戶端無法單獨達成；不在客戶端偽造伺服器回應。QA 實測用部署 bin ommd 0.6.0 @ 78bf1e5c 為舊二進位（故 `setup-token` / `auth logout`「不存在」），需以本 worktree 程式碼重新建置部署後重驗。

**純文件：** 是（僅追加 docs/notes/swe/SA-090.md `## 2026-12-17 swe-20261585 Redo` 節，無程式碼異動）

驗證結果：
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：全通過（唯一 `sa201_paste_collapse::sa201_non_bracketed_paste_5_lines_submitted_once` 為既知抖動，單獨重跑 pass，與本任務無關）。

## 本交付不合併、不刪 worktree、不直接執行 gh

PR 開立後由推進器規則 10b-pr 開 review tab 審查；merge-guard、CI、review 通過且分級 auto 後由 pr-merge.sh 以 `gh pr merge` 合併。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #265 335bf7d39f6c16d83fb09c6fb4fd94e5d7926c2d（pr_merge.py）
