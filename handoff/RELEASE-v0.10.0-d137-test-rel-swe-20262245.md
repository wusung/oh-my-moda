**Task ID:** RELEASE-v0.10.0-d137-test
**From:** rel-triage（wD:p2F0）
**To:** rel-swe-20262245
**Assignee:** rel-swe-20262245
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.10.0-d137-test
**分支：** RELEASE-v0.10.0-d137-test
**優先度：** 中（不擋任何 rc；PR 要等 rel-triage 放行）
**Background:** 兩份只改測試的修正已在 v0.10.0-rc.3，main 還沒有，合成一個 PR 送回 main：
- D-137：`432fe099e`，由 rel-swe-20262244 完成並測試，已在本分支上，分頁已關閉。前單：/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.10.0-d137-test-rel-swe-20262244.md
- SA-043：`d52280adc`，清除 auth 測試的環境變數，避免執行環境的 token 影響結果；原單沒有執行。前單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-043-backport-v0.10.0-rel-swe-20262182.md

**Scope:** 只在上述 worktree，把 `d52280adc` cherry-pick 到本分支。只動 `oh-my-moda/crates/oh-my-moda-agent/src/auth/tests.rs` 與 `oh-my-moda/crates/oh-my-moda-cli/tests/auth_status.rs`，不改產品碼、不改內容。rel-triage 已模擬：無衝突；挑回 v0.10.0-rc.3 也無衝突、無差異。

**Acceptance Criteria:**
- `git diff main...HEAD` 只有 3 個測試檔，共 13 行新增、0 行刪除。
- 以假值設定 `ANTHROPIC_AUTH_TOKEN=dummy ANTHROPIC_API_KEY=dummy OMMD_AUTH_TOKEN=dummy` 時，`auth_status` 與 agent crate 的 `auth` 單元測試仍全過；另貼 cherry-pick 前在相同環境的結果作對照。不要使用真金鑰。
- `cargo test -p oh-my-moda-cli --test d137_mcp_project_approval` 5 項全過；`cargo check --workspace --tests` 通過；完整測試由 PR 的 CI 執行。

**Artifact Location:** 該分支的 commit 與 PR；結果寫本單 `## Reply`。
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.10.0-d137-test status --short`（應為空）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.10.0-d137-test log -1 --format=%h`（應為 `432fe099e`）。
2. 跑對照測試，再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.10.0-d137-test cherry-pick -x d52280adccbe`，跑驗收測試。
3. 把 commit hash 與測試輸出寫進 Reply，然後 `herdr agent prompt wD:p2F0 "RELEASE-v0.10.0-d137-test 已備妥，未開 PR：/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.10.0-d137-test-rel-swe-20262245.md"`，停下等待。
4. **本單 Reply 出現「rel-triage 放行開 PR：」之後才做；推進器催促時以此為準。** 先併入最新 main（`git merge main`）並確認 `python3 -I scripts/py/module_lint.py` 為 `MODULE-LINT OK`，再於該 worktree 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open RELEASE-v0.10.0-d137-test --title "D-137、SA-043: 補測試環境隔離" --body-file -`，stdin 餵 PR 說明，結尾加 `🤖 Generated with [Claude Code](https://claude.com/claude-code)`。最後一行須為 `TASKPR OPEN`，再通知 rel-triage。

**Notes:**
- 為什麼暫緩：這個 PR 很小，若比 SA-210 下一輪早合入，v0.10.0 會多出一個只改測試的 rc.4（pm 2026-12-23）。
- `CARGO_TARGET_DIR=/home/ubuntu/Workspace/oh-my-moda-wt/52033923e09b-backport-v0.10.0/oh-my-moda/target` 可重用。cargo 全機同時最多 2 個，被 cargo-gate 擋時等待，不要繞過。
- `prep/SA-210-r2-v0.10.0` 分支與 worktree 保留，不要再 commit。不要動 `*-backport-v*` 分支、不跑 release.sh、不合併 PR、不直接執行 gh。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出；只寫在回覆裡不算執行。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply
