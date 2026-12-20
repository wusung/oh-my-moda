**Task ID:** D-048（出版線 backport：v0.8.0-rc.8 預先處理）
**From:** triage（出版工作，2026-12-20；lead 請求：D-048 進 rc.8 前需 backport）
**To:** swe-20261942
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-048-backport-v0.8.0（分支 D-048-backport-v0.8.0，基底 v0.8.0-rc.7＝82b21a054；已由 backport-register.sh 建立，不要另開）

**Background：** D-048（PR #457，合併 `8b07f08b2`，SSE error 事件不再被吞、空回應判錯、stop_reason／usage 寫入 session）已由 PM 納入 v0.8.0。rc.8 會依序 MERGE D-038 backport（4e4ca218b）→ PICK D-051（86b190b）→ D-048。triage 以拋棄式 worktree 從 rc.7 模擬 `cherry-pick -m 1 8b07f08b2`，有 3 個程式衝突＋baseline：
1. `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`：mod 宣告區。PR 端為 `mod d009_manual_reason;`、`mod empty_response;`。`d009_manual_reason`（D-009）不屬本線，rc.7 沒有該檔。
2. `oh-my-moda/crates/oh-my-moda-model/src/lib.rs`：PR 端為 `pub mod stop_reason;`、`pub mod tls;`。`tls` 不在 rc.7、也不在 D-048 diff。
3. `oh-my-moda/crates/oh-my-moda-cli/tests/session.rs`：衝突區塊是 D-008 的測試 `d008_print_session_listed_and_resumable_by_id`（D-008 不屬本線）。D-048 自己對 session.rs 的改動（把 responses 與 reqs 拆成兩個 `Vec<String>`）必須保留。
4. `scripts/module-baseline.json`。

D-048 與 D-038 backport 唯一共同檔是 loop_.rs，兩者 hunk 不相鄰（`mod empty_response;` 在 `mod max_turns;` 前，`mod tool_error;` 在 `mod merge_args;` 後），release 合併時預期無衝突；**不要**在本分支 cherry-pick D-038 或 D-051（backport 只能含本任務修正）。

**Scope：**
1. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-048-backport-v0.8.0 cherry-pick -x -m 1 8b07f08b2`。
2. 解衝突（每個 git 指令單獨一行）：
   - loop_.rs：只加 `mod empty_response;`（依字母序，放在 `mod max_turns;` 之前），**不要**加 `mod d009_manual_reason;`。
   - model/src/lib.rs：只加 `pub mod stop_reason;`，**不要**加 `pub mod tls;`。
   - cli/tests/session.rs：衝突區取 HEAD（不帶 D-008 測試）；確認 D-048 的 responses／reqs 拆分已在檔內（`rg -n 'reqs' <該檔>` 貼輸出）。
   - module-baseline.json：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-048-backport-v0.8.0 checkout HEAD -- scripts/module-baseline.json`。backport 不得改 `scripts/`。
   - `git add` 後 `cherry-pick --continue`。若有其他衝突，或編譯需要 d009／tls／D-008 的程式，停止並在 Reply 回報，不要搬入其他任務的程式。
3. 核對（貼輸出）：`git -C <wt> diff --stat HEAD~1 HEAD -- scripts/ .github/` 無輸出；`git -C <wt> diff 8b07f08b2 HEAD -- oh-my-moda/crates/oh-my-moda-agent/src/loop_/empty_response.rs` 與 stop_reason.rs 無輸出；說明 loop_.rs、lib.rs、session.rs 與 8b07f08b2 的剩餘差異來自哪些本線未含的任務。
4. 在 /home/ubuntu/Workspace/oh-my-moda-wt/D-048-backport-v0.8.0/oh-my-moda 執行 `cargo check --workspace --tests`、D-048 新增／修改的測試（以 `git show --stat 8b07f08b2^2` 找測試檔，逐一 `cargo test -p <crate> --test <名>` 或 `--lib <模組>`）、`cargo test -p oh-my-moda-cli --test session`，以及 `python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/D-048-backport-v0.8.0/scripts/py/module_lint.py`（不超過本線 baseline；超過就回報，不改 baseline），貼結果摘要。cargo 同時最多 2 個。
5. 不改 `.github/`、`scripts/`；不寫合併單、不合併 main、不開 PR（main 已有 8b07f08b2）。推進器若要求 `task_pr.py open`，不要照做。

**完工：** commit 後在下方 Reply 寫 commit hash 與驗證摘要；triage 收到後執行 `backport-register.sh --seal D-048-backport-v0.8.0`。

## Reply
