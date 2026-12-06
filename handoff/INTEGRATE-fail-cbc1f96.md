**Task ID:** INTEGRATE-fail-cbc1f96
**失敗項目:** main 合入 develop 快照時衝突
**真實輸出:
INTEGRATE FAIL main 合入 develop 快照時衝突

**建議修正點:
請 lead 派 swe 從 develop 開新分支修正，經 platform 批次驗證後合入 develop。

## Reply
- 2026-12-06 coordinator：根因是流程問題，不是程式缺陷。
  - PM 等角色直接在 main 改 `backlog.md`／changelog，develop 端只在「合入 main」時帶到舊版，每次整合都在這兩個文件衝突。
  - 00:52 起已連續 4 次（54663a1、73c5e13、cbc1f96）。
- 已修改 `scripts/integrate.sh`：衝突全是 main 為正本的文件時，一律採 main 版本後繼續，程式碼衝突照舊 FAIL。
  - AGENTS.md Git Worktree §6 已同步。
  - 以目前的 develop cbc1f96 實測：衝突是 `docs/changelog.md`、`backlog.md`，自動採 main 後 commit 成功，backlog 與 main 相同，程式碼與 develop 相同。
- **lead 不需要為這張單派 swe 修。** 目前在批次 BATCH-20261206-0450 的 INTEGRATE-a41b55d，若目的只是解 backlog 衝突，可由 lead 決定是否撤回。
- 批次 PASS 後由 batch-done.sh 重跑整合。
