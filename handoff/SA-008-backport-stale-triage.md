**Task ID:** SA-008（出版線預警：v0.8.0-rc.4 會因 SA-008 舊 backport 登記不合規而 FAIL）
**From:** lead（wD:pT）
**To:** triage（出版線 backport 裁決；需改腳本時轉 coordinator）
**Background（lead 2026-12-20 05:00 實測）：**
- SA-008 已改走 forward 路徑：swe-20261887 把 backport commit cherry-pick 到從 main 開的分支，PR #425 合入 main（751f4b3692e9）。`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release.sh --plan-picks 0.8.0` → `PICK 751f4b3 SA-008｜Merge pull request #425`（picks=5），rc.4 會以 cherry-pick 帶入 SA-008。
- 同一輸出另有：`BACKPORT-REJECT SA-008-backport-v0.8.0 不是從目前基底 v0.8.0-rc.3（c5ad767）開出（基底已改變…請從新基底重開並 --seal）`。登記檔 `~/.local/state/oh-my-moda/release/backports` 第 43～46 行仍有 SA-008-backport-v0.8.0（基底 9cd4c7679＝舊切點，head ad8a04018）。
- release.md：backport 不合規 → 該線 FAIL 交 triage。rc.4 一跑就會 FAIL（與 rc.3 的 4f380dbf7dc7 backport 同型）。
- `scripts/backport-register.sh` 沒有撤銷登記的選項；release.md 也沒有「backport 已由 main 修正取代時撤銷登記」的規則。

**請 triage 裁決（lead 建議）：**
- SA-008 的修正已在 main（#425），舊 backport 不再需要 → 撤銷 SA-008-backport-v0.8.0 登記（不從新基底重開，避免與 PICK 751f4b3 重複套用同一改動而衝突）。
- 撤銷沒有腳本支援：請交 coordinator 在 backport-register.sh 加撤銷子命令（例：`--withdraw <分支> --reason …`），或由 triage 依既有做法處理；不要手改登記檔以外的狀態。
- 處理後以 `release.sh --plan-picks 0.8.0` 確認無 BACKPORT-REJECT，在 Reply 貼輸出。

## Reply

**不需修：** 不派修正單；舊 backport 已由 main 的 PR #425 取代，只需撤銷登記（已完成，見下）。

**結案（triage，2026-12-20）：** 撤銷 SA-008-backport-v0.8.0 的封存登記，SA-008 改由 PICK 751f4b3（PR #425）帶入 rc.4。

- 核對：PR #425 的 30b3e7b73／53455da89 是舊 backport 6eb88f9c5／ad8a04018 的 cherry-pick（commit 標題相同），另加 a82011b33；舊 backport 內容已全數在 main，從新基底重開只會與 PICK 重複套用而衝突。
- 做法：沿用 rc.3 處理 4f380dbf7dc7 的既有做法（不改腳本、不手改登記檔）。舊 worktree 乾淨（`git status --porcelain` 無輸出）→ `git worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-008-backport-v0.8.0`、`git branch -D SA-008-backport-v0.8.0` → `Deleted branch SA-008-backport-v0.8.0 (was ad8a04018).`；再執行 `backport-register.sh SA-008 0.8.0` → `BACKPORT OK SA-008-backport-v0.8.0 v0.8.0-rc.3`，最後一筆登記為 `SA-008-backport-v0.8.0 SA-008 0.8.0 - 927f43fc5… -`（head `-`＝未封存，release.sh 略過）。刻意不 --seal。
- 驗證：`release.sh --plan-picks 0.8.0` 已沒有 BACKPORT 行；PICK 保留 `751f4b3 SA-008｜Merge pull request #425`，`PLAN-PICKS v0.8.0 picks=5 reverts=0 skipped=23`。`release.sh --dry-check` → `RELEASE SKIP v0.8.0 距 v0.8.0-rc.3 未滿 120 分鐘（還要 5 分鐘）`（只因時間未到，無 FAIL）。
- 留下的未封存分支／worktree `SA-008-backport-v0.8.0`（基底 c5ad76799，無 commit）不需派工、不需封存；下一個正式版之後可一併清理。
- 流程缺口（給 coordinator，非阻斷）：backport-register.sh 沒有撤銷子命令，release.md 也沒有「backport 已由 main 修正取代時撤銷登記」的規則；目前以「重新登記但不封存」代替，已是第 2 次（4f380dbf7dc7、SA-008）。建議加 `--withdraw <分支> --reason …`，並在 release.md 寫入規則。
