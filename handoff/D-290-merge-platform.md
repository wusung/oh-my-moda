**Task ID:** D-290
**PR:** #848 https://github.com/wusung/oh-my-moda/pull/848
**分支：** D-290-swe-20262466
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-290-swe-20262466
**Head：** 7a9b6264d96b2bac2ba23a87573e878768fcb058
**標題：** D-290: ALL_PROXY 代理主機無法解析時不重試並說明變數名
**開立：** task_pr.py 2026-12-26 13:47:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-290：ALL_PROXY 代理主機無法解析時不重試並說明變數名（退回修正）

**Task ID：** D-290
**分支：** D-290-swe-20262466
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-290-swe-20262466
**退回來源：** review agent FAIL（`handoff/D-290-verify-fail.md`，head 7ec9b5d15）

### 退回原因
- 代理主機名稱含大寫（例：`ALL_PROXY=http://NoHost-D290.invalid:3128`）時，錯誤未含變數名、進入重試。
- 根因：`proxy_hosts()` 經 `Url` 正規化為小寫；reqwest 傳入 `Resolver::resolve` 的主機保留原大小寫；`==` 比對不相符，回傳原始 DNS 錯誤。

### 本次修正
- `Resolver::resolve` 比對前將主機名稱統一小寫（`crates/oh-my-moda-model/src/tls/proxy_guard.rs`）。
- 單元測試改用含大寫主機 `NoHost-D290.invalid`，秘密比對改不分大小寫（`proxy_guard/tests.rs`）。
- CLI 端到端測試 `unresolvable_proxy_host_fails_without_retry` 改用含大寫主機，秘密比對不分大小寫（`d245_invalid_all_proxy.rs`）。
- 筆記：`docs/notes/swe/D-290.md`（同一 commit）。

### 退回項目處理
- 退回檔所列項目（大寫主機名稱、訊息含變數名、不重試）皆已修正並有測試覆蓋；無排除項目。

### 驗證
- `cargo check --workspace --tests`：`Finished` 通過。
- `cargo test -p oh-my-moda-model proxy_guard`：9 passed; 0 failed。
- `cargo test -p oh-my-moda-cli --test d245_invalid_all_proxy`：6 passed; 0 failed。
- `cargo test --workspace --no-fail-fast`：352 個 test result 行 ok；1 個失敗 `sa047_remote_control_reply::message_reply_reaches_the_client`，單獨重跑 9 passed; 0 failed（負載下的時序偶發，與本變更無關）。

### 本次 commit
```
7a9b6264d D-290: 代理主機名稱比對不分大小寫（PR 退回：大寫主機名稱無法回報變數名）
7ec9b5d15 D-290: ALL_PROXY 代理主機無法解析時不重試並說明變數名
```

### 驗收條件
- AC-327-09 K5：ALL_PROXY 無法解析時請求失敗、不重試、訊息含變數名與格式、不含主機與帳號密碼（含大寫主機名稱）。
- K5b（NO_PROXY）、K5c（其他有效代理）行為不變。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #848 eee948cdaa4d6721d0755a0ab6b56cdcfc6761d1（pr_merge.py）
