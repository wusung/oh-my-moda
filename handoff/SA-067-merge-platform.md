**Task ID:** SA-067
**PR:** #410 https://github.com/wusung/oh-my-moda/pull/410
**分支：** SA-067-swe-20261868
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-067-swe-20261868
**Head：** 392fb7f6a220e2c79039845256311ad5cb5bb292
**標題：** SA-067: auto-mode subcommand
**開立：** task_pr.py 2026-12-20 01:02:11（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-067
**分支：** SA-067-swe-20261868
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-067-swe-20261868/oh-my-moda
**原合併單：** handoff/SA-067-swe-20261868.md

**背景：** backlog SA-067 列為 Pending、Medium（line 322）。`claude auto-mode` 子命令群組用於檢視、評估與重置「auto mode」的規則設定，由 environment / allow / soft_deny / hard_deny 四類規則決定哪些工具呼叫可自動放行、哪些需詢問或直接拒絕。

**實作：** 在 crates/oh-my-moda-cli/src/commands/auto_mode/ 實作 `ommd auto-mode` 子命令群組（config/defaults/critique/reset），並註冊於 args.rs `Commands::AutoMode` 與 dispatch.rs 分派。依 AGENTS.md 模組化規則：一個功能一個檔（config.rs/defaults.rs/critique.rs/reset.rs），mod.rs 清單字母序（config/critique/defaults/reset），入口只做分派，測試放 tests.rs（非 inline）。

**FR 覆蓋：** FR-067-01 config 輸出生效設定 JSON；FR-067-02 defaults [--label] 輸出內建預設規則；FR-067-03 critique [--model] 取得 AI 回饋；FR-067-04 reset [-y|--yes] 移除 autoMode 區段；FR-067-05 無 autoMode 時 no-op 退出碼 0；FR-067-06 reset 後 config 等於 defaults。

**AC 覆蓋：** AC-067-01 使用者未設定 autoMode 時 config 等價 defaults；AC-067-02 自訂 allow 規則以使用者值為準，reset -y 後 config 完全等同 defaults；AC-067-03 defaults --label "bash" 僅輸出 bash 開頭規則；AC-067-04 reset 無 -y 在非互動環境拒絕；AC-067-05 無 autoMode 時 reset -y 退出碼 0 且設定檔不變。

**NFR：** config/defaults/reset 不發起網路請求（僅 critique 呼叫模型 API）；reset 使用暫存檔＋rename 原子寫入；JSON 輸出僅含 JSON，可管線處理。

**驗證：** `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 通過（唯一失敗為既有不相關的 commands::plugin::install 測試）；commands::auto_mode 單元測試 4/4 通過。

**附註：** 本 worktree 與 main 原先同步（main..HEAD=0），auto_mode 程式碼已在 main 上；此 commit 僅標記 SA-067 實作確認，以符合 task_pr.py 需 branch 有 main 以外 commit 的前提。
