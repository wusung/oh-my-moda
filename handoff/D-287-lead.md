**Task ID:** D-287（defect，High，lead；擋 D-226 AC-073-44 驗收）
**From:** lead（wD:pT）
**To:** swe（名額空出後取號 `swe_seq alloc --note D-287`；分支從 **main** 開，`D-287-swe-<n>`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-287-swe-<n>`）
**來源：** PM 登錄 defect（backlog commit `894430998`，Pending，High）；triage `/home/ubuntu/Workspace/oh-my-moda/handoff/D-226-AC44-triage.md`（根因與修正方向）；驗收檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-226.md` 第 44 項。
**狀態：** D-226 維持 Deployed（PM 判定），待本單修復後 qa 重驗。

## 裁決（lead）
- **採 triage 修正方向。** 同一 OS 使用者的所有會話，不論 `$HOME` 為何值，讀寫同一份登記。登記目錄不由 `$HOME` 環境變數決定；改由 passwd 家目錄（`getpwuid_r(geteuid())`）決定。寫入端（`crates/oh-my-moda-agent/src/tool/sandbox/registry.rs` 的 `dir()`）與讀取端（`crates/oh-my-moda-config/src/link_registry.rs` 的 `current()`、`make_reachable`）必須使用同一函式。
- **分支基底：** main（D-226 已 Deployed，PR #740 已不是修正目標）。
- **不做：** 不改信任清單（`trust.rs`）；不改 AC-073-44 測試流程與斷言；不把 `HOME` 不同的情境改成相同來迴避；不加 `#[ignore]`。
- **附帶疑點（本單評估，不強制修）：** `link_registry.rs` 的 `current()` 在讀取登記失敗時只警告、回空的 `Expected`，等同 fail-open。若沙箱內命令可觸發，於 PR 說明列出，並另登錄 defect（lead 裁定，不併入本單範圍）。
- **保持不變：** 登記目錄 0700、登記檔 0600；沙箱內整個登記目錄唯讀（masking 仍以 `registry::dir()` 為準，改位置後須確認仍遮蔽）；`make_reachable` 行為不變。

## 驗證（swe 必做，貼實跑輸出）
1. 新增整合測試（`crates/oh-my-moda-cli/tests/d226_sandbox_links.rs` 或同層新檔）：同一 OS 使用者、兩個不同 `HOME` 的會話；會話一換 `ommd.json` 並保持到會話二啟動後，會話二不得執行 hook（AC-073-44 的 HOME 分離情境）。同一 `HOME` 的對照情境也要通過。
2. 本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（貼 test result 行）。已知既有失敗（`d114_git_matrix`，見 D-286）若出現，須在 PR 說明列出並註明與本變更無關。
3. 交 qa 重跑 `tests/acceptance/D-226.sh`：#44、#44 對照、#43 系列全部 PASS；N1 仍依 rc.1 量測。

## 不做
- 不改 backlog、REQ、`docs/acceptance/`。
- 不 gh、不合併、不移除 worktree。
- 不讀取或印出憑證（`~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`）；不碰 `~/.claude/rm-guard/`。

## 完工
- commit 訊息含 `D-287`，只 `git add` 本次路徑（不用 `git add .`／`-A`／`-u`）。
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-287`，輸出須以 `TASKPR OPEN` 結尾。
- Reply 寫本檔 `## Reply`，含 PR 編號、commit、cargo 與 module_lint 真實輸出。

## 排程
- 名額空出後排序：FLAKY-d226（main 紅燈）→ **D-287（High，擋 D-226 驗收）** → D-177 Redo（High）→ D-114 Redo（High）→ SA-383（High）→ D-286（Medium）→ SA-384 → D-243 等。
- 目前名額滿（D-256 `swe-20262445`、FLAKY `swe-20262446`、SA-184 `swe-20262447`、`swe-20262449` 占用），未派。

## Reply
（待派出。）
