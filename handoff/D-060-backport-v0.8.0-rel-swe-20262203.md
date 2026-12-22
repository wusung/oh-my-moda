**Task ID:** D-060-backport-v0.8.0
**From:** rel-triage
**To:** rel-swe-20262203
**Assignee:** rel-swe-20262203
**Background:** v0.8.0-rc.16 的 6 個 backport 已能合併，但合併後 CI（run 51045014782，release/v0.8.0 @ 20e902363）build-test 1488 項中 30 項失敗。根因在 D-060 backport（3684692370e0，來源 #514）：#514 在 main 上是「修改」既有測試的 mock，本線沒有這些測試檔，cherry-pick 解衝突時把 main 整份檔案帶進來，測到本線沒有的功能（例：`--allowed-tools` 為 unexpected argument）。CI log 已存 /tmp/rc16-build-test.log。
**Scope:** 只改 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0`（分支 `D-060-backport-v0.8.0`，HEAD 3684692370e0）。在現有 HEAD 上加 commit，不改寫歷史、不合併 main。
1. 刪除下列 6 個本線（v0.8.0-rc.15）不存在的測試檔（都在 `oh-my-moda/crates/oh-my-moda-cli/tests/`）：`sa013_tool_allowlist.rs`、`sa039_forward_subagent_text.rs`、`sa060_ultrareview.rs`、`sa118_interrupt.rs`、`sa133_unchecked_action.rs`、`sa221_auth_request_path.rs`。這不是刪掉本線的測試：本線從未有過這些檔。
2. `sa202.rs`、`session.rs`：移除本線沒有對應功能的新增測試（失敗的是 `ac202_01_tools_line_printed_once_per_turn_and_sorted`、`ac202_03_04_print_mode_system_has_base_then_agents_md_then_append`、`d008_print_session_listed_and_resumable_by_id`）及只供它們使用的輔助碼。rc.15 原有的測試全部保留，只留 D-060 需要的 mock 調整。
3. `sa074_run_loop.rs`（rc.15 自有的測試，不可刪、不可放寬）：`ac016_01_run_with_print_sends_initial_prompt_then_exit_rc0` 預期 1 個請求、實得 2 個，研判多出的是 D-060 的 `GET /v1/models`。先確認多的確實是該請求，再讓 mock 對 `GET ` 回 404 且不計數（做法同 `tests/common/mod.rs`），「1 個模型請求」的斷言維持不變。若不是該請求，停下回報。
4. 逐一檢查其餘 D-060 改動的測試檔，同類夾帶一併移除。不改產品碼；若認為必須改，先在 Reply 說明。
**Acceptance Criteria:**
- `git diff --name-status v0.8.0-rc.15 HEAD` 的新增（A）檔只剩 D-060 自己的檔（model_limits、max_tokens 及其 tests）。
- `git diff v0.8.0-rc.15 HEAD` 中，rc.15 原有的測試函式一個都沒少。
- 下列測試 0 failure；worktree 乾淨；未動 `scripts/`、`.github/`。
**Artifact Location:** 上述分支的新 commit；結果寫本單 `## Reply`。
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0 status --short && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0 log --oneline -1`（證據：乾淨、368469237）。
2. 依 Scope 1～4 以 Edit／`git rm` 修改，路徑用該 worktree 的絕對路徑。
3. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0/oh-my-moda && cargo check --workspace --tests 2>&1 | tail -5`。
4. Bash：在同目錄跑 `cargo nextest run --workspace --no-fail-fast`（與 CI 相同；本機沒有 nextest 就用 `cargo test --workspace --no-fail-fast`），執行前以 `env -u` 清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*` 環境變數（證據：Summary 行）。
5. commit（訊息含 `D-060`），然後在本單 `## Reply` 貼 commit、測試 Summary、AC 三項證據。
**Notes:** 完成後由 rel-triage 核對並 `--seal`，不要自行 seal、不開 PR、不 forward-merge。同時 rel-swe-20262199 在改 SA-100／SA-111／SA-180 的 worktree，不要碰。不要載入任何 skill（例外：oh-my-moda-workflow）；所有指令用 Bash tool 實際執行。

## Reply

**狀態：** 完成（rel-swe-20262203，2026-12-22）。待 rel-triage 核對並 `--seal`；未 seal、未開 PR、未 forward-merge。
**Received：** repo d2b0cf0c3；AGENTS.md 45 行。
**Commit：** `d90827a6e`（分支 `D-060-backport-v0.8.0`，父 commit 368469237），只改測試，未改產品碼。

**修改**
1. 刪除 sa013、sa039、sa060、sa118、sa133、sa221 共 6 個測試檔。
2. `sa202.rs`、`session.rs` 還原為 rc.15 內容。原 diff 全是新增的 3 個測試與其輔助碼，沒有需保留的 mock 調整。
3. `sa074_run_loop.rs`：暫時加 log 實測，mock 收到的 2 個請求是 `GET /v1/models` 與 `POST /v1/messages`，多出的確為 D-060 的請求。mock 對 `GET ` 回 404 且不計數，「1 個請求」斷言未改。
4. 其餘 D-060 改動的測試檔（cli 14 檔含 common/mod.rs 與 d060、model 4 檔）逐一看過 diff：只有 mock 調整與 D-060 自己的案例，沒有同類夾帶。

**測試**（已清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`；本機 nextest 被 cargo-gate 擋下，改用 `cargo test --workspace --no-fail-fast`）
- `cargo check --workspace --tests`：通過。
- 預設平行：105 suites，1370 passed、**2 failed**、1 ignored（`/tmp/d060-backport-test.log`）。失敗為 `sa201_paste_collapse` 的 `sa201_non_bracketed_paste_5_lines_submitted_once`、`sa201_cache_lost_placeholder_removed_and_notified`。
- `RUST_TEST_THREADS=1`：rc=0，105 suites，**1372 passed、0 failed**、1 ignored（`/tmp/d060-backport-test-serial.log`）。
- 上述 2 項為偶發：同一執行檔 4 執行緒 2/25 次失敗、單執行緒 0/25 次。研判是測試輔助碼用了非執行緒安全的 `libc::ptsname`，同行程平行開 pty 時互相串線；rc.15 已有同一行，非本次引入（未在 rc.15 上實跑重現）。CI 的 nextest 每個測試獨立行程，rc.16 的 CI 中這 2 項為 PASS。超出本單範圍，未修；建議另開單改 `ptsname_r`。

**AC**
- 新增檔只剩 `max_tokens/tests.rs`、`model_limits.rs`、`model_limits/tests.rs`（皆在 oh-my-moda-model/src）；無刪除檔：符合。
- 以腳本比對改動檔中 rc.15 原有的測試函式：147 個，缺少 0 個：符合。
- 0 failure：序列執行符合，平行執行有上述偶發；worktree 乾淨；`scripts/`、`.github/` 無改動。修正後的 CI nextest 尚未跑，最終以 CI 為準。
