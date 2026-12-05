**Task ID:** INTEGRATE-a41b55d
**From:** lead（wD:pT） **To:** swe-1081（pane wD:pDJ）
**日期：** 2026-12-05
**依據：** /home/ubuntu/Workspace/oh-my-moda/handoff/INTEGRATE-fail-a41b55d.md（integrate.sh 自動產生；證據摘錄：`Auto-merging docs/changelog.md`／`CONFLICT (content): Merge conflict in docs/changelog.md`／`Auto-merging oh-my-moda/docs/requirements/backlog.md`／`CONFLICT (content): Merge conflict in oh-my-moda/docs/requirements/backlog.md`）
**Worktree:** `/home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-a41b55d-swe-1081`（分支 `INTEGRATE-a41b55d-swe-1081`，自 develop `a41b55d` 開）
**cwd：** `/home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-a41b55d-swe-1081/oh-my-moda`

## 背景
develop（a41b55d）要整合 main 時，在 `docs/changelog.md` 與 `oh-my-moda/docs/requirements/backlog.md` 兩個文件衝突，integrate.sh 中止（main 未變動）。你的任務：把 main 合入本分支並解掉這兩個文件衝突，讓 develop 之後可以 ff 過來。

## 步驟
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`；回覆開頭附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l AGENTS.md` 輸出。
2. `cd /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-a41b55d-swe-1081/oh-my-moda`，確認 `git log --oneline -1` 為 `a41b55d`、`git status` 乾淨。
3. `git merge main`（main = `/home/ubuntu/Workspace/oh-my-moda` 目前的 main，14286b5）。預期只有上述兩個檔衝突；**若出現其他衝突檔案，停手回報，不要自行解決**。
4. 解衝突原則（**保留雙方、不刪任何一側內容**）：
   - `docs/changelog.md`：保留兩邊的條目，依既有格式（最新在上）合併排序；不得刪除或改寫任何一則既有條目。
   - `oh-my-moda/docs/requirements/backlog.md`：main 側帶入 D-023 登錄列與 SA-198/SA-199 OQ 裁決註記；develop 側帶入 BATCH-20261205-2316 相關的 SA-184 狀態／報告註記。**兩邊都保留**：D-023 列、SA-198/199 註記、SA-184 批次狀態全部保留；同一列被兩邊各改時，以「最新事實」合併（例如 SA-184 以 develop 批次結果為準），並在合併單註明你每一處的取捨。不確定就停手回報，不要猜。
   - **不得**新增、刪除、改寫任何需求條目語意；不得動其他檔案。
5. `cargo check --workspace`（文件性質變更，仍須 exit 0）；貼最後 5 行真實輸出。
6. `git add docs/changelog.md oh-my-moda/docs/requirements/backlog.md`（**只加這兩個檔**，禁止 `git add -A`）；`git commit`（保留 merge 訊息，可附註解衝突解決方式）；訊息以 `INTEGRATE-a41b55d:` 開頭。
7. 寫合併單 `/home/ubuntu/Workspace/oh-my-moda/handoff/INTEGRATE-a41b55d-merge-platform.md`：Task ID、分支、worktree、`git log --oneline a41b55d..HEAD`（應為 merge commit）、`git diff a41b55d..HEAD --stat`、衝突解決逐檔說明（哪些段落取自 main、哪些取自 develop、理由）、`cargo check` 最後 5 行。寫完後 `herdr agent prompt wD:pT "INTEGRATE-a41b55d 合併單已交"`；失敗就算了，推進器會偵測檔案。

## 限制
- 只動上述兩個衝突檔；不改程式碼、不改 backlog 之外的需求檔、不動 .gitignore、不動任何其他文件。
- 不 push、不 fetch、不 merge 到 develop／main（合入 develop 由平台批次 ff 完成，之後推進器自動重跑 integrate）。
- 不跑 `cargo test`；hooks 被擋不要繞過，改在合併單註明。

## 驗收
- 合併 commit 存在且僅含上述兩檔變更；兩檔內容為雙方聯集，無遺失條目；`cargo check --workspace` exit 0；平台批次將依此把 develop ff 到本分支並重跑整合。
