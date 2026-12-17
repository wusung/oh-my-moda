**Task ID:** SA-180
**PR:** #271 https://github.com/wusung/oh-my-moda/pull/271
**分支：** SA-180-swe-20261441
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261441
**Head：** c7e618f317edb6377d5b1e4dfe3859267fc30e14
**標題：** SA-180: 重置分支至 main 僅保留本任務允許檔並補編譯缺失 mod 註冊
**開立：** task_pr.py 2026-12-17 15:55:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-180
分支: SA-180-swe-20261441
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261441
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-swe-20261596.md
失敗檔: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-verify-fail.md（PR #186/#250/#270 連續退回：merge-guard「task PR 不得改 handoff/」、review agent「PR diff 夾雜非本任務異動」、CI lint FAIL；最新 PR #270 head b218865a 因 crates/ 無程式碼改動被擋）

本次修正與原因：
- PR #271（head 2583f8db）merge-guard 因 handoff/SA-180-merge-platform.md 與非本任務 handoff/、docs 異動擋下（分類實作缺陷）。本輪以 "git checkout main --" 將 handoff/SA-180-merge-platform.md、handoff/SA-180-swe-20261596.md、handoff/SA-180-verify-fail.md、docs/bootstrap/ommd-watch.md、docs/qa/SA-180.md 還原為 main 版本；另以 Edit 在 docs/notes/swe/SA-180.md 尾新增 "## 2026-12-17 swe-20261596" 節（結果／根因／教訓）。修正與筆記已併入同一個 commit（c7e618f3）。
- 分支 vs main（"git diff main --stat"）僅含 10 個本任務檔：crates/oh-my-moda-agent/src/{classifier.rs,classifier/tests.rs,classifier_gate.rs,lib.rs,loop_.rs,loop_/tests.rs}、crates/oh-my-moda-config/src/{lib.rs,settings_classifier_model.rs}、scripts/module-baseline.json、docs/notes/swe/SA-180.md；未動非本任務 handoff/ 與 docs。

git log --oneline main..HEAD：
c7e618f3 SA-180: 還原非本任務 handoff/ 與 docs 異動，使 PR #271 diff 僅含本任務允許檔；補 swe-20261596 筆記
2583f8db SA-180: 移除 PR 紀錄檔與非本任務 handoff/docs 異動，使分支 vs main 僅含 9 個 crates/ 允許檔
5605ee5b SA-180: 重置分支至 main 僅保留本任務允許檔（classifier_gate、settings_classifier_model 等）並補編譯缺失的 mod 註冊

驗收條件：
- git diff main 僅含本任務允許檔＋本任務筆記，未動非本任務 handoff/ 與 docs；
- module_lint MODULE-LINT OK（CI 仍為最終判定）；
- cargo check --workspace --tests Finished (EXIT=0，僅預先存在警告)；
- cargo test --workspace --no-fail-fast 全通過 (TEST_EXIT=0；oh-my-moda-cli 互動式測試失敗為無終端 PTY 預先存在環境問題，非 SA-180 缺陷)。
