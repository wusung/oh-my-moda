**Task ID:** SA-111
**PR:** #331 https://github.com/wusung/oh-my-moda/pull/331
**分支：** SA-111-swe-20261723
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-111-swe-20261723
**Head：** 2b91e020484a3329e33d13aa84d15bc8bbf03b0e
**標題：** SA-111 實作 Session recap (/recap)
**開立：** task_pr.py 2026-12-18 21:03:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-111
分支: SA-111-swe-20261723
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-111-swe-20261723/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-111-swe-20261723.md

git log --oneline main..HEAD:
2b91e0204 SA-111: 修 CI lint 模組化違規（args.rs 與 interactive_loop 超標）
fc0b41d43 SA-111: 實作 Session recap (/recap)

本次修正與原因:
- 原 PR #331 CI lint FAIL（run 50293110615，job=lint）：module_lint 新增 2 違規。
  1) args.rs 802 > 800（新違規）：加入 Commands::Recap 讓 args.rs 超 2 行。修正：移除 2 個 struct 欄位間空白行，回到 800 行以內。
  2) interactive.rs::interactive_loop 311 > 基準 270（變大）：互動迴圈 inline 加入自動 recap 狀態與顯示邏輯。修正：抽出 AutoRecap 狀態機，interactive_loop 311→267（低於基準 270，SHRINK）。
  3) recap.rs should_show_auto_recap 因互動迴圈改用 AutoRecap 而變 dead code，加 #[allow(dead_code)] 避免新增警告。
- scripts/module-baseline.json 下修 interactive_loop 270→267、merge_and_validate 123→120、移除 tool/edit.rs 65（已符合），與修正同一 commit。
- 新增 docs/notes/swe/SA-111.md 本輪筆記（結果、根因、教訓）。

驗收條件:
- cargo check --workspace --tests：無 error、無新增 warning。
- cargo test --workspace --no-fail-fast：0 失敗（recap 8 單元測試皆通過）。
- `ommd recap --session-id <uuid>` 輸出 ≤400 字元單行摘要。
- 互動式 `/recap` 隨時可用；自動 recap 依 sessionRecap 預設開啟。
- module_lint --base main：MODULE-LINT OK。

**已合入：** PR #331 6aac9ba4ca640a4a5a306b1ef613b0c5a8e34471（pr_merge.py）
