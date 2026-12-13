**Task ID:** SA-172
**PR:** #108 https://github.com/wusung/oh-my-moda/pull/108
**分支：** SA-172-swe-20261302
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20261302
**Head：** 8a25af1b6ce0cf23e14ee9cbec43c20f354c618e
**標題：** SA-172: blockReads/blockWritesOutsideWorkingDirectories working-directory 圍欄（REQ-172）
**開立：** task_pr.py 2026-12-14 02:23:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-172
**分支:** SA-172-swe-20261302
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20261302
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-swe-20261302.md
**git log --oneline main..HEAD:**
8a25af1b SA-172: 實作 blockReads/blockWritesOutsideWorkingDirectories working-directory 圍欄（REQ-172）

**改了哪些檔與原因：**
- 新增 oh-my-moda/crates/oh-my-moda-config/src/block.rs：REQ-172 working-directory 圍欄核心（兩 block 鍵解析、working directories 判定、canonicalize fail-Closed 比對、拒絕訊息、settings 檔自我保護）。
- 新增 oh-my-moda/crates/oh-my-moda-config/src/block/tests.rs：該模組單元測試（元件邊界、讀/寫外部拒絕、允許規則不穿透、settings 檔寫保護、未設鍵零差異、canonicalize 失敗 fail-closed、memory 讀取納入 blockReads）。
- 修改 oh-my-moda/crates/oh-my-moda-config/src/lib.rs：註冊 pub mod block。
- 修改 oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs：在 permission_gate 插入 block_decision 判定（deny 同層、先於 allow/mode，bypassPermissions 不生效），線數與基準相同（net-zero，不超過 module_lint 上限）。

**驗收條件（REQ-172 AC-172-01～AC-172-14）：**
reads 基本拒絕＋訊息含鍵名；writes 基本＋bypass 不生效；any-true-wins；allow 規則不穿透；settings 檔寫保護（.claude/settings.json、~/.claude/settings.json、$OMD_SETTINGS_FILE）；repo additionalDirectories 不放行；symlink 外部拒絕；canonicalize 失敗 fail-closed；mock transport 零新增請求；未設鍵時行為零差異；拒絕訊息無憑證；managed fail-closed；元件邊界（/work/proj2 不屬於 /work/proj）。

本機不編譯（cargo 由 GitHub Actions 判定）；module_lint MODULE-LINT OK。
