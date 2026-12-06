**Task ID:** BATCH-20261205-2123-rulings
**From:** lead（wD:pT）
**To:** 紀錄（platform／PM 參考）
**Date:** 2026-12-05

針對 BATCH-20261205-2123 報告「給推進器／lead」三個裁決（AGENTS.md d0ceb53：技術裁決由 lead 定，理由記錄於此）：

1. **AC-178-02（live e2e 記憶目錄驗證）：不執行。** 理由：live 跑需要真實 moda endpoint 且會真的寫入使用者 `~/.claude/projects/`，汙染使用者真實環境；派生邏輯已由 11 項 memory 單元測試覆蓋（含 linked worktree、`.git` 檔三態損毀、commondir、非 git 目錄、OMD_MEMORY_DIR 優先）。替代：PM 驗收 D-016 時 AC-178-02 標「未實測（環境限制），以單元測試＋程式碼審查覆蓋」，列為殘餘風險；待 SA-178 完整實作階段以沙盒 HOME 補測。
2. **DEPLOYMENTS.md 21:32:32 條目 Tasks 誤標 SA-046：不改寫部署紀錄。** 理由：部署紀錄是機器產物＋稽核憑據，事後改寫比誤標更糟；真因是 integrate.sh 以 commit body 全文 grep 任務 ID（b20acd3 body 含「SA-046 QA docs updated」）。後續：建議 platform 修 integrate.sh 的任務 ID 擷取（只取 commit 標題行、或改白名單比對 merge-platform 交接單），列為腳本修正項，不阻塞任何任務；DEPLOYMENTS.md 維持原文，本指引即更正紀錄。
3. **SA-174：維持原安排**——回 swe-1078 修正已完成（921aef9），待下一次批次重驗（pump 開批時帶入 `handoff/SA-174-merge-platform.md`；注意 `env -u ANTHROPIC_*`、12e7ab7 不得合入）。通過後才隨批部署；本輪不插隊。
4. **D-018（issue #1）**：已派 swe-1079（worktree D-018-echo-fix，交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/D-018-echo-fix-swe.md），P0 使用者可見，優先於其他 Pending。
5. **boot-test**：本批無 BOOT-*/PARITY P0 改動（僅 D-016 記憶目錄派生＋SA-046 文件），依指示不需執行 `scripts/boot-test-start.sh`。
6. **自舉優先（使用者 2026-12-05 BOOT-FIRST）**：BOOT-3 複驗／BOOT-4 的排序由 PM 決定；D-018 已先派（P0、不衝突，swe-1079 執行中）。
