**Task ID:** D-290
**PR:** #848 https://github.com/wusung/oh-my-moda/pull/848
**分支：** D-290-swe-20262466
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-290-swe-20262466
**Head：** 7ec9b5d1558553dc7cb24230af3a0bcc0ef97bb7
**標題：** D-290: ALL_PROXY 代理主機無法解析時不重試並說明變數名
**開立：** task_pr.py 2026-12-26 12:36:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-290：ALL_PROXY 代理主機無法解析時不重試並說明變數名

對應 D-245 K5 驗收 FAIL（triage `handoff/D-245-K5-triage.md`）。

### 根因
- `proxy_guard::apply()` 在 `reqwest_reads_all()` 為真時原樣返回 builder，`Resolver` 不介入。
- 代理主機 DNS 失敗是一般連線錯誤：訊息退回 reqwest 原文（無變數名），且進入 `retry.rs` 重試路徑。

### 修正
- `Resolver` 持有代理主機與變數名；代理主機的名稱解析失敗時回 `InvalidProxy(變數名)`。訊息不含主機與帳號密碼。
- `apply` 兩個分支都安裝此 Resolver（reqwest 自行讀取的分支只在有代理變數時安裝）。
- `InvalidProxy` 不是 `TransportError`，`client_timeouts::describe` 回傳它，分類器不重試。
- 格式正確、可解析的代理行為不變；K5b（NO_PROXY）、K5c（`HTTP_PROXY`）不變；啟動行為不變（OQ-3）。

### 測試
- 單元：`tls::proxy_guard::tests::unresolvable_proxy_host_is_reported_without_retry`（修正前 FAIL：`left: None right: Some(InvalidProxy("ALL_PROXY"))`）。
- CLI 端到端：`d245_invalid_all_proxy::unresolvable_proxy_host_fails_without_retry`（修正前 FAIL：輸出 `connection error · retrying in 1s`、`dns error` 無變數名；修正後 PASS）。
- 既有 K5 CLI 檔 6/6 PASS；`proxy_guard` 單元 9/9 PASS。
- `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 一次全綠（EXIT=0，353 個 test result 行皆 ok，0 failed）。

### 注意
- 首次全量測試有 2 個與本變更無關的時序測試失敗（`signal_as_hook_finishes_ends_process`、`typed_ahead_yes_never_answers_permission_prompt`），在多個 cargo 行程併發時發生；單獨重跑皆 PASS，全量重跑亦 PASS。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
