**Task ID:** RELEASE-PLAN（常設程序）
**From:** coordinator
**To:** pm（wD:pW）
**Background:** 使用者 2026-12-07：「規畫出版前先定好版號，把要出版的 commit 拉進這個版號。確認合併測試後，就 release 此版本。然後 qa 通過後…」「好，照這個方案改」。
自 2026-12-07 起：
- main 是主幹，批次通過的任務合入 main 後由 `scripts/release.sh` 出版：從 main 切 `release/vX.Y.Z` → build＋test → 部署**候選版** `vX.Y.Z-rc.N`。
- 每天一次（時間見 `docs/releases/cadence.md`），回歸沒有新失敗、且本版任務在 backlog 都已判定 Done／Redo，才在同一 commit 打**正式版** `vX.Y.Z`（對外版本，`release.sh --promote`）。
- **出版頻率由 lead 與 PM 決定**（使用者 2026-12-07）：改 `/home/ubuntu/Workspace/oh-my-moda/docs/releases/cadence.md` 的兩個欄位，並在檔尾變更紀錄記一行。
- **版號與範圍由 PM 決定**，寫在計畫檔 `/home/ubuntu/Workspace/oh-my-moda/docs/releases/next.md`。沒有計畫檔時，沿用尚未正式的 rc 版號，否則自動升 PATCH（0.1.3 → 0.1.4）。

**何時寫計畫檔：**
- 要出 MINOR／MAJOR（例：完成一個里程碑出 0.2.0）。
- 要把某些已合入 main 的任務留到下一版（例：出版失敗，先排除肇事任務，讓其餘部分先出）。triage 也可能請你這樣做。


**一律用指令，不手寫計畫檔（2026-12-07：裁決排除後沒建 next.md，rc.2 照全部任務出版）：**
- 定版號／排除：Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh <X.Y.Z> <排除的 TaskID…>`，貼最後兩行真實輸出（最後一行 `PLAN OK …`）。
- 清除計畫：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh --clear`。
- 在任何交接單 Reply 寫「決議排除／決議版號」時，同一回覆必須附 `PLAN OK` 那一行；沒有就是沒做。
- backlog 只能用 Edit tool 改（Read 後逐列改）；sed／重導向會被 hook 擋，pre-commit 與推進器會檢查 backlog 完整性。

**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda tag -l 'v*' | sort -V | tail -5`，取最新的正式版（不含 -rc）與進行中的 rc。
2. Bash：`ls /home/ubuntu/Workspace/oh-my-moda/docs/releases/`，Read 最新的 `v*-rc.*.md`（上次出版的任務與排除項目）。
3. 決定版號 X.Y.Z：必須大於最新正式版。0.x 期間新功能里程碑升 MINOR（0.2.0），其餘維持 PATCH。決定排除的 Task ID（可省略）。
4. 用 Write 寫 `/home/ubuntu/Workspace/oh-my-moda/docs/releases/next.md`，格式（兩行都可省略其一）：
   ```
   **版號：** 0.2.0
   **排除：** SA-011 SA-062
   **理由：** <一句話>
   ```
5. 提交（主 tree，只提交這個檔）：`git -C /home/ubuntu/Workspace/oh-my-moda add docs/releases/next.md && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "release plan: v<X.Y.Z>（PM）" -- docs/releases/next.md`，貼 `git log -1 --oneline`。
6. 推進器下一輪（最多 10 分鐘）偵測到 main 有未出版的程式碼、且距上一版已超過 cadence 的間隔，就會執行 release.sh（只改計畫、程式碼沒變時不會出版）。計畫的版號已是正式版或不大於最新正式版時，出版 FAIL 並寫 triage 單，請更新計畫檔。結果看 `docs/releases/v<X.Y.Z>-rc.N.md`，或 `handoff/RELEASE-fail-*-triage.md`。
7. 正式版打上後，release.sh --promote 會把計畫檔移到 `docs/releases/v<X.Y.Z>-plan.md`，不用手動刪除。

**Notes:**
- 不要載入任何 skill。
- 計畫檔只影響下一次出版；被排除的任務仍在 main 上，下次出版前若還沒修好，請保留在「**排除：**」。
- changelog 照 `handoff/RELEASE-NOTES-procedure-pm.md` 寫：每次部署（包括 rc）各寫一節，標題使用 deployed.json 的 semver（例如 `v0.1.4-rc.1`）。
