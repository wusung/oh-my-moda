**Task ID:** D-383
**PR:** #1136 https://github.com/wusung/oh-my-moda/pull/1136
**分支：** D-383-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-383-swe-20262775
**Head：** eb0cabbe354ca5a81ea137f2699a741d85d43262
**標題：** 未受信任資料夾的專案技能不得自行放行命令
**開立：** task_pr.py 2027-01-01 19:29:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-383
**分支:** D-383-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-383-swe-20262775
**派工單:** /home/ubuntu/Workspace/oh-my-moda-wt/D-383-swe-20262775/handoff/D-383-swe-20262966.md

## 本次修正與原因

D-383 task PR #1136 與 main 衝突退回（退回原因：衝突，分類：實作缺陷），見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-383-verify-fil.md。在 worktree 執行 `git merge main`（不 rebase／force），將最新 main 併入任務分支；僅 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 一處測試註冊衝突：保留 main 既有程式碼 `// sa369` 佔位註解，去掉衝突標記，保留本任務 `mod d383_skill_allow_trust;`（FR-410-03）；無程式行為變更。補寫 `docs/notes/swe/D-383.md` `## 2027-01-01 swe-20262966` 筆記（結果、根因、教訓）。隨後於 GitHub 跑 `oh-my-moda-cli d383_`：5 項 QUICK PASS（runner https://github.com/wusung/oh-my-moda/actions/runs/53131317720）。重推同一張 PR #1136 更新遠端 head，重新 review。

## git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-383-swe-20262775 log --oneline main..HEAD

```
cde84bc5ce D-383: task PR 檢查未過（與 main 衝突），補寫 2027-01-01 swe-20262966 筆記（結果、根因、教訓）
83345aa335 Merge branch 'main' into D-383-swe-20262775
7ab1b5feaf D-383: 合併 main 並解 PR #1136 與 main 的測試清單衝突，解決 tests/it/main.rs 衝突（保留 main sa369 佔位註解），任務分支已與最新 main 對齊，重推 task PR 待執行
fbe9486541 D-383: 合併 main 並解 PR #1136 與 main 的測試清單衝突，補寫 2027-01-01 swe-20262927 筆記
7bfe238e01 Merge branch 'main' into D-383-swe-20262775
846bfc9eb9 D-383: 合併最新 main 並解測試清單衝突，重推 PR #1136
0528b8d2e9 D-383: worktree HEAD 已含最新 main，僅重推 PR #1136 更新遠端 head（補 2027-01-01 swe-20262875 筆記）
f3499d7220 D-383: 補寫 2027-01-01 swe-20262846 筆記（merge main 已完成於 HEAD，重推 PR #1136 待執行）
9d6623bc8e D-383: 合併 main 解決 PR #1136 與 main 衝突，補寫 2027-01-01 swe-20262807 筆記
6458f4a2a0 Merge branch 'main' into D-383-swe-20262775
5759148d46 Merge branch 'TESTLIST-anchors' into D-383-swe-20262775
086d5f823c Merge branch 'main' into D-383-swe-20262775
baf753e710 Merge branch 'main' into D-383-swe-20262775
1ce362730b Merge branch 'main' into D-383-swe-20262775
1d08d5bc22 D-383: 測試只計模型請求，不含啟動時的 GET
0bb435dab0 D-383: 專案技能的 allowed-tools 需要資料夾本身受信任才放行內嵌命令
```

## 驗收條件

- 專案技能與 `.claude/commands` 的 `allowed-tools`，只在資料夾本身受信任時計入；只由上層資料夾取得信任不算。
- 使用者層與內建技能、使用者設定的 allow 規則不受影響。
- 依 REQ-410 FR-410-03，比 Claude Code 嚴格。
- oh-my-moda-cli `d383_`：5 項通過（QUICK PASS，GitHub runner https://github.com/wusung/oh-my-moda/actions/runs/53131317720）。

**已合入：** PR #1136 0f58c85dbc504726f9e01ec65f15efcea2f22eaa（pr_merge.py）
