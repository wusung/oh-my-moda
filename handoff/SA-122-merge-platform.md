**Task ID:** SA-122
**PR:** #1221 https://github.com/wusung/oh-my-moda/pull/1221
**分支：** SA-122-swe-20263013
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-122-swe-20263013
**Head：** fe560d78a8386b434b5c90f2c734550244d39543
**標題：** 實作 PreSkillShellCommand hook 事件（SA-122 commit 1+2）
**開立：** task_pr.py 2027-01-02 02:57:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-122
分支: SA-122-swe-20263013
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-122-swe-20263013
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-122-swe-20263018.md

git log --oneline main..HEAD:
fe560d78a8 SA-122: 簡化兩個不送模型的測試（僅檢查行為結果）
a0d65403e8 SA-122: 修復兩個不送模型的測試（skill_content 回 Err 不呼叫 stub）
a8fb13114a SA-122: 修復 PreSkillShellCommand 測試（hook 需 command 欄位、payload 路徑、matcher 群組設定）
13a2c0106d SA-122: 實作 PreSkillShellCommand hook 事件
e611664db4 SA-122: 實作 PreSkillShellCommand hook 事件

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/loop_/skill_shell.rs → skill_shell/{mod.rs, hook.rs}：依 AGENTS.md「一個功能一個檔」拆分，hook 接線邏輯放 hook.rs
- crates/oh-my-moda-agent/src/agent/skill_prompt.rs：skill_content 傳入 invoked_by="user"（/名 互動）
- crates/oh-my-moda-hooks/src/hook/pre_skill_shell.rs：新增 PreSkillShellCommand 輸入結構、決策判定、verdict 合併（FR-113-01～08）
- crates/oh-my-moda-hooks/src/hook/pre_skill_shell/tests.rs：pre_skill_shell 單元測試
- crates/oh-my-moda-hooks/src/hook/events.rs：註冊 PreSkillShellCommand 至支援事件清單
- crates/oh-my-moda-hooks/src/hook/tool_matcher.rs：PreSkillShellCommand 列為 tool event
- crates/oh-my-moda-hooks/src/lib.rs：匯出 PreSkillShellInput/Outcome/Decision
- crates/oh-my-moda-cli/tests/it/sa122_preskill_hook.rs：16 個整合測試（exit2/decision/permissionDeny/ask/updatedInput/exit1/onFailure/failure/onlySecond/disableAll/continueFalse/matcher/permissionRefusal/slash payload/plugin source）
- crates/oh-my-moda-cli/tests/it/d201_hook_events.rs：註冊 PreSkillShellCommand 至支援事件清單測試
- crates/oh-my-moda-cli/tests/it/main.rs：註冊 sa122_preskill_hook 模組（依字母序）

驗收條件：
- PreSkillShellCommand hook 在技能內嵌命令執行前觸發，每條命令各觸發一次
- 全部命令的 hook 跑完後才執行未被擋者；hook 只能擋不能放行
- exit 2 / decision:block / permissionDecision:deny/ask / updatedInput / continue:false → 擋下，插入 [not run: blocked by hook: <reason>]
- exit 1 / 其他非預期失敗 → fail-open（僅 onFailure:"block" 時擋下）
- Payload 欄位：hook_event_name, tool_name, tool_input.command, session_id, cwd, permission_mode, tool_use_id (:preamble-{seq} / :inner:), command_name, command_source, invoked_by, agent_id/agent_type；無 file/line 欄位
- 16 個 sa122_ 整合測試全部通過，d201_ hook 事件測試通過，pre_skill_shell 單元測試 19 通過
- module_lint.py MODULE-LINT OK

本次為 commit 1+2（共 4 個 commit），commit 3（continue:false 行為）由另一張派工單處理。
