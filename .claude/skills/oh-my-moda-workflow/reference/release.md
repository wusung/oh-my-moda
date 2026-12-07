# 出版

## 分支與標記
- **main**：主幹（程式碼＋文件）。程式碼只由 `batch-done.sh` 合入。
- **release/vX.Y.Z**：主線版號，`release.sh` 每次從 main 重切（worktree `oh-my-moda-wt/release-vX.Y.Z`）。
- **hotfix/vX.Y.Z**：hotfix 版號，從該系列最新正式版 tag 切（worktree `oh-my-moda-wt/hotfix-vX.Y.Z`）；分支存在＝這個版號是 hotfix。
- **vX.Y.Z-rc.N**：候選版——build＋test PASS 並已部署。**vX.Y.Z**：正式版（對外），在最新 rc 同一 commit 打。
- develop 已退役（唯讀）；`deploy-*` tag 停用；`integrate.sh` 只印 SKIP。

## 版號線（多版本並行，lead／PM 裁決 handoff/MULTI-LINE-RELEASE-design-lead-pm.md）
```mermaid
flowchart LR
  main -->|revert 更新線＋未歸屬任務| P1[待正式 v0.2.0 rc]
  main -->|revert 未歸屬任務| P2[待正式 v0.3.0 rc]
  main -->|全部| O[開放線 v0.4.0<br/>出 rc.1 後凍結]
  F[正式版 v0.2.0] -->|cherry-pick main 上的修正| H[hotfix v0.2.1]
```
- **新功能升 MINOR、hotfix 升 PATCH。** 開放線版號＝計畫檔版號（須大於所有既有版號），否則自動 MINOR。
- **任務歸屬**：第一次出現在哪條線的 rc（報告 `- 任務：`）就屬於那條線；之後同一 Task ID 的修正照常納入該線與所有更新的線。未出過 rc 的任務屬開放線。
- 每條待正式線 revert「屬於更新的線＋尚未歸屬」的任務（報告 `- 凍結排除：`）＋計畫排除。新線一定包含舊線的修正（修正先進 main）。
- 單一線 FAIL 只擋該線（`RELEASE-fail-v<rc>-triage.md`），其他線照常。
- 查各線：`bash scripts/release.sh --lines`（唯讀）。

## 版號計畫（PM）
```bash
bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh - SA-011 SA-062        # 開放線自動 MINOR＋排除（排除套用所有線）
bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh 1.0.0 SA-011           # 指定開放線版號（須大於所有既有版號）
bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh --hotfix v0.2.0 D-031  # 用戶手上的 v0.2.0 出 hotfix
bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh --hotfix v0.2.0        # 移除該 hotfix 行
bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh --abandon 0.2.0       # 放棄一條待正式線（-0.2.0 取消）
bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh --clear
```
- 只 commit `docs/releases/next.md`；最後一行 `PLAN OK …` 必須貼進決議。不手寫計畫檔。
- `**納入：** <TaskID>[@X.Y.Z]`：PM 破例把任務歸到某線（不寫 @ 歸最舊的待正式線）並寫理由。
- **排除＝revert 該任務的 `Merge branch '<TaskID>-…'`**（所有 revert 依拓撲順序新→舊），跨版延續直到從計畫移除；移除後任務回到原本所屬的線。
- 新功能版號第三碼須為 0（`X.Y.0`）；PATCH 只給 hotfix。
- 已打正式版的任務之後的修正（同一 Task ID）所有線都納入；為修某條線新登錄的 Task ID 要 `**納入：** <TaskID>@<版號>`，否則被當成新功能從舊線 revert。
- 暫停出版（審查、事故）：`~/.local/state/oh-my-moda/release/hold` 存在時出版與正式版都停。

## 候選版（release.sh）
觸發：`batch-done.sh` 背景呼叫；推進器規則 1 補啟動（main 有未出版程式碼、計畫有 Hotfix 行、或正式版後 rebase；沒有進行中批次；`--dry-check` 回 `RELEASE WOULD-RUN`）。依序處理：待正式線（舊→新）→ 開放線 → hotfix 線。
1. 間隔：待正式線＝本線上一個 rc 起 `**候選版最短間隔（分鐘）：**`（預設 120）；例外：本線新的 RELEASE-fail、新 REGRESS 單、`RELEASE_NOW=1`、正式版後 rebase、同一輪較舊的線剛出 rc（修正同步到新線）。開放線（新開版號）＝最近一次任何版號 rc.1 起算，只有 `RELEASE_NOW=1` 例外。hotfix 不受間隔限制。
2. 指紋＝線＋與該線相關的程式碼 commit（本線、前版、已出版任務的修正、無 Task ID 的 commit）＋排除／納入；只有相關變動才重出（更新線的任務不會讓舊線重出 rc）。
3. 主線：切 release 分支 → revert → build → `test --no-fail-fast`。hotfix：從正式版 tag 切 → `cherry-pick -x -m 1` 任務的合併（任務須在 main 驗收 Done）→ build → test。
4. 部署槽：最新一條主線＝**主執行檔**（qa 驗收在此）；較舊主線與 hotfix＝**並行槽** `~/.local/state/oh-my-moda/lines/v<X.Y.Z>/`（`DEPLOY_LINE`）。主執行檔被新線取代前，舊線的 rc 會先搬到它的並行槽。
5. 部署前確認 release 分支 HEAD 與測試時相同（只部署測過的 commit）；部署紀錄經驗證（semver／hash 對上 rc tag）才被回歸與正式版採用。PASS：tag `vX.Y.Z-rc.N` → `docs/releases/vX.Y.Z-rc.N.md` → 通知 lead 標 Deployed → 背景 push。FAIL：`handoff/RELEASE-fail-vX.Y.Z-rc.N-triage.md`（triage 優先）。

## 正式版（release.sh --promote，推進器規則 1b 每輪）
- **主線依序**：只打最舊的待正式線；不限每天數量（cadence `**每天正式版上限：**` 0＝不限）。條件：①最新 rc 已部署（主執行檔或並行槽）②最新 rc 的「排除」與目前計畫相同（計畫改了要等新 rc）③已過 `**正式版時間（每天幾點後）：**` ④該部署回歸沒有新失敗（基準＝該線之前最新的正式版；不在此版的任務腳本記「不在此版」）⑤本線任務皆 Done／Redo。正式版 tag 打在 rc tag 的 commit 上。
- 打完：計畫檔複製為 `vX.Y.Z-plan.md`（版號用完刪除該行，排除／Hotfix 保留）、寫 `.release-rebase`（下一輪其餘線立即以新正式版為基礎重出 rc）、背景 push、通知 lead 與 PM。
- **hotfix**：rc 已部署、回歸沒有新失敗、任務皆 Done、已過每天的時間窗即打（不受每日上限）。`<正式版>` 須是該系列最新的主線正式版，且屬最近 `**Hotfix 支援正式版數：**`（2）個主線正式版的系列；該系列有待正式主線時不出 hotfix。cherry-pick 衝突 → lead 從正式版 tag 建 `<TaskID>-backport-v<hotfix 版號>` 分支派 swe 做 backport，release.sh 下一輪改合併該分支。

**查狀態用 `bash scripts/release-status.sh`（唯讀）**；`release.sh --promote [--now]` 會在條件成立時真的打 tag。

## changelog 與版本更新（PM）
部署 PASS 後推進器規則 14 偵測 `docs/changelog.md` 沒有該 hash 段落 → 推 PM 執行 `RELEASE-NOTES-procedure-pm.md`：`changelog-<hash>` worktree 改 changelog → 主 tree `git merge --ff-only` → 刪 worktree／分支 → 送 coordinator `【版本更新】`。

## push 到 GitHub
- 只有 `scripts/push-remote.sh`（main＋`v*` tag；gitleaks 掃描；不 force、不 fetch）。agent 一律不得 push（pre-push hook 要求 `OMMD_PUSH_OK`，git-guard 擋 agent 設定）。
- 推進器規則 1c 每輪 `push-preflight.sh` 檢查未推送範圍（憑證、>50MB）→ 問題寫 `PREPUSH-<hash>-triage.md`；改寫歷史屬破壞性操作，上報使用者。
- GitHub Release 頁面未啟用（對外發布待使用者決定）。
