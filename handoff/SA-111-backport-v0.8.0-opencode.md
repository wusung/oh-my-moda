**Task ID:** SA-111-backport-v0.8.0（v0.8.0-rc.16 出版阻斷；使用者「所有的資料都先處理 0.8.0」＝第一優先）
**From:** coordinator
**To:** opencode（tab「opencode」，wD:p2K2），代替 rel-swe
**Background:**
- v0.8.0-rc.16 從 03:54 到 09:38 連續失敗：`SA-111：合併 backport 分支 SA-111-backport-v0.8.0 衝突`，`CONFLICT (add/add): oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate.rs`。log：`/home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last-v0.8.0.log`。
- rel-swe-20262166 已把 SA-111 backport 重做成 2a6bc86df（合進 main 的 #528 SA-110），也已封存，**09:38 仍然衝突**：衝突的對象不是 main 版的 SA-110。
- 登記檔：`~/.local/state/oh-my-moda/release/backports`（只讀）。v0.8.0 線上的 backport 有 SA-110、SA-100、D-060、SA-210 等，release.sh 依序把它們合進 `release/v0.8.0`（基底 `v0.8.0-rc.15`＝ce675cd8a）。
**Worktree：** 修正只在 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-111-backport-v0.8.0`（分支 `SA-111-backport-v0.8.0`）。重現請自己另開暫存 worktree，例如 `git -C /home/ubuntu/Workspace/oh-my-moda worktree add --detach /tmp/claude-1000/sa111-repro v0.8.0-rc.15`，用完 `git worktree remove`。**不要動 `release/v0.8.0` 分支和主 tree。**
**Steps：**每步附實際輸出。
1. 讀 log 的 85～120 行，記下 SA-111 之前已經合進去的每個 backport 和 cherry-pick（順序和 sha）。
2. 在暫存 worktree 從 v0.8.0-rc.15 依同樣順序 `git merge --no-ff <登記 head>`／`git cherry-pick -x -m 1 <sha>`，一直做到 SA-111 前一步，再 `git merge --no-ff 2a6bc86df` 重現衝突。用 `git log --oneline --all -- oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate.rs` 和 `git show <sha>:…/stdin_gate.rs` 找出是哪一個 commit 先在線上加了不同版本的 `stdin_gate.rs`。
3. 在 SA-111 backport worktree 修：先 `git merge --no-ff <第 2 步找到的那個 backport 分支或 commit>`，解 `stdin_gate.rs` 衝突（同時保留兩邊的功能），commit。
4. 在暫存 worktree 再試一次 `git merge --no-ff <新的 SA-111 head>`，要能無衝突合併。附輸出。
5. 在 SA-111 backport worktree 的 `oh-my-moda/` 下跑 `cargo check --workspace --tests`、`cargo test --workspace --no-fail-fast 2>&1 | rg 'test result: FAILED|^error' || echo 0-failures`（跑之前 `pgrep -c cargo`，≥2 就等）。
6. 不 push、不開 PR、不 seal、不改 `scripts/`、`.github/`、`.claude/`。Reply 寫：衝突來源 commit、新的 head hash、第 4、5 步輸出。封存由 coordinator 交 rel-triage 執行。
**Reply:**

**結論：** 衝突來源為 `SA-111-backport-v0.8.0` 收錄的 `bad177066`（SA-111 PR #535）與已先在 v0.8.0 線合併的 `SA-110-backport-v0.8.0` sealed head `cb1d4cae608e0f70f3135f45e87c15b2a23150be` 各自新增 `oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate.rs`（add/add）。新 head：`3c3218c58a914830ca2096de14eb45dab2d59bd5`（未 push／未開 PR／未 seal）；重現用暫存 worktree 已移除。

**步驟 1（log 85～120 行，SA-111 前順序）：**
1. `3684692370e097ae7156c7ebde2b0221de7e1cd3`（D-060-backport-v0.8.0，36 files，第一個 `Merge made by the 'ort' strategy.`）
2. `30b5981636b48f0b7bd2f08d34fc895914350a65`（SA-102-backport-v0.8.0，5 files，第二個 merge）
3. `cb1d4cae608e0f70f3135f45e87c15b2a23150be`（SA-110-backport-v0.8.0，15 files，第三個 merge；首度在 v0.8.0 線新增 `stdin_gate.rs`）
4. `ade9999cff1197343eb7ebc4774bd8bc81f48eb5`（SA-100-backport-v0.8.0，25 files，第四個 merge）
其間無 cherry-pick；接著 SA-111 `2a6bc86df` 於 log 第 124 行 `CONFLICT (add/add): oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate.rs`。

**步驟 2（暫存 worktree `/tmp/claude-1000/sa111-repro`）：**
- `v0.8.0-rc.15`（`ce675cd8a`）依序 merge D-060 → SA-102 → SA-110 → SA-100 皆無衝突；再 `git merge --no-ff 2a6bc86df` 輸出 `Auto-merging oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate.rs`／`CONFLICT (add/add): Merge conflict in oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate.rs`／`Automatic merge failed; fix conflicts and then commit the result.`
- `git log --oneline --all -- oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate.rs` 前兩筆：`bad177066`（SA-111 PR #535）、`cb1d4cae6`（SA-110 PR #528）。
- `git show cb1d4cae6:…/stdin_gate.rs` vs `git show 2a6bc86df:…/stdin_gate.rs` 差異僅在 `has_pending()` 註解：
  - `cb1d4cae6`：`/// pending 是否還有位元組（REQ-091：讀 fd 前先確認，避免較晚的 fd 資料插到 pending 前面）。`
  - `2a6bc86df`：`/// pending 是否有尚未取用的位元組（REQ-092：有預先輸入時不進入焦點監看；REQ-091：讀 fd 前先確認，避免較晚的 fd 資料插到 pending 前面）。`
- 故先加檔者為 `cb1d4cae6`＝`SA-110-backport-v0.8.0` sealed head（登記檔可核對）；`2a6bc86df` 的 `bad177066` 帶 REQ-092 版本，兩邊 add/add。

**步驟 3（修正）：**
在 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-111-backport-v0.8.0`（原 head `2a6bc86df`）執行 `git merge --no-ff cb1d4cae608e0f70f3135f45e87c15b2a23150be`，於 `stdin_gate.rs` 解 add/add，保留同時涵蓋 REQ-092 與 REQ-091 的 `has_pending()` 註解（其餘內容兩邊一致），commit `3c3218c58a914830ca2096de14eb45dab2d59bd5`，parents `2a6bc86df`、`cb1d4cae6`；無衝突標記，`git merge-base HEAD main`＝`ce675cd8a`（與基底切點相同，未合併 main）。

**步驟 4（重試合併新 head，無衝突）：**
```
$ git merge --abort
$ git merge --no-ff 3c3218c58a914830ca2096de14eb45dab2d59bd5 -m "merge fixed SA-111 backport"
 ... 19 files changed, 1276 insertions(+), 60 deletions(-)
 create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/interactive/auto_recap.rs
 create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/interactive/auto_recap/line_edit.rs
 create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/interactive/auto_recap/line_edit/tests.rs
 create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/interactive/auto_recap/tests.rs
 create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/prompt_sigint.rs
 create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/prompt_sigint/tests.rs
 create mode 100644 oh-my-moda/crates/oh-my-moda-config/src/safety_refusal.rs
 create mode 100644 oh-my-moda/crates/oh-my-moda-config/src/safety_refusal/tests.rs
 create mode 100644 oh-my-moda/crates/oh-my-moda-config/src/session_recap.rs
 create mode 100644 oh-my-moda/crates/oh-my-moda-config/src/session_recap/tests.rs
 oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate.rs  | 2 +-
```
（合併乾淨完成，無 `CONFLICT`；`stdin_gate.rs` 僅更新為保留 REQ-092/091 的註解。）

**步驟 5（SA-111 backport worktree `oh-my-moda/`）：**
```
$ pgrep -c cargo   # 1（僅 ommd 行程，<2）
$ cargo check --workspace --tests
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.48s
$ cargo test --workspace --no-fail-fast 2>&1 | rg 'test result: FAILED|^error' || echo 0-failures
0-failures
```
補充：`cargo test --workspace --no-fail-fast` 共 106 個 `test result: ok`、399 tests passed、0 failed。

**步驟 6：** 未 push、未開 PR、未 seal、未改 `scripts/`／`.github/`／`.claude/`；`release/v0.8.0` 與主 tree 未動。請 coordinator 交 rel-triage 以 `backport-register.sh --seal SA-111-backport-v0.8.0` 封存新 head 後續跑 v0.8.0rc。
