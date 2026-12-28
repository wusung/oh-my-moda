**Task ID:** SA-035
**PR:** #924 https://github.com/wusung/oh-my-moda/pull/924
**分支：** SA-035-swe-20262539
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262539
**Head：** f5ac8cd561320e4c27a2d6f86f5a5edcd42802e0
**標題：** SA-035 第 1 段：--agents 格式、驗證與錯誤訊息
**開立：** task_pr.py 2026-12-28 19:44:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-035 第 1 段：--agents 格式、驗證與錯誤訊息（修正，重推 PR #924）

Task ID：SA-035
分支：SA-035-swe-20262539
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262539

本次修正（依 SA-035-verify-fail.md / CI run 52274560474 的 5 個失敗測試）：

1. sa217_agent_prompt::broken_agents_payload_still_fails（實作缺陷）
   agent_prompt.rs 載入 --agents 失敗時直接 std::process::exit(1) 並印
   "Error: Invalid --agents configuration"，跳過 resolve_agent 的 "agent not found"
   路徑，與既有 sa217 預期及 REQ-035 AC-035-10 訊息風格不符。改為：載入失敗
   於 stderr 印 "Warning: failed to load agent types: ..."，由後續 resolve_agent 以
   "agent not found: 'reviewer'" 以 exit 1 結束，不送模型請求。

2. sa035_agents::ac035_07 / ac035_flag_agents_file_deprecated（測試參數缺漏）
   缺 --output-format stream-json，stdout 不印 JSON init 行，assert_init_agents 無法
   解析。補上 --output-format stream-json（實作本身已正確：舊格式 exit 0＋deprecation
   符合 OQ-1 PM 裁決 B；--agents-file 指向有效 JSON 物件印一次 deprecation 並登記）。

3. sa035_agents::ac035_19_safe_mode_ignores_agents（測試斷言缺漏）
   斷言錯把 BUILTIN_AGENTS（建立兩份）當 extra，預期應為內建代理清單不含自訂。
   改為 assert_init_agents(&run, &[])（safe mode 忽略 --agents，AC-035-19）。

4. sa035_agents::ac035_18_interactive_file_rejected（測試參數缺漏）
   缺 --trust-workspace，資料夾信任對話框先於 --agents 檢查觸發。補上 --trust-workspace。

本機測試結果（步驟 5，使用者限定只跑兩個模組，全套交 PR CI）：
- cargo test -p oh-my-moda-cli --test it sa035_：12 passed, 0 failed
- cargo test -p oh-my-moda-cli --test it sa217_：10 passed, 0 failed
共 22/22 通過。cargo check --tests 與 module_lint 均 OK。

git log --oneline main..HEAD：
f5ac8cd56 SA-035: 修 sa217 agent-prompt 載入失敗與 sa035 測試參數缺漏
48b750bec SA-035: 修 --agents-file 未印 deprecation 與 subagent create 不略過 --safe-mode
8613f94c6 SA-035: 修 sa035 測試斷言並相容既有測試
e5686ab09 SA-035: --agents 格式、判讀、驗證與錯誤訊息（第 1 段）

改了哪些檔與原因：
- crates/oh-my-moda-cli/src/commands/agent_prompt.rs：sa217 載入失敗不提前 exit 1，改由 resolve_agent 回報 agent not found。
- crates/oh-my-moda-cli/tests/it/sa035_agents.rs：四條 sa035 測試補參數/修斷言（測試本身缺漏，非實作缺陷）。
- docs/notes/swe/SA-035.md：補 2026-12-28 swe-20262554 筆記（結果／根因／教訓）。

AC 編號 → 測試名（sa035_agents.rs）：
- AC-035-01 → ac035_01_cc_format_registered_in_init
- AC-035-04 → ac035_04_file_not_found
- AC-035-05 → ac035_05_invalid_json
- AC-035-06 → ac035_06_schema_errors
- AC-035-07 → ac035_07_old_format_deprecated（OQ-1 舊格式，exit 0＋deprecation）
- AC-035-08 → ac035_08_name_starting_with_dash
- AC-035-09 → ac035_09_unknown_fields_ignored
- AC-035-17 → ac035_17_subagent_uses_definition
- AC-035-18 → ac035_18_interactive_file_rejected
- AC-035-19 → ac035_19_safe_mode_ignores_agents
- --agents-file 過渡期 deprecation（OQ-1） → ac035_flag_agents_file_deprecated
- sa217 (REQ-217) → sa217_agent_prompt.rs（broken_agents_payload_still_fails 等 10 測試）

本段未做（第 2 段，留給後續）：
FR-035-05、06、07、09；AC-035-02、10～16、20（--agent 選擇主會話代理、設定鍵 agent、
主會話取代系統提示／換模型／限制工具、初始化訊息、permissionMode、initialPrompt 等）。
AC-035-03 與 09 中需要 --agent 的部分亦留到第 2 段。

Review 判定依 REQ-035 AC：
- 本段僅做 FR-035-01、02、03、04、08 與 AC-035-01、04～09、17～19，範圍與交接單一致，未擴散。
- 錯誤訊息對標 CC "Invalid --agents configuration"（逐欄 schema 問題、<名>: agent names must not start with '-'、invalid JSON、…and N more、file not found 絕對路徑、互動模式 t27 訊息）。
- --safe-mode 整個忽略 --agents（AC-035-19，六處呼叫點皆略過）。
- --agents-file 為 ommd 過渡期別名（非 CC 選項），使用時 stderr 印一次 deprecation（OQ-1 PM 裁決 B），下一個 minor 移除。
- NFR-035-01 純本地不發網路請求；NFR-035-02 錯誤僅寫 stderr，-p stdout 不混入錯誤。

**已合入：** PR #924 b7d10d8f8a097ad8aceb0e209054232c9c6a460d（pr_merge.py）
