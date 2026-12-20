**Task ID:** 由推進器 prompt 指定（「請執行 本檔，Task ID: <ID>」）
**From:** coordinator（流程；使用者 2026-12-06 同意：無法判定的合併單由 lead 裁決，不由 coordinator 代做）
**To:** lead（wD:pT）
**Background:** 推進器判定合併單 `handoff/<ID>-merge-platform.md` 為 unknown：找不到任務 worktree，main 上也沒有該 ID 的程式碼 commit（2026-12-07 起 develop 退役，main 為主幹）。可能是過期單、分支命名不符、或只改文件的單。unknown 的單不會進批次，不處理就一直卡在 dashboard。
**Scope:** 只處理 prompt 指定的那一張；裁決是否作廢、是否刪分支屬 lead 技術決策（§4.3、Lead 4）。lead 不改程式碼。
**Acceptance Criteria:** 該合併單已移到 `handoff/archive/`（作廢），或已補正使推進器判為 pending／done（續做）；結果寫在本程序對應的 Reply 段。
**Steps:**
1. Bash：`sed -n 1,30p /home/ubuntu/Workspace/oh-my-moda/handoff/<ID>-merge-platform.md`，記下分支名與 worktree 欄。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda branch -a --list '*<分支或ID>*'; git -C /home/ubuntu/Workspace/oh-my-moda worktree list | rg '<ID>'; git -C /home/ubuntu/Workspace/oh-my-moda log --oneline main --grep '<ID>' | head -5`，再 `git -C /home/ubuntu/Workspace/oh-my-moda log --oneline main..<分支> --stat | head -30`（分支存在時），貼真實輸出。
3. Bash：`rg -n "^\| <ID> \|" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md | cut -c1-300`，確認 backlog 狀態。
4. 裁決（擇一，寫明理由）：
   - **作廢**（分支已合入 main、改動已過期、或只改文件）：Bash `mkdir -p /home/ubuntu/Workspace/oh-my-moda/handoff/archive && git -C /home/ubuntu/Workspace/oh-my-moda mv handoff/<ID>-merge-platform.md handoff/archive/`，再用 Bash heredoc 在 archive 檔末尾追加「## 封存（lead，<日期>）」與理由；分支不再需要時 `git -C /home/ubuntu/Workspace/oh-my-moda branch -D <分支>`（只限該任務分支，不得動 main／release／develop）。commit：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "<ID>: 封存過期合併單" -- handoff/<ID>-merge-platform.md handoff/archive/<ID>-merge-platform.md`。
   - **續做**（分支有尚未合入 main 的程式碼）：分支沒有 worktree → `git -C /home/ubuntu/Workspace/oh-my-moda worktree add /home/ubuntu/Workspace/oh-my-moda-wt/<分支> <分支>`；在合併單補一行 `**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/<分支>`（Read 後 Edit）。推進器下一輪會判為 pending 進批次。
5. Bash：`bash -c '. /home/ubuntu/Workspace/oh-my-moda/scripts/lib-roles.sh; merge_facts /home/ubuntu/Workspace/oh-my-moda/handoff/<ID>-merge-platform.md'`（作廢則檔案已不在，貼 `ls handoff/archive/<ID>-merge-platform.md`），貼真實輸出為證。
**Notes:** 不要載入任何 skill；不送 coordinator；本檔為常設程序，不需回覆 Received.
## Reply
**Decision:** 經事實核對，SA-258 的合併單：分支 SA-258-changelog-2.1.348 無本地 worktree、無本地分支（僅有 remotes/origin/SA-258-changelog-2.1.348，不操作遠端參照）；main 上有 SA-258 相關 commit（PR #189 merge commit 0273ed75、88489ded、478a6941），分支已合入 main；交接單自記「已合入：PR #189 0273ed75135d4b749fbc46cd4e757dd9cff7a548（pr_merge.py）」；標註「純文件：是」（docs/bootstrap/ommd-watch.md、handoff/PR-163-done-platform.md、oh-my-moda/docs/requirements/sa/README.md），無程式碼差異。backlog SA-258 仍為 Pending（SA 裝置管理登入），不因本合併單作廢而動。判定為作廢，移 handoff/archive/，未刪本地分支（不存在）。**派給誰:** 無（已作廢，無須派工）**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/archive/SA-258-merge-platform.md **預計驗證方式:**
- 確認 handoff/archive/SA-258-merge-platform.md 存在（已作廢，commit faa1e710）
- 確認 git log --oneline main --grep 'SA-258' 有輸出（0273ed75 / 88489ded / 478a6941）
- 確認 git worktree list 不含 SA-258-changelog-2.1.348
- 確認本地不存在分支 SA-258-changelog-2.1.348（僅 remote，未操作）

**Decision:** 經事實核對，REBRAND-oh-my-jet-1 的合併單：分支 REBRAND-oh-my-jet-1-swe-20261384 無本地 worktree、無本地分支（僅有 remotes/origin/REBRAND-oh-my-jet-1-swe-20261384，不操作遠端參照）；main 上有 REBRAND-oh-my-jet-1 相關 commit（PR #155 merge commit 9ed54c8d、4a58673d、e494c9ab、638871b7、cd861a4b、19f94deb、fdce6fcb），分支已合入 main；交接單自記「已合入：PR #155 9ed54c8da74f39793bd3881d757c5c1a023d8a13（pr_merge.py）」；標註「純文件：是」（商標重新命名第一批 oh my moda → oh my jet），無程式碼差異。backlog REBRAND-oh-my-jet-1 仍為 Pending（商標重新命名第一批，歸屬 v0.7.0），不因本合併單作廢而動。判定為作廢，移 handoff/archive/，未刪本地分支（不存在）。**派給誰:** 無（已作廢，無須派工）**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/archive/REBRAND-oh-my-jet-1-merge-platform.md **預計驗證方式:**
- 確認 handoff/archive/REBRAND-oh-my-jet-1-merge-platform.md 存在（已作廢，commit a07d0344）
- 確認 git log --oneline main --grep 'REBRAND-oh-my-jet-1' 有輸出（9ed54c8d / 4a58673d / e494c9ab / 638871b7 / cd861a4b / 19f94deb / fdce6fcb）
- 確認 git worktree list 不含 REBRAND-oh-my-jet-1-swe-20261384
- 確認本地不存在分支 REBRAND-oh-my-jet-1-swe-20261384（僅 remote，未操作）

**Decision:** 經事實核對，SA-085 的合併單：分支 SA-085-swe-20261499 無本地 worktree、無本地分支（僅有 remotes/origin/SA-085-swe-20261499，不操作遠端參照）；main 上有 SA-085 相關 commit（PR #212 merge commit 959583a3、933725c4、69cf05e2、881ce95c、17f72aaf），分支已合入 main；交接單自記「已合入：PR #212 959583a313cd6807a05c7a2f5076424db474b465（pr_merge.py）」；標註「純文件：是」（本分支相對 main 的 merge-base 後無新 crates/ 改動，net 貢獻僅為驗收筆記 docs/notes/swe/SA-085.md；REQ-065 doctor 程式碼 commit cb18350a/SA-065 已併入 main），無程式碼差異。backlog SA-085 仍為 Pending（Doctor command，Medium，lead flow line），不因本合併單作廢而動。判定為作廢，移 handoff/archive/，未刪本地分支（不存在）。**派給誰:** 無（已作廢，無須派工）**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/archive/SA-085-merge-platform.md **預計驗證方式:**
- 確認 handoff/archive/SA-085-merge-platform.md 存在（已作廢，commit fa33ffc3）
- 確認 git log --oneline main --grep 'SA-085' 有輸出（959583a3 / 933725c4 / 69cf05e2 / 881ce95c / 17f72aaf）
- 確認 git worktree list 不含 SA-085-swe-20261499
- 確認本地不存在分支 SA-085-swe-20261499（僅 remote，未操作）

**Decision:** 經事實核對，MAIN-CI-fail-41b923d90cb2 的合併單：無本地 worktree（`ls oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2*` 無結果），無本地分支（`git branch --list '*MAIN-CI-fail-41b923d90cb2*'` 無結果）。main 上已有 PR #226 合併 commit `06ff2273`、修正 commit `0ed4190f`（args.rs 拆分子模組修復 lint 800 行上限）、合入收尾報告 `bdbd5879`、缺陷登錄 `57da9287`，分支已合入 main；交接單自記「已合入：PR #226 06ff227338c4ceb45e8c8a66a49b6f97332e8d9c（pr_merge.py）」；標註「純搬移：是」（args.rs ForwardSubagentArgs、AgentPromptArgs 搬移至 commands/args/），無行為改動。backlog 中無 MAIN-CI-fail-41b923d90cb2 獨立入口（僅在 SA-088 行提及搶佔 swe-20261518 名額），不因本合併單作廢而動。判定為作廢，移 handoff/archive/，未刪本地分支（不存在）。**派給誰：** 無（已作廢，無須派工）**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/archive/MAIN-CI-fail-41b923d90cb2-merge-platform.md **預計驗證方式:**
- 確認 handoff/archive/MAIN-CI-fail-41b923d90cb2-merge-platform.md 存在（已作廢，commit b7db837d）
- 確認 git log --oneline main --grep 'MAIN-CI-fail-41b923d90cb2' 有輸出（06ff2273 / 0ed4190f / bdbd5879 / 57da9287）
- 確認 git worktree list 不含 MAIN-CI-fail-41b923d90cb2-swe-20261519
- 確認本地不存在分支 MAIN-CI-fail-41b923d90cb2-swe-20261519（僅 remote，未操作）

**Decision:** 經事實核對，MAIN-CI-fail-41b923d90cb2 的合併單（PR #236 版本）：無本地 worktree（`ls oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2*` 無結果），無本地分支（`git branch --list '*MAIN-CI-fail-41b923d90cb2*'` 無結果，僅 remotes/origin/ 三個分支，不操作遠端參照）。main 上已有 PR #232 合併 commit `c3ee2bda`、修正 commit `3ede35f8`（args.rs lint 缺陷已修正為 771 行 ≤ 800，module_lint MODULE-LINT OK）、PR #236 合併 commit `5bd236fb`、修正 commit `ca8e8f5a`（僅補寫 swe-20261538 筆記，無 crates/ 程式碼異動）、合入收尾報告 `4fbdeeac`，分支已合入 main；交接單自記「已合入：PR #236 5bd236fb9875744d6ace07c9b3798cdf6c8dff90（pr_merge.py）」；標註「純文件：是」（僅補寫 swe 筆記，無程式碼異動）。backlog 中無 MAIN-CI-fail-41b923d90cb2 獨立入口，不因本合併單作廢而動。判定為作廢，移 handoff/archive/，未刪本地分支（不存在）。**派給誰：** 無（已作廢，無須派工）**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/archive/MAIN-CI-fail-41b923d90cb2-merge-platform.md **預計驗證方式:**
- 確認 handoff/archive/MAIN-CI-fail-41b923d90cb2-merge-platform.md 存在（已作廢，含 PR #226 與 PR #236 兩段封存，commit 698f538a）
- 確認 git log --oneline main --grep 'MAIN-CI-fail-41b923d90cb2' 有輸出（3ede35f8 / 5ec8268e / ca8e8f5a / 5bd236fb / 4fbdeeac）
- 確認 git worktree list 不含 MAIN-CI-fail-41b923d90cb2-swe-20261538
- 確認本地不存在分支 MAIN-CI-fail-41b923d90cb2-swe-20261538（僅 remote，未操作）

**Decision:** 經事實核對，MAIN-CI-fail-41b923d90cb2 的合併單（PR #242 版本）：無本地 worktree（`ls oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2*` 無結果），無本地分支（`git branch --list '*MAIN-CI-fail-41b923d90cb2*'` 無結果，僅 remotes/origin/ 四個分支，不操作遠端參照）。main 上已有 PR #242 合併 commit `305bb0d6`、修正 commit `2a8e8691`（args.rs 超標缺陷已於 main 修正為 771 行 ≤ 800，本輪無程式碼異動，僅補寫 swe 筆記）、合入收尾報告 `895acfd8`，分支已合入 main；交接單自記「已合入：PR #242 305bb0d65b5363da2c6a6e1a196c72011b216755（pr_merge.py）」；標註「純文件：是」（僅補寫 swe 筆記，無程式碼異動）。backlog 中無 MAIN-CI-fail-41b923d90cb2 獨立入口，不因本合併單作廢而動。判定為作廢，移 handoff/archive/，未刪本地分支（不存在）。**派給誰：** 無（已作廢，無須派工）**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/archive/MAIN-CI-fail-41b923d90cb2-merge-platform.md **預計驗證方式:**
- 確認 handoff/archive/MAIN-CI-fail-41b923d90cb2-merge-platform.md 存在（已作廢，含 PR #226、PR #236 與 PR #242 三段封存，commit 0f8f600f）
- 確認 git log --oneline main --grep 'MAIN-CI-fail-41b923d90cb2' 有輸出（2a8e8691 / 305bb0d6 / 895acfd8）
- 確認 git worktree list 不含 MAIN-CI-fail-41b923d90cb2-swe-20261548
- 確認本地不存在分支 MAIN-CI-fail-41b923d90cb2-swe-20261548（僅 remote，未操作）

**Decision:** 經事實核對（triage 代 lead，2026-12-20），D-031 的合併單：無 D-031 worktree（`git worktree list | rg D-031` 無輸出），無本地分支（只剩 remotes/origin/D-031-swe-20261883，不操作遠端參照）；PR #420 已 MERGED（merge commit 68fb1b261），swe commit d1862ab7c 為 main 祖先；改動只在 scripts/（swe-ommd-start/reload/ensure.sh 偵測 `--task`），PR 說明標「純文件：是」，main 上沒有 crates 程式碼 commit，所以推進器判為 unknown。backlog D-031 為 Deployed，qa 驗收 PASS（52c8d53de）。判定作廢，移到 handoff/archive/（commit 9d28b0e7a），沒有本地分支可刪。**派給誰：** 無（已作廢，無須派工）**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/archive/D-031-merge-platform.md **預計驗證方式:**
- 確認 handoff/archive/D-031-merge-platform.md 存在、handoff/D-031-merge-platform.md 不存在
- 確認 git log --oneline main --grep 'D-031' 有輸出（68fb1b261 / 6ed5dfa04 / 52c8d53de）

**Decision:** 經事實核對，MAIN-CI-fail-904d240601a1 的合併單：本地分支 `MAIN-CI-fail-904d240601a1-sa043-sa074` 存在（亦有 remotes/origin/ 對應），無本地 worktree（原 merge-platform 記錄的 `/home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-904d240601a1-swe-20261220` 已不存在）。fix commit `09b458dca`（修 sa043/sa074_run_loop，D-060 GET /v1_models 衝突）不在 main 上（`merge-base --is-ancestor 09b458dca main` 為否）。backlog 列為 defect，PR #534 已開立。判定為**續做**：補建 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-904d240601a1-sa043-sa074`，並將合併單 Worktree 欄更正為該路徑。推進器下一輪 `merge_facts` 會判為 pending 進批次。**派給誰：** 無（已補正 Worktree，等推進器 batch 進入 review 佇列；pr-merge.sh 以 gh pr merge 合併 PR #534）**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-904d240601a1-merge-platform.md **預計驗證方式:**
- 確認 git worktree list 含 `/home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-904d240601a1-sa043-sa074`
- 確認 merge_facts 回傳 pending（已回傳：pending MAIN-CI-fail-904d240601a1 待批次驗證）
- 確認 git log --oneline main --grep 'MAIN-CI-fail-904d240601a1' 後續會出現 09b458dca（PR #534 合入 main 後）
- 確認 main CI sa043/sa074_run_loop 測試回綠