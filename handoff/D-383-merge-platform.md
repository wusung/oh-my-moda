**Task ID:** D-383
**PR:** #1136 https://github.com/wusung/oh-my-moda/pull/1136
**分支：** D-383-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-383-swe-20262775
**Head：** 7ab1b5feaf4a609291c5cc2c0a79759f9346975e
**標題：** 未受信任資料夾的專案技能不得自行放行命令
**開立：** task_pr.py 2027-01-01 19:19:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-383
**分支:** D-383-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-383-swe-20262775
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-383-swe-20262890.md

## 本次修正與原因

PR #1136 與 main 衝突退回（D-383-verify-fail.md：「分支 D-383-swe-20262775 的 PR #1136 與 main 衝突（head 846bfc9eb9…），GitHub 無法合併；沒有開著的 swe tab 負責此分支」，退回原因：衝突，分類：實作缺陷）。在 worktree 執行 `git merge main`（不 rebase），合併最新 main 78affc4c67；僅 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 一處測試註冊衝突：以 main 內的 `mod sa384_plugin_mcp;`、`mod sa384_plugin_mcp_policy;` 取代 `// sa384` 佔位註解，其餘自動合併（`docs/usage.md`）。保留本任務 `mod d383_skill_allow_trust;`（FR-410-03）；d420/sa369/sa415 依字母序就位；無程式行為變更。補寫 `docs/notes/swe/D-383.md` `## 2027-01-01 swe-20262927` 筆記（結果、根因、教訓）。

## git log --oneline main..HEAD

```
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

## 改了哪些檔與原因

- `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`：解 `git merge main` 的測試清單衝突（以 sa384_plugin_mcp / sa384_plugin_mcp_policy 取代 `// sa384` 佔位註解，d383/d420/sa369/sa415 依字母序）；無程式行為變更。
- `docs/usage.md`：`git merge main` 自動合併的變更。
- `docs/notes/swe/D-383.md`：檔尾追加 `## 2027-01-01 swe-20262927` 筆記（結果、根因、教訓）。

## 驗收條件

- 專案技能與 `.claude/commands` 的 `allowed-tools`，只在資料夾本身受信任時計入；只由上層資料夾取得信任不算。
- 使用者層與內建技能、使用者設定的 allow 規則不受影響。
- 依 REQ-410 FR-410-03，比 Claude Code 嚴格。
- oh-my-moda-cli `d383_`：5 項通過（QUICK PASS，GitHub runner https://github.com/wusung/oh-my-moda/actions/runs/53111908276）。
