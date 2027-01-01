**Task ID:** SA-444
**PR:** #1217 https://github.com/wusung/oh-my-moda/pull/1217
**分支：** SA-444-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796
**Head：** fe6799df6c62b8f7290483939cd75248b35d4869
**標題：** 子行程標記與提示行移除
**開立：** task_pr.py 2027-01-02 02:18:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-444
分支: SA-444-swe-20262796
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796
派工單: handoff/SA-444-lead.md（原派工 SA-444-swe-20262987.md）

本次修正與原因:
- merge-guard FAIL：task PR 不得改 handoff/。以 `git checkout <merge-base> -- <指定檔>` 逐檔還原非本任務的 handoff/ 異動，再 `git merge main` 解衝突；main 在本輪修正期間已推進（deploy＋pump 規則 11 交接單自動提交），已將 handoff/ 與 DEPLOYMENTS.md 同步至 main 最新；確認 `git diff main -- handoff/` 為空，不帶入非本任務交接單。
- PR #1217 與 main 衝結：已併入 main（不要 rebase），DEPLOYMENTS.md 衝突取 main 版。
- crates/ 淨刪除 6280 行與 D-391/D-405 行為退化：已在 5d74000528 還原，此次 main..HEAD 僅保留 SA-444 子行程標記（mark_agent_child，CLAUDECODE／CLAUDE_CODE_CHILD_SESSION）與提示行移除（plugin_hint::strip），不夾帶非本任務改動。
- plugin_hint::is_hint 未檢查 64KiB LIMIT（sa444_long_lines_pass_through 失敗）：超過暫存上限的長行視為一般文字，已在 is_hint 加長度門檻。

git log --oneline main..HEAD:
fe6799df6c SA-444: 將 handoff/ 與 DEPLOYMENTS.md 同步至 main 最新（main 在本輪修正期間已推進，避免 PR diff 帶入非本任務交接單）
00c906ce24 SA-444: 修正 plugin_hint is_hint 超過 LIMIT 的長行仍被當提示行移除；補 swe-20263017 筆記
588db541a2 SA-444: 併入 main 並還原非本任務 handoff/，補 swe-20263017 筆記
a2b33942ca Merge branch 'main' into SA-444-swe-20262796
cc4adcc788 SA-444: 還原非本任務的 handoff/ 異動（merge-guard 要求交接單不進 PR）
f545f76afe SA-444: 移除非本任務 handoff 改動（僅保留 SA-444-merge-platform/verify-fail/swe-20263010 三檔）
a665d55b36 SA-444: 補回 bash.rs mark_agent_child（子行程標記 CLAUDECODE／CLAUDE_CODE_CHILD_SESSION）
5d74000528 SA-444: 修正 PR #1217 退回—還原非本任務誤刪與 D-391/D-405 行為退化，僅保留 SA-444 子行程標記與提示行移除
6b88f3f2fa Merge branch 'main' into SA-444-swe-20262796
8516392cf9 Merge branch 'main' into SA-444-swe-20262796
2689081a72 SA-444: 修 sa444 逾時案例測試時序不穩
73890acbea SA-444: 修正 plugin_hint Filter 跨 chunk 的提示行殘漏，修 cli sa444_ 兩失敗
9902b8ef0f SA-444: config lib.rs 宣告 provider_catalog 模組
8eb2628684 SA-444: 修正 hook::create_data_dir 未 export 導致編譯失敗
a072d973cf SA-444: 恢復子行程標記等正當生產代碼改動
83e5aec89a SA-444: 註冊 sa444_subprocess_marker 測試模組於 it/main.rs
8a2a6141f1 SA-444: 還原 handoff/ 非本任務交接單
df58d59479 SA-444: 還原 crates/ 非本任務誤刪，僅保留 sa444_subprocess_marker.rs 新增
f0578ca7fc SA-444: 修正提示行殘留斷言，僅檢查模型看到的工具輸出
193e79184a SA-444: 修正提示行殘留斷言，僅檢查模型看到的工具輸出
e3f856172d SA-444: 沙箱內 Bash 帶兩個變數的測試
db3954b3ca SA-444: 子行程標記 CLAUDECODE／CLAUDE_CODE_CHILD_SESSION，移除 claude-code-hint 行

驗收條件 (AC):
- AC-412-01：Bash 前景、背景、command hook 印出 CLAUDECODE=1 / CLAUDE_CODE_CHILD_SESSION=1。
- AC-412-02：stderr 整行提示移除、行中內嵌標籤保留；涵蓋命令失敗、逾時、背景輸出檔、超限存檔。
- AC-412-04：-p 合格提示移除、不詢問、不安裝；hook stdout 的提示行不進模型。

本機驗收（GitHub quick_test，全部 QUICK PASS）:
- oh-my-moda-cli sa444_：10 passed
- oh-my-moda-config --lib sa444_：6 passed

🤖 Generated with [Claude Code](https://claude.com/claude-code)
