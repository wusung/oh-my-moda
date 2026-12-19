**Task ID:** D-025-swe-ommd-handoff-execution-defect
**PR:** #406 https://github.com/wusung/oh-my-moda/pull/406
**分支：** D-025-swe-ommd-handoff-execution-defect-swe-20261860
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-025-swe-ommd-handoff-execution-defect-swe-20261860
**Head：** 6973a68207947fc2c89649b3abb77433d563d357
**標題：** D-025: ommd handoff file execution defect fix
**開立：** task_pr.py 2026-12-19 23:47:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-025-swe-ommd-handoff-execution-defect
分支: D-025-swe-ommd-handoff-execution-defect-swe-20261860
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-025-swe-ommd-handoff-execution-defect-swe-20261860/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-025-swe-ommd-handoff-execution-defect-swe-20261860.md
git log --oneline main..HEAD:
6973a6820 fix(D-025): refuse handoff *.md file execution as bash command

改了哪些檔與原因:
- crates/oh-my-moda-config/src/safety_refusal.rs：新增 is_markdown_file_command()，在 safety_refusal_reason() 開頭拒絕將 .md 檔案（特別 handoff 交接單 .md）當作 bash 命令執行；回傳安全拒絕訊息，不回顯完整命令。
- crates/oh-my-moda-config/src/safety_refusal/tests.rs：補 D-025 單元測試（refuses_md_file_as_command / allows_md_file_reading / allows_non_md_commands）。

缺陷描述：ommd agent 反復嘗試將 handoff *.md 檔案（例如 /home/ubuntu/Workspace/oh-my-moda/handoff/FIX-HANDOFF-LOCATION-001.md）當作命令執行，導致程序被殺死並重新啟動。

驗收條件：
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：oh-my-moda-config 全部通過（252 + 10）；workspace 全域 2 個 target 在個別執行時亦通過（d018_input_echo / --bin ommd），workspace 併行執行時出現資源競爭非本改動所致。
- ommd 遇到 handoff *.md 檔案時不嘗試作為命令執行，不導致過程被殺並重啟。

沒有金鑰、憑證或敏感資訊。

**已合入：** PR #406 07c6a9454fa4d3d26b0fb525f27a596e2eccc931（pr_merge.py）

**已合入：** PR #406 07c6a9454fa4d3d26b0fb525f27a596e2eccc931（pr_merge.py）
