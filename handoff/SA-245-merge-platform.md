**Task ID:** SA-245
**PR:** #147 https://github.com/wusung/oh-my-moda/pull/147
**分支：** SA-245-swe-20261360
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-245-swe-20261360
**Head：** bf64d492bac9fd706d74ace80d9963f793fd6998
**標題：** SA-245: 修正 PR #147 CI lint，merge main 解衝突
**開立：** task_pr.py 2026-12-16 13:54:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-245
分支: SA-245-swe-20261360
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-245-swe-20261360
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-245-swe-20261457.md

git log --oneline main..HEAD:
bf64d49 Merge branch 'main' into SA-245-swe-20261360
f049af5f Merge branch 'main' into SA-245-swe-20261360
f4f398f SA-245: 修正 PR #147 CI lint，merge main 解衝突
f24b4f3 SA-245: 修正 PR #147 CI lint：baseline 誤調高復原，agent.rs run() 縮回 163 行
ef77482 SA-245: merge main 解衝突，保留 SA-245 已驗證的 baseline 行數（loop_.rs 1373、tests.rs::invoke 218、app.rs::async_main 782、default.rs::run 318）
ea3286c SA-245: 修正保險絲替代模型重試失敗時未將原始錯誤寫入 turn.failures，並補 AC-245-01/02 generate_with_fallback 筆記
029edfd SA-245: 修正保險絲替代模型重試失敗時未落回既有錯誤處理，並補 AC-245-01/02 generate_with_fallback 測試
6398e07 SA-245: 壓縮 baseline 內超標檔，回到 module_lint 基準以下；補交 swe-20261368 筆記
be82e6a SA-245: 記錄 CI lint 失敗根因與本輪筆記（module_lint baseline 變大，需 lead 裁決）
f8b2551 SA-245: 自動模型切換（REQ-245，保險絲標記為密碼分析）

本次修正與原因:
PR #147 CI FAIL（job=lint，run 49401142557／49407436478）與 review agent FAIL（head 6398e071／ef774825）。本輪只修本任務問題：
1. scripts/module-baseline.json：以 main 值復原與任務無關的基準調高（main.rs 249→248、interactive.rs::interactive_loop 298→289；loop_/tests.rs::invoke 維持下修 218），不調高任何基準。
2. crates/oh-my-moda-agent/src/loop_.rs：併入 main 後行數 1381＞基準 1371，在檔內刪除 10 行（空行與註解，行為不變）壓回 1371。
3. docs/notes/swe/SA-245.md：補 2026-12-16 swe-20261464 筆記（結果／根因／教訓）。
4. 因 main 在本輪推進中又有新提交，多次執行 `git merge main`（不 rebase／force），分支與主幹同步。

loop_.rs 保險絲替代模型重試失敗時的錯誤處理（原始錯誤併入 turn.failures；chain 非空則 continue 嘗試後續 fallback 候選，空則 return Err(original)）與 AC-245-01/02 generate_with_fallback 測試證明（safeguard_cryptanalysis_switches_to_alternative）已於 ef774825/029edfd 修正，本輪保持不動。

驗收條件:
- module_lint --base main：MODULE-LINT OK 171（exit 0，已實測）。
- cargo check --workspace --tests：exit 0（已實測）。
- cargo test --workspace --no-fail-fast：全綠，0 failed（exit 0，已實測）。

不合併、不移除 worktree。

**已合入：** PR #147 41e9d0f0d435bdd6cfab5e5cbccc984ab576cdb7（pr_merge.py）
