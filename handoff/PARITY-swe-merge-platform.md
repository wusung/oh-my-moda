**Task ID:** PARITY-swe
**PR:** #376 https://github.com/wusung/oh-my-moda/pull/376
**分支：** PARITY-swe-20261809
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/PARITY-swe-20261809
**Head：** 672d0e5647ef4e5cdd635508214f1d931712b34f
**標題：** 對標 Claude Code P0 項目已對齊並更新 PARITY 分析狀態欄位
**開立：** task_pr.py 2026-12-19 13:46:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** PARITY
**分支:** PARITY-swe-20261809
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/PARITY-swe-20261809/oh-my-moda
**派工單:** handoff/PARITY-swe-20261809.md
**git log --oneline main..HEAD:**
672d0e564 PARITY: 對標 Claude Code P0 項目已對齊，更新 PARITY-claude-code.md 狀態欄位

**改了哪些檔與原因:**
- docs/requirements/sa/PARITY-claude-code.md：將 PARITY 對照盤點中已實作的 P0 項目（預設互動、-p/--print 佈林語意與 --output-format、--continue/--resume、內建工具迴圈、hooks PreToolUse/Stop、CLAUDE.md 自動載入、session 歷史注入）的狀態欄位從 ❌/🟡/⚠️ 更新為 ✅/🟡，反映已部署原始碼與測試實測結果。

**驗收條件:**
- cargo check --workspace 通過
- cargo test --package oh-my-moda-cli 全部通過（boot1/boot2/boot3/claudemd_injection/session 等 P0 測試）
- P0：預設互動 ✅、工具迴圈 ✅、CLAUDE.md 載入 ✅、hooks ✅、session 續接 ✅、模型可選 ✅

**純文件:** 是
