**Task ID:** SA-122
**PR:** #1221 https://github.com/wusung/oh-my-moda/pull/1221
**分支：** SA-122-swe-20263013
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-122-swe-20263013
**Head：** 0fcf2e0fcf8a37b8074e97becd26f186cc06ece2
**標題：** SA-122: PreSkillShellCommand hook（修正 callsite_lint skill_shell 路徑）
**開立：** task_pr.py 2027-01-02 16:58:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-122
**分支：** SA-122-swe-20263013
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-122-swe-20263013/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-122-swe-20261826.md
**提交:** `git log --oneline main..HEAD`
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

本輪未對 SA-122 程式碼做行為修正。CI 其餘失敗項已確認為 pre-existing，不屬本任務範圍，依範圍規則不實作：

1. `d135_protected_paths::deeply_nested_scripts_do_not_overflow_the_stack`：CI NEWFAIL（run 53269641618 / HEAD c497026d01）。在 main 分支 d43de15b 以相同命令重現相同失敗（ommd 在分類該 Bash 命令時中止，panic at d135_protected_paths.rs:242），為 pre-existing 堆疊溢位，非 SA-122 PreSkillShellCommand 回歸；不實作。
2. `windows-build`：Windows 平台 Unix-only API 編譯錯誤（`Metadata::dev/ino/nlink`、`unix in os`），與 SA-122 程式碼（skill_shell/mod.rs、hook.rs、pre_skill_shell.rs）無關；不實作。

本輪僅補寫實作筆記 `docs/notes/swe/SA-122.md`（節 `## 2027-01-02 swe-20263113`），記錄結果、根因與教訓。

## 驗收條件

- callsite_lint 通過（CI lint job=lint 不再 FAIL）：已於 run 53269641618 驗證通過（lint success）。
- PreSkillShellCommand hook 行為不變（d201_hook_events::hooks_command_lists_supported_events 測試預期清單已含 PreSkillShellCommand；本地該測試通過）。

未做原因（逐條）：
- d135：pre-existing（main 亦失敗），屬其他任務範圍，不實作。
- windows-build：Windows 平台工具鏈/Unix-only API 問題，與本任務無關，不實作。

Co-Authored-By: Claude Code <noreply@anthropic.com>
