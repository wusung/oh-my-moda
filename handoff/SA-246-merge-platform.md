**Task ID:** SA-246-swe-20261244
**Branch:** SA-246-swe-20261244
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-246-swe-20261244
**Original handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-246-swe-20261244.md
**cargo check last 5 lines:**
未在本地執行（cargo-gate 僅允許 CI，本機 hook 攔截，依交接單步驟 4 跳至步驟 5）。CI 將執行 `cargo check --workspace` 與 `cargo test --workspace`。
**git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-246-swe-20261244 log --oneline main..HEAD:**
ed42c70b SA-246: 實作 permissions.webFetchAllowRulesSkipAsk 設定

**Changes made:**
1. `crates/oh-my-moda-config/src/settings.rs`：新增 `permissions.web_fetch_allow_rules_skip_ask` 欄位（serde rename `webFetchAllowRulesSkipAsk`，預設 false）；在 `merge_and_validate` 中加入 managed settings 覆寫邏輯（FR-246-04：使用者不可單方覆寫管理者設定）。
2. `crates/oh-my-moda-agent/src/loop_.rs`：`main_tool_arg` 新增 `"webfetch" => "url"` 對映；`permission_gate` 新增 skip-ask 邏輯——當 `webFetchAllowRulesSkipAsk` 為 true 且 WebFetch URL 命中 allow 規則，直接回傳 `ToolPermission::Allow`，不觸發權限提示。
3. `crates/oh-my-moda-config/src/settings/tests.rs`：新增 `web_fetch_allow_rules_skip_ask_defaults_false`、`web_fetch_allow_rules_skip_ask_parses_true`、`web_fetch_allow_rules_skip_ask_parses_false`、`web_fetch_allow_rules_skip_ask_managed_overrides_file` 四個測試。
4. `crates/oh-my-moda-agent/src/loop_/tests.rs`：新增 `web_fetch_skip_ask_allows_when_url_matches_allow_rule`、`web_fetch_skip_ask_does_not_skip_when_url_not_in_allow_list`、`web_fetch_skip_ask_false_respects_normal_mode`、`web_fetch_skip_ask_allows_when_no_rules_and_auto_mode` 四個測試。

**Acceptance conditions (from REQ-246-web-fetch-allow-rules-skip-ask.md):**
- FR-246-01：設定檔支援 `permissions.webFetchAllowRulesSkipAsk` 布林鍵（預設 false）。
- FR-246-02：`webFetchAllowRulesSkipAsk` 為 true 且目標網站符合 WebFetch 允許規則時，WebFetch 擷取直接執行，不觸發權限提示。
- FR-246-03：目標網站不符合任何允許規則時，依既有權限模式（manual/auto/bypass 等）決定是否詢問或拒絕。
- FR-246-04：設定受管理設定層級約束，使用者不可單方覆寫管理者設定。
- AC-246-01：設定 `permissions.webFetchAllowRulesSkipAsk: true` 並將 `example.org` 加入允許清單後，對 `example.org` 的 WebFetch 請求不應彈出權限提示。
- AC-246-02：對未列入允許清單的 `other-site.org`，WebFetch 請求應仍依權限模式詢問或拒絕。

Co-Authored-By: Claude Code <noreply@anthropic.com>
🤖 Generated with [Claude Code](https://claude.com/claude-code)
