**Task ID:** SA-091-hotfix-v0.6.0
**PR:** #227 https://github.com/wusung/oh-my-moda/pull/227（已合入 main，commit 41fb014c）
**分支：** hotfix/v0.6.1（由 release.sh 從 v0.6.0 正式版 tag 重建）
**Worktree:** 由 release.sh / backport-register.sh 建立，路徑 `oh-my-moda-wt/hotfix-v0.6.1`
**Head：** v0.6.0 正式版 tag（cherry-pick PR #227 合併後）
**標題：** SA-091 Forward subagent text hotfix v0.6.1
**開立：** 2026-12-17 協調員派發（SA-091 部署二進位 @ 78bf1e5c 缺 --forward-subagent-text 旗標，4 條 AC-071 失敗）

## Background
SA-091 `--forward-subagent-text` 旗標已於 PR #227 合入 main（commit 41fb014c，args.rs 與 agent/loop_ 相關檔案變更），cargo check 與 cargo test 在 main 上通過。但部署二進位 ommd @ 78bf1e5c 建置自 release/v0.6.0 分支（v0.6.0 正式版），該分支不含 PR #227，導致 `ommd --forward-subagent-text` 回 `unexpected argument`（exit 2），4 條 AC-071 (01/03/04/05) ❌，AC-071-02 ✅。根因非原始碼缺陷，是 v0.6.0 正式版未同步 main 的 PR #227。

依 release.md 第 115-120 節（Hotfix）：修正先已進 main（PR #227，✓），現在需從 v0.6.0 正式版 tag 重建 hotfix/v0.6.1，cherry-pick PR #227 合併，CI build＋test PASS 後部署到並行槽並打正式版 v0.6.1。

## Scope
- 在 hotfix/v0.6.1 worktree 中 cherry-pick PR #227（41fb014c）的 forward-subagent-text 變更（args.rs、agent.rs、loop_.rs、loop_forward.rs、loop_helpers.rs、tool/agent.rs、tool/mod.rs、測試檔等），僅做最小修正讓 v0.6.1 恢復 --forward-subagent-text 旗標。
- 不寫合併單、不合併 main（forward-merge 由 release.sh / lead 處理）。
- 確保 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 在 hotfix/v0.6.1 上通過。
- release.sh 部署到並行槽 `~/.local/state/oh-my-moda/lines/v0.6.0/bin/`，打正式版 v0.6.1。
- 以新部署的 ommd @ v0.6.1 重跑 SA-091 驗收（5 條 AC-071 皆須 PASS）。

## Assignee
rel-swe（出版線 swe 名額，由 rel-triage 派工）

## Artifact Location
主 tree：/home/ubuntu/Workspace/oh-my-moda（handoff/ 為敏感路徑，改交接單需經 PR；不直接 push main）
Worktree：oh-my-moda-wt/hotfix-v0.6.1（由 release.sh 建立，不自行 rm）

## Steps（依 skill reference/handoff.md §4.1 A.2：tool＋絕對路徑＋動作＋證據）
1. 確認 PM 已執行 `bash scripts/release-plan.sh --hotfix v0.6.0 SA-091`（計畫檔 `**Hotfix：**` 行加入 SA-091）。未執行則通知 rel-pm/PM。
2. 確認 release.sh 已建立 hotfix/v0.6.1 分支與 worktree oh-my-moda-wt/hotfix-v0.6.1（從 v0.6.0 正式版 tag 重建）。
3. 在 worktree 中 cherry-pick PR #227 合併 41fb014c（或等価：手動添加 args.rs forward_subagent_text 旗標與相關 agent/loop_ 變更），commit（訊息含 Task ID）。
4. Bash：cd 到 worktree 並 `cargo check --workspace --tests`，貼最後結果行；有失敗先修到通過。
5. Bash：`cargo test --workspace --no-fail-fast`，貼最後 test result 行；有失敗先修到通過；CI 仍為最終判定。
6. release.sh 推 hotfix/v0.6.1 到 GitHub 跑 CI（build＋test），CI PASS 後部署到並行槽並打正式版 v0.6.1。
7. 以部署後的 ommd @ v0.6.1 重跑 SA-091 驗收（docs/acceptance/SA-091.sh，5 條 AC-071 皆須 PASS），貼真實輸出。
8. 在 SA-091-merge-platform.md Reply 區寫回執行結果與部署版本號（交接單在主 tree /home/ubuntu/Workspace/oh-my-moda/handoff/，改交接單需經 PR，不直接 push main）。

## 範圍規則
只修本任務的問題（恢復 --forward-subagent-text 旗標到 v0.6.1）；不改 `.github/`、`scripts/`、`.claude/`；非新增檔單檔 ≤300 行（merge-guard 規則 4）；不合併 main（forward-merge 由 release.sh / lead 處理）；不移除 worktree（release.sh 管理）。

## Notes
不要載入任何技能（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；不 prompt 自己；所有指令用 Bash tool 實際執行並貼真實輸出；改 repo 內任何檔案用 Claude Code 的 Edit／Write 工具；release/* 分支 agent 不得直接寫入（git-guard），所有變更經 cherry-pick 而非直接編輯 release 分支。
