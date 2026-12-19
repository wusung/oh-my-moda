**Task ID:** PARITY-swe
**PR:** #376 https://github.com/wusung/oh-my-moda/pull/376
**分支：** PARITY-swe-20261809
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/PARITY-swe-20261809
**Head：** 16547b99d30b860a16fad71bd7fb4e972d020dd8
**標題：** PARITY-swe: 復原未經部署實測的 PARITY 對照狀態欄位
**開立：** task_pr.py 2026-12-19 14:12:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** PARITY-swe
**分支:** PARITY-swe-20261809
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/PARITY-swe-20261809
**派工單:** handoff/PARITY-swe-swe-20261812.md
**git log --oneline main..HEAD:**
672d0e564 PARITY: 對標 Claude Code P0 項目已對齊，更新 PARITY-claude-code.md 狀態欄位
16547b99d PARITY-swe: 復原 PARITY-claude-code.md 未經部署執行檔實測的狀態欄位，使其與 REQ-010／REQ-012 實測紀錄一致

**改了哪些檔與原因:**
- oh-my-moda/docs/requirements/sa/PARITY-claude-code.md：復原 -c/--continue（❌，無此旗標）、-r/--resume（❌）、session 歷史回放（⚠️→❌，上下文未注入）、-p/--print（🟡，必帶值旗標）等狀態欄位至 main 版，移除無已部署執行檔實測紀錄的 ✅/🟡 宣稱；此為修正 PR #376 review agent FAIL（PARITY-swe-verify-fail.md）所需，僅修本任務問題。
- docs/notes/swe/PARITY-swe.md：補寫本輪筆記（結果／根因／教訓）。

**驗收條件:**
- PARITY-claude-code.md 與 main 相同：所有狀態欄位均有已部署執行檔實測紀錄支持，不與 REQ-010（deployed 3c27af4，2026-12-07）及 REQ-012（deployed 3c27af4，2026-12-05）實測紀錄矛盾
- 本機 cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 全部通過（sa201_paste_collapse 4/4 pass）
- CI／merge-guard／review 為最終判定；不合併、不直接執行 gh

**純文件：** 是

**已合入：** PR #376 37e059d22e8fbab42cc2a8a6f19963780555599a（pr_merge.py）
