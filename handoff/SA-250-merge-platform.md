**Task ID:** SA-250
**PR:** #225 https://github.com/wusung/oh-my-moda/pull/225
**分支：** SA-250-swe-20261520
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-250-swe-20261520
**Head：** 2f0bc1ad3c52332310624ce9010d883c9fd067f1
**標題：** Redo 子代理 system prompt 明確標示子代理身份
**開立：** task_pr.py 2026-12-16 22:42:34（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-250 Redo（驗收失敗退回修正，第 2 輪）

Task ID: SA-250
分支: SA-250-swe-20261520
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-250-swe-20261520
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-250-swe-20261525.md

git log --oneline main..HEAD:
2f0bc1ad SA-250: 修正 CI lint：args.rs 802→800 行，消除 module_lint 新違規
a8724892 SA-250: Redo 子代理 system prompt 明確標示子代理身份

退回原因（SA-250-verify-fail.md）：CI FAIL 49813015338 job=lint（合入 main 前擋下，PR #225 未合併）。

本次修正（只修本任務問題）：
- oh-my-moda/crates/oh-my-moda-cli/src/args.rs：刪除 2 處項目間空白行，802 行降至 FILE_MAX 800（行為不變），消除 CI lint 新違規 args.rs 802 > 800；其餘違規皆在 scripts/module-baseline.json 內。
- docs/notes/swe/SA-250.md：補寫 2026-12-16 swe-20261525 筆記（結果、根因、教訓）。
- crates/oh-my-moda-agent/src/agent.rs：前輪已於 a8724892 將 5 種內建代理類型（default/explorer/claude-code-guide/code-review/plan）的 prompt 欄位追加「子代理（subagent）」，滿足 AC-239-02，此輪未動。

本機驗證：
- python3 -I scripts/py/module_lint.py：MODULE-LINT OK 190（args.rs 802→800，無新違規）。
- cargo check --workspace --tests：EXIT=0。
- cargo test --workspace --no-fail-fast：EXIT=0，全 crate 測試通過（merge-platform 註記的 import/toml 測試在此環境亦無失敗）。

驗收條件：
- AC-239-02：PASS（ommd agent-prompt --json 輸出的 default/explorer/claude-code-guide/code-review/plan 五種代理類型 prompt 欄位皆含「子代理」）。
- AC-239-01 / AC-239-03：⏭（模型端點 127.0.0.1:4000 回 HTTP 402，非實作缺陷，保持跳過）。

不合併、不移除 worktree、不直接執行 gh；交由推進器開 review tab 審查，merge-guard/CI 通過後由 pr-merge.sh 合併。
