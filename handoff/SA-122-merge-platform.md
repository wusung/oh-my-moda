**Task ID:** SA-122
**PR:** #1221 https://github.com/wusung/oh-my-moda/pull/1221
**分支：** SA-122-swe-20263013
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-122-swe-20263013
**Head：** aad2e850f002e421a046e59bbf3d312588c09218
**標題：** SA-122: PreSkillShellCommand hook 事件實作完成
**開立：** task_pr.py 2027-01-02 18:06:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-122
**分支:** SA-122-swe-20263013
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-122-swe-20263013
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-122-swe-20263013.md
**提交:** `git log --oneline main..HEAD`
aad2e850f0 SA-122: 記錄 commit 1 驗證結果於交接單 Reply
0fcf2e0fcf SA-122: 記錄 d135 與 windows-build 均為 pre-existing，非本任務回歸（swe-20263113）
c497026d01 Merge origin/main into SA-122-swe-20263013（多分支共同失敗、main 已前進：自動重新判定，shared_recheck.py）
1f5ba7f3b3 Merge origin/main into SA-122-swe-20263013（多分支共同失敗、main 已前進：自動重新判定，shared_recheck.py）
deefec1f74 Merge origin/main into SA-122-swe-20263013（多分支共同失敗、main 已前進：自動重新判定，shared_recheck.py）
5fb2318933 Merge origin/main into SA-122-swe-20263013（多分支共同失敗、main 已前進：自動重新判定，shared_recheck.py）
8a9e797cda SA-122: 修正 callsites.json，skill_shell 拆分為 mod.rs（callsite_lint）
fe560d78a8 SA-122: 簡化兩個不送模型的測試（僅檢查行為結果）
a0d65403e8 SA-122: 修復兩個不送模型的測試（skill_content 回 Err 不呼叫 stub）
a8fb13114a SA-122: 修復 PreSkillShellCommand 測試（hook 需 command 欄位、payload 路徑、matcher 群組設定）
13a2c0106d SA-122: 實作 PreSkillShellCommand hook 事件
e611664db4 SA-122: 實作 PreSkillShellCommand hook 事件

## 改了哪些檔與原因

- `crates/oh-my-moda-hooks/src/hook/pre_skill_shell.rs`：新增 PreSkillShellCommand hook 事件模組（輸入結構、決策、合併、判定、解析），每條 inline shell 指令各觸發一次，hook 只能拒絕不能放行，exit 1/timeout/壞 JSON fail-open（onFailure:block 才擋）。
- `crates/oh-my-moda-agent/src/loop_/skill_shell/mod.rs`、`crates/oh-my-moda-agent/src/loop_/skill_shell/hook.rs`：將 skill_shell.rs 拆分為 mod.rs 與 hook.rs（一個功能一個檔），串接 run_pre_skill_shell，拒絕時代入 [not run: blocked by hook: <理由>]，continue:false 停止回合。
- `crates/oh-my-moda-config/src/settings/hook_events.rs`：將 PreSkillShellCommand 從 UNSUPPORTED 移到 SUPPORTED。
- `crates/oh-my-moda-agent/src/agent/skill_prompt.rs`：callsite 路徑調整（skill_shell 拆分後）。
- `crates/oh-my-moda-cli/tests/it/d201_hook_events.rs`：支援事件清單增加 PreSkillShellCommand。
- `crates/oh-my-moda-cli/tests/it/main.rs`：註冊 sa122 整合測試。
- `crates/oh-my-moda-cli/tests/it/sa122_preskill_hook.rs`：新增 13 個整合測試案例。
- `handoff/SA-122-swe-20263013.md`：補充交接單 Reply 區，記錄 commit 1 驗證結果（module_lint 與 quick_test 均通過）。

## 驗收條件

- PreSkillShellCommand hook 事件新增，於技能／自訂命令的 inline shell 指令執行前觸發，每條指令各觸發一次（FR-113-01）。
- stdin payload 含共同欄位＋ hook_event_name、tool_name:"Bash"、tool_input.command、tool_use_id、command_name、command_source、invoked_by、子代理 agent_id/agent_type；無檔案與行號欄位（FR-113-02、NFR-113-02）。
- 拒絕條件：exit 2、permissionDecision deny／ask／defer、decision:"block"、updatedInput、hookEventName 不符、prompt／agent 型 → 只跳過該指令，代入 [not run: blocked by hook: <理由>]（FR-113-03、FR-113-08）。
- allow／approve／無輸出 → 照常執行；hook 只能拒絕不能取代權限核准（FR-113-04）。
- exit 1、逾時、純文字、壞 JSON、程式不存在 → 指令照常執行；onFailure:"block" 才拒絕（FR-113-05）。
- hook 決策寫入 debug log（FR-113-06）。
- matcher 比對工具名稱 Bash（D-405：帶 if 的 hook 不能核准）。
- continue:false 停止整個回合（打 /名：Operation stopped by hook: <stopReason>、exit 1、零請求）。
- 紀錄：cli/tests/it/sa122_preskill_hook.rs 13 個案例通過（QUICK PASS，16 passed；0 failed）；module_lint MODULE-LINT OK 1717。
