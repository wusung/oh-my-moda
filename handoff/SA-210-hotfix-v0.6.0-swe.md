**Task ID:** SA-210-hotfix-v0.6.0
**PR:** #219 https://github.com/wusung/oh-my-moda/pull/219（已合入 main，commit 062ce2df）
**分支：** hotfix/v0.6.1（由 release.sh 從 v0.6.0 正式版 tag 重建）
**Worktree:** 由 release.sh / backport-register.sh 建立，路徑 `oh-my-moda-wt/hotfix-v0.6.1`
**Head：** v0.6.0 正式版 tag（cherry-pick PR #219 合併後）
**標題：** SA-210 Interactive layout hotfix v0.6.1
**開立：** 2026-12-17 協調員派發（SA-210 部署二進位 @ 78bf1e5c 互動模式模型呼叫迴路未產生助手回應，AC-207-02/05/06/11 失敗）

## Background
SA-210 互動佈局（REQ-207）已於 PR #219 合入 main（commit 062ce2df，interactive_loop 拆分輔助函式、提示符改回 `>`、固定底部區佈局），cargo check 與 cargo test 在 main 上通過。但部署二進位 ommd @ 78bf1e5c 建置自 release/v0.6.0 分支（v0.6.0 正式版），該分支為單檔 main.rs 架構（251 行，內嵌 `mod interactive;` 等），與 main 的模組化架構完全不同，不含 PR #219 修正。`--print` 非互動模式可正常回應（`1+1=?` → `2`），但互動模式下模型呼叫迴路未產生助手回應，AC-207-02/05/06/11 ❌，AC-207-01/04/09 ✅。根因非原始碼缺陷，是 v0.6.0 正式版未同步 main 的 PR #219。

依 release.md 第 115-120 節（Hotfix）：修正先已進 main（PR #219，✓），現在需從 v0.6.0 正式版 tag 重建 hotfix/v0.6.1，cherry-pick PR #219 合併，CI build＋test PASS 後部署到並行槽並打正式版 v0.6.1。

## Scope
- 在 hotfix/v0.6.1 worktree 中 cherry-pick PR #219（062ce2df）的互動佈局變更（interactive_loop 拆分、提示符、底部區等），僅做最小修正讓 v0.6.1 恢復互動模式助手回應。
- 不寫合併單、不合併 main（forward-merge 由 release.sh / lead 處理）。
- 確保 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 在 hotfix/v0.6.1 上通過。
- release.sh 部署到並行槽 `~/.local/state/oh-my-moda/lines/v0.6.0/bin/`，打正式版 v0.6.1。
- 以新部署的 ommd @ v0.6.1 重跑 SA-210 驗收（AC-207-01~15 皆須 PASS）。

## Assignee
rel-swe（出版線 swe 名額，由 rel-triage 派工）

## Artifact Location
主 tree：/home/ubuntu/Workspace/oh-my-moda（handoff/ 為敏感路徑，改交接單需經 PR；不直接 push main）
Worktree：oh-my-moda-wt/hotfix-v0.6.1（由 release.sh 建立，不自行 rm）

## Steps（依 skill reference/handoff.md §4.1 A.2：tool＋絕對路徑＋動作＋證據）
1. 確認 PM 已執行 `bash scripts/release-plan.sh --hotfix v0.6.0 SA-210`（計畫檔 `**Hotfix：**` 行加入 SA-210）。未執行則通知 rel-pm/PM。
2. 確認 release.sh 已建立 hotfix/v0.6.1 分支與 worktree oh-my-moda-wt/hotfix-v0.6.1（從 v0.6.0 正式版 tag 重建）。
3. 在 worktree 中 cherry-pick PR #219 合併 062ce2df（或等值：手動添加 interactive_loop 拆分、提示符改回 `>`、固定底部區變更），commit（訊息含 Task ID）。
4. Bash：cd 到 worktree 並 `cargo check --workspace --tests`，貼最後結果行；有失敗先修到通過。
5. Bash：`cargo test --workspace --no-fail-fast`，貼最後 test result 行；有失敗先修到通過；CI 仍為最終判定。
6. release.sh 推 hotfix/v0.6.1 到 GitHub 跑 CI（build＋test），CI PASS 後部署到並行槽並打正式版 v0.6.1。
7. 以部署後的 ommd @ v0.6.1 重跑 SA-210 驗收（docs/acceptance/SA-210.sh，AC-207-01~15 皆須 PASS），貼真實輸出。
8. 在 SA-210-merge-platform.md Reply 區寫回執行結果與部署版本號（交接單在主 tree /home/ubuntu/Workspace/oh-my-moda/handoff/，改交接單需經 PR，不直接 push main）。

## 範圍規則
只修本任務的問題（恢復互動模式助手回應到 v0.6.1）；不改 `.github/`、`scripts/`、`.claude/`；非新增檔單檔 ≤300 行（merge-guard 規則 4）；不合併 main（forward-merge 由 release.sh / lead 處理）；不移除 worktree（release.sh 管理）。

## Notes
不要載入任何技能（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；不 prompt 自己；所有指令用 Bash tool 實際執行並貼真實輸出；改 repo 內任何檔案用 Claude Code 的 Edit／Write 工具；release/* 分支 agent 不得直接寫入（git-guard），所有變更經 cherry-pick 而非直接編輯 release 分支。
