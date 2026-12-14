**Task ID:** SA-245
**PR:** #147 https://github.com/wusung/oh-my-moda/pull/147
**分支：** SA-245-swe-20261360
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-245-swe-20261360
**Head：** f8b2551bc778cf09f819a93bf5e1e2a5990b6fcc
**標題：** SA-245: 自動模型切換（REQ-245，保險絲標記為密碼分析，Fable 5.2→Fable 5.1、Opus 5.5→Opus 5）
**開立：** task_pr.py 2026-12-15 05:47:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-245
分支: SA-245-swe-20261360
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-245-swe-20261360
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-245-swe-20261360.md

git log --oneline main..HEAD:
f8b2551b SA-245: 自動模型切換（REQ-245，保險絲標記為密碼分析）

改了哪些檔與原因:
- crates/oh-my-moda-model/src/safeguard.rs（新）：保險絲/密碼分析標記偵測模組（is_safeguard_signal、alternative_model Fable 5.2→Fable 5.1、Opus 5.5→Opus 5、detect_switch、format_switch_notice）
- crates/oh-my-moda-model/src/safeguard/tests.rs（新）：偵測、對應表、日誌格式單元測試
- crates/oh-my-moda-model/src/lib.rs（改）：註冊 safeguard 模組並 export
- crates/oh-my-moda-agent/src/loop_.rs（改）：generate_with_fallback 僅 primary 候選在端點保險絲標記時以替代模型重試當次請求；下一輪恢復原始模型；無替代時回原錯誤，流程不中斷
- crates/oh-my-moda-agent/src/loop_/tests.rs（改）：MockOutcome 新增 HttpCryptanalysis 變體

驗收條件:
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：全綠（無失敗）
- module_lint：loop_.rs/loop_/tests.rs 已在 baseline 內且因新增 code 變大，未能 exit 0（CI 最終判定；需 lead 裁決 baseline）

不合併、不移除 worktree。
