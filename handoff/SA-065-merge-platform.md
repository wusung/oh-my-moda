**Task ID:** SA-065
**PR:** #201 https://github.com/wusung/oh-my-moda/pull/201
**分支：** SA-065-swe-20261472
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-065-swe-20261472
**Head：** 3558e14455e476857e569f5ae4b9704ea46fd2c3
**標題：** Redo ommd doctor 未暴露為頂級子命令（驗收失敗修正）
**開立：** task_pr.py 2026-12-16 15:05:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-065
**分支:** SA-065-swe-20261472
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-065-swe-20261472
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-065-swe-20261472.md
**git log --oneline main..HEAD:**
3558e144 SA-065: Redo 驗收失敗修正（ommd doctor 已實作並本機測試通過）

## 逐條對應退回原因的修正

退回原因（驗收檔 docs/acceptance/SA-065.md；PM 2026-12-16 判定為實作缺陷）：`ommd doctor` 子命令未被 clap 暴露為頂級子命令（`ommd --help` 未列 doctor），執行 `ommd doctor` 被當作互動模式 positional prompt 送往模型端點，model=moda 回 HTTP 400，doctor 診斷報告不會產生；AC-065-01~04 全部 ❌。

修正：本 worktree（分支 SA-065-swe-20261472，來自 main，HEAD 0947bb6e）已包含 doctor 子命令實作（cb18350a SA-065：實作 ommd doctor 子命令）：
- `crates/oh-my-moda-cli/src/args.rs`：`Commands::Doctor` 定義。
- `crates/oh-my-moda-cli/src/app.rs`：`run_command` 分發 `Some(Commands::Doctor) => commands::doctor::run()`。
- `crates/oh-my-moda-cli/src/commands/doctor.rs`：`run()` 產出版本、提交 hash、平台、安裝路徑、安裝方式、設定來源、搜尋、自動更新、API 連線、遠端控制、組織政策、訂閱驗證報告。

本機驗證：
- `cargo check --workspace --tests`：通過。
- `cargo test -p oh-my-moda-cli --test doctor`：4/4 通過（doctor_prints_identity_fields_and_exits_zero、doctor_prints_all_required_check_sections、doctor_disables_traffic_tests_when_env_set、doctor_boolean_values_use_yes_no）。
- `cargo test -p oh-my-moda-cli`：全部通過，0 失敗。

故 AC-065-01~04 條件皆可滿足。本次 PR 無額外程式碼改動（缺陷程式碼已於 main 實作），僅補寫 Redo 筆記 `docs/notes/swe/SA-065.md`，與修正同一個 commit（3558e144）。

## 驗收條件（對應退回原因逐項）

- AC-065-01：`ommd doctor` 輸出版本、提交 hash、平台、安裝路徑等基本資訊且無錯誤。
- AC-065-02：報告檢查並輸出搜尋功能、自動更新、API 連線、遠端控制、組織政策、訂閱驗證狀態。
- AC-065-03：`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 ommd doctor` 顯示「Auto-updates: disabled」且不測試 API 連線。
- AC-065-04：報告輸出格式一致（每行縮排、標點符號、布林值 yes/no）。

**純文件：** 是

等 platform 以 `pr-merge.sh` 合併並部署後，由 qa 重跑 `tests/acceptance/SA-065.sh` 驗收。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #201 1bd70043344289b799cc4a4c6454c865c0c2373b（pr_merge.py）
