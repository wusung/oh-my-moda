**Task ID:** MAIN-CI-fail-e626d1d3cc1a
**PR:** #547 https://github.com/wusung/oh-my-moda/pull/547
**分支：** MAIN-CI-fail-e626d1d3cc1a-swe-20262093
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-e626d1d3cc1a-swe-20262093
**Head：** 4ee3cf468c6377273b64575ed91aee1731224106
**標題：** args.rs 拆成子模組，消除 CI lint 800 行違規
**開立：** task_pr.py 2026-12-21 05:25:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：MAIN-CI-fail-e626d1d3cc1a
分支：MAIN-CI-fail-e626d1d3cc1a-swe-20262093
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-e626d1d3cc1a-swe-20262093
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-e626d1d3cc1a-swe-20262093.md
驗收條件：module_lint 判定 OK（args.rs 降至 800 行以下，消除不在 module-baseline.json 內的新違規）；cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 通過（oh-my-moda-agent loop_/auth 與 cli auth_status/install 測試於 HEAD 即已失敗，與本改動無關，屬環境相關預先問題）。

git log --oneline main..HEAD：
4ee3cf468 MAIN-CI-fail-e626d1d3cc1a: args.rs 拆成子模組，解決 CI lint 單檔超過 800 行違規

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-cli/src/args.rs：將 SubagentCommands、PluginCommands、MarketplaceSubcommands、InstanceCommands 四大子命令列舉，與 parse_permission_*、validate_*、apply_* 等 CLI 解析／驗證函式，拆至 src/args/ 子模組；mod 宣告依字母序一行一筆註冊，pub(crate) use 重出口保持既有 crate::args 路徑相容；args.rs 由 802 行 > 800 上限降至 800 行以下，消除 CI lint 新違規。
- oh-my-moda/crates/oh-my-moda-cli/src/args/apply.rs、instance.rs、marketplace.rs、parse.rs、plugin.rs、subagent.rs、validate.rs：新增子模組，各自行數遠小於 800。
- docs/notes/swe/MAIN-CI-fail-e626d1d3cc1a.md：補 2026-12-21 swe-20262093 筆記（結果、根因、教訓）。

原因：main CI lint 因 crates/oh-my-moda-cli/src/args.rs 802 行 > FILE_MAX 800 失敗（VIOLATION file ...args.rs 802 > 800，MODULE-LINT FAIL 1），且 args.rs 未列入基準檔，revert SA-078 不會降低行數，故以模組化拆分修正；不改變 CLI 行為。

**已合入：** PR #547 357ee338fef5cd09e58c5d777bec3e218196a2f7（pr_merge.py）
