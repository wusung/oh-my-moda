**Task ID:** REGRESS-37f7cf48f（PM Q2：D-164 第 3m 項無法解析的寫入應回到詢問）
**From:** rel-triage（wD:pF8 出版線）
**To:** rel-swe-20262396
**Assignee:** rel-swe-20262396
**Background:** 部署 37f7cf48f（0.11.0-rc.1）重跑 D-164 驗收，第 3m 項（循環連結）互動模式直接拒絕、不詢問，腳本期待詢問。PM 裁決 Q2（REGRESS-37f7cf48f-pm-rulings.md 的 Reply，6df87d853）：(b) 應詢問，產品需修。依據：REQ-153 FR-153-32「無法解析 → 不放行」，REQ-304 FR-304-02「結果只是回到原本的詢問流程，不是拒絕」。3m 條文寫「不豁免」，指不走 scratchpad 的免詢問，應回到一般詢問流程。rc.1 直接回 `permission denied: cannot resolve path`，是跳過詢問的靜默拒絕，與條文不符。
**分支／worktree：** REGRESS-37f7cf48f-rel-swe-20262396 ／ /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-37f7cf48f-rel-swe-20262396（已從 main 1abcc530c 建立，未改任何檔）
**Scope:**
1. 無法解析的寫入與讀取（循環連結、無法解析的路徑）改回一般詢問流程：互動模式出現核准詢問；`-p` 仍拒絕（與 ask 被拒相同）。
2. 不改 deny 規則、不改 allow 規則的比對；不改 REQ 條文。
3. 不改驗收腳本（腳本期望不改，由 qa 依 PM 裁決維持）。
4. D-164 相關既有測試若期待舊的直接拒絕，依 PM 裁決更新並在 Reply 列出，不得放寬其他斷言。
**Acceptance Criteria:**
- 以 rebuilt 執行檔重跑 D-164 腳本第 3m 項：互動模式出現詢問；`-p` 拒絕。
- `cargo test` 相關套件通過，PR 的 `cargo test` 步驟不是 skipped。
- 其餘 D-164 項目結果不變（rc.1 重跑 40 項 PASS）。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-37f7cf48f-rel-swe-20262396/oh-my-moda/（程式碼）；驗收腳本 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-164.sh；裁決 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-pm-rulings.md。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。修正後以 task_pr.py open 開 PR，不直接執行 gh；不合併、不移除 worktree。交接單路徑：/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-rel-swe-20262396.md。

## Reply

### 完工（rel-swe-20262396，2026-12-24）

**Received：** repo 版本 1abcc530c；AGENTS.md 45 行。

**狀態：** 完成。task PR #795（https://github.com/wusung/oh-my-moda/pull/795），commit 991d12e1c。未合併、未移除 worktree（依 Notes）。

**根因：** `loop_/file_gate.rs` 的 `hard_denial` 對所有模式、在權限判定前，直接以 `path_rules::unresolvable` 拒絕無法解析路徑（D-134 舊行為）。

**修正：**
- `hard_denial` 新增 `mode` 參數。Manual、Plan、Accept、AcceptEdits 不在此拒絕，回到一般詢問。Auto、BypassPermissions、DontAsk 無法確認範圍，維持直接拒絕。
- `permission/scope.rs`：AcceptEdits 的 `UnresolvablePath` 由 Deny 改為 Prompt（FR-153-32）。
- `permission/protected.rs`：移除 Accept、AcceptEdits 對無法解析受保護路徑的直接 Deny，改走 Prompt。
- 未改 deny、allow 規則比對，未改 REQ 條文，未改驗收腳本。

**決定（執行方裁決，列於此）：**
1. 範圍含 Plan 與 AcceptEdits（與 Manual 同樣會詢問）。理由：PM 裁決是「無法解析 → 回到詢問」的通則，不限 Manual。
2. Auto、BypassPermissions、DontAsk 維持拒絕。理由：這些模式不詢問，回到詢問在這些模式不成立；bypass 若放行，無法解析的寫入會失去圍欄。
3. 核准後執行前的重驗（`denied_now`）保留 fail-closed：核准後路徑仍無法解析則拒絕。代價：使用者可能先被詢問、核准後仍被拒。若 PM 要求「核准即執行」，需另裁決。

**更新的既有測試（依 PM Q2 裁決；未放寬其他斷言）：**
- `crates/oh-my-moda-cli/tests/d134_symlink_scope.rs` `link_loops_are_denied`：期望由 `permission denied: cannot resolve path` 改為 `cannot be resolved` 且 `not granted`（-p 無核准者）。
- `crates/oh-my-moda-cli/tests/sa321_symlink_rules.rs` `ac_298_33_loops_and_dangling_links`：bypassPermissions 仍期望 `cannot resolve path`；acceptEdits、default 期望 `not granted`。
- `crates/oh-my-moda-config/src/permission/protected/tests.rs` `unresolvable_protected_path_is_still_denied` 改名 `unresolvable_protected_path_still_asks`：AcceptEdits 由 Deny 改為 Prompt。
- `crates/oh-my-moda-config/src/permission/symlink_tests.rs` `loops_are_denied_without_prompt` 改名 `loops_ask_instead_of_denying`：Deny 改為 Prompt。

**驗證（實跑輸出摘要）：**
- `cargo check --workspace --tests`：`Finished`，exit 0。
- `cargo test --workspace --no-fail-fast`：EXIT=0；`test result: ok` 共 322 行，無 FAILED。修正前同一指令有 4 項失敗（上列 4 測試），已依上表更新。
- D-164 驗收：`bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-164.sh <沙盒> <worktree>/oh-my-moda/target/debug/ommd`，rc=0，輸出 41 行 `PASS`、0 行 `FAIL`。
  - 3m：`-p` 結果 is_error=True（拒絕）；互動「有詢問」PASS。
  - 其餘項目與 rc.1 比對：無 FAIL。rc.1 的 Reply 記 40 項 PASS，本次計 `PASS` 行為 41，計數口徑未對齊，已如實列出。
- `cargo check` 無新增於本次修改檔的警告。

**產出：** commit 991d12e1c（8 檔，+24/−25）；PR #795。

**Done：** Q2 (b) 產品修正完成。PR 等推進器 review 與 pr-merge.sh 合併。
