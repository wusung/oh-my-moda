**Task ID:** SA-090
**PR:** #246 https://github.com/wusung/oh-my-moda/pull/246
**分支：** SA-090-swe-20261553
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261553
**Head：** bf8dfb08627d5466ec6182b9a94b18fde459279c
**標題：** Redo setup-token 驗收缺陷修正
**開立：** task_pr.py 2026-12-17 04:43:46（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-090 Redo（驗收失敗退回）→ task PR（PR-PER-TASK；不進 platform 批次，由推進器開 review tab 審查，pr-merge.sh 合併）

- **Task ID:** SA-090
- **分支:** SA-090-swe-20261553
- **Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261553
- **交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-090-swe-20261553.md
- **Commits (main..HEAD):**
  bf8dfb08 SA-090: Redo setup-token 驗收缺陷修正（儲存路徑、--print 認證後援、auth logout 撤銷）

## 逐條對應退回原因的修正（docs/acceptance/SA-090.md #1~#4；PM 判定：實作缺陷）

- AC-079-01：無訂閱帳號下 `ommd setup-token` 須輸出需訂閱錯誤且不產生任何 token 檔。—— 本 tree 已符合：`OMMD_CLAUDE_SUBSCRIPTION_ACTIVE` 未設定時回報 "Error: setup-token requires a Claude subscription..."、exit 1，不寫入任何檔案。無須修改。
- AC-079-02：有訂閱帳號下須儲存長效 token 且權限 0600。—— 修正：儲存路徑由 `~/.ommd/.setup-token.json` 改為驗收腳本 `oh-my-moda/tests/acceptance/SA-090.sh` 檢查的 `~/.ommd/token.json`，建檔後 `set_permissions(0o600)`（`crates/oh-my-moda-cli/src/commands/setup_token.rs`）。
- AC-079-03：設定長效 token 後，非互動 `ommd --print "hi"` 須成功認證。—— 修正：`setup.rs` `build_model` 在未設定其他 API Key 時，以 `~/.ommd/token.json` 裡的 setup-token 作為 `api_key` 後援（客戶端半；伺服器端是否接受該 token 為 QA 沙盒／伺服器端行為，不在客戶端可控）。
- AC-079-04：`auth logout` 撤銷後，同一 token 請求須 401/未授權。—— 修正：`crates/oh-my-moda-cli/src/commands/auth/logout.rs` 併同移除 setup-token 檔（本地撤銷半；伺服器端回 401 不在客戶端可控）。

## 驗證
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：`commands::setup_token` 新增 3 測試全通過；其餘全綠，唯兩個失敗目標為先前既有抖動失敗（`commands::import::build_plan_codex_extracts_model_from_toml`、`d018_input_echo::d018_echo_restored_after_session_exit`），單獨重跑 pass，與本任務無關。

## 相依／限制（不在本 PR 實作）
- 長效 token 的伺服器端簽發與撤銷後的 401（REQ-079 NFR-079-02／AC-079-03／04）需伺服器端／QA 沙盒配合，非客戶端可單獨達成。
- REQ-221-auth-methods.md 已將 REQ-079（需 Claude 訂閱／Anthropic OAuth，交集外）列為作廢、SA-090 關閉（不做）；本 PR 僅修客戶端可控的驗收實作缺陷，不改該裁決。

## 筆記
- `docs/notes/swe/SA-090.md` 追加 `## 2026-12-17 swe-20261553 Redo` 節（結果／根因／教訓），與修正同一個 commit bf8dfb08。

**已合入：** PR #246 b9a97635dafdbbf9050d5e933f0473e05b14bb83（pr_merge.py）
