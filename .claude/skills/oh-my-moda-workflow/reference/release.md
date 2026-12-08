# 出版

## 分支與標記
- **main**：主幹（程式碼＋文件）。程式碼只由 `batch-done.sh` 合入。
- **release/vX.Y.Z**：主線版號（branch for release）。`release.sh` 在該版號 rc.1 時從 main 切一次，之後的 rc 在分支上 cherry-pick main 的修正，不再重切；tip＝本線最新 rc，打正式版後保留（worktree `oh-my-moda-wt/release-vX.Y.Z`）。
- **hotfix/vX.Y.Z**：hotfix 版號，每個 rc 都從該系列最新正式版 tag 重建（worktree `oh-my-moda-wt/hotfix-vX.Y.Z`）；hotfix 身分以帳本 `~/.local/state/oh-my-moda/release/hotfix-lines` 為準。
- **vX.Y.Z-rc.N**：候選版——build＋test PASS 並已部署。**vX.Y.Z**：正式版（對外），在最新 rc 同一 commit 打。
- **合併清單（manifest）**：`~/.local/state/oh-my-moda/release/manifest/v<tag>.txt`，每行「<main 合併> <承載它的 commit>」，release.sh 建 rc／正式版 tag 時寫入；沒有紀錄的舊 tag 第一次用到時由歷史推算（祖先合併扣除標準 revert）並快取（唯讀模式與 hold 期間不寫）。「已套用／已出貨／含在此版」一律看它：rc 的 cherry-pick／revert、hotfix、正式版條件②、回歸「不在此版」、`is_deployed`（done-audit ⑥、推進器規則 6）。共用函式在 `scripts/lib-release.sh`：`tag_manifest`、`tag_merges <tag>`、`contains <main 合併> <tag>`、`task_in_tag <TaskID> <tag> [all]`、`batch_merges`、`release_cut`。
- develop 已退役（唯讀）；`deploy-*` tag 停用；`integrate.sh` 只印 SKIP。

## main 上的合併怎麼算
- 只認**批次合併**：main 第一父鏈上的 `Merge branch '<分支>' into batch-…`；PR merge commit（`Merge pull request #n …`）與其他非批次合併往第二父鏈找。任務分支內部的合併（`Merge branch 'main' into SA-x-…`、合併別的任務分支）不算。
- 分支名決定歸屬：`<TaskID>-…`＝該任務；`REGRESS-<部署 hash>-…`＝回歸修正，自動歸部署該 hash 的待正式線（找不到歸最舊的待正式線）；`RELEASE-v<X.Y.Z>-…`＝該線的出版修正；其他名稱（`DEVELOP-REGRESS-*`、`INTEGRATE-*` 等）不進任何待正式線，要進用 `release-plan.sh --include <合併 sha>@<X.Y.Z>`。歸到某線的合併同時進所有更新的待正式線。

## 版號線（多版本並行）
```mermaid
flowchart LR
  main -->|rc.1 切一次<br/>只 revert 計畫排除| R1[release/v0.2.0<br/>rc.1]
  R1 -->|rc.2＝rc.1＋revert＋cherry-pick<br/>屬於本線的修正| R2[release/v0.2.0<br/>rc.2]
  main -.->|修正先進 main<br/>cherry-pick -x -m 1| R2
  main -->|全部未歸屬任務| O[開放線 v0.3.0<br/>rc.1＝切分支，之後凍結]
  F[正式版 v0.2.0] -->|cherry-pick 不在正式版清單的修正| H[hotfix v0.2.1]
```
- **新功能升 MINOR、hotfix 升 PATCH。** 開放線版號＝計畫檔版號（須大於所有既有版號），否則自動 MINOR。
- **任務歸屬**：第一次出現在哪條線的 rc（報告 `- 任務：`）就屬於那條線；之後同一 Task ID 的修正照常納入該線與所有更新的線。未出過 rc 的任務屬開放線。放棄的線（`--abandon`）的任務歸下一條更新的待正式線，沒有才回開放線。
- **切一次**：開放線 rc.1 從 main 切 release 分支，含所有尚未歸屬的任務；只 revert **計畫排除**的任務合併（上一個主線正式版已出貨的除外）。
- **之後 revert＋cherry-pick**：rc.N（N≥2）＝本線最新 rc tag，先 revert 最新 rc 含但「計畫排除（上一個主線正式版已出貨的除外）」或「main 已以標準 `git revert` 拿掉」的合併（同一個 commit 只 revert 一次），再依 main 拓撲順序舊→新 `cherry-pick -x -m 1` 切點（`merge-base <最新 rc tag> main`）之後屬於本線、且不在最新 rc 合併清單裡的合併：本線任務、`**納入：**`、較舊待正式線與已出版任務的修正、回歸／出版修正、取消排除後回到本線的任務。其他線的任務、無 Task ID 的 commit、`**略過：**` 的合併不挑。
- 舊線打正式版後其他線不重切：較新的線切自已含舊線任務的 main，舊線任務之後的修正照常 cherry-pick 進去。
- 分支 tip 不等於最新 rc（例：失敗的套用）→ 下一次出版以最新 rc tag 重設；切點一律以 merge-base 求得。
- 單一線 FAIL 只擋該線（`RELEASE-fail-v<rc>-triage.md`），其他線照常。
- 查各線：`bash scripts/release.sh --lines`（唯讀，含 base／cut／picks／reverts 欄）。預覽下一個 rc（待正式線、開放線、hotfix 線）：`bash scripts/release.sh --plan-picks [X.Y.Z]`（唯讀；`PLAN=<檔>` 預覽另一份計畫）。

## 版號計畫（PM）
```bash
bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh - SA-011 SA-062        # 開放線自動 MINOR＋排除（排除套用所有線）
bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh 1.0.0 SA-011           # 指定開放線版號（須大於所有既有版號）
bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh --hotfix v0.2.0 D-031  # 用戶手上的 v0.2.0 出 hotfix
bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh --hotfix v0.2.0        # 移除該 hotfix 行
bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh --abandon 0.2.0       # 放棄一條待正式線（-0.2.0 取消）
bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh --skip 3dfe7c3        # main 上這些合併不 cherry-pick（整欄取代；不給 sha＝清除）
bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh --include SA-220@0.2.0 7498e8a7bd2b@0.1.4   # 破例歸線（整欄取代；不給＝清除）
bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh --clear
```
- 只 commit `docs/releases/next.md`；最後一行 `PLAN OK …` 必須貼進決議。**release.sh 只讀 main 上已 commit 的計畫**；計畫檔只由 PM 以本腳本改（edit-guard 擋其他角色、path-typo-guard 擋 shell 寫入）。
- `**納入：** <TaskID>[@X.Y.Z] | <合併 sha>@X.Y.Z`：破例歸線（TaskID 不寫 @ 歸最舊的待正式線；sha 給非 `<TaskID>-` 分支的修正，須寫 @）並寫理由。sha 須是 main 上的合併，release.sh 每次重新驗證。
- **排除＝revert 該任務的批次合併**：開放線切分支時 revert；已切的線若最新 rc 含該任務，下一個 rc 在分支上 revert（上一個主線正式版已出貨的不 revert）。跨版延續直到從計畫移除；移除後任務回到原本所屬的線，下一個 rc 重新 cherry-pick。
- **main 上的標準 revert 會同步到待正式線**：在 main 上 `git revert -m 1 <任務合併>`（走批次）後，含它的待正式線下一個 rc 也 revert；只想從某條線拿掉任務用排除。
- **`**略過：** <sha…>`＝這些 main 合併不 cherry-pick**（所有主線與 hotfix；須是 main 上的合併 commit，7～40 位；不是批次合併時只警告）。不 revert 已在分支上的內容、不影響開放線切分支；略過的合併不算已套用，從略過移除後下一個 rc 恢復可挑。跨版延續直到移除；其他選項保留此欄。`--plan-picks` 標「計畫略過」，rc 報告記「- 計畫略過（不 cherry-pick）：」，該線指紋含它；`release-status.sh` 顯示。
- 新功能版號第三碼須為 0（`X.Y.0`）；PATCH 只給 hotfix。
- 已打正式版的任務之後的修正（同一 Task ID）所有線都納入；為修某條線新登錄的 Task ID 要 `--include <TaskID>@<版號>`，否則被當成新功能、不會 cherry-pick 進舊線。
- 暫停出版（審查、事故）：`~/.local/state/oh-my-moda/release/hold` 存在時出版與正式版都停，也不寫任何出版狀態。

**下一版規劃（規則 1e）**：上一條線出 rc 後，開放線 vX.Y.Z 一出現，推進器建 `handoff/RELEASE-PLAN-vX.Y.Z-pm.md` 推 PM（檢視排除／略過、預覽、本版目標、版號）。Reply 寫 `**規劃完成：**` 前不切該版 rc.1。

## 候選版（release.sh）
觸發：`batch-done.sh` 背景呼叫；推進器規則 1 補啟動（main 在最新 release 切點——各 rc／正式版 tag 與 main 的 merge-base 中最新者——之後有程式碼變動、或計畫有 Hotfix 行、或計畫檔比最新 tag 新；沒有進行中批次；`--dry-check` 回 `RELEASE WOULD-RUN`）。依序處理：待正式線（舊→新）→ 開放線 → hotfix 線。
1. 間隔：待正式線＝本線上一個 rc 起 `**候選版最短間隔（分鐘）：**`（預設 120）；例外：本線新的 RELEASE-fail、新 REGRESS 單、`RELEASE_NOW=1`、同一輪較舊的線剛出 rc（修正同步到新線）。開放線（新開版號）＝最近一次任何版號 rc.1 起算，只有 `RELEASE_NOW=1` 例外。hotfix 不受間隔限制。
2. 指紋（每條線只看自己的輸入）：待正式線／hotfix＝基底 commit＋本線要套用的 cherry-pick／revert＋本線被計畫略過的合併＋不合規的 backport；沒有要套用的就不出 rc。開放線＝main 程式碼＋計畫排除。同一指紋失敗過不重跑、成功過不重出；改別條線的計畫不會讓失敗的線重跑。
3. 開放線 rc.1：從 main 切 release 分支 → revert 計畫排除 → build → `test --no-fail-fast`。待正式線：分支重設為最新 rc → revert → `cherry-pick -x -m 1 --keep-redundant-commits`／合併 backport → build → test。hotfix：從正式版 tag 重建 → 同一套套用流程（任務須在 main 驗收 Done）→ build → test。
4. **backport**（cherry-pick 衝突時，triage 單會寫明）：lead／triage `bash scripts/backport-register.sh <TaskID|合併 sha> <X.Y.Z>` 從本線最新 rc（hotfix 線＝基底正式版）建 `<TaskID>-backport-v<版號>` 與 worktree `oh-my-moda-wt/<分支>` 並登記（`~/.local/state/oh-my-moda/release/backports`；git-guard 擋 agent 自行建立 `*-backport-v*`）→ swe commit（不寫合併單、不合併 main）→ lead／triage `backport-register.sh --seal <分支>`。release.sh 只合併封存過、head 相符、merge-base 等於切點、沒改 `scripts/`／`.claude/`／`build.rs`／`Cargo.lock`（`--seal … --allow-sensitive` 例外）的分支；取代登記時 main 上已有的該任務合併（合併訊息記 `(cherry picked from commit <main 合併>)`），之後才合入 main 的同任務修正照常 cherry-pick。不合規 → 該線 FAIL 交 triage。
5. 部署槽：最新一條主線＝**主執行檔**（qa 驗收在此）；較舊主線與 hotfix＝**並行槽** `~/.local/state/oh-my-moda/lines/v<X.Y.Z>/`（`DEPLOY_LINE`）。主執行檔被新線取代前，舊線的 rc 會先搬到它的並行槽。
6. 部署前確認 release 分支 HEAD 與測試時相同（只部署測過的 commit）；部署紀錄經驗證（semver／hash 對上 rc tag）才被回歸與正式版採用。PASS：tag `vX.Y.Z-rc.N` → 合併清單 → `docs/releases/vX.Y.Z-rc.N.md`（「- 任務：」只列此 rc 真的含有的任務）→ 通知 lead 標 Deployed → 背景 push。FAIL：`handoff/RELEASE-fail-vX.Y.Z-rc.N-triage.md`（triage 優先；工具輸出以「> 」引用並標明不可信）。

## 正式版（release.sh --promote，推進器規則 1b 每輪）
- **主線依序**：只打最舊的待正式線；不限每天數量（cadence `**每天正式版上限：**` 0＝不限）。條件：①最新 rc 已部署（主執行檔或並行槽）②最新 rc 的合併清單不含計畫排除的任務合併（上一個主線正式版已出貨的除外，與 revert 規則相同），也不含 main 已 revert 的合併——有的話等下一個 rc 在分支上 revert ③已過 `**正式版時間（每天幾點後）：**` ④該部署回歸沒有新失敗（基準＝該線之前最新的正式版；合併清單不含的任務腳本記「不在此版」）⑤本線任務皆 Done／Redo。正式版 tag 打在 rc tag 的 commit 上，合併清單照抄。
- 打完：main 上的計畫複製為 `vX.Y.Z-plan.md`（版號用完刪除該行，排除／納入／略過／Hotfix 保留）、背景 push、通知 lead 與 PM。
- **hotfix**：rc 已部署、回歸沒有新失敗、任務皆 Done、已過每天的時間窗即打（不受每日上限）。`<正式版>` 須是該系列最新的主線正式版，且屬最近 `**Hotfix 支援正式版數：**`（2）個主線正式版的系列；該系列有待正式主線時不出 hotfix。cherry-pick 衝突 → backport 同上（`backport-register.sh <TaskID> <hotfix 版號>` 從正式版開）。

**查狀態用 `bash scripts/release-status.sh`（唯讀）**；`release.sh --promote [--now]` 會在條件成立時真的打 tag。

## changelog 與版本更新（PM）
部署 PASS 後推進器規則 14 偵測 `docs/changelog.md` 沒有該 hash 段落 → 推 PM 執行 `RELEASE-NOTES-procedure-pm.md`：`changelog-<hash>` worktree 改 changelog → 主 tree `git merge --ff-only` → 刪 worktree／分支 → 送 coordinator `【版本更新】`。

## push 到 GitHub
- 只有 `scripts/push-remote.sh`（main＋`v*` tag；gitleaks 掃描；不 force、不 fetch）。agent 一律不得 push（pre-push hook 要求 `OMMD_PUSH_OK`，git-guard 擋 agent 設定）。
- 推進器規則 1c 每輪 `push-preflight.sh` 檢查未推送範圍（憑證、>50MB）→ 問題寫 `PREPUSH-<hash>-triage.md`；改寫歷史屬破壞性操作，上報使用者。
- GitHub Release 頁面未啟用（對外發布待使用者決定）。
