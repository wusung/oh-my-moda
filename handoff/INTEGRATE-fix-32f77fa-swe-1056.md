**Task ID:** INTEGRATE-fix-32f77fa
**From:** Lead（wD:pT）
**To:** swe-1056
**Assignee:** swe-1056

**Background:**
develop @ 32f77fa（BOOT-1）整合失敗：`cargo test --workspace` 中 `oh-my-moda-cli --test from_pr` 4 個測試失敗（見 `/home/ubuntu/Workspace/oh-my-moda/handoff/INTEGRATE-fail-32f77fa.md`，含失敗輸出）：

```
ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, ANTHROPIC_AUTH_TOKEN or ANTHROPIC_API_KEY
thread 'from_pr_*' panicked: Unexpected failure. code=1
```

根因（研判）：BOOT-1 讓 `--print` 真正呼叫模型；`tests/from_pr.rs` 的 `ommd --session-id … --pr … --print "x"` 在沒有 API key 的環境（整合機）走 exit 1 錯誤路徑。你本機通過是因為開發機環境有可用憑證（或 127.0.0.1:4000 代理可達），測試因此隱含依賴環境——這正是 BOOT-1 要求「測試一律用假端點」要避免的情況。注意：`from_pr.rs` 似乎未遷移到 `tests/common/mod.rs` 的 echo mock（你回報的 4 個遷移檔案是 background_mode.rs、safe_mode.rs、session_id.rs、session_no_persistence.rs、worktree.rs）。

**Scope:**
1. 修 `crates/oh-my-moda-cli/tests/from_pr.rs`：改用共用的本機 mock（比照 `tests/common/mod.rs` / `tests/boot1_model.rs` 的手法：TcpListener mock + `ANTHROPIC_BASE_URL=http://127.0.0.1:<port>` + 假 token + `OMD_SESSIONS_DIR`/HOME 隔離），使測試在**無任何模型憑證的乾淨環境**下也綠。被測宣告的行為不得放寬（PR tag 查詢/恢復邏輯原樣保留）。
2. 全庫掃描同類隱患：`rg -n '"--print"' crates/oh-my-moda-cli/tests/`；凡是會觸發模型呼叫且依賴環境憑證的測試，一律改走 mock 或明確注入假端點。逐一列在回覆中（檔案＋改法），即使判定不需改也要列出判定理由。
3. 禁止依賴真實網路、真實 127.0.0.1:4000 代理、或環境既有憑證讓測試變綠。

**Acceptance Criteria:**
1. 乾淨環境測試全綠：`env -u ANTHROPIC_AUTH_TOKEN -u ANTHROPIC_API_KEY -u ANTHROPIC_BASE_URL -u MODA_API_KEY cargo test --workspace` → 全綠（貼真實輸出摘要）。若 `HOME` 含憑證，也請另用 `HOME=$(mktemp -d)` 複驗 `cargo test -p oh-my-moda-cli --test from_pr`。
2. `cargo test --workspace`（一般環境）仍全綠。
3. from_pr.rs 不再出現任何需要環境憑證的路徑；git diff 僅含測試檔（及必要的 tests/common 擴充）。

**Steps**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`（回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l`）。
2. Read `crates/oh-my-moda-cli/tests/from_pr.rs`、`crates/oh-my-moda-cli/tests/common/mod.rs`、`tests/boot1_model.rs`（範式）、`tests/session_id.rs`（遷移範例）。
3. `git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b INTEGRATE-fix-32f77fa-swe-1056 /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-fix-32f77fa-swe-1056 develop`；cd 進去。
4. 實作 Scope 1–2；跑 AC1/AC2 驗證。
5. commit（訊息含 `INTEGRATE-fix-32f77fa`）→ `git rebase develop` → `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only INTEGRATE-fix-32f77fa-swe-1056` → 清理 worktree 與分支。
6. 回覆 wD:pT：附 git log -1、AC1/AC2 真實輸出、Scope 2 掃描清單。不要 prompt 其他 pane。

**Notes:** 不載入任何 skill；不 prompt 自己；main tree 不提交；develop 只收 ff 合入；禁止 revert/reset。新整合會由推進器自動觸發。
