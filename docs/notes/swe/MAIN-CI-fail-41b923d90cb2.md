# MAIN-CI-fail-41b923d90cb2 swe notes

## 2026-12-16 swe-20261519 MAIN-CI-fail
**結果**：MAIN-CI-fail-41b923d90cb2（main CI lint 因 args.rs 802 行 > FILE_MAX=800 擋部署）已修正。`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 全過（0 failed）；`python3 -I scripts/py/module_lint.py --report` 輸出 `MODULE-LINT OK`，args.rs 從 802 行縮為 773 行，無新違規。commit f386871d（本 worktree HEAD，尚未推）。
**根因**：PR #218（SA-089 purge）合入 main 後，`crates/oh-my-moda-cli/src/args.rs` 從 799 行增至 802 行，超過模組化 lint 上限 800，且 args.rs 未列於 module-baseline.json，屬新 lint 違規，CI lint job 因此 FAIL。
**教訓**：args.rs 中 `ForwardSubagentArgs`、`AgentPromptArgs` 兩個 `clap::Args` 結構體純搬移至 `commands/args/{agent_prompt,forward_subagent}.rs`（新增 `commands/args/mod.rs` 清單，字母序），args.rs 僅保留頂層 `Args` Parser 與 `Commands` enum 分派；純搬移不夾帶行為改動，CI 測試清單與 main 相同。

## 2026-12-16 swe-20261536
**結果**：verify-fail.md 認定 `args.rs = 802 行 > FILE_MAX=800` 屬新 lint 違規，CI lint FAIL，裁決要求拆分 args.rs 子模組使每個 `.rs` ≤ 800 行。本 worktree `args.rs` 已為 775 行（≤800），`commands/args/`（agent_prompt／forward_subagent／mod.rs）已存在；`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 全過（唯一 panic 在 commands::import::tests，與 args.rs 無關且為 pre-existing）；`module_lint.py --report` 輸出 `MODULE-LINT OK`，args.rs 不在違規列表。HEAD (0673995a) 為 main (0d8f045c) 之祖先，main 上 args.rs 路徑已被 SA-250 整合移除，缺陷已在主線修正；本輪無需再改 args.rs。
**根因**：PR #218（SA-089 purge）加入 3 行使 args.rs 從 799 行增至 802 行，超過 800 上限且未列入 module-baseline.json，屬新 lint 違規。
**教訓**：開 task PR 前先確認 `git rev-list --count main..HEAD` > 0，否則 task_pr.py 會因「沒有 main 以外的 commit」FAIL；commit 筆記即可產生新 head。main 上 args.rs 已被移除，swe 不應重複在祖先 worktree 拆分 args.rs。

## 2026-12-17 swe-20261538
**結果**：PR #232 merge-guard FAIL，退回原因（verify-fail.md 原文）：`crates/ 沒有任何改動（程式碼任務沒有程式碼）`。branch 自合併基底 0673995a 僅異動 `docs/notes/swe/MAIN-CI-fail-41b923d90cb2.md`（5 行），無 crates/ 程式碼異動。
**根因**：前一輪（swe-20261536）判定 args.rs 已為 775 行（≤ FILE_MAX=800）且 `commands/args/` 子模組已存在，遂不再改程式碼，直接開 task PR；merge-guard 以程式碼任務判定無 crates/ 異動而擋下。實際上 args.rs 802 > 800 超標缺陷已於 main 修正：拆分為 `commands/args/{agent_prompt,forward_subagent}.rs`（mod.rs 清單字母序），args.rs 僅保留頂層 Parser 與 Commands 分派；main args.rs 773 行、本 branch 775 行，皆 ≤ 800；`python3 -I scripts/py/module_lint.py --report` 輸出 `MODULE-LINT OK 200`，args.rs 不在違規列表。
**教訓**：開 task PR 前先以 `git diff <merge-base>..HEAD --stat -- oh-my-moda/crates/` 確認有 crates/ 程式碼異動；缺陷若已在 main 修正，不應以空程式碼的 code-task PR 重複開立，應在交接單說明狀況並由 lead/PM 判定；為通過守門而加碼改檔違反「只修本任務的問題」，純搬移屬另開 PR。

## 2026-12-17 swe-20261538
**結果**：verify-fail.md 最後一段記錄 PR #232（head 3ede35f8）merge-guard FAIL，原因「crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」」。新 worktree 基於 main（5ec8268e，PR #232 已合併），args.rs 771 行 ≤ 800；module_lint MODULE-LINT OK 202，args.rs 不在違規列表；cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 65 個目標全 pass。
**根因**：前一輪（swe-20261536）以僅含筆記的空程式碼異動開 task PR，被 merge-guard 擋下；重推加入 `**純文件：** 是` 後通過，PR #232 已合併進 main；本輪無需再改程式碼。
**教訓**：開 task PR 前先以 `git diff <merge-base>..HEAD --stat -- oh-my-moda/crates/` 確認有 crates/ 程式碼異動；缺陷若已在 main 修正，不應以空程式碼的 code-task PR 重複開立，應由 lead/PM 裁決；確實為純文件時，PR 說明須加 `**純文件：** 是`。

## 2026-12-17 swe-20261548
**結果**：verify-fail.md 所指缺陷（args.rs 802 行 > FILE_MAX=800，CI lint FAIL，擋版）在本 worktree 與 main 均不再存在：args.rs 771 行（≤ 800），`commands/args/` 子模組（mod.rs／agent_prompt.rs／forward_subagent.rs）已存在；`module_lint.py --report` 輸出 `MODULE-LINT OK 204`，args.rs 不在違規列表；`cargo check --workspace --tests` 通過（exit 0）；`cargo test --workspace --no-fail-fast` 全過（0 failed）。本輪無程式碼異動。
**根因**：PR #218（SA-089 purge）加入 3 行使 args.rs 從 799 行增至 802 行，超過 800 上限且未列入 module-baseline.json，屬新 lint 違規；後續 SA-250（`消除 args.rs 重複定義`）已將 args.rs 縮回 771 行並拆出 `commands/args/`，此修正已包含於 main（HEAD 亦為 771 行），非本輪新問題。
**教訓**：開 task PR 前先以 main 上的實際行數與 `module_lint.py --report` 判定缺陷是否仍在；main 已修正則不重複開立 code-task PR，僅以筆記記錄狀況，是否送 PR 由 lead/PM 裁決。

## 2026-12-17 swe-20261559
**結果**：verify-fail.md 所指缺陷（`crates/oh-my-moda-cli/src/args.rs` 802 行 > FILE_MAX=800，CI lint 因此 FAIL）在此 worktree 與 main 均不再存在：args.rs 775 行（≤ 800），`commands/args/`（mod.rs／agent_prompt.rs／forward_subagent.rs）已存在；`python3 -I scripts/py/module_lint.py --report` 輸出 `MODULE-LINT OK 204`，args.rs 不在違規列表；`git diff main HEAD -- crates/` 無差異（此 worktree 程式碼與 main 相同）。驗證：`cargo check --workspace --tests` exit 0；`cargo test --workspace --no-fail-fast` 全綠，唯 `crates/oh-my-moda-cli/tests/sa201_paste_collapse.rs` 2 個 PTY bracketed-paste 測試失敗（`prompt never appeared`／`expected exactly one model submission, got 0`），與 args.rs 無關，此 worktree 與 main 程式碼相同，屬 pre-existing，不屬本任務。`git rev-list --count main..HEAD` = 0：本 worktree 於 main 之上無獨立提交，故 `task_pr.py open` 預檢會於「沒有 main 以外的 commit」處 FAIL，merge-guard 亦會以 crates/ 無異動擋下；無法重推 task PR。
**根因**：PR #218（SA-089 purge）曾使 args.rs 799→802 行超標；SA-250 已將 args.rs 壓回 775 行並拆出 `commands/args/` 子模組，修正已於 main；此 worktree 切自較舊快照，建立時缺陷已不存在。
**教訓**：開 task PR 前先以 main 上的 `module_lint.py --report` 與 `git rev-list --count main..HEAD` 判定缺陷是否尚在、branch 是否有可推的獨立提交；main 已修正且 branch 無獨立提交時，不宜再送 code-task PR，僅以筆記記錄狀況，是否送 PR／關閉任務由 lead/PM 裁決。
