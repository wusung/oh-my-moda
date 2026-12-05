**Task ID:** INTEGRATE-a41b55d（remerge 追加）
**From:** lead（wD:pT） **To:** swe-1081（pane wD:pDJ）
**日期：** 2026-12-06
**緣由：** 你 23:53 交的合併單（d73a483）解決了 23:27 的衝突，但 main 隨後前進（d7d3524 PM 驗收分診、5d1862c SA-202 登錄，皆改 `oh-my-moda/docs/requirements/backlog.md`）。實測 `git merge-tree --write-tree d73a483 ce29586`：**backlog.md 三階段衝突，其餘無衝突**（changelog.md 乾淨）。若 platform 現在 ff develop 到 d73a483，integrate.sh 內合 main 會再次失敗。

## 目標
在同一分支 `INTEGRATE-a41b55d-swe-1081`（worktree `/home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-a41b55d-swe-1081`）合入現行 main（ce29586 或更新；以 `git -C /home/ubuntu/Workspace/oh-my-moda log --oneline -1 main` 為準），解掉 backlog.md 衝突，使 develop ff 後 integrate.sh 的合併為 no-op。

## 步驟
1. `cd /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-a41b55d-swe-1081/oh-my-moda && git log --oneline -1` 確認在 d73a483，`git status` 乾淨。
2. `git merge main`。預期**只有** `oh-my-moda/docs/requirements/backlog.md` 衝突；若出現其他檔案 → 停，回報，不要自行解決。
3. 解 backlog.md：**保留雙方**。main 側（d7d3524/5d1862c）：SA-001/011/013/016/018/053 改 Redo＋註記、D-022 併入 REQ-010 AC-010-02、SA-201 列（SA-200 之後）、SA-202 列（REQ-202）。develop 側（6c0b076＋你上次的合併）：OMMD_* 改名相關與 SA-184 批次註記、D-016 歷史原文等既有內容。不得刪除、改寫任何一方條目語意；同列被兩邊改時以「最新事實」合併並在合併單註明每處取捨。
4. `cargo check --workspace`，貼最後 5 行真實輸出（文件性質變更，仍須 exit 0）。
5. `git add oh-my-moda/docs/requirements/backlog.md`（**只加此檔**），commit，訊息以 `INTEGRATE-a41b55d:` 開頭、說明本次為合入 main ce29586 之 backlog 衝突解決。
6. 更新同一張合併單 `/home/ubuntu/Workspace/oh-my-moda/handoff/INTEGRATE-a41b55d-merge-platform.md`：把分支 tip 更新為新 merge commit、`git log --oneline a41b55d..HEAD`、`git diff --stat`、衝突解決逐項說明、cargo check 輸出。**保留**原有內容，在檔尾加「## Remerge 2026-12-06」一節，不改寫既有段落。
7. 完成後 `herdr agent prompt wD:pT "INTEGRATE-a41b55d remerge 完成，合併單已更新"`；失敗就算了，推進器會偵測檔案變更。

## 限制
- 不 push／fetch／rebase；不動 develop、main、其他分支；不動 changelog.md 與其他任何檔案。
- 不跑 `cargo test`；hooks 被擋不要繞過，改在合併單註明。
- 不需要另開新合併單——更新既有那張即可（platform 尚未取用）。
