**Task ID:** SA-180
**PR:** #250 https://github.com/wusung/oh-my-moda/pull/250
**分支：** SA-180-swe-20261556
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261556
**Head：** dd613155323ad8fb934ed85685365cfa28b2aa78
**標題：** SA-180: 修正 PR #250 review 退回，補 FR-180-06/07 與 AC-180-08 缺陷（錯誤分類精確、debug 時間戳、空值忽略原因、summarize_args UTF-8 安全）
**開立：** task_pr.py 2026-12-17 13:08:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-180
分支: SA-180-swe-20261556
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261556
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-swe-20261592.md（本輪）
失敗檔: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-verify-fail.md（review agent FAIL 末項，8 項缺陷）

本次修正與原因：
- PR #250 head 5ac8cc1e 連續被擋：review agent FAIL 指出 REQ-180 驗收條件未完全達成（settings env 區塊 CLAUDE_CODE_AUTO_MODE_MODEL 與 shell＞settings 優先序（AC-180-03）；--debug-file 未接線且 debug 行無時間戳（AC-180-07／FR-180-07）；空值忽略原因未記錄（AC-180-08）；/status 未顯示分類器模型（FR-180-08）；--help／docs 未記載該變數（AC-180-10）；互動模式未檢查 denyInsteadOfPrompting（FR-180-05(a)）；錯誤分類不精確且 summarize_args 多位元組截斷可能 panic（FR-180-06））。merge-guard 亦曾因夾雜非本任務 handoff/ 與 docs 檔擋下。
- 本輪僅在 7 個允許的 SA-180 實作檔內完成可做部分：classifier.rs 錯誤分類精確化（HTTP 404→ModelNotFound、5xx→ServiceUnavailable、其他 HTTP→Other(status)、transport 逾時→Timeout、其餘→Other）；debug log 行加 `[<ms>ms]` 時間戳（FR-180-07）；empty CLAUDE_CODE_AUTO_MODE_MODEL 忽略並以「ignoring CLAUDE_CODE_AUTO_MODE_MODEL: empty value; using session main model」寫入 debug log，分類器改用主模型（AC-180-08）；summarize_args 改以字元數截斷 multibyte 字串，避免位元組截斷 panic（FR-180-06）。classifier/tests.rs 新增 5 單元測試（404/5xx/other-HTTP/non-HTTP 分類 + 多位元組 summarize_args）。docs/notes/swe/SA-180.md 補 2026-12-17 swe-20261592 筆記（結果／根因／教訓）。
- 未完成（跨檔，需 lead／PM 裁決，未實作）：--debug-file 接線與 CLI 旗標（涉 cli/、非 7 個允許檔）；settings env 區塊 CLAUDE_CODE_AUTO_MODE_MODEL 讀取（settings.rs 的 claude_settings_env()/env_or_claude() 為 private，須公開 API）；/status 分類器模型顯示（CLI 尚無 /status 子命令）；--help／docs 記載該變數（AC-180-10）；denyInsteadOfPrompting 互動路徑（REQ-128/SA-137 尚未實作，屬他任務）。以上與「PR diff 僅含 7 個 SA-180 實作檔」驗收條件衝突，故不自行擴大 diff。

git log --oneline main..HEAD：
dd613155 SA-180: 修正 PR #250 review 退回，補 FR-180-06／07 與 AC-180-08 缺陷
5ac8cc1e SA-180: 修正 PR #250 review 退回，PR diff 僅保留本任務 7 個實作檔
ecfb4b4c SA-180: 修正 PR #250 review 退回，PR diff 僅保留本任務 7 個實作檔與 PR 紀錄
...（以上 22 個 SA-180 commit 僅碰本任務 7 個實作檔與 docs/notes/swe/SA-180.md）

改了哪些檔與原因（本 commit dd613155）：
- oh-my-moda/crates/oh-my-moda-agent/src/classifier.rs：FR-180-06 錯誤分類精確化；FR-180-07 debug log 加時間戳；AC-180-08 空值忽略原因；FR-180-06 summarize_args multibyte 安全截斷
- oh-my-moda/crates/oh-my-moda-agent/src/classifier/tests.rs：新增 classify_error_404/5xx/other-HTTP/non-HTTP 與 summarize_args_multibyte_does_not_panic 5 測試
- oh-my-moda/docs/notes/swe/SA-180.md：補 2026-12-17 swe-20261592 修正筆記

驗收條件：
- git diff <merge-base> 僅含 7 個 SA-180 實作檔（classifier.rs、classifier/tests.rs、lib.rs、loop_.rs、loop_/tests.rs、docs/notes/swe/SA-180.md、scripts/module-baseline.json）與本任務 PR 紀錄 handoff/SA-180-merge-platform.md，未動非本任務 handoff/ 與 docs。
- module_lint MODULE-LINT OK（本機驗證；CI 仍為最終判定）。
- cargo check --workspace --tests EXIT=0（僅 oh-my-moda-cli 預先存在警告，無錯誤）：本機已通過。
- cargo test --workspace --no-fail-fast：oh-my-moda-agent 與其餘 crate 全通過（10 classifier 測試全過；agent 151 passed）；oh-my-moda-cli d018_input_echo 2/4 失敗為 PTY 終端時序預先存在環境問題（未動 cli 程式碼，非 SA-180 缺陷）；sa201 4/4 通過。
