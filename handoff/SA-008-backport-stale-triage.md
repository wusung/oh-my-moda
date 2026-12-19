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
