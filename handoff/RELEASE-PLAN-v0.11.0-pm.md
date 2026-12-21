**Task ID:** RELEASE-PLAN-v0.11.0
**From:** 推進器（規則 1e，2026-12-21 18:03:18）
**To:** rel-pm（出版專用臨時 tab，推進器以 scripts/py/rel_start.py 開；用完即關）
**Background:** 上一條線已切 rc（第一次切 rc 即凍結，不論 rc.1 成不成功；最新 rc tag：凍結線 v0.10.0（切點 ed81199，rc.1 尚未成功；最新 rc tag v0.9.0-rc.4）），功能凍結；之後合入 main 的新任務歸開放線 **v0.11.0**。使用者：「版本有 rc 的時候，就可以規劃新版本了」。規則正本：/home/ubuntu/Workspace/oh-my-moda/skill reference/release.md 原 Git Worktree §6；計畫指令見 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-procedure-pm.md。
**Scope:** 決定 v0.11.0 出什麼、不出什麼。**你在 Reply 區寫 `**規劃完成：**` 之前，release.sh 不會切 v0.11.0-rc.1**（待正式線、hotfix 照常）。
**Acceptance Criteria:** Reply 區有下列各欄；有改計畫就附 `PLAN OK` 那一行真實輸出；最後一行 `**規劃完成：** <日期>`。

**Steps:**
1. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-status.sh`，貼各線與計畫欄位（排除、略過、納入、Hotfix）。
2. 檢視**排除**與**略過**：它們套用所有版號線、跨版延續。逐項判斷是否只為上一版加的（例：為了讓上一版出版而排除的任務、略過的合併）；v0.11.0 不該再排除的，用 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh - <仍要排除的 TaskID…>`（整欄取代）與 `release-plan.sh --skip <仍要略過的 sha…>`（不給 sha＝清除）更新。
3. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release.sh --plan-picks 0.11.0`，貼「任務」與「計畫排除」；Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md，列出本版目標（要在 v0.11.0 完成的 Pending／Redo 任務，依優先順序），交 lead 派工。
4. 版號：預設 v0.11.0（MINOR）；要改（例：MAJOR）用 `release-plan.sh <X.Y.Z> <排除…>`。出版頻率要調整就改 /home/ubuntu/Workspace/oh-my-moda/docs/releases/cadence.md（與 lead 協調）。
5. 在本檔 Reply 區寫下列欄位，最後一行 `**規劃完成：** <日期>`。

**Notes:** 不要載入任何 skill；計畫檔不得手改（edit-guard 擋），一律用 release-plan.sh；完成後不送 coordinator。

## Reply
**版號：** v0.11.0（MINOR，第三碼 0；不調整 cadence，維持整合開始 18 點、候選版間隔 120 分）
**排除（保留／移除與理由）：** 保留 SA-305 SA-303 D-067 D-077。四者 backlog 註記「已排除 v0.9.0，延到下一版」，尚未進 main 驗收 Done（D-077 僅有 main 上 PR 合併 84b5ab1，未驗收；SA-303／SA-305／D-067 無 main 合併），lead 2026-12-20 已重派，代碼未穩定；保留避免被 cherry-pick 進開放線 v0.11.0。無計畫變動，未執行 release-plan.sh。
**略過（保留／移除與理由）：** 保留 12 個 sha（62b367211db6 3a81a6095e01 5e1709f0f010 515e2fc01471 131fbce06222 f96173efe2af ea49ffb9f98a 4143413afab4 6294e46f12c1 3fbdcc12088e 385063ba2378 5536e062cbf0）。跨版延續；對開放線 rc.1 切分支不適用（release.sh --plan-picks 0.11.0 顯示 skipped=0）；保留避免後續 rc.N 時誤 cherry-pick 已判定不納入的合併。
**本版目標任務：** BOOT-3、D-017、MAIN-CI-fail-904d240601a1（開放線 v0.11.0 切點 main@900193180 包含的三個任務，依 release.sh --plan-picks 0.11.0 預覽）；交 lead 派工（由 lead 決定派工順序與 swe 名額；rel-pm 不自行派工）。
**PLAN OK 輸出（有改計畫時）：** （無計畫變動，未執行 release-plan.sh，無 PLAN OK）

**規劃完成：2026-12-21**
