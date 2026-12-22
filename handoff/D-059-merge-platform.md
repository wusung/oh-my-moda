**Task ID:** D-059
**PR:** #478 https://github.com/wusung/oh-my-moda/pull/478
**分支：** D-059-swe-20261941
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-059-swe-20261941
**Head：** bdc25ad7f970cab76f45ed0103cd62abdb90a3ca
**標題：** D-059: 預設 plans 目錄展開 ~ 並與清理共用解析
**開立：** task_pr.py 2026-12-20 10:27:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
`ExitPlanMode` 在 `plansDirectory` 未設定時直接用字串 `"~/.moda/plans"`，沒有展開 `~`，計畫檔寫到 `<cwd>/~/.moda/plans/`（qa rc.7 實測，RC7-accept-qa.md D-040 疑點 2）。清理端 `session/retention.rs` 會展開 `~`，兩邊路徑不一致，舊計畫檔也清不到。

## 修法
- 新增 `crates/oh-my-moda-config/src/plans_dir.rs`：`resolve_plans_dir(setting) -> anyhow::Result<PathBuf>`
  - 空值＝`<HOME>/.moda/plans`；`~`、`~/…` 展開成 HOME
  - HOME 取不到時回錯，不退回 cwd 相對路徑
  - 其他路徑（含相對路徑）原樣回傳，維持既有語意
- `exit_plan_mode.rs`：刪掉 `expand_plans_dir` 與寫死的預設字串，改呼叫 `resolve_plans_dir`（`?` 傳出錯誤）
- `session/retention.rs::plans_dir`：改成 `resolve_plans_dir(setting).ok()`（HOME 取不到就不清理 plans）
- config crate 已被 agent 與 cli 相依，放在這裡不會造成循環相依

## 測試
`crates/oh-my-moda-cli/tests/d059_plans_dir_default.rs`（HOME 與 cwd 都用 tempdir，不碰真實 HOME）：
- (a) 未設定 plansDirectory → 檔案寫到 `<HOME>/.moda/plans/`，cwd 底下沒有 `~` 目錄
- (b) `~/x` → `<HOME>/x`；單獨 `~` → HOME
- (c) `retention::plans_dir` 與寫入用的 `resolve_plans_dir` 解析成同一目錄
- 相對路徑維持原樣；HOME 取不到時回錯（`dirs` 有 getpwuid fallback 時這條會跳過）

本機結果：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` exit=0（105 個 test target 全部 ok）；`module_lint.py` MODULE-LINT OK。

## 舊碼 FAIL 證據
只把 `exit_plan_mode.rs` 換回 HEAD 版本再跑新測試，結果 FAILED：
`canonicalize /tmp/.tmp2Bk8gA/.moda/plans: No such file or directory`（計畫檔沒有寫進 HOME，寫到 cwd 底下）。

## 殘留說明
這個 PR 不搬遷也不刪除使用者已經誤寫在 `<cwd>/~/.moda/plans/` 的舊計畫檔（不刪使用者資料）。這些檔案會留在原專案目錄，retention 也不會清理，需要時由使用者自行移除。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #478 cd3a3142b3e68c260336720e9efc571de28e63ee（pr_merge.py）
