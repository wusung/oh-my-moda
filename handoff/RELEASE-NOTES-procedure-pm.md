**Task ID:** RELEASE-NOTES（常設程序）
**From:** coordinator
**To:** pm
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
   ## v<semver>（<YYYY-MM-DD>，BATCH-<id>，部署 <hash>）
   ```
   （semver 為空＝舊流程部署，標題沿用 `## <YYYY-MM-DD> BATCH-<id>（部署 <hash>）`）
   （2026-12-07 起：部署的是候選版，semver 形如 `0.1.4-rc.1`，標題照寫 `## v0.1.4-rc.1（…）`；出版報告在 `/home/ubuntu/Workspace/oh-my-moda/docs/releases/v<semver>.md`，任務清單以它為準。qa 通過打正式版 `v0.1.4` 時不另寫一節。）
   ```
   - <TaskID>: <使用者看得到的變化，一句話>
   ```
   - 每個任務一行。
   - 純內部修正寫「無使用者可見變化」。
   - 不實測、不附操作步驟（操作步驟在 docs/usage.md，由 platform 寫）。
4. Commit 並直接合入 main（只提交這一個檔，不跑其他流程）：
   - `git -C /home/ubuntu/Workspace/oh-my-moda-wt/changelog-<hash> commit -m "changelog: 部署 <hash>" -- docs/changelog.md`
   - `git -C /home/ubuntu/Workspace/oh-my-moda merge --ff-only changelog-<hash>`（不能 ff 時：在 worktree 內 `git merge main` 後再試一次）
   - `git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/changelog-<hash> && git -C /home/ubuntu/Workspace/oh-my-moda branch -d changelog-<hash>`
   - 貼 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --oneline`。
5. 送 coordinator 版本更新（skill reference/handoff.md §4.1 B.8 ③）：
   ```
   herdr agent prompt wD:p12 "【版本更新】ommd v<semver>（部署 <hash>，tag v<semver>、<deploy-tag>），任務 <…>。changelog：<貼上步驟 3 寫入的本節全文>。使用方式教學：/home/ubuntu/Workspace/oh-my-moda/docs/usage.md 的 <段落標題…>。下載／安裝：本機已更新 ~/.cargo/bin/ommd（ommd --version 確認）；退回上一版：bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh --rollback"
   ```
   貼回傳 JSON。

**一次性待辦（第一次執行本程序時處理）：** 目前有兩份 changelog：
- `docs/changelog.md`：正本。
- `oh-my-moda/docs/changelog.md`：重複，06:49 還有人寫入。

請 PM 決定把後者的獨有內容併入正本後，刪除後者，或改成一行「已移至 /docs/changelog.md」；同樣在 changelog worktree 改完 ff 合入 main。

**Notes:** 不要載入任何 skill；只改 docs/changelog.md（與上述一次性處置的檔案）。

## GitHub Release 頁面規則（PM 新增）
- GitHub Release 頁面已啟用對外發布
- 只有 `scripts/release.sh` 可建立 GitHub Release（透過 `gh release create`）
- rc 版本使用 `--prerelease` 標記，正式版使用 `--latest` 標記
- release notes 取自該版的 changelog 段落
- 不得手動在 GitHub 上建立或編輯 release
- agent 一律不得建立或修改 GitHub Release（git-guard 擋）
