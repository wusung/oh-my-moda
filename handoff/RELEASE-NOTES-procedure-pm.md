**Task ID:** RELEASE-NOTES（常設程序）
**From:** coordinator
**To:** pm（2026-12-10 起由出版專用臨時 tab rel-pm 執行：推進器規則 14 與 release.sh 正式版通知以 scripts/py/rel_start.py 開 rel-pm）
**Background:** 使用者 2026-12-06：「changelog 統一只能讓 pm 改，在 main 裡面改完 commit。開 WT 改完直接 merge. 不跑其他流程」（同日稍早「不開 WT 發」已由此取代）。

自 2026-12-06 起：
- changelog 只由 PM 撰寫。
  - 正本：main 的 `docs/changelog.md`。
  - PM 從 main 開 `changelog-<部署hash>` worktree 修改，commit 後直接 `--ff-only` 合入 main，不走批次／整合等其他流程。
  - 其他角色改 changelog 會被 edit-guard 擋下；主 tree 的 merge 只放行 PM 的 changelog-* 分支（git-guard）。
- platform 不再寫 changelog，也不再送【版本更新】。
- 每次部署 PASS 後，推進器（規則 14）偵測到 changelog 還沒有該部署 hash 的段落，就推 PM 執行本程序。

**Steps:**（推進器訊息會附「部署 <hash>」）
1. 取得部署資訊：
   - Bash：`jq -c . ~/.local/state/oh-my-moda/deployed.json`，取 hash、tasks、semver（版號，如 0.2.0；2026-12-06 起由 deploy-ommd.sh 依 semver 計算並打 `v<semver>` tag）。
   - Bash：`git -C /home/ubuntu/Workspace/oh-my-moda tag --points-at <hash> | grep ^deploy-`，取實際 tag 名稱。
2. Read 最新的批次報告：`ls -t /home/ubuntu/Workspace/oh-my-moda/docs/batches/ | head -1`。
   - 取各 PASS 任務的「使用者看得到的變化」。
   - 再對照 backlog 該任務的 Item 欄。
3. 開 worktree：Bash `git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b changelog-<hash> /home/ubuntu/Workspace/oh-my-moda-wt/changelog-<hash> main`，貼輸出。
   寫入 changelog：Read `/home/ubuntu/Workspace/oh-my-moda-wt/changelog-<hash>/docs/changelog.md` 前 10 行，用 Edit 在最上方插入一節。格式：
   ```
   ## oh my jet v<semver>（<YYYY-MM-DD>，BATCH-<id>，部署 <hash>）
   ```
   （2026-12-20 起標題加產品名 oh my jet（REBRAND-oh-my-jet-1 PM 判定 #5；執行檔名 ommd 不改，內文可照寫）；之前的段落 `## v<semver>（…）` 不回頭改，腳本兩種都認。正本是 repo 根目錄 main 的 `docs/changelog.md`，每個 rc 與正式版都寫這一份。）
   （semver 為空＝舊流程部署，標題沿用 `## <YYYY-MM-DD> BATCH-<id>（部署 <hash>）`）
   （2026-12-07 起：部署的是候選版，semver 形如 `0.1.4-rc.1`，標題照寫 `## oh my jet v0.1.4-rc.1（…）`；出版報告在 `/home/ubuntu/Workspace/oh-my-moda/docs/releases/v<semver>.md`，任務清單以它為準。qa 通過打正式版 `v0.1.4` 時不另寫一節。）
   （**候選版段落要列出候選版的全部內容**（使用者 2026-12-13：「候選中的話，應該要有 changelog」）：任務清單＝出版報告的「- 任務：」**加上**「- 含前版任務：」，也就是上一個正式版之後這個候選版帶給使用者的全部任務，不是只列本次 rc 新增的。起因：v0.5.0-rc.2／rc.3 段落只有「未通過驗收」小節，SA-016／SA-062／SA-063／SA-207／SA-210 等實際出貨的功能沒有出現在任何段落。backlog 為 Redo 的照舊放 `### 未通過驗收，待重做`。）
   ```
   - <TaskID>: <使用者看得到的變化，一句話>
   ```
   - 每個任務一行。
   - 純內部修正寫「無使用者可見變化」。
   - 正式版段落：backlog 為 Redo 的任務不是本版功能，不得寫在功能清單；寫在段落最後的 `### 未通過驗收，待重做` 小節（或不列）。announce.py 會擋（reference/release.md「changelog 與版本更新」）。
   - 不實測、不附操作步驟（操作步驟在 docs/usage.md，由 platform 寫）。
4. Commit 並直接合入 main（只提交這一個檔，不跑其他流程）：
   - `git -C /home/ubuntu/Workspace/oh-my-moda-wt/changelog-<hash> commit -m "changelog: 部署 <hash>" -- docs/changelog.md`
   - `git -C /home/ubuntu/Workspace/oh-my-moda merge --ff-only changelog-<hash>`（不能 ff 時：在 worktree 內 `git merge main` 後再試一次）
   - `git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/changelog-<hash> && git -C /home/ubuntu/Workspace/oh-my-moda branch -d changelog-<hash>`
   - 貼 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --oneline`。
5. 送 coordinator 版本更新（skill reference/handoff.md §4.1 B.8 ③、reference/release.md「changelog 與版本更新（PM）」）——**一律用 announce.py，不得自己組 herdr agent prompt**（herdr-prompt-guard 會擋；起因 2026-12-09：本步驟舊範本用雙引號組指令，changelog 的反引號被 shell 當命令替換吃掉，使用者收到「新增  旗標」）：
   - 先預覽：Bash `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v<semver> --dry-run`，貼全文與最後一行。
   - 確認無誤後送出：Bash `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v<semver>`，貼 herdr 回傳 JSON 與最後一行 `ANNOUNCE OK v<semver> → wD:p12`。
   - 內容由腳本自動取 main 的 docs/changelog.md `## [oh my jet ]v<semver>` 段落、deployed.json（並行槽 lines/vX.Y.Z/）、docs/usage.md 教學段落標題；標頭任務只列 changelog 段落內的 Task ID。
   - `ANNOUNCE FAIL <原因>` 時不會送出：段落不存在或含字面 \n → 回步驟 3 修 changelog；REQ 路徑不存在 → 修正 changelog 的路徑；使用者可見任務沒有教學段落 → 寫交接單請 platform 補 docs/usage.md，補好後重跑；部署紀錄不符 → 核對 deployed.json 與 changelog 標題的部署 hash；`… 在 backlog 是 Redo …不得列為本版功能` → 回步驟 3 把該任務移到 `### 未通過驗收，待重做` 小節。

**一次性待辦（第一次執行本程序時處理）：** 目前有兩份 changelog：
- `docs/changelog.md`：正本。
- `oh-my-moda/docs/changelog.md`：重複，06:49 還有人寫入。

請 PM 決定把後者的獨有內容併入正本後，刪除後者，或改成一行「已移至 /docs/changelog.md」；同樣在 changelog worktree 改完 ff 合入 main。

**Notes:** 不要載入任何 skill；只改 docs/changelog.md（與上述一次性處置的檔案）。

## GitHub Release 頁面
- 正本：skill `reference/release.md`「GitHub Release 頁面規則」。tag 推上 GitHub 即由 `.github/workflows/release.yml` 建立 Release；內文＝docs/changelog.md 該版段落，changelog 推上 main 後由 release-notes-sync 自動更新。**改 Release 內文＝改 changelog**；PM 不需要、也不得用 gh 操作 Release。
