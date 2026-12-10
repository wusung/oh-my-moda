# 自動化（watchdog 與推進器）

本檔為自動化規則正本（原 AGENTS.md 產品原則「事件觸發為主、loop 備援」、§6 watchdog 與推進器規則）。

## 監看原則（原 產品原則：事件觸發為主）
要持續看資訊時：**事件觸發為主、loop 備援，不得只用 loop**。適用所有腳本、hooks 與各角色的監看／等待。
- **主路徑用事件**：herdr `events.subscribe`（agent 狀態、tab／pane 增減）、`herdr agent wait`／`herdr pane wait-output`、herdr `pane.output_matched`、inotify（`inotifywait` 監看檔案與 git refs）。事件只負責「觸發」，處理邏輯以事實核對為準（事件可能遺漏或重複，處理須冪等）。
- **備援 loop**：間隔長（≥ 5 分鐘，例：推進器 `PUMP_FALLBACK`、巡邏 `PATROL_INTERVAL` 600 秒），只補事件漏掉的情況與時間型規則（逾時、冷卻）；不得用短間隔 `sleep` 輪詢取代事件。
- **新增監看功能**：交付須寫明「觸發事件」與「備援間隔」兩項；只有 loop、沒有事件來源的設計退回修改（確實沒有事件可用時，在設計中寫明原因）。
- **現行實作**：`scripts/coordinator-watch.sh`（event-watch herdr／files → pump；600 秒定時備援；patrol 600 秒安全網）。

## watchdog（tab `watchdog`，`scripts/coordinator-watch.sh` 前景常駐）
| 層 | 腳本 | 觸發 |
|---|---|---|
| 事件來源 | event-watch.sh | herdr `events.subscribe`（agent idle／done／blocked、tab 增減）、inotify（release／任務／批次分支 refs、handoff） → 呼叫 pump |
| 1 | watch-files.sh | inotify：做完但忘了通知下一棒 |
| 1.5 | watch-errors.sh | **目前未啟用**（coordinator-watch.sh 未啟動） |
| 2 | watch-idle.sh | **目前未啟用**，由 patrol.sh 代為提示閒置角色；sa 一律排除（`watch-idle.sh sa` 直接結束），sa 的閒置推送只由推進器規則 5 節流 |
| 3 | patrol.sh | 安全網輪詢（600 秒） |
| 5 | pump.sh | 事實驅動推進器（事件觸發＋600 秒備援）。coordinator-watch.sh `pump_once` 單一執行（`$COORD/.pump.lock`，鎖由 watchdog 以 fd 持有、pump.sh 與其背景子孫不繼承）：拿不到鎖記「pump 略過（上一輪執行中）」，只有 pump.sh exit≠0 才記「pump 執行失敗（exit <碼>）」（2026-12-09；測試 `tests/coordinator-watch-test.sh`） |
| — | quota-watch.sh、bypass-guard.sh、ommd-agent-report.sh | 額度、權限模式、ommd 狀態事件化 |

紀錄：`docs/coordination/patrol.log`。重啟 watchdog 需在該 tab 前景重跑 `coordinator-watch.sh`（coordinator 負責）。

## 推進器規則（`scripts/pump.sh`）
| 規則 | 條件 → 動作 |
|---|---|
| 2 | swe-N（含出版專用 rel-swe-N）以 task_pr.py 開出 task／fix PR（PR 紀錄 `handoff/<ID>-merge-platform.md`）或完成 → 立即關 tab |
| 出版專用 | （使用者 2026-12-10：出版資源獨立、用完即關）推送對象 `rel-triage`／`rel-pm` 是 tab label 不是 pane：`push` 改呼叫 `scripts/py/rel_start.py push <label> --msg …`——tab 已存在且 idle／done 就推、忙碌不送（冷卻不記，下一輪再推）；不存在就開 tab（cwd 主 tree、`moda`）再推。冷卻 key 與一般 push 相同。release.sh FAIL（RELEASE-fail 單）與正式版通知 PM 改以背景 `rel_start.py` 推 rel-triage／rel-pm |
| 10 | 無批次＋有合併單（最舊 ≥10 分或沒有 swe 在做）→ 寫 `BATCH-<id>-platform.md` 推 platform；verify-fail（實作缺陷）→ `swe-fix-start.sh` 開新 dev-N；`docs/coordination/.pump/hold-batch` 存在時不開新批次，只記 log（使用者 2026-12-09：改每任務 PR 流程前暫停本機合併）。PR-PER-TASK 上線後批次流程停用，`hold-batch` **常駐保留**作回退手段：刪除即回到批次流程（lifecycle.md §3.0.1） |
| 1 | （main 在最新 release 切點——各 rc／正式版 tag 與 main 的 merge-base、切點紀錄的 main commit 中最新者——之後有程式碼變動，或計畫有 Hotfix 行、或計畫檔比最新 tag 新）、沒有批次、沒有收尾中合併單（或已等 >3600 秒）、`--dry-check` 回 WOULD-RUN → 背景 `release.sh`（各版號線依序）。release.sh 執行期間持 `.release.lock`（含推 release 分支、等 CI：總預算 ≤ 2700 秒從推送前起算＋每次 ci-result 外層緩衝 60 秒，先等 run 出現 600 秒；CI FAIL 以本機 cargo 複核，逾時／ERROR／STALE 退回本機 cargo build／test ≤ 70 分），本規則以 `flock -n` 判定出版進行中、不另啟動也不中止；沒有任何逾時規則會中止 release.sh（規則 10 逾時只看 `ci-result.sh --sha batch-<id>`，release.sh 等 CI 用 commit hash＋`--branch` 出版分支，不互相干擾）。release.sh 等 CI 是時間有上限的 ci-result.sh 輪詢（GitHub 端無本機事件，同規則 10b） |
| 1b | 每輪 `release.sh --promote`（條件見 release.md） |
| 1g | 正式版安裝（使用者 2026-12-09）：每輪一行呼叫 `python3 -I scripts/py/install_release.py --root $ROOT`，把主執行檔換成 GitHub Release 的正式版 asset，直到 OK（狀態檔 `~/.local/state/oh-my-moda/release-install.json` 記已處理的版號，之後不連網）。asset 未建好、出版鎖被占用 → WAIT 下一輪重試；主執行檔已是較新的 rc 或手動部署 → 不覆蓋；驗證失敗 → FAIL、30 分鐘冷卻。判斷規則與驗證見 release.md「正式版」；測試 `tests/test_install_release.py` |
| 1c | `push-preflight.sh`（未推送範圍：憑證、大檔） |
| 1d | `backlog-check.sh`（working copy 損壞 → 推 PM） |
| 1 補充 | 新版號（開放線第一次切）受 cadence `**整合開始時間（每天幾點後）：**` 管：未到該點或今天已開過新版號 → `--dry-check` 回 `RELEASE SKIP 新版號 …`，本規則不啟動（release.md「整合開始時間」） |
| 1e | 下一版規劃：開放線 vX.Y.Z 出現（`release.sh --lines` 的 `open=`；上一條線第一次切 rc 寫切點紀錄即凍結，不必等 rc.1 成功；範本 `{{LASTRC}}` 有凍結線時填「凍結線 v<X>（切點 <7 碼>，rc.1 尚未成功；最新 rc tag …）」）→ 建 `handoff/RELEASE-PLAN-vX.Y.Z-pm.md` 推 rel-pm；Reply 有 `**規劃完成：**` 前 release.sh 不切該版 rc.1 |
| 1f | 凍結上限（使用者 2026-12-09）：待正式線（`release.sh --lines` 的 `LINE … mainline`）凍結超過 `FREEZE_MAX_S`（24 小時）仍 `rc1=pending`，或已登記 backport ≥ `FREEZE_MAX_BP`（3）→ 每條線每個條件推 rel-pm 一次（`lib-release.sh freeze_limit_pump`；狀態 `$COORD/.pump/freeze-<rc1|bp>-v<X_Y_Z>`；rel-pm 忙碌時不推不記）。訊息依 `ci-result.sh --sha main --timeout 0 --require ''`：`CI PASS` → 建議 `release-plan.sh --abandon <X.Y.Z>` 從 main 重切；否則先修 main。觸發事件：同 1e；備援：600 秒定時。測試 `tests/pump-blocker-test.sh` F 段 |
| 3 | 有 Redo 且沒人在做 → `swe-redo-start.sh`；lead 派 Pending |
| 3c | `*-triage.md` Reply 空白 → 推 triage；`RELEASE-fail-*`／`REGRESS-*` 推 rel-triage（出版專用臨時 tab，沒有就開）；verify-fail 自動開 dev-N 失敗時，Task ID 為 `RELEASE-v*`／`REGRESS-*`／`*-backport-*` 也推 rel-triage |
| 3d | RELEASE-fail／INTEGRATE-fail／DEVELOP-TEST-fail（各取最新一張）／BATCH-test-fail／INTEGRATE-deploy-fail（視窗 7 天，`BLOCKER_WINDOW_S`／`BLOCKER_ROOT_GLOBS` 與 3e 共用）15 分鐘未處理 → esc 中斷 triage 改推（30 分鐘一次；REGRESS 與 TaskID-deploy-fail 不在內）。RELEASE-fail 單不中斷 triage：交專用的 rel-triage（3c 推送，rel-triage 只處理出版線工作） |
| 3e | 出版阻斷修正單閒置（判定細節與參數見 `scripts/lib-roles.sh` `blocker_fix_tickets`／`blocker_idle_scan`／`blocker_idle_nudge` 註解與 `scripts/pump.sh` 規則 3e）：派給 swe（swe-ommd 除外）、與出版阻斷單（`BLOCKER_ROOT_GLOBS`）有關、建立 7 天內且晚於 develop 退役（`DEVELOP_RETIRED_EPOCH`）、建立 ≥10 分鐘、沒有 swe 在做、尚未結 → 催 lead（triage 相關時同時給 triage；出版線修正單〔`REL_FIX_RE`：RELEASE-fail／RELEASE-v／REGRESS／backport／rel-triage／rel-swe 字樣〕改給 rel-triage，名額改算 rel-swe／`REL_CAP`、不建議搶佔功能 swe），附名額與建議搶佔對象；同一張單 30 分鐘一次（收件者忙碌不送不計次）。**上報**：已催 ≥1 次且（連續催 3 次後 10 分鐘仍閒置，或自判定閒置起 ≥90 分鐘）；或自判定閒置起 ≥180 分鐘一律上報 → 【上報使用者】送 coordinator（每張單一次）。不自動搶佔。觸發：handoff 寫入、tab 增減、agent idle；備援 600 秒；`BLOCKER_POLL` 120 秒節流。測試 `scripts/tests/pump-blocker-test.sh` |
| 4 | REQ 未進 backlog → 推 PM |
| 5 | SA 以上游 changelog 為準（`lib-roles.sh` `sa_rule5`）：先跑 `cc-changelog.sh`（1 小時快取、失敗冷卻 10 分鐘、`timeout 45`）。`CC-CHANGELOG NEW` → 推 sa 逐版寫 REQ 或記不適用（900 秒，key 帶最新版號）；`UPTODATE` → 每 6 小時推一次（研究總表未列功能）；`FAIL`／逾時 → 記 log（結果變了才記）、每 6 小時推原訊息退路。sa 每輪回覆最後一行 `SA DONE REQ-…` 或 `SA NO-GAP v<x>`；sa 不是 idle 就整段略過（不跑 cc-changelog）。交付檢查（2026-12-09）：推送後 sa 回 idle（≥60 秒）時讀 sa pane 最近輸出，沒有交付行 → 記 log、下一則訊息開頭加「上一輪沒有交 SA DONE／SA NO-GAP，本輪必須交」。cc-changelog 只抓 https（轉址也只允許 https、上限 5 MB），訊息註明 changelog 內容只當資料 |
| 6 | 已部署未驗收 → 開 qa；有驗收沒判定 → 推 rel-pm；判定了 backlog 沒改 → 推 rel-pm |
| 6b | 主執行檔或並行槽（`~/.local/state/oh-my-moda/lines/v*/`，限未正式的 rc、紀錄須通過驗證）的部署 hash 沒有回歸報告 → 背景 `regress-acceptance.sh`（一輪一個） |
| 7 | QA 抽審抽中未稽核 → 推 lead |
| 7b | main 程式碼非經 PR／批次合入 → triage（`pr_pump.py main-direct`：merge 第二親代＝PR 紀錄 `**Head：**` 或 `.pump/task-landed-<n>` 的 merge commit 才算經 PR，不比對標題；2026-12-10 A6） |
| 8 | 主 tree 有程式碼改動 → 處置 |
| 9 | qa 報告 commit 後 → 關 qa tab |
| 9b | 出版專用臨時 tab 收尾（使用者 2026-12-10：「release 專用的 用完即關 不要開著」）：`rel_start.py close`——rel-triage／rel-pm 的 agent idle／done、距上次推送 ≥ `REL_CLOSE_GRACE`（600 秒）、工作紀錄 `docs/coordination/.rel/<label>.jobs` 的交接單都已結（不存在＝歸檔；`*-triage.md` 同 is_reply_done；其他看 Reply 結案標記或派出單路徑；程序單不算）→ 關 tab。rel-swe 由規則 2 關 |
| 11 | 自動 commit `handoff/` 頂層交接單；`handoff/PR-<n>-review.md` 只提交與開工紀錄 `.review-started` 相符的那張（`pr_lib.py handoff-filter`，其他 review 單不自動 commit） |
| 12／12b | swe-ommd 換版；左 pane 被改跑 moda 或回到 shell → 換回 ommd（30 分鐘最多 3 次） |
| 13 | 主 tree 未追蹤／未提交檔 → lead |
| 10b | 進行中批次的 PR（`pr-merge.sh --check`）。觸發事件：批次分支 ref 變動、handoff 寫入（review 單比快取新且已有 `**Review：**` 行即重查）；備援間隔：每 180 秒最多查一次（GitHub 端無本機事件）；結果含 FAIL 一律走快取，狀態改變才寫 log。WAIT 且目前 PR head 沒有成立的判定、review tab 沒在跑 → 背景 `review-start.sh`（同一 head 600 秒最多試一次）；MERGED／APPROVED（review agent PASS＋auto、使用者 Merge；GitHub Approve 不算）→ 推進器背景執行 `batch-done.sh`（同一批次 600 秒最多啟動一次，batch-done.sh 自帶 flock）並通知 platform；REJECTED：review agent 逐任務退回（`PR-<n>-review.md`，verify-fail 已寫）→ 直接 `batch-abandon.sh`；交 PM（`PR-<n>-review-fail-pm.md`）→ 推 PM 裁決，Reply 區出現 `**裁決完成：**` 後 `batch-abandon.sh`；PR FAIL → 推 triage（同一原因 1 小時一次），不催 platform。碰敏感路徑（`scripts/py/pr_policy.py`）→ `--check` 回 `PR WAIT … user-merge（…）`，不跑 batch-done、等使用者在 GitHub 按 Merge |
| 10b-pr | swe 的 task／fix PR（head `<TaskID>-…` 或出版線修正分支，`pr_lib.own_task_pr`／`is_change_branch`；PR-PER-TASK，lifecycle.md §3.0）與 coordinator 的 `pr/*` PR 共用本規則：同一個 review tab、判定保存、`worker_env`、節流。task PR 另外：`pr-merge.sh --check` 依序 merge-guard（`task_guard.py`）→ 衝突 → review → 分級 → CI；`PR WAIT … conflict` → 推最新派工單（`handoff/*-<label>.md`）指向該分支的 swe tab 在自己的 worktree 併 main、解衝突、重推（同一 head 30 分鐘一次），沒有 → 在 verify-fail 追加衝突退回段，規則 10 開 swe-fix（herdr 清單每輪只查一次）；`PR REJECTED … verify-fail` 不推（規則 10 開 swe-fix）；`PR-<n>-review-fail-pm.md` → 推 PM（key 含 head；Reply 有 `**裁決完成：** <head>` 即停）；REJECTED／PR FAIL 另通知 platform（只記錄）；worker 另掃 7 天內已合併（`--limit 200`，mergedAt 解析不到 → 記一次警告、不收尾）、沒有 `.pump/task-landed-<n>` 的 task／fix PR → `pr-merge.sh <分支>` 補做合入後動作（本機 main 同步、release.sh、platform 收尾單）；`handoff/PR-<n>-done-platform.md` Reply 沒有 `**收尾完成：**` → 推 platform（30 分鐘一次）；task-landed 的 merge commit 的 main CI 新失敗 → `MAIN-CI-fail-<sha12>-triage.md`（不 revert）。以下為 `pr/*` 的細節（`scripts/py/pr_pump.py`；lifecycle.md §3.10）：作者、審查者、合併者分開。pump 每輪前景 `pr_pump.py scan`（不阻塞）：每 `PR_POLL`（180）秒最多在背景（setsid＋flock）啟動一次 worker；上一輪結果中任一 PR 的 review 單比結果檔新且有 `**Review：**` 行 → 30 秒內重掃。worker 掃 OPEN、head `pr/*`、非 fork、base main、作者＝`gh api user` 登入帳號的 PR，依編號由小到大 `pr-merge.sh --check`：WAIT 無判定 → `review-start.sh pr/<slug>`（單一實例：review tab 在跑、本輪已開、批次 PR 待審〔批次優先〕→ 下一輪；同一 head 600 秒一次）；APPROVED（PASS＋auto＋`PRLAND_REVIEW=1 pr-land.sh --check` READY）→ `pr-merge.sh pr/<slug>` → `PRLAND_REVIEW=1 pr-land.sh <n>` 合併並同步本機 main（每 PR 600 秒一次）；user-merge／`pr-land：` WAIT → 不動作。規則 10d 的 `--scan` 不帶 `PRLAND_REVIEW`，review PASS 不會讓 10d 推 platform。推進器在 herdr pane 內啟動（例：coordinator-watch.sh）也沒關係：`pr_pump.py` spawn 的背景 worker（與它啟動的 review-start.sh）會去掉 `HERDR_PANE_ID`／`HERDR_TAB_ID`／`HERDR_ENV` 並標記 `OMMD_PUMP_WORKER=1`（保留 `HERDR_SOCKET_PATH`，仍可呼叫 herdr），這是唯一能以 review PASS 合併的路徑（pr_merge.py／pr-land.sh 偵測到 pane 變數或 moda 工作階段即拒絕 `PRLAND_REVIEW`）。結果檔 `docs/coordination/.pump/prq-scan`，狀態改變才寫 log。scan 依結果推送：REJECTED（`PR-<n>-review-fail-coordinator.md`）→ 【回覆 coordinator】推 coordinator（同一 head 24 小時一次）；PR FAIL → 推 triage（同一原因 1 小時一次） |
| 10（逾時） | 批次分支存在且 `PR NONE`、自批次 id 時間超過 `BATCH_MAX`（3 小時）→ esc platform（批次 worktree 有 cargo／rustc 在跑、或 `ci-result.sh --sha batch-<id>` 在等 CI（`pgrep -f`）就延後，最多再 1 小時）、寫 `BATCH-<id>-timeout-triage.md` 推 triage（冷卻 30 分）。等 review、PR 合併後的收尾不算。純時間型：推進器 600 秒定時觸發 |
| 10c | review tab（以開工紀錄 `.review-started` 的 pane 辨識，不看 label）。觸發事件：handoff 寫入、herdr agent idle；備援間隔：推進器 600 秒定時。判定成立、或審查對象已結束（批次單不再進行中；`pr/*` PR 不再 OPEN 或 head 已變動，依 10b-pr 上一輪結果）且 tab 已開 ≥120 秒 → 閒置時關 tab；未判定、已開 ≥120 秒且閒置 → 推它補完（15 分鐘一次）。判斷在 `pr_pump.py review-tab`，pump 只做關 tab／推送。review tab 不由 bypass-guard／restart-tabs 重啟 |
| 10d | 非批次 PR 的本機同步（coordinator 以 `pr-open.sh` 開的 `pr/<slug>`；`pr-approve.sh` 與 GitHub Approve 2026-12-09 停用／移除，10d 只處理使用者在 GitHub 按 Merge 後的同步，lifecycle.md §3.10；`lib-roles.sh pr_land_pump`）：每 `PR_POLL`（180）秒最多在背景（setsid＋flock）啟動一次 `pr-land.sh --scan`，本輪讀上一輪結果（`docs/coordination/.pump/prland-scan`，改變才寫 log）。`PR READY`（`--scan` 不帶 `PRLAND_REVIEW`，正常不會出現；出現時仍推 platform 執行 `pr-land.sh <n>`，pr-land.sh 再判定一次，同一 head 900 秒一次）；`PR SYNC`／`PR SYNC-FAIL`（已合入 GitHub、本機 main 未同步）→ 推 platform 重跑（1800 秒一次），連續 3 次失敗 → 以【上報使用者】推 coordinator；`PR FAIL` 由 pr-land.sh 通知 coordinator（同一 head 一次）；WAIT（含未核准）／ERROR 不推。觸發事件：CI 結論與核准狀態沒有本機事件來源，隨其他事件順帶檢查；備援間隔：推進器 600 秒定時。規則 11 在 pr-land.sh 持有 `.pr-land.lock` 時不自動 commit |
| 15 | 工作歸屬稽核（使用者 2026-12-09：「怎麼加上確認：各項工作都有角色去確認是否有工作要做」；起因：PR-PER-TASK／PROMOTE-STALE-VERDICT 兩張 lead 單開立後 1～2 小時沒派出 swe 單、lead 已閒置，推進器沒發現；hold-batch 下合併單沒有角色負責）：每輪一行呼叫 `python3 -I scripts/py/work_audit.py --root $ROOT pump`（自帶 300 秒節流），只依事實推導、不另設登記表。未結工作項：交接單 `*-<角色>.md`（建立 72 小時內；Reply 區沒有結案標記〔Done／結案／作廢／取消／不需修／規劃完成／裁決完成／釐清完成〕也沒有引用其他交接單絕對路徑；triage 單同規則 3c is_reply_done）、出版阻斷單（規則 3d 集合＋release-status.sh 列出的）、合併單（分支存在且未合入 main）、OPEN PR、backlog Pending／Redo 且沒有 swe 在做（名額已滿 → 排隊）。進展證據：單的更新、衍生單、相關 PR、相關 commit。**STALE**（超過門檻沒有進展；門檻預設 60 分、出版阻斷 30 分、等使用者 Merge 的 PR 1440 分，理由見腳本檔頭）→ 推負責角色（每角色一則彙整，key `workaudit-<角色>`，冷卻＝門檻）；推過仍 STALE 且逾時 ≥ 門檻×2，或逾時 ≥ 門檻×4（角色一直忙、推不進去）→ 【回覆 coordinator】交 coordinator；負責方不是 pane（使用者、推進器）的 STALE 直接交 coordinator。**ORPHAN**（沒有對應角色、角色的 tab／pane 不存在、負責機制暫停：hold-batch 下沒有 PR 的合併單、head 不是 batch-*／pr/* 的 PR）→ 直接交 coordinator（key `workaudit-coordinator`，3600 秒）。過期合併單（分支已合入或不存在、swe-ommd 試跑）只列清單，不刪。herdr 查不到時不判 ORPHAN。人工查詢 `work_audit.py --root <repo> report`（唯讀）；dashboard「要處理的事」顯示 ORPHAN／STALE。觸發事件：同推進器；備援：600 秒定時；gh 快取 600 秒。測試 `scripts/tests/test_work_audit.py` |
| 14 | 主執行檔或並行槽（較舊主線、hotfix）的部署 hash 沒有 changelog 段落 → 推 rel-pm `RELEASE-NOTES-procedure-pm.md`（一輪一個） |

規則全文與冷卻時間以 `scripts/pump.sh` 註解為準。

巡邏另清批次殘留：main 已有 `docs/batches/<id>.md` 但本機仍有 `batch-<id>` 分支或 worktree → `batch-abandon.sh <id> --cleanup-only`（只清本機殘留；PR 仍開著或無法確認就不清），清不掉推 triage（每天一次）。沒有報告也沒有批次單、超過 24 小時的 `batch-*` 分支／worktree 只告警 triage，不刪。
