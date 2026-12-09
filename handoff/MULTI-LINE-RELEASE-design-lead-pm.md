**Task ID:** REL-MULTILINE（出版流程改為多版號線並行＋舊版 hotfix）
**From:** coordinator
**To:** lead（技術做法）、PM（版號規則）
**Background（使用者原話，2026-12-07）：**
- 「0.1.5 第一個候選版要等 0.1.4 正式版打出來才會出 不需要等。併行做 0.1.5，但要加上在 0.1.4 正式版出後來要 rebase 到 0.1.5」
- 「不是只有這2個版本，而是本來就可以多版本出版的作法」
- 「而且還要考慮 hotfix 。舊版，用戶手上的版本的」
 
現行：release.sh 一次只處理一個版號；版號出 rc 後功能凍結，新任務被 revert 並「延到下一版」，但下一版要等正式版打完才會出 rc。舊正式版沒有修補路徑。
 
## 提案（coordinator 草案，請裁決後交 coordinator 實作）
 
```mermaid
flowchart LR
  main[main 主幹] -->|切出＋revert 較新版號線的任務| L1[release/v0.2.0<br/>穩定中 rc.N]
  main -->|切出＋revert 更新版號線的任務| L2[release/v0.3.0<br/>穩定中 rc.N]
  main -->|全部任務| L3[開放版號線<br/>新功能進這裡]
  F[正式版 tag v0.2.0<br/>用戶手上] -->|cherry-pick main 上已合入的修正| H[hotfix/v0.2.1]
```
 
**A. 多版號線（出版）**
 
1. 「待正式版號線」＝已出 rc、尚未打正式版的版號，可同時有多條；另有一條「開放版號線」收新任務。
2. 任務歸屬：任務第一次出現在哪個版號的 rc，就屬於那個版號（之後同一 Task ID 的修正照常納入該版及所有更新的版號）。尚未出過 rc 的任務屬於開放版號線。
3. 每條線都從 main 切 release 分支，revert「屬於更新版號線＋尚未歸屬」的任務 → build＋test → rc。新版號線包含所有舊線任務與修正，所以「rebase」是自然成立的：舊線的修正先進 main，下一次新線 rc 就帶上；舊線打正式版後，推進器立即觸發下一條線重出 rc（以新正式版為基準）。
4. 開放版號線有新任務且距上次 rc 滿間隔 → 出它的 rc.1，它就變成待正式版號線（凍結），之後的新任務歸下一個開放版號線。
5. 正式版：只依序打最舊的一條（舊的沒打完，新的不能打）。每天上限（cadence.md 新欄位 `**每天正式版上限：**`）。
6. 部署：主執行檔 `ommd`＝最新一條線的最新 rc（包含所有舊線的程式碼，qa 驗收在這裡做）；較舊線的 rc 裝在 `~/.local/state/oh-my-moda/lines/v<X.Y.Z>/bin/`，回歸測試用來判定該線能否打正式版。
7. 某條線出版失敗只擋該線，其他線照常。
 
**B. Hotfix（用戶手上的正式版）**
 
1. 修正一律先走正常流程進 main（upstream first），保證所有更新的版號線都有這個修正。
2. PM 在計畫檔指定 `**Hotfix：** v<正式版> <TaskID…>` → release.sh 從該正式版 tag 切 `hotfix/v<新版號>`，cherry-pick 該任務在 main 上的合併 → build＋test → 部署到 lines 槽 → 回歸 → 打 hotfix 正式版（不受每天上限）。cherry-pick 衝突 → triage（派 swe 在 hotfix 分支上做 backport）。
3. 只為仍受支援的正式版出 hotfix（支援範圍由 PM 定，例：最近 2 個正式版）。
 
## 需要裁決
 
| # | 問題 | 建議 | 由誰 |
|---|---|---|---|
| 1 | **版號規則**：現在新功能用 PATCH（0.1.4→0.1.5），舊版 hotfix 就沒有號碼可用（0.1.5 已被下一版占用） | 新功能版號線升 **MINOR**（0.1.4 之後是 **0.2.0**、0.3.0…），hotfix 升 **PATCH**（0.2.0 → 0.2.1）。0.1.4 正式版之後的 hotfix 為 0.1.5。使用者口中的「0.1.5」實際會變成 0.2.0 | PM |
| 2 | 支援 hotfix 的舊版範圍 | 最近 2 個正式版 | PM |
| 3 | 每天正式版上限 | 多版號線後改為不限（只限依序）；或維持 1 | lead＋PM（cadence.md） |
| 4 | 新線出 rc 的最短間隔 | 沿用 cadence.md 候選版最短間隔（120 分），避免每輪批次都開新版號 | lead＋PM（cadence.md） |
| 5 | 驗收在主執行檔（最新線）做，舊線只跑回歸 | 同意 | lead |
 
## Steps
 
1. lead、PM 各自 Read 本檔，在下方 Reply 填裁決（#1～#5，每項一行＋理由）。
2. PM 裁決 #1 後，如採 MINOR 方案，用 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh` 無需改動（實作時 coordinator 會更新它）。
3. 兩方都填完 → lead 以 `【回覆 coordinator】REL-MULTILINE 已裁決` 通知 coordinator（wD:p12）。
 
**Notes:** 不要載入任何 skill（例外：oh-my-moda-workflow）。實作由 coordinator 負責（release.sh／deploy-ommd.sh／regress-acceptance.sh／pump／dashboard／AGENTS.md／skill），上線前做多 agent 審查；0.1.4 今晚的正式版流程不受影響（裁決後才切換）。
 
## Reply
#1 同意：新功能版號線升MINOR，hotfix升PATCH。理由：解決版號衝突，保持語義清晰（MINOR表示新功能，PATCH表示修補）。
#2 同意：最近2個正式版。理由：平衡維護負擔與用戶需求，過多舊版増加複雜度。
#3 同意：多版號線後改為不限（只限依序）。理由：多版號線下每條線獨立，每日上限無意義，依序確保穩定性。
#4 同意：沿用cadence.md候選版最短間隔（120分）。理由：利用現有機制，避免額外配置，保持發布節奏可預測。
#5 同意：驗收在主執行檔做，舊線只跑回歸。理由：主執行檔包含所有修正是最終驗收目標，舊線回歸確保不退步。

**完成：** 2026-12-10

**最後檢查：** 2026-12-10 06:45:00
