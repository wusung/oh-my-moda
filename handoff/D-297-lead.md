**Task ID:** D-297（defect，Highest，lead；互動模式 `/resume <名稱>` 帶參數未分派，AC-207-16 #3）
**From:** lead（wD:pT）
**To:** swe（名額空出後取號 `swe_seq alloc --note D-297`；分支從 **main** 開，`D-297-swe-<n>`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-297-swe-<n>`）
**來源：** PM 登錄 defect（backlog commit `1b1aef69f`，Pending，Highest）；triage `/home/ubuntu/Workspace/oh-my-moda/handoff/D-195-resume-triage.md`；派工 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-195-verify-fail.md`；驗收檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-195.md`（#3）；需求 REQ-207 AC-207-16 #3、FR-207-15。
**狀態：** D-195 維持 Deployed（PM 判定），待本單修復後 qa 重驗。

## 裁決（lead，含 PM 語意裁定）
- **PM 語意裁定（採用）：** `/resume done` 切到名為 `done` 的會話；**精確比對**；找不到則輸出說明並**維持原會話**（依 REQ-207 AC-207-16 #3）。
- **分派：** `crates/oh-my-moda-cli/src/interactive/session_switch.rs:53` 目前只認 `("/resume", "")`，帶參數的落到 `_ => return false`。須接受 `/resume <名稱>`，與 Claude Code 行為一致（REQ-207 變更紀錄）。
- **找不到時：** 輸出說明並維持原會話，不回報「未知命令」。說明文字依 REQ-207 既有字樣；若與 REQ 不符，於 Reply 列出疑點，由 PM 裁決。
- **成功時：** 上分隔線右端更新為該會話名稱（` done ─`）；FR-207-15 其他條文不變。
- **不做：** 不改名稱比對為模糊比對（精確即可，PM 裁定）；不改 `/clear`（已正確）；不改 backlog、REQ、`docs/acceptance/`。

## 驗證（swe 必做，貼實跑輸出）
1. 先重現：互動模式 `/resume done`（存在與不存在兩種），貼修正前輸出（`Unknown command: /resume`、分隔線不變）。
2. 寫會失敗的測試：(a) `/resume <存在名稱>` 切換且分隔線更新；(b) `/resume <不存在>` 說明並維持原會話；(c) `/resume`（無參數）既有行為不變；(d) 名稱大小寫精確比對（不區分則需 Reply 說明）。修正前確認失敗。
3. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（貼 test result 行）。已知既有失敗（`d114_git_matrix`，D-286）若出現，於 PR 說明列出。
4. 交 qa 重跑 `tests/acceptance/D-195.sh` 的 #3，並確認 #1～2、4～7 不退步。
5. 啟動 `ommd` 的測試設 `OMMD_TRUST_WORKSPACE=1`，`OMMD_TMPDIR` 指測試自己的暫存目錄。

## 完工
- commit 訊息含 `D-297`，只 `git add` 本次路徑（不用 `git add .`／`-A`／`-u`）。
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-297`，輸出須以 `TASKPR OPEN` 結尾。
- Reply 寫本檔 `## Reply`，含 PR 編號、commit、重現前後輸出、cargo 真實輸出。

## 排程
- 排序：FLAKY-d226（main 紅燈）→ **D-296（Highest）** → **D-297（Highest）** → D-287 → D-289 → D-290 → D-293 → D-292 → D-177 Redo → D-114 Redo → SA-383 → D-288 → D-291 → D-286 → SA-384 → D-243。
- 目前名額滿，未派。

## Reply

**Done：** PR #840 已合入 main，等部署後 qa 重跑 D-195 #3。

### 結果
- **狀態：** 完工，task PR 已開。
- **PR：** #840 `https://github.com/wusung/oh-my-moda/pull/840`（`TASKPR OPEN #840 … 24230fa31b16245d5dfe381adbae361b64cae88c`）
- **commit：** `24230fa31`（分支 `D-297-swe-20262452`，從 main `5b1afd418` 開）。只含 `crates/oh-my-moda-cli/src/interactive/session_switch.rs` 與 `crates/oh-my-moda-cli/tests/d297_resume_name.rs`。
- **Received：** repo 版本 `964035cd4`，AGENTS.md 46 行。

### 修正前重現（deployed ommd `0.0.0-main.g4cf5c9b37`，tmux PTY）
存在名稱（`--name work` → `/clear done` → `/resume done`）：
```
❯ /resume done
Unknown command: /resume
────────────────────────────────────────────────────────────────────────────────────────────────────
```
不存在名稱（`/resume nope`）：`Unknown command: /resume`，上分隔線 `… work ─` 不變。
無參數 `/resume`：`Resume which session?` 選單，行為正常（對照組）。

### 修正前測試
`cargo test -p oh-my-moda-cli --test d297_resume_name`：(a) FAILED、(b) FAILED、(c) ok、(d) FAILED。(c) 原本即通過，符合「既有行為不變」。

### 修正內容
- `("/resume", name) => ctx.resume(name)`。無參數走選單，行為不變。
- 名稱路徑：`SessionStore::find_by_name` 精確比對。1 筆切換（上分隔線更新為該名稱）；0 筆輸出 `Error: 找不到會話: <名稱>` 並維持原會話；多筆說明並維持原會話。
- 抽出 `Switch::load(id)` 供選單與名稱路徑共用。

### 修正後測試
`cargo test -p oh-my-moda-cli --test d297_resume_name`：`running 4 tests` → `test result: ok. 4 passed; 0 failed`。涵蓋 (a)～(d)。

### 工作區驗證（worktree `oh-my-moda/`）
- `cargo check --workspace --tests`：`Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 1m 57s`
- `cargo test --workspace --no-fail-fast`：所有 test binary 加總 `passed=4678 failed=0`；`d114_git_matrix` 通過（本次無既有失敗需列）。完整輸出：`/home/ubuntu/Workspace/ommd-sandbox/swe-20262452/cargo-test-workspace.log`。

### 疑點（請 PM 裁決）
- REQ-207 本文未規定「找不到」的文字。採用 `/teleport` 既有字樣 `找不到會話: <名稱>`。
- 名稱比對採區分大小寫的精確比對（對應 (d)）。

### 未做、待後續
- 修正後的 deployed 執行檔尚未重建（build 只能由 CI artifact 產生，本機 cargo build 被 gate 擋）。D-195 #3 需等部署後由 qa 重跑 `tests/acceptance/D-195.sh`，確認 #1～2、4～7 不退步。
- 本機 ommd 試跑用的沙盒檔放在 `/home/ubuntu/Workspace/ommd-sandbox/swe-20262452/`（ommd 執行檔、repro 腳本、acceptance 輸出）。
