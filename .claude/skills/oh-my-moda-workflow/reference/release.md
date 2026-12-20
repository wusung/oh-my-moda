# 出版

本檔為出版規則正本（原 AGENTS.md Git Worktree §6）。

## 觸發
- `scripts/release.sh` 正常由 task／fix PR 合入 main 後觸發（`pr_merge.py` 合入後 `release.sh --dry-check`，WOULD-RUN 就背景執行；回退用批次則由 `batch-done.sh` 觸發）；推進器規則 1 在 main 有未出版程式碼且沒有進行中批次時補啟動（細節見「候選版」）。

## 分支與標記
- **main**：主幹（程式碼＋文件）。程式碼只由 task／fix PR（review PASS 後 platform 執行 `pr-merge.sh`，以 `gh pr merge` 合入；使用者 2026-12-12）進入；`batch-done.sh` 只在批次回退時使用。
- **release/vX.Y.Z**：主線版號（branch for release）。`release.sh` 在該版號第一次切 rc 時從 main 切一次（同時寫切點紀錄、該線凍結），之後的 rc（含 rc.1 失敗後的重試）在分支上 cherry-pick main 的修正，不再重切；tip＝本線基底（最新 rc；沒有 rc 時＝切點），出版失敗時重設回基底，打正式版後保留不刪（worktree `oh-my-moda-wt/release-vX.Y.Z`）。
- **hotfix/vX.Y.Z**：hotfix 版號，每個 rc 都從該系列最新正式版 tag 重建（worktree `oh-my-moda-wt/hotfix-vX.Y.Z`）；hotfix 身分以帳本 `~/.local/state/oh-my-moda/release/hotfix-lines` 為準。
- `release/*`、`hotfix/*` 分支與 `oh-my-moda-wt/release-v*`、`oh-my-moda-wt/hotfix-v*` worktree 只由 release.sh 管理（git-guard 擋其他寫入）。
- **vX.Y.Z-rc.N**：候選版——build＋test PASS 並已部署。**vX.Y.Z**：正式版（對外），在最新 rc 同一 commit 打。
- **合併清單（manifest）**：`~/.local/state/oh-my-moda/release/manifest/v<tag>.txt`，每行「<main 合併> <承載它的 commit>」，release.sh 建 rc／正式版 tag 時寫入（只由 release.sh 寫）；沒有紀錄的舊 tag 第一次用到時由歷史推算（祖先合併扣除標準 revert）並快取（唯讀模式與 hold 期間不寫）。「已套用／已出貨／含在此版」一律看它：rc 的 cherry-pick／revert、hotfix、正式版條件②、回歸 `regress-acceptance.sh` 的「不在此版」、`is_deployed`（done-audit ⑥、推進器規則 6：部署 rc 的合併清單含該任務在 main 上的全部批次合併才算已部署）。分支上的自由文字 trailer 不算。共用函式在 `scripts/lib-release.sh`：`tag_manifest`、`tag_merges <tag>`、`contains <main 合併> <tag>`、`task_in_tag <TaskID> <tag> [all]`、`batch_merges`、`release_cut`、`cut_record`。
- **切點紀錄（cut record）**：`~/.local/state/oh-my-moda/release/cut/v<X.Y.0>.txt`，release.sh 為開放線第一次切 release 分支時寫入（只由 release.sh 寫：暫存檔寫好、驗證後以 `ln` 原子換入，既有檔不覆寫；唯讀模式與 hold 期間不寫）。**只有表頭**：`# cut v<X.Y.Z>`、`# main <切點 main commit 40 位>`（須為 main 的祖先）、`# time <ISO 8601>`（不得晚於現在）、`# source release.sh|migrate`、`# tasks <TaskID…>`。**不存合併清單**（狀態檔在 repo 外、不可盡信）：切點含哪些合併一律以 `_replay <切點>` 重算（承載＝合併本身）；`# tasks` 只採用切點實際含有其任務批次合併的 TaskID。`# tasks`＝切分支當時的開放線任務（`open_line_tasks`，寫入與遷移共用）：切點含的任務批次合併的 TaskID（在 backlog 中），扣除最新主線正式版合併清單已出貨的合併（該正式版排除的任務除外）、已出貨任務（各主線正式版報告「- 任務：」，其後的修正屬 prior）、計畫 Hotfix 任務、其他未正式且未放棄的待正式線擁有的任務；**計畫排除中的任務照記**（rc 時 revert，取消排除即回本線、不 revert）。不以「曾在任何 rc 報告出現」排除。有效紀錄的版號＝**凍結線**。紀錄檔存在但無效（空、截斷、main 非祖先、time 晚於現在…）→ 該版開放線出版 FAIL 交 triage（訊息寫明檔案與原因；同一狀態不重跑），由 coordinator 檢查移走後重跑。
- **遷移（一次性，白名單）**：`release/v<X.Y.0>` 分支存在、沒有 `v<X.Y.Z>-rc.*` tag、不是正式版／hotfix、沒有切點紀錄檔，**版號＝舊算法（只看 tag）的開放線版號**，且有舊版開放線切分支的證據（`docs/coordination/patrol.log`／`release-last*.log` 有「出版 v<X.Y.Z>-rc.1（開放線切分支」，或 `handoff/`（含 archive）有 `RELEASE-fail-v<X.Y.Z>-rc.1-triage.md`）→ release.sh 以 `merge-base(release/v<X.Y.Z>, main)` 為切點補寫紀錄（`# source migrate`；`# time`＝分支 reflog 建立時間，取不到用分支 tip committer date；`# tasks` 同上 `open_line_tasks`），視為已凍結。例：2026-12-08 的 `release/v0.2.0` 停在 main c2050b72，補寫後 v0.2.0 的任務＝SA-001 SA-016 SA-018 SA-039 SA-061 SA-062 SA-200 SA-205 SA-207 SA-210 SA-212（SA-205 排除中→revert）。唯讀模式（`--lines`／`--plan-picks`／`--promote-check`／`--dry-check`）只在記憶體推算、不寫檔。其他殘留 `release/v*` 分支不遷移、不視為凍結線（記一次 log）。
- develop 已退役（唯讀）；`deploy-*` tag 停用（不再建立，既有的保留）；`integrate.sh` 只印 SKIP（`docs/integration/` 為歷史紀錄）。

## main 上的合併怎麼算
- 只認**任務合併**（`scripts/py/main_merges.py`，lib-release.sh `batch_merges` 一行呼叫）：main 第一父鏈上的 `Merge branch '<分支>' into batch-…`，以及 task／fix PR 的 merge commit `Merge pull request #n from <owner>/<分支>`（分支須為 task 或 fix，`pr_lib.is_change_branch`）；`pr/*` PR、本機同步 commit 與其他非任務合併往第二父鏈找。分類：`REGRESS-<十六進位 7 位以上>-…` 一律 regress、其他 `REGRESS-…` → other（絕不當 task）、`RELEASE-v<X.Y.Z>…` → release。任務分支內部的合併（`Merge branch 'main' into SA-x-…`、合併別的任務分支）不算。
- 分支名決定歸屬：`<TaskID>-…`＝該任務；`REGRESS-<部署 hash>-…`＝回歸修正，自動歸部署該 hash 的待正式線（找不到歸最舊的待正式線）；`RELEASE-v<X.Y.Z>-…`＝該線的出版修正（任何 Task ID 的合併單都可用此分支名，作為本線 backport 的 forward-merge，見「候選版」第 4 點）；其他名稱（`DEVELOP-REGRESS-*`、`INTEGRATE-*` 等）不進任何待正式線，要進用 `release-plan.sh --include <合併 sha>@<X.Y.Z>`。歸到某線的合併同時進所有更新的待正式線。

## 版號線（多版本並行）
```mermaid
flowchart LR
  main -->|第一次切 rc＝切一次＋切點紀錄（即凍結）<br/>只 revert 計畫排除| R1[release/v0.2.0<br/>rc.1]
  R1 -->|rc.2＝rc.1＋revert＋cherry-pick<br/>屬於本線的修正| R2[release/v0.2.0<br/>rc.2]
  main -.->|修正先進 main<br/>cherry-pick -x -m 1| R2
  main -->|全部未歸屬任務| O[開放線 v0.3.0<br/>第一次切 rc＝切分支，即凍結]
  F[正式版 v0.2.0] -->|cherry-pick 不在正式版清單的修正| H[hotfix v0.2.1]
```
- **線的種類**：多條**待正式主線**（已切 rc——有切點紀錄或 rc tag——未打正式版；rc.1 尚未成功的凍結線也是）＋一條**開放線**（收尚未切進任何線的新任務）＋多條 **hotfix 線**（修用戶手上的舊版）。新版號線不必等舊線正式版，並行出版；每條線的 release 分支只切一次。
- **新功能升 MINOR（0.1.4 之後是 0.2.0、0.3.0…）、hotfix 升 PATCH（0.2.0 → 0.2.1）。** 開放線版號＝計畫檔版號（須大於所有既有版號，含凍結線的版號），否則自動 MINOR；PM 要指定（例：MAJOR）一律用 `release-plan.sh <X.Y.Z|-> <排除…>`。
- **功能凍結**（使用者 2026-12-08：有了 rc 表示該版不會再有新需求 commit，應建新的下一版號收 commits）：開放線**第一次切 rc（release.sh 寫切點紀錄、建 release/vX.Y.Z）就凍結，不論那次 build／test 成不成功**；之後的新任務歸下一條開放線（下一個 MINOR，`--lines` 的 `open=` 隨即改變，推進器規則 1e 為它建規劃單）。新版號線最短間隔沿用 cadence 的候選版間隔（以最近一次 rc.1 tag 或切點紀錄起算）。
- **任務歸屬**：第一次出現在哪條線的**切點紀錄**（`# tasks`）或 rc（報告 `- 任務：`）就屬於那條線；之後同一 Task ID 的修正照常納入該線與所有更新的線。切點之後才合入 main 的新任務屬開放線。放棄的線（`--abandon`，含 rc.1 尚未成功的凍結線）的任務歸下一條更新的待正式線，沒有才回開放線。
- **切一次**：開放線第一次切 rc＝寫切點紀錄（main tip）並從它切 release 分支，含所有尚未歸屬的任務；只 revert **計畫排除**的任務合併（上一個主線正式版已出貨的除外；拓撲順序新→舊）。之後不再從 main 重切。
- **凍結線重試 rc.1**：rc.1 失敗時分支重設回切點；重試的基底＝切點（沒有 rc tag 時；`--lines` 顯示 `base=cut/v<版號> rc1=pending`），套用規則與 rc.N≥2 相同：revert 計畫排除（例：PM 排除肇事任務）、main 已 revert 的合併、以及切點內未出貨但不屬本線的任務合併（原因「不屬本線」；不在 backlog 的任務與非任務分支的合併照舊保留），cherry-pick 屬於本線的修正（本線任務之後的同 Task ID 修正、`**納入：**`、REGRESS／RELEASE-v 修正、較舊線的修正）。切點之後的新任務不挑。rc.1 成功後基底改為最新 rc tag，照常出 rc.2…；登記在舊基底（切點）的 backport 分支不再採用，出版時以 backport 不合規 FAIL（請從新基底重開）。
- **不增生版號**：最新的待正式線已凍結但還沒有任何 rc 時，開放線照常收任務並列在 `--lines`（`open=`），但先不切（`RELEASE SKIP v<開放線> 開放線等 v<凍結線> rc.1`）。推進器規則 1b 遇到 `PROMOTE SKIP … 已凍結，rc.1 尚未成功`（最舊的線卡住正式版）狀態改變時記 log。
- **之後 revert＋cherry-pick**：rc.N（N≥2）＝本線最新 rc tag（凍結線 rc.1 重試＝切點），先 revert 最新 rc 含但「計畫排除（上一個主線正式版已出貨的除外）」或「main 已以標準 `git revert` 拿掉」的合併（同一個 commit 只 revert 一次），再依 main 拓撲順序舊→新 `cherry-pick -x -m 1` 切點（`merge-base <最新 rc tag> main`）之後屬於本線、且不在最新 rc 合併清單裡的合併：本線任務、`**納入：**`、較舊待正式線與已出版任務的修正、回歸／出版修正、取消排除後回到本線的任務。其他線的任務、無 Task ID 的 commit、`**略過：**` 的合併不挑。
- 舊線打正式版後其他線不重切：較新的線切自已含舊線任務的 main，舊線任務之後的修正（一律先進 main）照常 cherry-pick 進舊線與所有更新的線。
- 每個 rc：套用 → build／test（見下「build／test 在 CI 跑」：推 release／hotfix 分支，以 GitHub Actions 代管 runner 的 `cargo build --workspace`＋`cargo nextest run --workspace --no-fail-fast`＋`cargo test --workspace --doc` 判定（出版分支不還原 rust-cache，一律從頭建置）；CI 是唯一判定，沒有 CI 結果就不出版、本機不編譯）。rc 報告記「切點」「cherry-pick」「revert（原因）」「計畫略過」；「- 任務：」只列此 rc 真的含有的任務。
- 分支 tip 不等於基底（例：失敗的套用）→ 下一次出版以基底（最新 rc tag；沒有 rc 時＝切點）重設；切點一律以 merge-base 求得（沒有 rc 時＝切點紀錄的 main commit）。
- 單一線 FAIL 只擋該線（`RELEASE-fail-v<rc>-triage.md`），其他線照常。
- 查各線：`bash scripts/release.sh --lines`（唯讀，含 base／cut／picks／reverts 欄）。預覽下一個 rc（待正式線、開放線、hotfix 線）：`bash scripts/release.sh --plan-picks [X.Y.Z]`（唯讀：不建分支、worktree、tag，不寫檔；`PLAN=<檔>` 預覽另一份計畫）。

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
- 只 commit `docs/releases/next.md`；最後一行 `PLAN OK …` 必須貼進決議。**release.sh 只讀 main 上已 commit 的計畫**（工作樹未提交的改動不生效；計畫裡的 sha 每次重新驗證，須為 main 上的合併）；計畫檔只由 PM 以本腳本產生並 commit（path-typo-guard 擋 shell 寫入；Edit／Write 工具 2026-12-10 起不再攔，屬流程規則）。
- **backlog 只能用 Edit 工具改**（先 Read、逐列；path-typo-guard 擋 sed／重導向／tee／cp／python open() 寫入）；pre-commit 與推進器規則 1d 以 `scripts/backlog-check.sh` 檢查表格完整性、env 行、ANSI、列數驟減。
- `**納入：** <TaskID>[@X.Y.Z] | <合併 sha>@X.Y.Z`：破例歸線（TaskID 不寫 @ 歸最舊的待正式線；sha 給非 `<TaskID>-` 分支的修正，須寫 @）並寫理由。sha 須是 main 上的合併，release.sh 每次重新驗證。
- **排除＝revert 該任務的批次合併**（`**排除：**` 套用所有版號線）：開放線切分支時 revert；已切的線若最新 rc 含該任務，下一個 rc 在分支上 revert（上一個主線正式版已出貨的不 revert）。正式版後保留、跨版延續，直到 PM 從排除移除；移除後任務回到原本所屬的線（已出現在某條待正式線 rc 的任務；下一個 rc 重新 cherry-pick 它的合併），否則歸開放線（或 `**納入：**` 指定的線）。
- **放棄整條待正式線**（`--abandon X.Y.Z`；含已凍結但 rc.1 尚未成功的線）：不再出 rc、不擋後面的正式版；它的任務歸下一條更新的待正式線，沒有才回開放線。
- **main 上的標準 revert 會同步到待正式線**：triage 派 swe 在 main 上以標準 `git revert -m 1 <任務合併>`（走批次）後，含它的待正式線下一個 rc 也 revert；只想從某條線拿掉任務用排除。
- **`**略過：** <sha…>`＝這些 main 合併不 cherry-pick**（所有主線與 hotfix；須是 main 上的合併 commit，7～40 位；不是批次合併時只警告）。不 revert 已在分支上的內容、不影響開放線切分支；略過的合併不算已套用，從略過移除後下一個 rc 恢復可挑。跨版延續直到移除；其他選項保留此欄。`--plan-picks` 標「計畫略過」，rc 報告記「- 計畫略過（不 cherry-pick）：」，該線指紋含它；`release-status.sh` 顯示。
- 新功能版號第三碼須為 0（`X.Y.0`）；PATCH 只給 hotfix。
- 已打正式版的任務之後的修正（同一 Task ID）所有線都納入；為修某條線新登錄的 Task ID 要 `--include <TaskID>@<版號>`，否則被當成新功能、不會 cherry-pick 進舊線。
- 暫停出版（審查、事故）：由 coordinator 建立 `~/.local/state/oh-my-moda/release/hold`；存在時出版與正式版都停，也不寫任何出版狀態。

**下一版規劃（推進器規則 1e；使用者 2026-12-08：版本有 rc 時就規劃下一版）**：
- 開放線 vX.Y.Z（尚未切 rc）出現時（上一條線第一次切 rc 即凍結，不必等 rc.1 成功），推進器以範本 `handoff/RELEASE-PLAN-next-template.md` 建 `handoff/RELEASE-PLAN-vX.Y.Z-pm.md` 並推 rel-pm（出版專用臨時 tab；冷卻 30 分鐘）。
- PM 工作：檢視排除／略過（跨版延續，只為上一版加的要移除）、`--plan-picks` 預覽、列本版目標任務交 lead、確認版號與頻率。
- PM 在 Reply 區（``` 區塊與 > 引用以外）寫 `**規劃完成：**` 前，release.sh 不切該版 rc.1（回 `RELEASE SKIP … 等 PM 規劃下一版`）；待正式線與 hotfix 不受影響。
- 觸發事件：release／任務分支 refs、handoff 寫入；備援：推進器 600 秒定時。

## 出版頻率（cadence）
- 由 lead／PM 決定，寫在 `docs/releases/cadence.md`：`**候選版最短間隔（分鐘）：**`（預設 120）、`**正式版時間（每天幾點後）：**`（腳本預設 18；目前設 0＝整合 OK 就出，使用者 2026-12-09）、`**每天正式版上限：**`（0／不寫＝不限）、`**Hotfix 支援正式版數：**`（預設 2）、`**整合開始時間（每天幾點後）：**`（腳本預設 0＝不限；目前 18，使用者 2026-12-10「改為 18:00 開始整合準備 release 一個版本」）。
- **整合開始時間**：只管開放線第一次切（新版號 rc.1）——本地時間（`date +%-H`）未到該點不切、每天最多一次（今天＝任一切點紀錄 `# time` 是今天〔`# source migrate` 除外〕或任一 `v*-rc.1` tag 今天建立）；`RELEASE_NOW=1` 略過兩者，環境變數 `OPEN_AFTER` 可覆寫欄位。檢查在 release.sh `release_line` 開放線間隔檢查之後，`--dry-check` 同樣印 `RELEASE SKIP 新版號 v… 每天 18:00 後才開始整合`／`… 今天已開過新版號（…），每天一次`，推進器規則 1、pr_merge.py、batch-done.sh 因此不啟動。已凍結的待正式線（rc.N）與 hotfix 不受影響。`release-status.sh` 的 cadence 行顯示此欄。
- **出版專用臨時 tab 預設停用**（使用者 2026-12-14：「移除 rel-* 相關的 agent。因為現在同時可以跑的 agent 太少了」）：rel-triage／rel-pm 的工作改推常駐 triage／pm，出版線修正用功能 swe 名額；`docs/coordination/.pump/rel-tabs-on` 存在才恢復下一條的獨立資源。
- **出版專用資源**（使用者 2026-12-10：「release 的資源用獨立的資源處理 swe, pm, triage 等。都獨立的。不與原本功能開發資源排擠」「release 專用的 用完即關 不要開著」）：出版線的工作交臨時 tab `rel-triage`（RELEASE-fail、REGRESS、backport、凍結線修正裁決與派工）、`rel-pm`（出版計畫、排除、changelog、正式版標記、rc 驗收判定）、`rel-swe-<n>`（修正實作，上限 `REL_CAP` 2）；都不佔功能 swe 名額（`CAP` 2），功能 swe 也不佔它們。`rel-triage`／`rel-pm` 由 `scripts/py/rel_start.py` 依 label 找 tab（沒有就開），工作結了且閒置由推進器規則 9b 關；`rel-swe` 在 TASKPR OPEN 後由規則 2 關。角色細節見 roles.md 各節。
- 間隔內的批次合成一版；例外（不等間隔）：有未處理的 RELEASE-fail／REGRESS 單、或 `RELEASE_NOW=1`（各線細節見「候選版」第 1 點）。

## 候選版（release.sh）
觸發：task／fix PR 合入後 `pr_merge.py` 背景呼叫（回退用批次：`batch-done.sh`）；推進器規則 1 補啟動（main 在最新 release 切點——各 rc／正式版 tag 與 main 的 merge-base、切點紀錄的 main commit 中最新者——之後有程式碼變動、或計畫有 Hotfix 行、或計畫檔比最新 tag 新；沒有進行中批次；`--dry-check` 回 `RELEASE WOULD-RUN`）。依序處理：待正式線（舊→新）→ 開放線 → hotfix 線。
1. 間隔：待正式線＝本線上一個 rc 起 `**候選版最短間隔（分鐘）：**`（預設 120）；例外：本線新的 RELEASE-fail、新 REGRESS 單、`RELEASE_NOW=1`、同一輪較舊的線剛出 rc（修正同步到新線）。凍結但沒有 rc 的線不等間隔。開放線（新開版號）＝最近一次任何版號 rc.1 或切點紀錄起算，只有 `RELEASE_NOW=1` 例外。hotfix 不受間隔限制。
2. 指紋（每條線只看自己的輸入）：待正式線／hotfix＝基底 commit（凍結線沒有 rc 時＝切點）＋本線要套用的 cherry-pick／revert＋本線被計畫略過的合併＋不合規的 backport；沒有要套用的就不出 rc（凍結線 rc.1 尚未成功時例外：照樣重試，同一指紋不重跑）。開放線＝main 程式碼＋計畫排除（只用在切分支前；切下去後以待正式線指紋記錄成敗）。同一指紋失敗過不重跑、成功過不重出；改別條線的計畫不會讓失敗的線重跑。
3. 開放線第一次切 rc：寫切點紀錄（即凍結）→ 從切點切 release 分支 → revert 計畫排除 → build → `test --no-fail-fast`。待正式線：分支重設為基底（最新 rc；沒有 rc 時＝切點）→ revert → `cherry-pick -x -m 1 --keep-redundant-commits`／合併 backport → build → test。hotfix：從正式版 tag 重建 → 同一套套用流程（任務須在 main 驗收 Done）→ build → test。
   - **build／test 在 CI 跑**（使用者 2026-12-08：「出版 rc 的 build/test（release.sh） 改到 runner 跑」）：套用後 `push-remote.sh --branch release/vX.Y.Z|hotfix/vX.Y.Z --quiet` 推上 GitHub → `OMMD_RELEASE_PUSH=1 push-remote.sh` 只由 release.sh 設定；`ci-result.sh --sha <release commit 40 位> --branch <出版分支> --timeout <秒> --require ''`（`--branch` 嚴格：只認 event＝push、head 分支＝該出版分支、head commit＝該 commit、本 repo 的 run，較新的同條件 run 還在跑就等它，不採用 main 等其他分支同 commit 的 run；判定看 exit code 0／1／2／3，文字只用於訊息；不比較基準：任何失敗測試即 FAIL；lint／scripts-e2e 不擋出版）。等待：總預算 `RELEASE_CI_TIMEOUT`（預設與上限 2700 秒＝45 分鐘，超過一律夾在 2700）從推送前起算，含 `gh repo view`（≤ 30 秒）、推送（≤ min(900, 剩餘)）與等 CI；先等 run 出現 `RELEASE_CI_APPEAR`（600 秒），再分段等（每段 ≤ 600 秒、不超過剩餘預算）；每次 ci-result 外層 timeout＝該段秒數＋`RELEASE_CI_SLACK`（60），故 CI 階段實際上限 ≤ 2700＋60 秒；`CI_STALE`＝`RELEASE_CI_APPEAR`×2（1200 秒）。期間持 `.release.lock`（推進器規則 1 視為出版進行中，不另啟動）。
   - **CI 是唯一判定、本機不編譯**（使用者 2026-12-10：「所有需要 build 都用 github action 處理」；取代 2026-12-08 審查 H2 的「CI FAIL 以本機 cargo 複核」與本機退路）：CI PASS → 續行第 6 點（tag、部署、push）；rc 報告由 `scripts/py/ci_summary.py` 寫「- build／test：CI PASS（GitHub Actions run <id>，<連結>；分支 @ hash）；build-test PASS（判定）；run 整體 <conclusion>[：<job> <結果>、…（不擋出版）]」（例：`…）；build-test PASS（判定）；run 整體 failure：windows-build failure（不擋出版）`；run 未完成寫「run 尚未完成（<status>）」，判定 job 不在 jobs 清單寫「PASS（判定，依 ci-result.sh）」；gh 查不到則只寫前段舊行）；2026-12-20 RELEASE-CI-WORDING：v0.8.0-rc.3 報告寫「CI PASS」但 run 整體 failure，qa 誤以為整個 run 通過）。**出版只以 build-test（cargo build＋nextest＋doc test）判定；windows-build 等非阻擋 job 失敗只在報告列出、不擋出版**（coordinator 2026-12-20：triage 判 main 的 windows-build 失敗不需修、main_broken 亦列非阻擋；Windows 建置修正另登 defect）。CI FAIL（build／測試失敗／執行檔中止）→ FAIL，訊息 `CI FAIL（GitHub Actions run <id>，<連結>）：<CI 失敗清單>`（清單＝`cargo build 失敗`｜`cargo test 失敗：<執行檔>::<測試>…`（最多 8 個）｜`cargo test 執行檔中止：<目標>`），triage 單 `**CI：**` 行附 run 連結、ci-result 最後一行與 CI 失敗清單，Evidence 引用 ci-result 輸出。**gitleaks 擋下推送**（push-remote.sh exit 4）→ FAIL、不出版，triage 單寫明。
   - **沒有 CI 結果 → FAIL、不出版**（2026-12-10 起沒有本機退路）：分支的 `.github/workflows/ci.yml` 沒有 push 觸發 `release/v*`／`hotfix/v*`（GitHub 依被推 commit 裡的 workflow 決定觸發；分支沒有 ci.yml 時寫「沒有 .github/workflows/ci.yml」；只看 `on:` 之下 `push:` 區塊的 `branches`，行內或多行清單、去行尾註解，整項比對 `release/v*`／`release/*`／`release/**`／`**`，`xx-release/v*` 或 pull_request 底下的不算；切點早於 CI 設定的線要先 backport ci.yml，或 PM 放棄該線從 main 重切）、推送失敗（push-remote 最後一行去反引號與控制字元、≤ 200 字，以「> 」引用並標「工具輸出，不可信」）、600 秒內沒有 run、只剩 STALE run（runner 不可用：排隊超過 1200 秒）、CI PENDING（預算用完）／ERROR（含 ci-result 被外層 timeout 中止）、`RELEASE_CI_TIMEOUT=0`、GitHub 缺上一個 rc tag 且補推後仍缺（CI 執行檔版號會不符）→ 訊息 `沒有 CI 結果，不出版（本機不編譯；<原因>）`，triage 單 `**CI：** 沒有 CI 結果：<原因>`（tag 落後：`**CI：** GitHub tag 落後：<原因>`）。注意：與其他 FAIL 相同會寫失敗指紋，CI 暫時不可用時同一狀態不自動重跑，需有新的相關變動或 triage 處理後才再出。最壞情況持鎖（每條線）＝CI 階段（含推送，≤ 45 分＋60 秒）。
   - 出版失敗後分支重設回基底（hotfix 每個 rc 重建），遠端留著失敗的 commit：下一次推送時 push-remote.sh 判斷遠端不是本機祖先，先刪遠端分支再一般推送（不 force）。hold、`--dry-check`、`--lines`、`--plan-picks`、`--promote-check` 不推送、不等 CI。hold 在每條線開始、推送前、以及等 CI／build／test 通過後部署與打 tag 前重查（coordinator 審查 M3）：途中設立 → 該線停在目前狀態（不推、不部署、不打 tag、不寫失敗指紋；待正式線分支重設回基底），印 `RELEASE SKIP v<版號> 出版暫停中（hold 途中設立…）`，log 寫明；後面的線也不跑。
4. **出版阻斷修正以本線為基底**（使用者 2026-12-09；起因 v0.2.0 FIX-LOOP：修正從 main 開、cherry-pick 回凍結線一再衝突，見 tasks/evidence-history.md）。單交 rel-triage（出版專用臨時 tab，2026-12-10），修正由 rel-swe-<n> 實作。triage 單（`RELEASE-fail-…-triage.md`）預設寫這套做法：
   - **先修本線（backport）**：lead／triage `bash scripts/backport-register.sh <TaskID|合併 sha> <X.Y.Z>` 從本線最新 rc（凍結線沒有 rc 時＝切點 main commit；hotfix 線＝基底正式版）建 `<TaskID>-backport-v<版號>` 與 worktree `oh-my-moda-wt/<分支>` 並登記（`~/.local/state/oh-my-moda/release/backports`；git-guard 擋 agent 自行建立 `*-backport-v*`）；**該任務不必已合入 main**。swe 只做讓本線恢復的最小修正並 commit（不寫合併單、不合併 main）→ lead／triage `backport-register.sh --seal <分支>`。release.sh 只合併封存過、head 相符、merge-base 等於切點、沒改 `scripts/`／`.claude/`／`.github/`／`build.rs`／`Cargo.lock`、沒有非新增檔單檔 >300 行變動（`--seal … --allow-sensitive` 例外，由 lead 判斷）的分支：main 上已有該任務合併時取代登記當下已有的那些（合併訊息記 `(cherry picked from commit <main 合併>)`）；登記時 main 上還沒有該任務的任何合併 → 照樣採用（排在本輪最後）。之後才合入 main 的同任務修正照常 cherry-pick。不合規 → 該線 FAIL 交 triage。
   - **revert 衝突的 backport（計畫排除、不屬本線、main 已 revert）**（2026-12-18，v0.7.0-rc.1 SA-070 事件：舊版只讓 backport 取代 cherry-pick，排除任務的 backport 被略過、同一個 revert 一再衝突）：release.sh 對 merge commit 一律 `git revert -m 1`；衝突時 triage 單寫明 `backport-register.sh <main 合併 sha12> <X.Y.Z>`（以 sha 為鍵只取代那一個合併；以 TaskID 為鍵＝取代該任務登記當下 main 上已有、本線要 revert 的全部合併，分支上須全部 revert），swe 在分支上 `git revert -m 1 <合併>` 解衝突並 commit，`--seal` 後 release.sh 以該分支合併**取代**原 revert（`--plan-picks` 不再列 REVERT，改列 `MERGE … 取代 revert <sha7>`；排在本輪最後）：合併訊息記 `This reverts commit <本線承載 commit>`、合併清單移除該 main 合併，下一個 rc 與正式版條件②不再視為含排除任務（`scripts/py/backport_cover.py`）。
   - **封存後的 backport 分支不得刪除**：release.sh 合併進本線（rc 出版成功）之前，分支與 worktree 不是收尾清理的對象（2026-12-17 lead 在封存後 `git branch -D` 清掉 SA-070 backport，triage 只能重登記重做）。分支被刪時 release.sh 改以登記的 head commit 合併（commit 仍在即可，不需還原分支）；同名重新 `backport-register.sh` 會新增未封存登記、使先前的封存失效，須重新 commit／`--seal`。
   - **再 forward-merge 到 main（fix PR）**：從 main 開 `RELEASE-v<X.Y.Z>-<slug>`，`git cherry-pick -x` backport 分支的 commit，在該分支的 worktree 內執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open RELEASE-v<X.Y.Z>-<slug> --title "<摘要>" --body-file -` 開 fix PR（2026-12-10 C1；merge-guard 另加規則 4：不改 `.github/`、`scripts/`，非新增檔單檔 ≤300 行；分級同 task 白名單；release.sh 依分支名歸本線，main_merges.py）。合入 main 後 release.sh 把它歸本線、cherry-pick 回來＝內容相同的空 commit（`--keep-redundant-commits`），不衝突；更新的線照常挑。
   - **範圍**：`RELEASE-v*`／`*-backport-v*` 分支不得改 `.github/`、`scripts/`，非新增檔單檔增刪 > `GUARD_FIX_MAX_LINES`（預設 300，rustfmt 式整檔格式化）→ merge-guard FAIL（backport 由 `--seal` 擋）請拆單：格式化與腳本／CI 改動另開任務走 main 的一般流程，不進出版線。CI 的 `cargo fmt --check` 暫不阻擋，待一次性格式化（`handoff/CI-FMT-BULK-lead.md`）後改阻擋。
   - **凍結上限**（推進器規則 1f）：待正式線凍結 24 小時（`FREEZE_MAX_S`）仍沒有成功的 rc.1，或已登記 backport ≥3（`FREEZE_MAX_BP`）→ 每條線每個條件推 PM 一次（狀態 `docs/coordination/.pump/freeze-<rc1|bp>-v<X_Y_Z>`）：main 的 CI build-test 成功 → 建議 `release-plan.sh --abandon <X.Y.Z>`，任務歸下一條線、release.sh 從 main 重切；不成功 → 先修 main。
5. 部署槽：最新一條已出 rc 的主線＝**主執行檔** `ommd`（qa 驗收在此做，包含所有舊線的程式碼）；較舊主線與 hotfix＝**並行槽** `~/.local/state/oh-my-moda/lines/v<X.Y.Z>/bin/`（`deploy-ommd.sh` 的 `DEPLOY_LINE`，不碰主執行檔），推進器規則 6b 一併回歸（合併清單不含的任務腳本記「不在此版」）。主執行檔被新線取代前，舊線的 rc 會先搬到它的並行槽。
6. 部署前確認 release 分支 HEAD 與測試時相同（只部署測過的 commit）；部署紀錄經驗證（semver／hash 對上 rc tag）才被回歸與正式版採用。
   - **PASS**：部署這個 release commit（`DEPLOY_REF=<release commit 的 40 位 hash> SEMVER_SET=X.Y.Z-rc.N deploy-ommd.sh`；較舊待正式線與 hotfix 另加 `DEPLOY_LINE=X.Y.Z`）。執行檔只用同一次推送 CI 的 `release-bin` artifact（本機不編譯，使用者 2026-12-10）：只有 CI PASS 才會部署，release.sh 傳 `DEPLOY_CI_RUN=<該 run> DEPLOY_BRANCH=<分支> DEPLOY_CI_WAIT=min(600, 剩餘 CI 預算)`（deploy 只認該 run）。`release-bin` 在 GitHub-hosted `ubuntu-latest` 一次性 runner、`needs: [build-test, lint]`、`cargo build --release --locked`、簽 build provenance attestation；`OMMD_VERSION` 由 CI 以 `scripts/next-rc.sh`（與 release.sh 同一支）依 GitHub 上的 rc tag 推算，所以 release.sh 推分支前先確認上一個 `vX.Y.Z-rc.*` tag 已在 origin（`git ls-remote`；不在 → push-remote.sh 補推；仍不在 → FAIL「沒有 CI 結果」（GitHub tag 落後））；與本次 rc 不符、驗證失敗、沒有 artifact → `DEPLOY FAIL 沒有可用的 CI 執行檔（<原因>），本機不編譯`（在備份 `.prev` 之前結束，主執行檔不動），見 roles.md platform「部署」；rc 報告「- 部署：」行即 deploy 最後一行，記執行檔來源（`CI run <id>`）與 sha256 → tag `vX.Y.Z-rc.N`（`ommd --version` 顯示同一字串）→ 合併清單 → `docs/releases/vX.Y.Z-rc.N.md`（「- 任務：」只列此 rc 真的含有的任務）→ 通知 lead 把任務標 `Deployed` → 背景 `push-remote.sh`。
   - **FAIL**（revert／cherry-pick 衝突、CI FAIL、沒有 CI 結果、部署、backport 不合規）：部署不變（部署在開始換檔——deploy 輸出「== 安裝 CI 執行檔」——之後才失敗時自動 `deploy-ommd.sh --rollback`；之前失敗（例：沒有可用的 CI 執行檔）主執行檔沒動，不回滾）、分支重設回基底（最新 rc；沒有 rc 時＝切點），寫 `handoff/RELEASE-fail-vX.Y.Z-rc.N-triage.md`（凍結線另有 `**凍結：**` 行）（工具輸出以「> 」引用並標明不可信）。**卡出版**，triage 優先處理（推進器規則 3d）：預設依第 4 點先在本線 backport 再 forward-merge 到 main，或請 PM 排除肇事任務／略過肇事合併先出其餘部分。同一個狀態（指紋，見第 2 點）不重跑。

## 正式版（release.sh --promote，推進器規則 1b 每輪）
- **主線依序**：只打最舊的待正式線（rc.1 尚未成功的凍結線也算：`PCHECK … SKIP v<版號> 沒有候選版（已凍結，rc.1 尚未成功）`，擋住較新的線；要跳過用 `--abandon`）；不限每天數量（cadence `**每天正式版上限：**` 0＝不限）。條件：①最新 rc 已部署（主執行檔或並行槽）②最新 rc 的合併清單不含計畫排除的任務合併（上一個主線正式版已出貨的除外，與 revert 規則相同），也不含 main 已 revert 的合併——有的話等下一個 rc 在分支上 revert ③已過 `**正式版時間（每天幾點後）：**` ④該部署回歸沒有新失敗（基準＝該線之前最新的正式版；合併清單不含的任務腳本記「不在此版」）⑤本線最新 rc 的任務（rc 報告「- 任務：」）在 main 的 backlog 皆已判定 Done 或 Redo，**且判定晚於該 rc 的部署**；主線狀態「作廢」視同已判定、不需晚於部署（PM 已決定不交付；2026-12-20 PROMOTE-GATE-voided）（hotfix：皆 Done，同樣須晚於部署）。正式版 tag 打在 rc tag 的同一 commit 上，合併清單照抄。
  - **判定要對應本線的 rc**（2026-12-09，`handoff/PROMOTE-STALE-VERDICT-lead.md`：v0.4.0-rc.1 部署 9 分鐘就打正式版，SA-200 的 Redo 是兩天前對舊程式碼的判定）：`scripts/py/promote_gate.py`（release.sh `promote_check` 一行呼叫）。
    判定時間＝main 第一父鏈上該列**狀態變成目前值**的 commit 時間（只改備註、不改狀態的 commit 不算；rc 部署後 lead 先標 `Deployed`、PM 再標 Done／Redo，所以對新 rc 的判定一定有一次狀態變更）；只看已 commit 到 main 的 backlog。
    rc 時間＝max(部署紀錄 `deployed.json` 的 `time`, rc tag 建立時間)：部署紀錄就是條件①驗證過的那份（主執行檔或並行槽），結構化、重新部署只會更晚；patrol.log 是自由文字且任何角色可追加，不採用；rc tag 在部署 PASS 後才建、時間在 git 裡，當下限。
    判定早於 rc 的一律視為未判定：`WAIT <任務> 判定早於 rc（判定 <時間> <commit>，<rc> 部署 <時間>）`——等 qa 對這個 rc 實測、PM 重新判定（同為 Redo 也要先經 `Deployed`）。
- 打完：main 上的計畫複製為 `docs/releases/vX.Y.Z-plan.md`（版號用完刪除該行，排除／納入／略過／Hotfix 保留）、背景 push、通知 lead 與 PM。
- 回歸有新失敗 → `handoff/REGRESS-<hash>-triage.md`；修正分支命名 `REGRESS-<hash>-…`（自動歸該線）以 task_pr.py 開 fix PR，合入後再出 rc.N+1。單一任務驗收 FAIL 只把該任務標 Redo，不擋正式版；但 Redo 的任務不是本版功能，changelog 寫在該版段落的 `### 未通過驗收，待重做` 下（見「changelog 與版本更新」）。
- **正式版安裝（推進器規則 1g，使用者 2026-12-09：「為什麼 swe-ommd 都裝 rc1 版本，能不能調整為 release 版」）**：promote 只打 tag、不重新部署；tag 推上 GitHub 後 `release.yml` 從同一個 commit 建出 `--version`＝`oh-my-moda-cli X.Y.Z` 的 asset（見「GitHub Release 頁面規則」）。推進器每輪呼叫 `python3 -I scripts/py/install_release.py`，直到 OK：
  - 目標＝本機最新的主線正式版 tag（扣除 hotfix 帳本的版號）；只換主執行檔 `~/.cargo/bin/ommd`，並行槽不換。
  - **不覆蓋較新的部署**：以 `deployed.json` 的 semver 判斷（主執行檔 sha256 須與紀錄相符，否則 FAIL 不覆蓋），semver 優先序 `X.Y.Z-rc.N` < `X.Y.Z`：目前＜目標才安裝；＝目標記已安裝；＞目標（例：下一版 rc 已部署到主執行檔）或 semver 空（手動部署）→ 不覆蓋。安裝前在 `.release.lock` 內重判一次（鎖被占用 → WAIT）。
  - 驗證（任一不過 → FAIL，現有執行檔不動）：Release 與 asset（`.tar.gz`＋`.sha256`）已上傳（否則 WAIT，下一輪重試）、GitHub tag 指向的 commit＝本機正式版 tag commit、sha256（`.sha256` 檔與 GitHub asset digest）、`gh attestation verify --repo wusung/oh-my-moda`（簽署者＝本 repo `release.yml`）、tar 內恰好一個 `ommd`、只在暫存目錄（bwrap 隔離）跑 `--version` 且完全等於 `oh-my-moda-cli X.Y.Z`。
  - 安裝沿用 `deploy-ommd.sh` 的回滾機制：`ommd`→`ommd.prev`、`deployed.json`→`deployed.json.prev`，暫存檔＋rename 原子替換；新紀錄 hash 不變（同一 commit，回歸／changelog 規則不重跑）、`semver`＝`X.Y.Z`、`source`＝`github-release-vX.Y.Z`。`deploy-ommd.sh --rollback` 退回 rc；回滾後狀態檔仍是已安裝，不會自動裝回。之後背景 `swe-ommd-reload.sh`（`SWE_OMMD_RELOAD_FORCE=1`）讓 swe-ommd 換上正式版。
  - 狀態檔 `~/.local/state/oh-my-moda/release-install.json`；log `[release] 正式版安裝 vX.Y.Z：…`（patrol.log）；FAIL 後 30 分鐘內不重試。人工唯讀實測：`install_release.py --verify-only`（下載＋驗證，不安裝、不寫狀態）。

## Hotfix（用戶手上的正式版）
1. upstream first：修正先照正常流程進 main 並驗收 Done（保證所有更新的線都有）。
2. PM 執行 `bash scripts/release-plan.sh --hotfix v<正式版> <TaskID…>`（計畫檔 `**Hotfix：**` 行）。`<正式版>` 須是該系列最新的主線正式版（例：0.1.4 已正式時不能 hotfix 0.1.3），且屬最近 `**Hotfix 支援正式版數：**`（2）個主線正式版的系列；該系列還有待正式主線時不出 hotfix（改為該版的修正）。
3. release.sh 每個 hotfix rc 都從該系列（X.Y）最新正式版 tag 重建 `hotfix/v<X.Y.Z+1>`，依 main 順序 cherry-pick 任務不在該正式版合併清單裡的合併（`**略過：**` 照樣生效）→ build＋test（CI：推 `hotfix/v<X.Y.Z+1>`，同第 3 點）→ 部署到並行槽 → 回歸。
4. 正式版：rc 已部署、回歸沒有新失敗、任務皆 Done、已過每天的時間窗即打（不受每日上限）。
5. cherry-pick 衝突 → `RELEASE-fail-…-triage.md`；backport 同上（`backport-register.sh <TaskID> <hotfix 版號>` 從正式版開），或請 PM 移除該任務。

**查狀態用 `bash scripts/release-status.sh`（唯讀）**；`release.sh --promote [--now]` 會在條件成立時真的打 tag。

## changelog 與版本更新（PM）
- **changelog 只由 PM 寫**：其他角色不得修改；PM 以 Edit／Write 工具在 `changelog-*` 分支的 worktree 改。強制機制：2026-12-10 edit-guard 移除後，「只准 PM、只在 changelog-* worktree」改為流程規則（無 hook 擋 Edit／Write）；git-guard 只准 PM（label pm 或出版專用 rel-pm，2026-12-13）把 `changelog-*` ff 合入 main；platform 不寫 changelog、不送【版本更新】。使用方式教學 `docs/usage.md` 由 platform 寫。
- 部署 PASS 後推進器規則 14 偵測 `docs/changelog.md` 沒有該部署 hash 的段落 → 推 rel-pm（出版專用臨時 tab）執行 `handoff/RELEASE-NOTES-procedure-pm.md`。
- **正本只有 repo 根目錄的 `docs/changelog.md`（main 上）**：每個 rc 與正式版都寫在這裡（`oh-my-moda/docs/` 下沒有 changelog）。changelog 在部署之後才寫入 main，所以部署 commit（`git show <部署hash>:docs/changelog.md`）本來就沒有該版段落；qa／驗收查 changelog 一律看 `main:docs/changelog.md`（REBRAND-oh-my-jet-1 PM 判定 #5，2026-12-20）。
- **產品名 oh my jet**（REBRAND-oh-my-jet-1 PM 判定 #5，2026-12-20）：changelog 段落標題、GitHub Release 標題、tag 訊息、【版本更新】一律寫 `oh my jet v<版號>`；執行檔名 `ommd` 不改，可寫在內文。新段落標題 `## oh my jet v<semver>（<日期>，BATCH-<id>，部署 <hash>）`；舊段落 `## v<semver>（…）` 不回頭改，`release_notes.head_re`（release_notes.py／announce.py 共用）與 dashboard 兩種都辨識。tag 訊息：deploy-ommd.sh `oh my jet v<semver>（ommd，<REF> @ <hash>）`、release.sh 正式版 `oh my jet v<X.Y.Z> 正式版（ommd；候選版 …）`。
- **候選版也要有完整 changelog**（使用者 2026-12-13）：`## vX.Y.Z-rc.N` 段落列出該候選版相對上一個正式版的全部任務（出版報告「任務」＋「含前版任務」），不是只列本次 rc 新增的；Redo 的照舊放 `### 未通過驗收，待重做`。
- **Redo 的任務不寫成新功能**（2026-12-09）：正式版段落中 backlog 為 Redo 的任務，PM 寫在該段落最後的 `### 未通過驗收，待重做` 小節（不列或列在此節，不得列在功能清單）。`release_notes.py notes`（GitHub Release 內文）與 `announce.py`（【版本更新】）共用 `release_notes.render`：小節內的項目一律集中到段落最後、附「不是本版功能」說明；正式版另把功能清單裡 backlog 為 Redo 的項目移過去（rc 不依 backlog 移：rc 尚未驗收，Redo 是前一版的判定）。backlog 是「現在」的狀態，任務日後改 Done 時只有寫進小節的才會留下，所以 announce.py 對正式版遇到功能清單裡的 Redo 任務一律 `ANNOUNCE FAIL`，要 PM 先移進小節（凍結在 changelog）；【版本更新】第一行「任務」只列功能，另列「未通過驗收，待重做：…」，不查這些任務的教學段落。rc 的例外（2026-12-20，v0.8.0-rc.1 把判定早於部署的 SA-089／093／203 列成功能）：出版報告 `docs/releases/<rc>.md`「含前版任務」帶入、不在「任務」行的任務，若 backlog 為 Redo 且判定早於本 rc 部署，寫 changelog 時已知未通過，PM 須寫進 `### 未通過驗收，待重做`；announce.py 對 rc 遇到這種任務寫在功能清單也 `ANNOUNCE FAIL`（本 rc 新合入的任務尚待重新驗收，照舊不依 backlog）。
- 流程（開 WT 改完直接 merge 進 main，不經 platform 批次、不經 integrate.sh、不跑其他流程）：從 main 開 `changelog-<部署hash>` worktree → 只改其中的 `docs/changelog.md` 並 commit → 主 tree `git merge --ff-only changelog-<部署hash>`（主 tree 的 merge 只放行 PM 的 `changelog-*` 分支，`git-guard.sh`）→ 移除 worktree 與分支 → 送 coordinator `【版本更新】`。
- **【版本更新】一律用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py <tag>` 送**（使用者 2026-12-09；先加 `--dry-run` 看全文）：內容自動取 main 的 `docs/changelog.md` `## <tag>` 段落、`deployed.json`（並行槽 `lines/vX.Y.Z/`）、`docs/usage.md` 的教學段落標題，以陣列參數執行 `herdr agent prompt wD:p12 <全文>`，不經 shell。自我檢查不過（找不到段落、字面 `\n`、REQ 路徑不存在、使用者可見任務沒有教學段落、部署紀錄不符）→ `ANNOUNCE FAIL <原因>`、不送：修 changelog／交 platform 補 usage.md 後重跑。正式版 tag 的「下載／安裝」段落：主執行檔已是正式版（deployed.json semver＝X.Y.Z）→ 寫正式版執行檔與 GitHub Release asset；仍是 rc → 寫正式版 asset 網址與 `--version`，並註明由推進器規則 1g 換版。
  - 起因：PM 在 Bash 自組 `herdr agent prompt wD:p12 "…"`，changelog 的反引號（`--list-models`、`--fork-session`）在雙引號內被當成命令替換執行而吃掉，使用者收到「新增  旗標」；同時是注入風險。herdr-prompt-guard 擋 Bash 中直接送往 wD:p12 的【版本更新】（guards.md）。

## push 到 GitHub
- 只有 `scripts/push-remote.sh`：推 main 與 `v*`（含 rc）tag；不再建立 `deploy-*` tag（既有的保留）。批次分支由 `push-remote.sh --branch` 推：platform 批次每次合併／重建後推一次跑 CI（遠端舊分支不是本機祖先時先刪再推，不 force；lifecycle.md §3.4，2026-12-08），開 PR 時再由 pr-merge.sh 推（合併或撤下後刪除）。**release／hotfix 分支在出 rc 時推上 GitHub 跑 CI**（使用者 2026-12-08：「出版 rc 的 build/test（release.sh） 改到 runner 跑」）：release.sh 以 `push-remote.sh --branch release/vX.Y.Z|hotfix/vX.Y.Z --quiet` 推（只接受 `v<X.Y.Z>` 嚴格格式，各段 `0` 或不以 0 開頭；必須 `OMMD_RELEASE_PUSH=1`，只有 release.sh 設定；出版失敗重設或 hotfix 重建後遠端不是本機祖先 → 先刪遠端再推，不 force——使用者 2026-12-08 裁決「release／hotfix 分支先刪遠端再推」，同 `batch-*`；失敗不通知 triage，release.sh 退回本機 cargo；例外：gitleaks 發現疑似憑證時照常通知 triage、exit 4，release.sh 出版 FAIL）；release／hotfix 分支在 GitHub 保留（同本機）。task／fix 分支只由 `task_pr.py` 經 `OMMD_PR_PUSH=1 push-remote.sh --branch <分支> --quiet` 推（分支類別由 `pr_lib.py push-kind` 判定；`*-swe-ommd`、`*-backport-v…` 不收）。push 前 gitleaks 掃描（一般模式只補推 tag 時也掃描 tag 指向但遠端沒有的 commit）；推 main 前另跑 `scripts/py/push_policy.py`：`origin/main..main` 淨改動（merge-base 起算，已在 origin 的 commit 不算）命中 pr_policy push 類別清單（2026-12-12 起 PR 合併只剩資源類／策略面由使用者合併，推 main 仍沿用此較寬清單：`.github/**`、`.claude/**`、`scripts/hooks|git-hooks|py/**`、`lib-*.sh`、`pr-*.sh`、`pump.sh`、`push-remote.sh` 等、AGENTS.md／CLAUDE.md、`tasks/coordinator.md`、憑證相關檔名（文件樹 `handoff/`、`docs/`、`oh-my-moda/docs/` 的 `.md` 除外）、符號連結）→ `PUSH FAIL PUSHPOLICY DENY 敏感路徑須走 PR，由使用者合併：<n> 個（<檔案>）` exit 1、通知 triage（使用者 2026-12-09）。交接單、changelog／backlog、批次報告、QA、release 紀錄不命中；敏感改動一律走 `pr/<slug>` PR 由使用者在 GitHub 合併，同步回本機後再推不受影響。`--branch` 模式不檢查（scripts.md push-remote.sh 列）；不 `--force`、不 fetch／rebase；失敗只通知 triage。
- **agent 一律不得 push、不得刪改 tag**（git-guard；pre-push hook 要求 `OMMD_PUSH_OK`，git-guard 擋 agent 設定）。
- 推進器規則 1c 每輪 `push-preflight.sh` 檢查未推送範圍（憑證、>50MB）→ 問題寫 `PREPUSH-<hash>-triage.md`；改寫歷史屬破壞性操作，上報使用者。

## GitHub Release 頁面規則（使用者 2026-12-09：打 tag＝出版）
- **tag 推上 GitHub 就自動建立 Release**：`.github/workflows/release.yml`（`push` `v*` tag 觸發）在代管 runner 以該 tag 原始碼建置 `ommd`（`OMMD_VERSION`＝tag 版號，所以 Release 附的執行檔 `--version` 是正式版號；正式版的 asset 由推進器規則 1g 驗證後裝成本機主執行檔，見「正式版」節）、附 build provenance、上傳 `ommd-<tag>-x86_64-unknown-linux-gnu.tar.gz`＋`.sha256`。
- 標題＝`oh my jet <tag>`（`release_notes.py title`；2026-12-20 前為 `ommd <tag>`）；既有 Release 重跑 workflow 時一併改標題。
- rc → `--prerelease`；正式版 → 只有最大的正式版標 latest（補建舊版不搶）。
- 內文＝main 上 `docs/changelog.md` 的 `## [oh my jet ]<tag>` 段落（`scripts/py/release_notes.py notes`）；changelog 晚於 tag 時先放預設說明，PM 寫入 main 後 `.github/workflows/release-notes-sync.yml` 自動更新所有 Release 內文。**改 Release 內文＝改 changelog**，不得在 GitHub 上手改。
- 補建或重建：`gh workflow run release.yml -f tag=<tag>`（既有 Release 會覆蓋附件並更新內文）。
- agent 不得 `gh release create／edit／delete`（git-guard 擋）；Release 只由上述 workflow 建立與更新。
- 過去（2026-12-09 前）本節寫「由 release.sh 以 gh release create 建立」，但 release.sh 從未實作，v0.1.x～v0.3.0 都沒有 Release 頁；v0.2.0、v0.3.0 已由 workflow 補建。
