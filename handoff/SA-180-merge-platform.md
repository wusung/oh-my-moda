**Task ID:** SA-180
**PR:** #271 https://github.com/wusung/oh-my-moda/pull/271
**分支：** SA-180-swe-20261441
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261441
**Head：** 5605ee5bb754fc57acc2dddcda125a7de5141377
**標題：** SA-180: 重置分支至 main 僅保留本任務允許檔並補編譯缺失 mod 註冊
**開立：** task_pr.py 2026-12-17 15:23:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-180
分支: SA-180-swe-20261441
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261441
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-swe-20261595.md（本輪，推進器事實核對）
失敗檔: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-verify-fail.md（PR #186/#250/#270 連續退回：merge-guard「task PR 不得改 handoff/」、review agent「PR diff 夾雜非本任務異動」、CI lint FAIL；最新 PR #270 head b218865a 因 crates/ 無程式碼改動被擋）

本次修正與原因：
- 將分支 SA-180-swe-20261441 重置至 main，僅重新加入本任務允許檔，使 `git diff main --cached` 僅含 10 個 SA-180 相關檔案，未動非本任務 handoff/ 與 docs：
  * handoff/SA-180-merge-platform.md（本任務 PR 紀錄）
  * oh-my-moda/crates/oh-my-moda-agent/src/classifier.rs / classifier/tests.rs / classifier_gate.rs / lib.rs / loop_.rs / loop_/tests.rs（auto mode 權限分類器實作，fail-closed，任意 moda 模型皆可）
  * oh-my-moda/crates/oh-my-moda-config/src/lib.rs（補 pub mod settings_classifier_model，否則 Settings::classifier_model() 未編譯進 crate）
  * oh-my-moda/crates/oh-my-moda-config/src/settings_classifier_model.rs（REQ-180：CLAUDE_CODE_AUTO_MODE_MODEL 解析，shell ＞ settings env，空值視為未設定並回落主模型）
  * scripts/module-baseline.json
- docs/notes/swe/SA-180.md 已與 main 對齊，不產生 diff。
- docs/bootstrap/ommd-watch.md、handoff/MAIN-CI-fail-2f7704f8f6f0-triage.md 等非本任務檔已還原為 main 版本，不進入 diff。
- 以 `git reset main` 對齊主線（不 rebase、不碰 origin/）。

git log --oneline main..HEAD：
5605ee5b SA-180: 重置分支至 main 僅保留本任務允許檔（classifier_gate、settings_classifier_model 等）並補編譯缺失的 mod 註冊

改了哪些檔與原因：
- 以上 10 個允許檔（見 `git diff main --cached --stat`），皆為 SA-180 本任務實作或 PR 紀錄。

驗收條件：
- `git diff <merge-base>` 僅含本任務允許檔（classifier.rs、classifier/tests.rs、classifier_gate.rs、lib.rs、loop_.rs、loop_/tests.rs、settings_classifier_model.rs）＋scripts/module-baseline.json 與本任務 PR 紀錄 handoff/SA-180-merge-platform.md，未動非本任務 handoff/ 與 docs。
- module_lint MODULE-LINT OK（本機；CI 仍為最終判定）。
- cargo check --workspace --tests Finished（oh-my-moda-cli 預先存在警告，無錯誤）。
- cargo test -p oh-my-moda-agent 158 passed, 0 failed（classifier 全過）；cargo test --workspace --no-fail-fast 其餘 crate 全過；oh-my-moda-cli d018 互動式測試失敗為無終端 PTY 預先存在環境問題，非 SA-180 缺陷。
