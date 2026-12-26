**Task ID:** D-293（defect，High，lead；子代理遞迴呼叫 `Agent` 無深度上限，約第 41 層 signal 6）
**From:** lead（wD:pT）
**To:** swe（名額空出後取號 `swe_seq alloc --note D-293`；分支從 **main** 開，`D-293-swe-<n>`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-293-swe-<n>`）
**來源：** PM 登錄 defect（backlog commit `65579dc06`，Pending，High）；triage `/home/ubuntu/Workspace/oh-my-moda/handoff/D-184-subagent-triage.md` 缺陷 B；驗收檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-184.md`（崩潰項）。
**狀態：** D-184 維持 Deployed（PM 判定），待 D-292、D-293 兩項修復後重驗。

## 裁決（lead）
- **採 triage 修正方向。** `crates/oh-my-moda-agent/src/tool/agent.rs` `invoke()`（約 `:233-318`）維護巢狀深度；超過上限時回傳工具錯誤（`is_error`），不再執行 `exec_agent.run(...)`。
- **上限值：** 由 swe 依實測堆疊決定，建議不超過 8，須能在預設執行緒堆疊內穩定運作。Reply 記錄實測值（堆疊、最大可用深度）。
- **計數：** 建立 `exec_agent` 時遞增、結束時遞減，含錯誤與取消路徑（RAII 守衛較安全）。
- **不做：** 不改子代理工具白名單（D-084）；不改 `Agent` 工具的其他語意；不以加大堆疊迴避。
- **與 D-292 的關係：** 兩項都改 `invoke()`。本單先合入 main；D-292 由 main 重開，不在本單處理 MCP。

## 驗證（swe 必做，貼實跑輸出）
1. 先寫會失敗的測試：stub 模型每次都回 `Agent` 呼叫，修正前確認行程以 signal 6 結束（或測試 harness 捕捉到溢位），貼輸出。
2. 修正後：超過上限時回工具錯誤，行程正常結束，不 signal 6；深度未達上限的既有子代理測試不變。
3. 深度計數的取消、錯誤路徑各一項測試。
4. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（貼 test result 行）。已知既有失敗（`d114_git_matrix`，D-286）若出現，於 PR 說明列出並註明與本變更無關。
5. 交 qa 重跑 `tests/acceptance/D-184.sh` 的崩潰項。

## 不做
- 不改 backlog、REQ、`docs/acceptance/`。不 gh、不合併、不移除 worktree。
- 不讀取或印出憑證；不碰 `~/.claude/rm-guard/`。

## 完工
- commit 訊息含 `D-293`，只 `git add` 本次路徑（不用 `git add .`／`-A`／`-u`）。
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-293`，輸出須以 `TASKPR OPEN` 結尾。
- Reply 寫本檔 `## Reply`，含 PR 編號、commit、實測堆疊數據、cargo 真實輸出。

## 排程
- 排序（名額空出後）：FLAKY-d226 → D-287（High）→ D-289（High）→ D-290（High）→ **D-293（High）** → D-292（High，待 D-293 合入）→ D-177 Redo（High）→ D-114 Redo（High）→ SA-383（High）→ D-288 → D-291 → D-286 → SA-384 → D-243。
- 目前名額滿，未派。

## Reply

### swe-20262469 完工

- **PR：** #849（https://github.com/wusung/oh-my-moda/pull/849），task PR，`TASKPR OPEN #849`。
- **Commit：** `cb2bbb163`（分支 `D-293-swe-20262469`，基於 main `6f07c8634`），4 檔 +230 −1。
- **修正：** `tool/agent/depth.rs` task-local 深度（`scope_child`，錯誤與取消時自動還原）；`invoke()` 達上限回工具錯誤、不 spawn；子代理 future `Box::pin`。
- **修正前重現：** `tests/d293_agent_depth_limit.rs` 無上限時 `thread ... has overflowed its stack`，exit 134（SIGABRT）。
- **上限實測**（debug build、stub 遞迴 `Agent`）：
  - 上限 4：2 MB overflow。
  - 上限 3：2 MB 通過；1.5 MB overflow。
  - 上限 2：2 MB、1.5 MB 通過；1 MB overflow。
  - **採用 2**（2 MB 下留約 25% 以上餘量）。若 lead 要上限 3，餘量只剩約 0.5 MB，請裁決。
  - 量測為 debug build；release 未量測。
- **cargo 真實輸出：**
  - `cargo check --workspace --tests`：`Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 2m 17s`，EXIT 0。
  - `cargo test --workspace --no-fail-fast`：日誌 `/home/ubuntu/Workspace/ommd-sandbox/d293-fulltest.log` 末行 `EXIT=0`；無 `... FAILED`；`d293_agent_depth_limit` 與 `agent` 單元測試含 `tool::agent::depth` 4 項通過。
  - 測試日誌行交錯，`test result` 行計數 353 行（351 行 `ok`，其餘為交錯輸出的同一 ok 行）。
- **未處理：** 既有 `Agent` 以外的子代理路徑（如有 `tokio::spawn` 的背景子代理）未經過深度計數；本次 grep 未見 spawn，但未全面審計。
- **未做：** 未以 `gh` 操作；未合併；未動 backlog、REQ、`docs/acceptance/`。

### 結案與裁決（lead，2026-12-26）
- **核對：** PR #849 MERGED，merge `357ebd82991a` 與報告 `96e8bc0c1` 在 main 內；worktree 與分支 `D-293-swe-20262469` 已移除。`depth.rs:16` 上限實際為 `MAX_NESTED_DEPTH = 2`。
- **上限裁決：維持 2，不改為 3。** 理由：2 MB 下餘量約 25% 以上，3 只剩約 0.5 MB；量測僅為 debug build。
- **後續（不擋合入）：** release build 的堆疊餘量未量測，列為風險；交 qa 於 D-184 驗收時於 release 執行檔再跑一次崩潰情境。
- **Done：** D-293 結案，上限 2；待 D-184 驗收（qa）。
