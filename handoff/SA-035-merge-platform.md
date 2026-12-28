**Task ID:** SA-035
**PR:** #924 https://github.com/wusung/oh-my-moda/pull/924
**分支：** SA-035-swe-20262539
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262539
**Head：** 8613f94c6b0bde50fcfa3881226c7588ce118311
**標題：** SA-035 第 1 段：--agents 格式、驗證與錯誤訊息
**開立：** task_pr.py 2026-12-28 16:37:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-035 第 1 段：--agents 格式、判讀、驗證與錯誤訊息

Task ID: SA-035（High，第 1 段，共 2 段）
分支：SA-035-swe-20262539（沿用 main `8a09a9bd0`）
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262539/oh-my-moda
派工單：handoff/SA-035-swe-20262548.md（派給 swe-20262548，lead 裁決 2026-12-28 13:04 接手）

改了哪些檔與原因：
- 新增 crates/oh-my-moda-agent/src/subagent/definitions.rs：純本地解析＋驗證 `--agents`（NFR-035-01 不發網路請求，NFR-035-02 錯誤僅寫 stderr）。對標 CC `Invalid --agents configuration`：頂層須為物件；陣列或含 `name` 的單一物件視舊格式（OQ-1，exit 0＋deprecation）；description/prompt 必填字串與 CC frontmatter 欄位型別檢查；不認得欄位靜默忽略；代理名不得以 `-` 開頭；錯誤依序 JSON→schema→代理名，超過 20 行印 `…and N more`。
- crates/oh-my-moda-agent/src/subagent.rs：增 `pub mod definitions;`（單一行，入口只做分派）。
- 6 個呼叫處統一呼叫 `load_agents`：interactive.rs:249、default.rs:385、agent_prompt.rs:32、session/mod.rs:35、subagent/mod.rs:19、subagent/create.rs:6。Loaded → register_agent_type（--agents 優先覆蓋內建，FR-035-03）；Deprecated → 僅 stderr 印一次 deprecation；Failed → 印 render() 並 exit 1；--safe-mode 六處皆略過（AC-035-19）。
- default.rs：`-p` stream-json `system/init` 新增 `"agents"` 欄位（內建＋自訂，AC-035-01）；抽出 `stream_json_init()` 助手以維 module_lint 行數上限。
- 既有測試改用 CC 新格式 `--agents '{"名":{...}}'`（d084_subagent_tools、sa217_agent_prompt、d182_remove_fs_tool），舊陣列格式現在視為已棄用且不登記。
- docs/usage.md：更新 `--agents` 章節（JSON 物件格式、欄位、檔案路徑、--agents-file 棄用、舊格式棄用、錯誤訊息格式、init agents 欄位）。
- docs/notes/swe/SA-035.md：做法、測試結果、第 2 段可沿用的介面。
- scripts/module-baseline.json：default.rs::run 收縮 248→241（SHRINK 下修）。

驗收條件（AC 編號 → 測試名，sa035_agents.rs）：
- AC-035-01（CC 格式）：ac035_01_cc_format_registered_in_init
- AC-035-03（檔案可載入、init 含代理）：ac035_03_file_load_init_agents
- AC-035-04（檔案不存在）：ac035_04_file_not_found
- AC-035-05（無效 JSON）：ac035_05_invalid_json
- AC-035-06（schema 錯誤）：ac035_06_schema_errors
- AC-035-07（OQ-1 舊格式 deprecation）：ac035_07_old_format_deprecated
- AC-035-08（名稱以 - 開頭）：ac035_08_name_starting_with_dash
- AC-035-09（忽略欄位）：ac035_09_unknown_fields_ignored
- AC-035-17（子代理用定義 model/tools/prompt）：ac035_17_subagent_uses_definition
- AC-035-18（互動拒絕檔案）：ac035_18_interactive_file_rejected
- AC-035-19（safe mode 忽略）：ac035_19_safe_mode_ignores_agents

附加驗證：`--agents-file` 非 CC 選項過渡期 deprecation（ac035_flag_agents_file_deprecated）。

驗證方式：本機假 Messages API（127.0.0.1 scripted stub，隔離 HOME/settings），斷言請求內容、結束碼、stderr 原文；`-p go --output-format stream-json` 檢查 init `agents` 與模型請求的 model/tools/system；`env -u ANTHROPIC_AUTH_TOKEN -u ANTHROPIC_API_KEY -u ANTHROPIC_BASE_URL -u ANTHROPIC_MODEL cargo check --workspace --tests` OK；`cargo test --workspace --no-fail-fast` 全部通過（預設 4 項失敗：d089_thinking::always_thinking_setting_enables_default_budget_and_env_zero_disables、doctor::doctor_output_follows_format_rules、d106_default_retry::ac24_tls_certificate_failure_is_not_retried、d115_redirect_key_guard::model_lists_do_not_follow_cross_host_redirect，均與本單無關）；`python3 -I scripts/py/module_lint.py` OK，基準未調高。

第 2 段未做的 FR／AC（由 lead 裁決派工）：
- FR-035-05、06、07；AC-035-02、10～16、20（`--agent` 選擇主會話代理、設定鍵 `agent`、主會話取代系統提示／換模型／限制工具、初始化提示、permissionMode、header `@<name>`）。AC-035-03 與 09 中需要 `--agent` 的部分留到第 2 段。
- OQ-3、OQ-4、OQ-6 待 Lead 裁決。

沒有測試的 AC 照實寫：本段所有 AC-035-01/03/04/05/06/07/08/09/17/18/19 均已有測試；其餘 AC（02、10～16、20）屬第 2 段，本段不做。

审核依 REQ-035 的 AC 判定，不依 PR 自訂條件。

TASKPR OPEN
