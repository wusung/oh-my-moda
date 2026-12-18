**Task ID:** D-004
**PR:** #350 https://github.com/wusung/oh-my-moda/pull/350
**分支：** D-004-swe-20261764
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-004-swe-20261764
**Head：** 629c66510b26a2d07c5f1ec3e2203644487e5799
**標題：** 修正 instance list_instances pane_id 路徑並補 fake herdr 單元測試（D-004 Redo）
**開立：** task_pr.py 2026-12-19 02:26:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-004
分支: D-004-swe-20261764
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-004-swe-20261764
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-004-swe-20261764.md

git log --oneline main..HEAD:
629c66510 D-004: 修正 instance root_pane 路徑與 ETXTBSY 並行寫入競態

改了哪些檔與原因:
- crates/oh-my-moda-cli/src/instance.rs：list_instances() pane_id 路徑從頂層 pane.get("pane_id") 改為解析 .result.root_pane（Value::Array → root_pane 陣列；Value::Object → .result.panes 回退；_ → 空陣列）；start_instance swe 分支已正確使用 .result.root_pane.pane_id，維持不變；移除除錯 eprintln!。
- crates/oh-my-moda-cli/tests/instance.rs：以 fake herdr（PATH 注入、std::sync::Once 單次安裝避免 ETXTBSY）重寫為非 #[ignore] 單元測試，涵蓋 list/start/stop/logs/restart_instance 及無效 pane；start/stop/restart 無匹配 pane 時不呼叫 herdr。

驗收條件:
cargo check --workspace --tests 無錯誤、0 instance.rs 警告；cargo test --workspace --no-fail-fast 全 target ok、0 failure；tests/instance 9/9 ×5 穩定。已驗證。

**已合入：** PR #350 a570532a76e4df3872e1626a2ddfca739af6402b（pr_merge.py）

**已合入：** PR #350 a570532a76e4df3872e1626a2ddfca739af6402b（pr_merge.py）
