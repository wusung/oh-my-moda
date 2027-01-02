**Task ID:** SA-122
**PR:** #1221 https://github.com/wusung/oh-my-moda/pull/1221
**分支：** SA-122-swe-20263013
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-122-swe-20263013
**Head：** c497026d018faa443652ec9019f12f6745453d34
**標題：** SA-122: PreSkillShellCommand hook（修正 callsite_lint skill_shell 路徑）
**開立：** task_pr.py 2027-01-02 16:28:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-122
**分支：** SA-122-swe-20263013
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-122-swe-20263013/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-122-swe-20261826.md
**提交:** `git log --oneline main..HEAD`
8a9e797cda SA-122: 修正 callsites.json，skill_shell 拆分為 mod.rs（callsite_lint）
fe560d78a8 SA-122: 簡化兩個不送模型的測試（僅檢查行為結果）
a0d65403e8 SA-122: 修復兩個不送模型的測試（skill_content 回 Err 不呼叫 stub）
a8fb13114a SA-122: 修復 PreSkillShellCommand 測試（hook 需 command 欄位、payload 路徑、matcher 群組設定）
13a2c0106d SA-122: 實作 PreSkillShellCommand hook 事件
e611664db4 SA-122: 實作 PreSkillShellCommand hook 事件

## 改了哪些檔與原因

CI lint `job=lint` 的 `callsite_lint` 步驟 FAIL：SA-122 將 `skill_shell.rs` 拆分為 `skill_shell/mod.rs` 與 `skill_shell/hook.rs`（PreSkillShellCommand hook），但 `scripts/callsites.json` 的 `tool-invoke` 清單仍記錄舊路徑 `skill_shell.rs`（2 次），導致 `mod.rs` 的 2 次 `tool.invoke` 未登記，判定為新入口 VIOLATION。

修正：`scripts/callsites.json` 將 `"agent/loop_/skill_shell.rs"` 換成 `"agent/loop_/skill_shell/mod.rs"`（次數 2，理由相同），移除舊路徑。

本地驗證：
- `cargo check --workspace --tests`：通過（無新增錯誤）
- `cargo clippy -p oh-my-moda-hooks -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli`：無 error
- `python3 -I scripts/py/module_lint.py --base $(git merge-base HEAD main)`：MODULE-LINT OK（僅 SHRINK，無新違規）
- `python3 -I scripts/py/callsite_lint.py`：CALLSITE-LINT OK 59

## 驗收條件

- callsite_lint 通過（CI lint job=lint 不再 FAIL）
- PreSkillShellCommand hook 行為不變（d201_hook_events::hooks_command_lists_supported_events 測試預期清單已含 PreSkillShellCommand；本地該測試通過）
