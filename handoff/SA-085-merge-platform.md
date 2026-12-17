**Task ID:** SA-085
**PR:** #258 https://github.com/wusung/oh-my-moda/pull/258
**分支：** SA-085-swe-2026160
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-085-swe-2026160
**Head：** 5d68dca96879ea8f7b187054e35d5012f81ce7cb
**標題：** SA-085: 實作 doctor 子命令
**開立：** task_pr.py 2026-12-17 09:07:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-085
**分支:** SA-085-swe-2026160
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-085-swe-2026160/oh-my-moda
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-085-swe-20261570.md
**Commit:** git log --oneline main..HEAD
bba745ad Merge branch 'main' into SA-085-swe-2026160
a63f477b SA-085: 修正 doctor 整合測試 Auto-updates 斷言須先設 CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1
30aecce4 SA-085: 實作 doctor 子命令（獨立函式，避免擴大既有函式）
**改動檔與原因:** oh-my-moda/crates/oh-my-moda-cli/tests/doctor.rs（doctor_prints_all_required_check_sections 自行設定 CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1，使 AC-065-03「Auto-updates: disabled」斷言不依賴 CI shell 環境；修正 CI NEWFAIL doctor::doctor_prints_all_required_check_sections run=49943342132，CI 未設該變數會輸出 Auto-updates: enabled 導致斷言失敗）；docs/notes/swe/SA-085.md（補 2026-12-17 swe-20261570 筆記：結果、根因、教訓）。
**驗收條件:** AC-065-01 版本/提交 hash/平台/安裝路徑、無錯誤；AC-065-02 搜尋/自動更新/API 連線/遠端控制/組織政策/訂閱驗證；AC-065-03 CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 顯示 Auto-updates: disabled 且不測試 API 連線；AC-065-04 輸出格式一致（縮排、標點、布林 yes/no）。
**驗證:** cargo check --workspace --tests EXIT=0；cargo test --workspace --no-fail-fast doctor 4/4 通過；workspace 餘綠（commands::import::tests::build_plan_codex_extracts_model_from_toml 為既存 flaky 與本任務無關，單獨執行通過，未動）；ommd doctor 實執行 AC-065-01～04（標題、分隔線、Search/Auto-updates/API connectivity/Remote control/Organization policy/Subscription verification 全列出；env=1 顯示 Auto-updates: disabled 且 API connectivity 為 skipped）。

**已合入：** PR #258 c4dfc2907f2666b9d9762cf63066649358c920c5（pr_merge.py）
