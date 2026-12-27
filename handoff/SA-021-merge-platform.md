**Task ID:** SA-021
**PR:** #885 https://github.com/wusung/oh-my-moda/pull/885
**分支：** SA-021-swe-20262506
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-20262506
**Head：** 882c39e7ac936655fc730b9244f0125282e20869
**標題：** SA-021 Bare 模式：--bare 停用非 managed hooks，精簡 system prompt，工具上限 Bash/Edit/Read
**開立：** task_pr.py 2026-12-27 10:07:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-021
Branch: SA-021-swe-20262506
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-20262506

本次修正與原因：
CI FAIL（run 52025512765）於 d015_add_dir_cli::bare_loads_instructions_from_added_directory 與 d103_skill_listing::no_skills_means_no_listing。
1. agent.rs system_prompt_parts 裸模式分支未疊加 claude_md_content（--add-dir CLAUDE.md／AGENTS.md），導致 --bare --add-dir 的指令檔不出現在 system prompt。補上疊加。
2. d103 no_skills_means_no_listing 沿用舊版「僅精簡 prompt」假設，斷言裸模式仍有 Skill 工具，與 REQ-021 FR-021-07／AC-021-05（裸模式僅 Bash/Edit/Read，無 Skill）衝突。改為斷言裸模式不提供 Skill 工具亦不列清單。
筆記與修正同一個 commit（docs/notes/swe/SA-021.md 新增 2026-12-27 swe-20262515 節：結果、根因、教訓）。

Commits:
882c39e7a SA-021: 修正裸模式 --add-dir 指令檔不注入與 Skill 工具誤殘留（re-push PR #885）
8d15f433d SA-021: 補充 Swe 筆記 docs/notes/swe/SA-021.md
476689508 SA-021: 實作 --bare 裸模式（FR-021-01～13，AC-021-01～14）

驗收條件 (AC-021-01～14)：
- cargo check --workspace --tests：通過
- d015_add_dir_cli：5/5 通過（含 bare_loads_instructions_from_added_directory）
- d103_skill_listing：14/14 通過（含 no_skills_means_no_listing）
- agent bare_* 單元測試：4/4 通過
- cargo test --workspace --no-fail-fast：其餘失敗為環境相關既有失敗（proxy/TLS/redirect/sandbox/resume/doctor/思考設定/權限規則時序），與本任務裸模式無關；本任務相關測試全綠

**已合入：** PR #885 9612ff01f64d8348c270b94636b9c049666dd0e2（pr_merge.py）
