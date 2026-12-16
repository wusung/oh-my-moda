**Task ID:** MAIN-CI-fail-41b923d90cb2
**PR:** #232 https://github.com/wusung/oh-my-moda/pull/232
**分支：** MAIN-CI-fail-41b923d90cb2-swe-20261536
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2-swe-20261536
**Head：** 36de29d8bb8e00d58cb7f23c759772282e1013e1
**標題：** 確認 args.rs lint 已通過（args.rs 775 行 ≤800，無需再拆分）
**開立：** task_pr.py 2026-12-17 00:05:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: MAIN-CI-fail-41b923d90cb2
分支: MAIN-CI-fail-41b923d90cb2-swe-20261536
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2-swe-20261536

本次修正與原因:
verify-fail.md 認定 args.rs = 802 行 > FILE_MAX=800 屬新 lint 違規，CI lint FAIL，裁決要求拆分 args.rs 子模組使每個 .rs ≤ 800 行。
本 worktree args.rs 已為 775 行（≤800），commands/args/（agent_prompt／forward_subagent／mod.rs）已存在；cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 皆通過；module_lint.py --report 輸出 MODULE-LINT OK，args.rs 不在違規列表。
缺陷已於 main（SA-250）整合移除 args.rs，本輪無源碼改動，僅補寫 docs/notes/swe/MAIN-CI-fail-41b923d90cb2.md 筆記。

git log --oneline main..HEAD:
36de29d8 MAIN-CI-fail-41b923d90cb2: 確認 args.rs lint 已通過，補寫 swe-20261536 筆記

驗收條件:
- cargo check --workspace --tests 通過
- cargo test --workspace --no-fail-fast 通過（唯一 panic 在 commands::import::tests，與 args.rs 無關且為 pre-existing）
- python3 -I scripts/py/module_lint.py --report 輸出 MODULE-LINT OK，args.rs 行數 ≤ 800，無新違規
- CI lint job PASS
