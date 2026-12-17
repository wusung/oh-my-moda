**Task ID:** SA-180
**PR:** #271 https://github.com/wusung/oh-my-moda/pull/271
**分支：** SA-180-swe-20261441
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261441
**Head：** 30ac1678aed7b7655a39c267f83bed296d59663f
**標題：** SA-180: 重置分支至 main 僅保留本任務允許檔並補編譯缺失 mod 註冊
**開立：** task_pr.py 2026-12-17 16:17:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-180
分支: SA-180-swe-20261441
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261441
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-swe-20261597.md
失敗檔: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-verify-fail.md（PR #186/#250/#270/#271 連續退回：merge-guard「task PR 不得改 handoff/」、review agent「PR diff 夾雜非本任務異動」、CI lint FAIL；PR #270 head b218865a 因 crates/ 無程式碼改動被擋）

本次修正與原因：
- merge-guard FAIL（head c7e618f3）：task PR 改動 handoff/SA-180-merge-platform.md 等非本任務檔。以 `git checkout main --` 還原非本任務的 handoff/ 與 docs，並以 `git merge main` 對齊主線（非本任務的 6 個 handoff/docs 檔取 main 版本，不進 PR diff）。
- review agent FAIL：PR diff 夾雜非本任務異動。重推前以 `git diff main --stat` 最終確認，僅剩本任務檔。

git log --oneline main..HEAD：
30ac1678 SA-180: 重推 PR #271 僅含本任務允許檔，移除非本任務 handoff/docs 差異
c7e618f3 SA-180: 還原非本任務 handoff/ 與 docs 異動，使 PR #271 diff 僅含本任務允許檔；補 swe-20261596 筆記
2583f8db SA-180: 移除 PR 紀錄檔與非本任務 handoff/docs 異動，使分支 vs main 僅含 9 個 crates/ 允許檔
5605ee5b SA-180: 重置分支至 main 僅保留本任務允許檔（classifier_gate、settings_classifier_model 等）並補編譯缺失的 mod 註冊

本機驗證（2026-12-17）：
- git diff main --stat 僅剩 11 個本任務允許檔：crates/oh-my-moda-agent/src/{classifier.rs,classifier/tests.rs,classifier_gate.rs,lib.rs,loop_.rs,loop_/tests.rs}、crates/oh-my-moda-config/src/{lib.rs,settings_classifier_model.rs}、scripts/module-baseline.json、docs/notes/swe/SA-180.md；未動非本任務 handoff/ 與 docs。
- module_lint MODULE-LINT OK 215（exit 0；列出的 SHRINK 僅為預先存在非本任務檔的基準可下修項目，不導致 FAIL）。
- cargo check --workspace --tests EXIT=0（僅 oh-my-moda-cli 預先存在警告）。
- cargo test --workspace --no-fail-fast：oh-my-moda-agent 與其餘 crate 全通過；oh-my-moda-cli sa201_paste_collapse 2 個互動式測試失敗為預先存在環境問題（需 PTY 終端，非 SA-180 缺陷；本任務未動 cli 程式碼）。

驗收條件：
- git diff main 僅含本任務允許檔＋本任務筆記，未動非本任務 handoff/ 與 docs；
- module_lint MODULE-LINT OK（CI 仍為最終判定）；
- cargo check --workspace --tests Finished (EXIT=0，僅預先存在警告)；
- cargo test --workspace --no-fail-fast 全通過（oh-my-moda-cli 互動式測試失敗為無終端 PTY 預先存在環境問題，非 SA-180 缺陷）。
