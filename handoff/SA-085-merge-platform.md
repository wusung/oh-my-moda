**Task ID:** SA-085
**PR:** #258 https://github.com/wusung/oh-my-moda/pull/258
**分支：** SA-085-swe-2026160
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-085-swe-2026160
**Head：** 30aecce470d22c39a5ebfc5372193e354140e2bb
**標題：** SA-085: 實作 doctor 子命令
**開立：** task_pr.py 2026-12-17 08:40:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-085
**分支:** SA-085-swe-2026160
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-085-swe-2026160/oh-my-moda
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-085-swe-20261558.md
**Commit:** git log --oneline main..HEAD
30aecce4 SA-085: 實作 doctor 子命令（獨立函式，避免擴大既有函式）
**改動檔與原因:** oh-my-moda/crates/oh-my-moda-cli/src/commands/doctor.rs（doctor 子命令：版本、提交 hash、平台、安裝路徑、設定來源、搜尋、自動更新、API 連線、遠端控制、組織政策、訂閱驗證；CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC 尊重；邏輯抽獨立函式，未擴大 default.rs::run）
**驗收條件:** AC-065-01 版本/提交 hash/平台/安裝路徑、無錯誤；AC-065-02 搜尋/自動更新/API 連線/遠端控制/組織政策/訂閱驗證；AC-065-03 CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 顯示 Auto-updates: disabled 且不測試 API 連線；AC-065-04 輸出格式一致（縮排、標點、布林 yes/no）。
**驗證:** cargo check --workspace --tests EXIT=0；cargo test --workspace --no-fail-fast 僅 pre-existing flaky tests/agent_prompt.rs（單獨執行全過）；module_lint MODULE-LINT OK 204；ommd doctor 實執行 AC-065-01～04 全 PASS。
