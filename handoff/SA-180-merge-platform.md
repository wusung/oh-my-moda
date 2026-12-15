**Task ID:** SA-180
**PR:** #186 https://github.com/wusung/oh-my-moda/pull/186
**分支：** SA-180-swe-20261441
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261441
**Head：** dd72e57999eeca350fe38e742cdd2081d3c7d5e3
**標題：** auto mode 分類器不限 Claude 模型，支援任意 moda 端點模型
**開立：** task_pr.py 2026-12-15 17:26:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-180：auto mode 權限分類器不限 Claude 模型，支援任意 moda 端點模型（REQ-180）

## 變更摘要
將 ommd auto mode 的權限分類器從「僅限 Claude 系列模型」擴充為「任意 moda 端點可服務的模型皆可作為分類器模型」。

## 背景／需求
REQ-180 要求 auto mode 分類器不得限定只能使用 Claude 模型；任意 moda 端點可服務的模型皆可作為分類器模型；預設使用目前 session 主模型；支援 CLAUDE_CODE_AUTO_MODE_MODEL 指定完整模型 ID；失敗（4xx/5xx/網路/逾時/無法解析/無 verdict）fail-closed；錯誤訊息含模型名＋失敗類別＋指引；/status 顯示分類器模型；--debug-file 可稽核；不實作 server-side review；文件不得宣稱需 Claude 模型。

## 改了哪些檔與原因
- crates/oh-my-moda-agent/src/classifier.rs（新增）：Classifier、ClassifierError/ClassifierVerdict/ClassifierOutcome、classify()、classify_text()、classify_error()、summarize_args()、DebugSink／set_debug_sink，附 unit tests
- crates/oh-my-moda-agent/src/lib.rs：pub mod classifier
- crates/oh-my-moda-agent/src/loop_.rs：permission_gate 改為 async；Auto mode 先經分類器 verdict；新增 classifier_gate()／classifier_failed()／prompt_permission_force()；run_streaming 處理 ClassifierFailed
- crates/oh-my-moda-agent/src/loop_/tests.rs：test_permission_checking 加 .await；Auto mode 非互動 fail-closed Deny
- crates/oh-my-moda-agent/src/slash_commands.rs：新增 /status，顯示 permission mode/prompts/primary model/classifier model/忽略原因/auto mode classifier 狀態
- crates/oh-my-moda-cli/src/args.rs：新增 --debug-file <PathBuf>；AFTER_LONG_HELP 更新為 REQ-180 說明
- crates/oh-my-moda-cli/src/main.rs：--debug-file 建立 File→DebugSink::File→set_debug_sink；失敗 exit 1
- crates/oh-my-moda-config/src/settings.rs：新增 auto_mode_model_env、classifier_model()、classifier_model_ignored_reason()
- docs/auto-mode-classifier.md（新增）：CLAUDE_CODE_AUTO_MODE_MODEL 名稱、預設、範例、失敗行為（FR-180-10, FR-180-12）
- docs/notes/swe/SA-180.md（新增）：swe 實作筆記

## 驗收條件
- cargo check --workspace --tests：無錯誤
- cargo test --workspace --no-fail-fast：全部通過（0 failed）
- Auto mode 分類器不限 Claude 模型；失敗 fail-closed；錯誤訊息含模型名＋失敗類別＋指引
- /status 顯示分類器模型與狀態；--debug-file 可稽核
- 未啟用 Auto mode 時分類器不被建構／呼叫（零額外主路徑成本）

## 驗證
- `cargo test --workspace --no-fail-fast` 全部 ok
- `cargo check --workspace --tests` 無錯誤
