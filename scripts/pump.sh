#!/usr/bin/env bash
# 第 5 層：事實驅動推進器（由 coordinator-watch.sh 每 PUMP_INTERVAL 秒呼叫）。
# 目的：工作流不停在任何一個 tab。不靠 agent 記得交棒，也不靠定時催促；
#       每輪從 git／檔案／交棒紀錄算出「下一步卡在誰」，只推那個角色，並附具體動作。
# 規則：只推 idle/done 的 agent；同一件事有冷卻（避免重複轟炸）；沒有可做的事就不推。
#   0 main   ：本機 main 同步 origin/main（main_sync.py：落後 ff、分岔建同步 commit；衝突寫 MAIN-SYNC-FAIL-coordinator.md；不推送）
#   2 swe-N  ：依 swe_facts 階段推本人（dev/handoff/fix；handoff 且派工單有 **等前置 PR：** #N、前置 PR OPEN → 不催（park_wait.py；乾淨且無執行中程序 → 關 tab），前置 PR 合入／關閉 → 通知 lead（2b）；backport 分支 seal：寫 Reply、通知派工者 --seal，不推 task_pr.py；出版準備分支 prep 同理）；wait（已開 task PR）／done → 關 tab；label 推不出任務 → 以 pane cwd／foreground_cwd 所在 worktree 判定；仍 unknown → 【上報使用者】coordinator（資源問題）
#  10 platform：批次驗證。收集合併單，最舊等滿 BATCH_WAIT（預設 600s，使用者 2026-12-06 由 30 分改 10 分）或沒有 dev-N 在工作 → 開 BATCH-<id>-platform.md，一次合併＋完整測試；FAIL 退回原 dev-N（不在才推 lead）；PASS → platform 以 batch-done.sh 部署
#  10b PR   ：批次 PR 等 review → 開 review tab（review-start.sh）；review agent PASS／使用者 Merge → 推進器背景執行 batch-done.sh 合入並通知 platform；review agent 逐任務 FAIL → 撤下批次（verify-fail 已寫）；使用者退回 → 推 PM 裁決；PR FAIL → 推 triage
#            coordinator 的 pr/* PR 同樣開 review tab（單一實例、批次優先）→ PASS（PR APPROVED）推 platform 執行 pr-merge.sh 合併（使用者 2026-12-12）；碰資源類／策略面（pr_policy.py）只審不合、等使用者按 Merge；FAIL → 推 coordinator
#  10c review：判定成立或批次／pr/* PR 結束 → 關 review tab（以開工紀錄的 pane 辨識）
#  10d 非批次 PR：coordinator 的 pr/<slug> PR CI 通過（pr-land.sh --scan READY）→ 推 platform 執行 pr-land.sh；已合併未同步 → 推 platform 重跑
#   1 出版   ：main 在最新的 release 切點（各 rc／正式版 tag 與 main 的 merge-base 中最新者）之後有程式碼變動（有未出版的任務），
#              且沒有批次進行中、沒有合併單在收集（或最舊已等超過 RELEASE_MAX_WAIT 秒）
#              → 背景執行 release.sh（開放線切 release 分支、待正式線 cherry-pick→build＋test→部署候選版 vX.Y.Z-rc.N）
#   3 lead   ：swe 有空位且 backlog 有 Pending → 推 lead 開新 swe；有 deploy-fail 交接單 → 推 lead 處理
#  3e lead   ：出版阻斷修正單建立 ≥10 分鐘仍沒有 swe 在做 → 催 lead／triage 派工或搶佔 swe 名額（附建議對象）；30 分鐘一次；已催 ≥1 次且（連續催 3 次後 10 分鐘仍閒置，或自判定閒置起 ≥90 分鐘）；或自判定閒置起 ≥180 分鐘一律上報 → 【上報使用者】coordinator
#   4 pm     ：有 REQ 尚未出現在 backlog（REQ-NNN 或 SA-NNN 皆算）→ 推 pm 吸收
#   5 sa     ：先跑 cc-changelog.sh（1 小時快取，timeout 45）：上游 changelog 有比 SA 總表標記新的版本（NEW）→ 推 sa 逐版寫 REQ／記不適用（900 秒，key 帶最新版號）；
#              UPTODATE → 每 6 小時推一次（研究總表未列功能）；FAIL → 記 log、每 6 小時推原訊息退路（lib-roles.sh sa_rule5）
#  14 rel-pm ：部署 hash 不在 docs/changelog.md → 推 rel-pm（出版專用臨時 tab，rel_start.py 開）寫 changelog＋送【版本更新】
#  9b rel-*  ：出版專用臨時 tab（rel-triage／rel-pm）工作已結且閒置 → 關 tab（rel_start.py close）；1e／1f／6 的 PM 工作、3c 的 RELEASE-fail／REGRESS 單也推 rel-pm／rel-triage
#   6 qa/pm  ：任務已部署但無驗收檔 → qa 執行 ACCEPT-procedure-qa（實測）；有驗收檔未判定 → 推 pm 執行 ACCEPT-procedure-pm（判定）；已判定但 backlog 仍 Deployed → 推 pm 標 Done／Redo（§4.2 C）
#   7 lead   ：done-audit 抽中的任務尚無 QA 稽核檔 → 推 lead 執行 QA-SAMPLE-procedure（§4.2 D）
#   8 lead   ：主 working tree 的 crates/ 有未提交改動（swe 越界）→ 推 lead 搬回 worktree
#   9 qa（原 boot-test）：該輪自舉測試報告已 commit 且閒置 → 關 tab（重開由 lead 執行 scripts/qa-start.sh）
#  16 lead／gc：退回 PR 等名額／等裁決 ≥24h → 推 lead 重新裁決，≥48h →【上報使用者】；遠端任務分支 MERGED 或 CLOSED 滿 24h → 刪（pr_gc.py）；/tmp 閒置 ommd-* 測試殘留刪、閒置大檔推 coordinator（tmp_gc.py）
set -u
. "$(dirname "$0")/lib-roles.sh"
. "$(dirname "$0")/lib-release.sh"   # 2026-12-07 多版號線：plan_all、stamp_ok、RFLAGS
CD=$COORD/.pump; mkdir -p "$CD"
: > "$CD/round-trace"   # 本輪各指令的行號與時間（DEBUG trap 追加），輪末 pump_step.py --trace 算各規則耗時寫 pump-timing.log（2026-12-23 REVIEW-QUEUE-throughput Scope 3）
trap 'printf "%s %s\n" "$LINENO" "$EPOCHSECONDS" > "$CD/round-step"; printf "%s %s\n" "$LINENO" "$EPOCHSECONDS" >> "$CD/round-trace"' DEBUG   # bash-ok: 目前執行行號（只在本檔頂層，函式內不觸發）供 coordinator-watch.sh 逾時／過慢時以 pump_step.py 對應規則（2026-12-19 一輪 88 分無從判定）
LEAD=${RESIDENT[lead]}; TRIAGE=${RESIDENT[triage]}; PM=${RESIDENT[pm]}; SA=${RESIDENT[sa]}; PLAT=$PLAT_PANE; RTRIAGE=rel-triage; RPM=rel-pm
# 出版專用臨時角色（使用者 2026-12-10：獨立資源、用完即關）：RTRIAGE／RPM 是 tab label 不是 pane；push 遇 rel-* 改由 rel_start.py 依 label 找 tab（忙碌不送）或開 tab 後推送
declare -A PUSHED=()
push() { # key cooldown_s pane msg
  local f=$CD/${1//[^A-Za-z0-9_-]/_} now; now=$(date +%s)
  [ $(( now - $(stat -c %Y "$f" 2>/dev/null || echo 0) )) -lt "$2" ] && return 0
  [ -n "${PUSHED[$3]:-}" ] && return 0   # 同一輪同一 pane 只推一次
  case $3 in rel-*) python3 -I "$ROOT/scripts/py/rel_start.py" --root "$ROOT" push "$3" --msg "$4" >/dev/null 2>&1 && { touch "$f"; PUSHED[$3]=1; log pump "$1 → $3"; }; return 0 ;; esac
  is_idle "$3" || return 0
  timeout 60 herdr agent prompt "$3" "$4" >/dev/null 2>&1 && { touch "$f"; PUSHED[$3]=1; log pump "$1 → $3"; }
}

# 0 本機 main 同步 origin/main（2026-12-10：使用者在 GitHub 網頁合入 #53 #57 #58 後本機 main 落後 11 個 commit，推進器與 hooks 持續跑舊腳本）：
#   每 MAIN_SYNC_EVERY（180）秒 fetch 一次；落後 → ff，分岔 → merge-tree 無衝突才建同步 commit 再 ff（持 .pr-land.lock，不碰未提交改動、不推送）；
#   衝突／被未提交改動擋住 → handoff/MAIN-SYNC-FAIL-coordinator.md（同一 origin/main sha 一次）。放第一個：本輪之後呼叫的 py 腳本即是新版。見 scripts/py/main_sync.py 檔頭
python3 -I "$ROOT/scripts/py/main_sync.py" --root "$ROOT" --every "${MAIN_SYNC_EVERY:-180}" >/dev/null 2>&1
#   commit-graph（含 changed-path Bloom filter）每 COMMIT_GRAPH_EVERY（3600）秒在背景重寫一次（PUMP-perf 2026-12-24）：各規則的「git log main … -- <路徑>」
#   不必逐 commit 比對 tree（handoff 單檔 1.5～4.8 秒 → 0.2 秒），查詢結果不變。見 scripts/py/commit_graph.py 檔頭
setsid python3 -I "$ROOT/scripts/py/commit_graph.py" --root "$ROOT" --every "${COMMIT_GRAPH_EVERY:-3600}" >/dev/null 2>&1 < /dev/null &

# 2 swe-N（dev-N）：dev/handoff/fix 推本人；交出合併單（wait）或已完成（done）→ 立即關 tab（2026-12-06 起不等批次結果）
tabs=$(herdr tab list --workspace $WS); panes=$(herdr pane list --workspace $WS); FINISHING=""; ACTIVE_IDS=" "; WORKING=""
declare -A SWE_FACTS=(); TABS_CHANGED=""   # 規則 3e 沿用：各 swe 的 swe_facts、本輪是否關過 tab
while IFS=$'\t' read -r tab label; do
  pane=$(jq -r --arg t "$tab" '[.result.panes[]|select(.tab_id==$t)][0].pane_id' <<<"$panes")
  # swe-ommd 只是試跑（使用者 2026-12-06：「ommd 做的事不算在進度，他有可能做不完這個事。所以單純就是拿工作來試跑。但成果不進系統」）：不算進度、不交合併單、不影響批次時機
  if [ "$label" = swe-ommd ]; then
    f=$CD/swe-ommd-idle; st=$(status_of "$pane")
    # 非 idle 刪計時檔；閒置起點＝計時檔與 .swe-ommd-session 較晚者（換任務／重啟即重新計時，PUMP-ommd-idle-timer 2026-12-23）
    read -r _ act idle_s <<<"$(python3 -I "$ROOT/scripts/py/ommd_idle.py" --timer "$f" --session "$COORD/.swe-ommd-session" --status "$st" --min "${OMMD_TRIAL_IDLE:-600}")"
    [ "$act" = PUSH ] || continue
    task=$(sed -n 's/^task=//p' "$COORD/.swe-ommd-session" 2>/dev/null)
    mon=$(jq -r --arg t "$tab" '[.result.panes[]|select(.tab_id==$t)][1].pane_id // empty' <<<"$panes")
    if [ -n "$mon" ]; then
      push "ommd-trial-idle-$task" 1800 "$mon" "推進器：swe-ommd 的 ommd 已閒置 $((idle_s/60)) 分鐘（試跑 ${task:-?}）。請依 $HANDOFF_DIR/OMMD-WATCH-monitor.md「閒置處理」：記錄本次結果 → 有新版就換版後同一任務再跑一次 → 沒有新版就派下一個試跑任務（成果不進系統）。$NS"
    else
      [ "$(pending_count)" -gt 0 ] && push "swe-ommd-next" 1800 "$LEAD" "推進器：swe-ommd 試跑 ${task:-?} 已停（閒置 $((idle_s/60)) 分鐘），swe-ommd tab 沒有監控 pane。請派下一個試跑任務（成果不進系統）：步驟見 $HANDOFF_DIR/OMMD-WATCH-monitor.md「閒置處理」3。$NS"
    fi
    continue
  fi
  # label 推不出任務（無 *-<label>.md 派工單／worktree／合併單）時以 pane cwd 所在 worktree 退路（2026-12-12 swe-1352 在 SA-016-swe-1092 閒置三天）
  IFS=$'\t' read -r pcwd pfcwd <<<"$(jq -r --arg p "$pane" '[.result.panes[]|select(.pane_id==$p)][0]|[.cwd // "", .foreground_cwd // ""]|@tsv' <<<"$panes")"   # bash-ok: 取 pane cwd 傳給 swe_facts（同上方取 pane_id 的 jq）
  IFS=$'\t' read -r stage id fact <<<"$(swe_facts "$label" "$pcwd" "$pfcwd")"
  # shellcheck disable=SC2034   # SWE_FACTS 由 lib-roles.sh swe_slots（規則 3e）讀取
  SWE_FACTS[$label]="$stage"$'\t'"$id"$'\t'"$fact"
  ACTIVE_IDS+="$id "
  case "$stage" in dev|handoff|fix|start) WORKING+="$label " ;; esac
  [ "$stage" = done ] || rm -f "$CD/done-$label"
  [ "$stage" = unknown ] || rm -f "$CD/swe-unk-$label"
  [ "$stage" = decide ] || rm -f "$CD/swe-dec-$label"   # decide：swe 回報無變更待 lead 裁決（2026-12-14 SA-216），計時檔供升級
  [ "$stage" = handoff ] && pk=$(python3 -I "$ROOT/scripts/py/park_wait.py" --root "$ROOT" pump "$label" "$tab" "$(swe_wt "$label" "$id")" <<<"$panes") && { [ "$pk" = CLOSED ] && TABS_CHANGED=1; continue; }   # 等前置 PR 停放（PROC-park-waiting-swe）：派工單有 **等前置 PR：** #N 且 PR OPEN → 不催開 PR；乾淨且無執行中程序 → 關 tab（worktree 保留）
  is_idle "$pane" || continue
  case "$stage" in
    # 使用者 2026-12-06：「dev-N 開發完工/交接後，無需等回報，就直接關 tab。如果合併後測試有問題。再開 dev-N 修改。」
    #   wait（已開 task PR，PR 紀錄沿用合併單檔名）／done → 立即關 tab（worktree／分支保留）；PR 檢查沒過由規則 10 以 swe-fix-start.sh 開新 dev-N
    prep)    push "swe-$label-prep" 600 "$pane" "推進器（事實核對，不依你的回報）：$id 在出版準備分支，目前在「prep」。$fact 只做這一步，做完貼真實輸出（不開 task PR、不 push、不合併）。$NS" ;;   # 2026-12-23 REGRESS-verdict-gate 第 9 點；完工（Reply 已寫）→ swe_facts wait → 關 tab（PR-664 review）
    #   swe_close.py（2026-12-24 PUMP-close-reused-swe）：已改派未完成的任務或仍有背景 shell → 延後（有上限），否則關 tab 並記 log
    wait|done)
      python3 -I "$ROOT/scripts/py/swe_close.py" --root "$ROOT" "$label" "$tab" "$pane" "$stage" "$id" "$pcwd" "$pfcwd" && { rm -f "$CD/done-$label"; TABS_CHANGED=1; } ;;
    # unknown 先觀察 SWE_UNKNOWN_GRACE 秒（預設 15 分）：lead 先建 tab 再寫派工單，swe-20261285／20261289 建 tab 後 1～2 分鐘即被上報（2026-12-13）
    unknown) u=$CD/swe-unk-$label; [ -f "$u" ] || touch "$u"; [ $(( $(date +%s) - $(stat -c %Y "$u") )) -ge "${SWE_UNKNOWN_GRACE:-900}" ] && push "swe-$label-unknown" 1800 "$COORD_PANE" "【上報使用者】推進器（事實核對）：$label（tab $tab，pane $pane）閒置佔 swe 名額且狀態無法判定（資源問題，派工單／worktree／合併單／pane cwd 都對不上任務）：$fact 請查明處理（關 tab 前先備份未提交改動）。$NS" ;;   # 2026-12-12：原推 triage，triage 無從處理
    decide) d=$CD/swe-dec-$label; [ -f "$d" ] || touch "$d"; push "lead-swedecide-$label" "${SWE_DECIDE_EVERY:-1800}" "$LEAD" "$(python3 -I "$ROOT/scripts/py/lead_nudge.py" --root "$ROOT" decide "$label" "$id" "$(pending_count)")"
      [ $(( $(date +%s) - $(stat -c %Y "$d") )) -ge "${SWE_DECIDE_ESC:-7200}" ] && python3 -I "$ROOT/scripts/py/swe_close.py" --root "$ROOT" "$label" "$tab" "$pane" decide "$id" "$pcwd" "$pfcwd" && { rm -f "$d"; TABS_CHANGED=1; push "swe-$label-decide-esc" 3600 "$COORD_PANE" "【回覆 coordinator】推進器（事實核對）：$label（$id）無變更待 lead 裁決逾 $(( ${SWE_DECIDE_ESC:-7200} / 60 )) 分鐘，已自動關 tab 釋放 swe 名額（分支 0 commit、無改動，worktree 保留）；派工單交 lead 結案或重派。$NS"; } ;;   # 2026-12-16：只升級不釋放 → 名額被佔 16 小時；2026-12-24 TLA+ 缺陷 4：關前同 wait／done 經 swe_close.py 核對背景 shell／改派（延後有上限，log 由它記）
    seal)    push "swe-$label-seal" 600 "$pane" "推進器（事實核對，不依你的回報）：$id 是 backport 分支，目前在「seal」。$fact 只做這一步，做完貼真實輸出（不開 task PR、不 push、不合併）。$NS" ;;   # 2026-12-22 BACKPORT-pump-task-pr
    *)       push "swe-$label-$stage" 600 "$pane" "推進器（事實核對，不依你的回報）：$id 目前在「$stage」。$fact 只做這一步，做完貼真實輸出，然後繼續下一步直到以 task_pr.py 開出 task PR（commit 前本機 cargo check 與 cargo test 都通過；不合併、不直接執行 gh）。$NS" ;;
  esac
done < <(jq -r '.result.tabs[]|select(.label|test("^(rel-)?swe-.+$"))|"\(.tab_id)\t\(.label)"' <<<"$tabs")   # bash-ok: 既有行只放寬 label regex（rel-swe 同 swe：TASKPR OPEN 後關 tab）
# 2b 等前置 PR 停放的任務（tab 多已關）：前置 PR 已合入 → 通知 lead 派工接續；被關閉未合入 → 通知 lead 裁決（不自動開工）；冷卻 PARK_NOTIFY_EVERY（預設 6 小時），lead 派新單或開 PR 後停止
while IFS=$'\t' read -r k m; do [ -n "$k" ] && push "$k" "${PARK_NOTIFY_EVERY:-21600}" "$LEAD" "$m $NS"; done < <(python3 -I "$ROOT/scripts/py/park_wait.py" --root "$ROOT" scan <<<"$tabs" 2>/dev/null)

# 10 platform 批次驗證（使用者 2026-12-05：收集一段時間的版本後一次測試，有問題 feedback，沒問題再接下一輪）
#    進行中的批次（BATCH-<id>-platform.md 尚無 docs/batches/<id>.md）→ 推 platform 繼續；
#    沒有進行中的批次、有待驗證的合併單，且（最舊的已等 BATCH_WAIT 秒，或沒有 swe 還在開發）→ 開新一輪
#    各合併單狀態先以 merge_facts.py 一次判定（PUMP-perf 2026-12-24：逐張 bash merge_facts 各跑一次 git worktree list＋python，約 280 張一輪 90～180 秒）；
#    陣列沒有的（或本輪 swe-fix-start.sh 開過 worktree 後）退回 bash merge_facts
pend=(); oldest=""; declare -A MF=()   # bash-ok: 規則 10 批次判定結果的查表（merge_facts.py，PUMP-perf）
while IFS=$'\t' read -r mfp mfl; do MF[$mfp]=$mfl; done < <(python3 -I "$ROOT/scripts/py/merge_facts.py" --root "$ROOT" "$HANDOFF_DIR"/*-merge-platform.md 2>/dev/null)
for mr in $(ls -tr "$HANDOFF_DIR"/*-merge-platform.md 2>/dev/null); do
  IFS=$'\t' read -r mst mid mfact <<<"${MF[$mr]-$(merge_facts "$mr")}"   # bash-ok: 既有行改先查 merge_facts.py 的結果，沒有才逐張 bash merge_facts
  case "$mst" in
    pending) pend+=("$mr"); [ -n "$oldest" ] || oldest=$(stat -c %Y "$mr") ;;
    trial) ;;   # swe-ommd 試跑，不進批次
    # 無法判定：觀察 MERGE_UNKNOWN_GRACE 秒（預設 30 分）仍是 unknown → 推 lead 依程序裁決作廢／續做（使用者 2026-12-06：由 lead 處理，不由 coordinator 代做）
    unknown) u=$CD/unk-seen-$mid; [ -f "$u" ] || touch "$u"
      [ $(( $(date +%s) - $(stat -c %Y "$u") )) -ge "${MERGE_UNKNOWN_GRACE:-1800}" ] && \
        push "lead-merge-unknown-$mid" 3600 "$TRIAGE" "推進器（事實核對）：$mfact。請執行 $HANDOFF_DIR/MERGE-UNKNOWN-procedure-lead.md，Task ID: $mid（核對分支／worktree／backlog → 作廢移到 handoff/archive/ 或補 Worktree 欄續做 → 結果寫 Reply）。$NS" ;;
    fail) vfm=$HANDOFF_DIR/$mid-verify-fail.md
          if needs_clarify "$vfm"; then   # 需求待釐清：先推 PM，不派 dev
            push "pm-clarify-$mid" 1800 "$PM" "請執行 $HANDOFF_DIR/CLARIFY-procedure-pm.md，Task ID: $mid，退回檔：$vfm（platform 分類為需求待釐清；釐清前不會派 dev-N）。$NS"; continue; fi
          no_redispatch "$vfm" && continue
          [[ "$ACTIVE_IDS" == *" $mid "* ]] && continue   # 已有 dev-N 在處理該任務（規則 2 的 fix／dev 階段）；改派給別的 tab 的由 swe-fix-start.sh 以 swe_close.py holder 認（TLA+ 缺陷 5）
          # 合併後測試沒過 → 自動開新 dev-N 沿用原分支修（swe-fix-start.sh；名額滿就排隊，下一輪再試）
          # verifyfail_route.py：暫停中（`SWE-FIX SKIP <ID> 暫停中`）不推、狀態改變才記 log；其他 SKIP 推 triage／rel-triage（2026-12-24 PUMP-paused-verifyfail）
          #   停放中（最新 swe 派工單有「**等前置 PR：** #N」且 #N OPEN：`SWE-FIX SKIP <ID> 等前置 PR #N（停放中）`，swe-fix-start.sh 以 park_wait.py parked 判定）同樣不推（TLA+ 缺陷 1）
          r=$(bash "$(dirname "$0")/swe-fix-start.sh" "$mid" 2>&1 | tail -1); vr=$(python3 -I "$ROOT/scripts/py/verifyfail_route.py" --state-dir "$CD" "$mid" "$r"); MF=()   # bash-ok: 開過 worktree，其餘合併單改回逐張 bash merge_facts（與批次前行為相同）
          [ "$vr" = quiet ] || log pump "verify-fail $mid：$r"
          case "$vr" in skip|quiet) ;; *)   # 輔助程式失敗（空輸出）照舊推 triage
            push "lead-verifyfail-$mid" 1800 "$([ "$vr" = rel-triage ] && echo "$RTRIAGE" || echo "$TRIAGE")" "推進器（事實核對）：$mid $mfact，自動開新 dev-N 失敗（$r）。請派新 swe 接續同一分支（cwd＝原 worktree），讀 $HANDOFF_DIR/$mid-verify-fail.md 修正後在該 worktree 內以 task_pr.py open $mid 重推（同一張 PR 更新）。$NS" ;; esac ;;
  esac
done
python3 -I "$ROOT/scripts/py/main_broken.py" --root "$ROOT" fix-dispatch >/dev/null 2>&1   # 結果寫 patrol.log； main CI 壞了：triage 的 MAIN-CI-fail-*-verify-fail.md 未修、還沒有 PR 紀錄 → swe-fix-start.sh（從 origin/main 開 worktree、名額 CAP+1）；main 紅了卻沒有未修的單 → MAIN-CI-fail-<sha12>-triage.md
for u in "$CD"/unk-seen-*; do [ -e "$u" ] || continue; i=${u##*/unk-seen-}
  { [ -f "$HANDOFF_DIR/$i-merge-platform.md" ] && [ "$(merge_facts "$HANDOFF_DIR/$i-merge-platform.md" | cut -f1)" = unknown ]; } || rm -f "$u" "$CD/lead-merge-unknown-$i"; done
bf=$(batch_open)
if [ -n "$bf" ]; then
  FINISHING+="$(basename "$bf" .md) "
  # 10b 批次 PR 的 review 狀態（pr-merge.sh --check）與 review agent（review tab）
  #   觸發事件：批次分支 ref 變動、handoff/ 寫入由 event-watch 叫醒推進器；review 單比快取新且 Reply 區已有「**Review：**」行 → 立即重查。
  #   備援間隔：GitHub 端（使用者按 Merge／Close／label）沒有本機事件來源（webhook 需對外端點），每 PR_POLL 秒（預設 180）最多查一次。
  #   查詢結果（含 PR FAIL）一律走同一快取；狀態改變才寫 log。
  #   WAIT 且目前 PR head 沒有成立的判定、review tab 沒在跑 → 背景 review-start.sh（同一 head 每 600 秒最多試一次）
  #   MERGED／APPROVED → 推進器在背景執行 batch-done.sh 合入（同一批次每 600 秒最多啟動一次、batch-done.sh 自帶 flock），並通知 platform 等結果做清理與步驟 8～10
  #   REJECTED：review agent 逐任務退回（PR-<n>-review.md；verify-fail 已由 pr-merge.sh 寫好）→ 直接 batch-abandon.sh；
  #             交 PM（PR-<n>-review-fail-pm.md）→ 推 PM 逐任務裁決，Reply 區出現「**裁決完成：**」後 batch-abandon.sh
  #   PR FAIL → 推 triage（同一原因 1 小時一次），不催 platform 重跑
  bid=$(basename "$bf" -platform.md); bid=${bid#BATCH-}; prf=$CD/prstate-$bid; prs=""
  if git -C $ROOT rev-parse -q --verify "refs/heads/batch-$bid" >/dev/null; then
    old=$(cat "$prf" 2>/dev/null); pn=$(grep -oP '^PR \S+ #\K[0-9]+' <<<"$old")
    if [ $(( $(date +%s) - $(stat -c %Y "$prf" 2>/dev/null || echo 0) )) -ge "${PR_POLL:-180}" ] \
       || { [ -n "$pn" ] && [ "$HANDOFF_DIR/PR-$pn-review.md" -nt "$prf" ] && pr_review_lines "$pn" | grep -qP '^\s*\*\*Review:\*\*'; }; then
      prs=$(bash "$(dirname "$0")/pr-merge.sh" --check "batch-$bid" 2>&1 | tail -1); echo "$prs" > "$prf"
      [ "$prs" = "$old" ] || log pump "批次 $bid PR 狀態：${prs:0:300}"
    else prs=$old; fi
  fi
  case "$prs" in
    "PR WAIT"*)   # 等 review：不催 platform；目前 head 沒有判定 → 開 review tab
      read -r _ _ pn _ ph <<<"$prs"; pn=${pn#\#}; rtry=$CD/review-try-$pn-${ph:0:12}
      if [[ $pn =~ ^[0-9]+$ && $ph =~ ^[0-9a-f]{40}$ ]] && [ -z "$(pr_review_verdict "$pn" "$ph")" ] && ! review_running \
         && [ $(( $(date +%s) - $(stat -c %Y "$rtry" 2>/dev/null || echo 0) )) -ge 600 ]; then
        touch "$rtry"; setsid bash "$(dirname "$0")/review-start.sh" "$bid" "$pn" "$ph" >> "$COORD/review-start.log" 2>&1 < /dev/null &
        log pump "批次 $bid PR #$pn 等 review → review-start.sh（背景）"
      fi ;;
    "PR MERGED"*|"PR APPROVED"*)   # review 通過：推進器自己合入，不靠 platform
      btry=$CD/batchdone-try-$bid; bdl=$COORD/.batch-done-$bid.log
      if ! git -C $ROOT merge-base --is-ancestor "batch-$bid" main 2>/dev/null \
         && [ $(( $(date +%s) - $(stat -c %Y "$btry" 2>/dev/null || echo 0) )) -ge 600 ]; then
        touch "$btry"; setsid bash "$(dirname "$0")/batch-done.sh" "$bid" >> "$bdl" 2>&1 < /dev/null &
        log pump "批次 $bid PR 已通過 review（${prs%% http*}）→ batch-done.sh（背景，輸出 $bdl）"
      fi
      push "platform-pr-$bid" 900 "$PLAT" "推進器（事實核對）：批次 $bid 的 PR 已通過 review（${prs%% http*}），推進器已在背景執行 batch-done.sh 合入 main（輸出 $bdl，最後一行 BATCH-DONE PASS／FAIL／WAIT）。請 Bash \`tail -3 $bdl\` 貼真實輸出：PASS → 完成 $bf 步驟 7 的清理與步驟 8～10；FAIL 標示暫時性 → 可重跑 \`bash $ROOT/scripts/batch-done.sh $bid 2>&1 | tail -15\`；標示持續性 → 不要重跑（推進器已交 triage）。不要自行 gh pr merge。$NS" ;;
    "PR REJECTED"*)
      rf=$(grep -oP '\S+\.md$' <<<"$prs")
      case "$rf" in
        */PR-*-review.md)   # review agent 逐任務退回：verify-fail 已寫好（推進器規則 10 依分類開 swe-N 或推 PM 釐清），直接撤下批次
          r=$(bash "$(dirname "$0")/batch-abandon.sh" "$bid" 2>&1 | tail -1); log pump "批次 $bid review agent FAIL → $r"; rm -f "$prf" ;;
        *) if [ -f "$rf" ] && reply_section "$rf" | grep -qP '^\*\*裁決完成(：|:)\*\*'; then
             r=$(bash "$(dirname "$0")/batch-abandon.sh" "$bid" 2>&1 | tail -1); log pump "批次 $bid review 不通過已裁決 → $r"; rm -f "$prf"
           elif [ -f "$rf" ]; then
             push "pm-prfail-$bid" 3600 "$PM" "請執行 $rf（批次 $bid 的 PR review 不通過：逐任務裁決修正（寫 verify-fail＋分類）／放行／撤下；需求面問題協同 SA；完成後在 Reply 區最後寫「**裁決完成：**」行，推進器隨即撤下批次）。$NS"
           fi ;;
      esac ;;
    "PR FAIL"*)
      push "triage-prfail-$bid-$(cksum <<<"${prs%%（*}" | cut -d' ' -f1)" 3600 "$TRIAGE" "推進器（事實核對）：批次 $bid 的 PR 狀態檢查失敗：${prs#PR FAIL }。請查明處理；GitHub 上已合併過期內容或需改寫歷史屬使用者決策，以【上報使用者】送 coordinator。不要自行 gh pr merge／close。$NS" ;;
    *) # 批次逾時（使用者 2026-12-08：批次 1854 platform 違規操作 14 小時無人察覺）：批次分支存在且尚未開 PR（PR NONE）的 platform 階段，
       #   自批次 id 的時間起算超過 BATCH_MAX（預設 3 小時）→ 中斷 platform、寫 BATCH-<id>-timeout-triage.md 交 triage（triage 續做或撤下）。
       #   批次 worktree 內有 cargo／rustc 在跑、或 platform 正在等 CI（ci-result.sh --sha batch-<id>）時先不中斷，但超過 BATCH_MAX＋1 小時就不再等。等 review、PR 合併後的收尾不算逾時。
       #   純時間型規則：由推進器 600 秒定時備援觸發（另隨批次分支 refs、handoff、agent 狀態事件順帶檢查）。
       bts=$(date -d "${bid:0:8} ${bid:9:2}:${bid:11:2}" +%s 2>/dev/null || echo 0); bage=$(( $(date +%s) - bts )); bmax=${BATCH_MAX:-10800}
       if [ "$prs" = "PR NONE" ] && [ "$bts" -gt 0 ] && [ "$bage" -ge "$bmax" ]; then
         tf=$HANDOFF_DIR/BATCH-$bid-timeout-triage.md
         busy=$(for p in $(pgrep -x 'cargo|rustc'); do [[ "$(readlink /proc/$p/cwd 2>/dev/null)" == "$ROOT-wt/batch-$bid"* ]] && echo "$p"; done | head -1)
         # 2026-12-08：platform 正在等 GitHub CI（ci-result.sh --sha batch-<id> 執行中）也算忙碌，同樣最多再等 1 小時
         [ -n "$busy" ] || busy=$(pgrep -f -- "ci-result\.sh --sha batch-$bid( |$)" | head -1)
         if [ -n "$busy" ] && [ "$bage" -lt $(( bmax + 3600 )) ]; then log pump "批次 $bid 已 $((bage/60)) 分鐘，批次 worktree 有 cargo 在跑或正在等 CI（pid $busy），本輪不中斷"
         else
           if [ ! -f "$tf" ]; then
             herdr agent send-keys "$PLAT" esc >/dev/null 2>&1
             batch_timeout_write "$bid" "$bage" "$bmax" "$tf"
             log pump "批次 $bid 逾時（$((bage/60)) 分鐘）→ esc platform、$(basename "$tf") 交 triage"
           fi
           push "triage-batch-timeout-$bid" 1800 "$TRIAGE" "請執行 $tf（批次 $bid 逾時 $((bage/60)) 分鐘，出版阻斷優先）。$NS"
         fi
       else
         push "platform-$(basename "$bf" .md)" 900 "$PLAT" "推進器（事實核對）：批次 $bf 尚未完成（main 上還沒有對應的 docs/batches 報告）。請執行 $bf，從尚未完成的步驟繼續，每步貼真實輸出。$NS"
       fi ;;
  esac
elif [ ${#pend[@]} -gt 0 ] && [ -e "$COORD/.pump/hold-batch" ]; then
  log pump "批次暫停（$COORD/.pump/hold-batch 存在；使用者 2026-12-09：改每任務 PR 流程前不再本機合併）：待驗證合併單 ${#pend[@]} 張"
elif [ ${#pend[@]} -gt 0 ]; then
  devs=$WORKING   # 規則 2 算出的 dev/handoff/fix/start 階段 dev-N
  age=$(( $(date +%s) - oldest ))
  if [ "$age" -ge "${BATCH_WAIT:-600}" ] || [ -z "${devs// }" ]; then
    if is_idle "$PLAT"; then
      bf=$(batch_write "${pend[@]}")
      push "platform-$(basename "$bf" .md)" 900 "$PLAT" "請執行 $bf（本輪批次 ${#pend[@]} 張合併單：合併→一次 build/test→逐項驗收→PASS 的經 batch-done.sh 合入 main 並出版、FAIL 寫 verify-fail；skill reference/lifecycle.md 原 Git Worktree §4）。$NS"
      FINISHING+="$(basename "$bf" .md) "
    fi
  else
    FINISHING+="pending-merge "   # 還在收集：整合先等（最多 INTEGRATE_MAX_WAIT）
  fi
fi
# 10b-pr coordinator 的 pr/* PR（使用者 2026-12-09：作者、審查者、合併者分開）：OPEN、head 分支 pr/*、作者＝gh 登入帳號、非 fork → 沒有判定開 review tab（單一實例，
#   批次 PR 待審時批次優先）、review PASS＋auto＋CI 通過 → 推 platform 執行 pr-merge.sh 合併（2026-12-12）；user-merge 只審不合；FAIL → 交接單推 coordinator。實作與節流：scripts/py/pr_pump.py 檔頭。
#   觸發事件：handoff/ 寫入（review 單寫回）叫醒推進器；備援間隔：GitHub 端沒有本機事件來源，背景掃描每 PR_POLL（180）秒最多一次。
while IFS=$'\t' read -r qk qc qp qm; do push "$qk" "$qc" "$qp" "$qm"; done < <(python3 -I "$ROOT/scripts/py/pr_pump.py" --root "$ROOT" scan --batch-state "${prs:-}")

# 1 出版（放在 swe、platform 之後：要知道是否有合併單正在驗證）。正常由 batch-done.sh 觸發，這裡補漏（例：手動合入、出版失敗後修正）
rs1=""   # 規則 1 本輪是否已背景啟動出版（1b 依此跳過）
if flock -n "$COORD/.release.lock" true; then   # 沒有出版在跑（release.sh 持有同一把鎖）
  lt=$(git -C $ROOT for-each-ref --sort=-taggerdate --sort=-creatordate --count=1 --format='%(refname:short)' 'refs/tags/v*')
  # tag 打在 release 分支上（不在 main），比較基準改用 main 上最新的切點：rc tag 與 main 的 merge-base 中最新者
  lcut=$(release_cut); lcut=${lcut:-$(git -C $ROOT rev-list --max-parents=0 main | tail -1)}
  # 計畫檔有 Hotfix 行、或計畫檔比最新 tag 新時，main 程式碼沒變也要讓 release.sh 判斷（新的 rc 可能來自 cherry-pick 修正、排除或略過的變更）
  if ! git -C $ROOT diff --quiet "$lcut" main -- "$RS/crates" "$RS/Cargo.toml" "$RS/Cargo.lock" \
     || plan_all Hotfix | grep -q . \
     || { [ -n "$lt" ] && [ "$(git -C $ROOT log -1 --format=%ct main -- docs/releases/next.md 2>/dev/null || echo 0)" -gt "$(git -C $ROOT for-each-ref --format='%(creatordate:unix)' "refs/tags/$lt")" ]; }; then
    oldest=$(git -C $ROOT log --no-merges --reverse --format=%ct "$lcut..main" -- "$RS/crates" | head -1)
    age=$(( $(date +%s) - ${oldest:-$(date +%s)} ))
    # 批次進行中一律不啟動：批次通過後由 batch-done.sh 觸發。間隔、指紋、版號檢查都由 release.sh --dry-check 判斷（頻率由 lead／PM 在 docs/releases/cadence.md 決定）
    if [ -z "$(batch_open)" ] && { [ -z "$FINISHING" ] || [ "$age" -gt "${RELEASE_MAX_WAIT:-3600}" ]; }; then
      r=$(bash "$ROOT/scripts/release.sh" --dry-check 2>/dev/null | tail -1)
      case "$r" in "RELEASE WOULD-RUN"*)   # 新 rc 啟動須有書面同意（reference/release.md）：無同意只留 --dry-check 結果，記「待同意」、不啟動
        if rcc=$(python3 -I "$ROOT/scripts/py/rc_consent.py" check --run-line "$r" --handoff "$HANDOFF_DIR" 2>&1); then
        setsid nohup bash "$ROOT/scripts/release.sh" >>"$COORD/release.log" 2>&1 </dev/null &
        rs1=1; rm -f "$COORD/.pump/rc-consent-pending"
        log pump "release 啟動：${r#RELEASE WOULD-RUN }（切點 ${lcut:0:7} 之後最舊 ${age}s；收尾中：${FINISHING:-無}；本輪略過 1b）"
        else [ "$(cat "$COORD/.pump/rc-consent-pending" 2>/dev/null)" = "$rcc" ] || { log pump "待同意：${r#RELEASE WOULD-RUN }（$rcc）；未啟動 release.sh（只跑 --dry-check；同意檔寫入後下一輪自動啟動）"; mkdir -p "$COORD/.pump"; printf '%s\n' "$rcc" > "$COORD/.pump/rc-consent-pending"; }
        fi ;;
      esac
    fi
  fi
  # 1b 正式版（release.sh --promote 自行檢查：部署中為 rc、每天時間窗、回歸沒有新失敗、本版任務皆已驗收判定）
  #    規則 1 本輪剛背景啟動出版 → 本輪跳過 1b 與停擺紀錄（不動 promote-wait-ids／promote-frozen），下一輪再判斷：兩者都以 flock -n 取 .release.lock，
  #    --promote 先搶到時出版印 RELEASE SKIP 已有出版在跑就退出（2026-12-22 連 5 次，v0.8.0-rc.16 晚約 23 分鐘，PUMP-release-lock-race）
  if [ -z "$rs1" ]; then r=$(bash "$ROOT/scripts/release.sh" --promote 2>/dev/null | tail -1)
  case "$r" in "PROMOTE PASS"*) log pump "正式版：$r" ;; "PROMOTE WAIT"*) [ "$(date +%M)" -lt 10 ] && log pump "正式版等待：${r#PROMOTE WAIT }" ;; esac
  [[ $r =~ 尚未驗收判定：(.*)$ ]] && printf '%s\n' ${BASH_REMATCH[1]} > "$COORD/.pump/promote-wait-ids" || rm -f "$COORD/.pump/promote-wait-ids"   # 規則 6 派 qa 時正式版阻斷項排最前（2026-12-14 SA-248 被擠出 5 項批次）
  # 最舊的待正式線已凍結但 rc.1 尚未成功 → 正式版依序停擺；狀態改變才記 log（不另推 triage：已有 RELEASE-fail 單）（審查 M2）
  pf=$COORD/.pump/promote-frozen; mkdir -p "$COORD/.pump"
  if [[ $r == "PROMOTE SKIP"*已凍結* ]]; then [ "$(cat "$pf" 2>/dev/null)" = "$r" ] || { log pump "正式版停擺：${r#PROMOTE SKIP }（較新的線要等它 rc.1 成功或 PM --abandon）"; printf '%s\n' "$r" > "$pf"; }
  else rm -f "$pf"; fi
  fi
  # 1g 正式版安裝（使用者 2026-12-09：「為什麼 swe-ommd 都裝 rc1 版本，能不能調整為 release 版」）：promote 只打 tag，這裡每輪一次把主執行檔換成
  #    GitHub Release 的正式版 asset（驗 sha256、attestation、--version、commit；原子替換、保留 .prev 可 deploy-ommd.sh --rollback），直到 OK；
  #    主執行檔已是較新的 rc／手動部署時不覆蓋；asset 未建好 → WAIT 下一輪重試。判斷規則、狀態檔、log 見 scripts/py/install_release.py 檔頭
  python3 -I "$ROOT/scripts/py/install_release.py" --root "$ROOT" >/dev/null 2>&1
fi

# 1e 下一版規劃（使用者 2026-12-08：「版本有 rc 的時候，就可以規劃新版本了」）：開放線 vX.Y.Z（尚未切 release 分支）出現 → 建規劃單推 PM；
#    上一版第一次切 rc（寫切點紀錄）就凍結，--lines 的 open= 隨即改為下一個 MINOR（不必等 rc.1 成功）；
#    PM 在 Reply 寫 **規劃完成：** 前 release.sh 不為它切 rc.1。觸發事件：release／任務分支 refs、handoff 寫入（event-watch files）；備援：推進器 600 秒定時，推 PM 冷卻 1800 秒
rl=$(bash "$ROOT/scripts/release.sh" --lines 2>/dev/null)
ov=$(grep -oP '^LINES .*\bopen=v\K[0-9]+\.[0-9]+\.[0-9]+' <<<"$rl")
if [ -n "$ov" ] && ! plan_review_done "$ov"; then
  pf=$(plan_review_file "$ov")
  if [ ! -f "$pf" ]; then
    lf=$(git -C $ROOT for-each-ref --sort=-creatordate --count=1 --format='%(refname:short)' 'refs/tags/v*-rc.*')
    # 有凍結但 rc.1 尚未成功的線時，範本的 {{LASTRC}} 改填它（審查 L4）
    fz=$(grep -oP '^LINE \K\S+(?= mainline .*\brc1=pending\b)' <<<"$rl" | tail -1)
    [ -n "$fz" ] && lf="凍結線 v$fz（切點 $(grep -oP "^LINE ${fz//./\\.} mainline .*\bcut=\K[0-9a-f]+" <<<"$rl")，rc.1 尚未成功；最新 rc tag ${lf:-無}）"
    sed -e "s/{{VER}}/$ov/g" -e "s/{{LASTRC}}/${lf:-無}/g" -e "s/{{DATE}}/$(date '+%F %T')/g" "$HANDOFF_DIR/RELEASE-PLAN-next-template.md" > "$pf" \
      && log pump "下一版規劃：開放線 v$ov（上一個 rc：${lf:-無}）→ 建 $(basename "$pf") 推 PM"
  fi
  push "pm-plan-v$ov" 1800 "$RPM" "請執行 $pf（規劃下一版 v$ov：檢視排除／略過、預覽本版任務、決定範圍與版號；Reply 區寫 **規劃完成：** 前不會切 v$ov-rc.1）。$NS"
fi

# 1f 凍結上限（使用者 2026-12-09）：待正式線凍結超過 24 小時仍無 rc.1、或已登記 backport ≥3 → 每線每條件推 PM 一次（建議 --abandon 從 main 重切，或先修 main）；
#    規則本體 lib-release.sh freeze_limit_pump（狀態 $COORD/.pump/freeze-<rc1|bp>-v<X_Y_Z>）
freeze_limit_pump "$rl" "$RPM"

# 1d backlog 完整性（2026-12-07：PM 以 sed 改壞 working copy 的 backlog，推進器與 promote 讀不到任務狀態）：壞了立刻推 PM 還原（30 分鐘一次）
r=$(bash "$(dirname "$0")/backlog-check.sh" | tail -1)
[[ $r == "BACKLOG OK"* ]] || { log pump "backlog 損壞：$r"; push "backlog-broken" 1800 "${RESIDENT[pm]}" "推進器（事實核對）：主 tree 的 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md 損壞：$r。請先還原：git -C /home/ubuntu/Workspace/oh-my-moda restore --source=HEAD -- oh-my-moda/docs/requirements/backlog.md，再用 Edit 工具逐列修改（先 Read；不得用 sed／重導向／python open()）。$NS"; }

# 1c push 前預檢（使用者 2026-12-07「三個都加」）：未推送的範圍有疑似憑證或 >50MB 檔案 → 交 triage（push-preflight.sh 以狀態指紋去重，約 1 秒）
setsid bash "$(dirname "$0")/push-preflight.sh" >/dev/null 2>&1 < /dev/null &

# 3e 閒置的出版阻斷修正單（使用者 2026-12-08：「pump 自動偵測閒置的出版阻斷單也一起做」；起因 FIX-LOOP-TEST-FAILURES-001 約 10 小時沒派出）：
#    派給 swe 的出版阻斷修正單建立滿 BLOCKER_IDLE_MIN（10 分鐘）、沒有 swe 在做、尚未結 → 催 lead（From／To／Assignee 含 triage 時同時給 triage），附名額 n/CAP、
#    各 swe 的 Task ID／優先序／commit 數與建議搶佔對象（名額未滿改為「請立即派工」）；同一張單 1800 秒最多一次；
#    已催 ≥1 次且（連續催 3 次後 10 分鐘〔BLOCKER_RECHECK〕仍閒置，或自判定閒置起 ≥90 分鐘）；或自判定閒置起 ≥180 分鐘一律上報（不論催促是否送出）→ 【上報使用者】送 coordinator。herdr tab list 失敗 → 本輪略過。
#    不自動搶佔（不關 tab、不改 backlog）。辨識、閒置、已結的判斷見 lib-roles.sh blocker_fix_tickets／blocker_idle_scan／blk_closed。
#    觸發事件：handoff/ 寫入、tab 增減、agent idle（event-watch 叫醒推進器）；備援間隔：推進器 600 秒定時；本規則另以 BLOCKER_POLL（120 秒）節流（掃 handoff 約 2 秒）。
#    排在規則 3 lead-spawn 之前：同一輪 lead 先收出版阻斷訊息。規則 2 關過 tab 時不沿用本輪的 tab list（重查）。
if [ $(( $(date +%s) - $(stat -c %Y "$CD/blocker-poll" 2>/dev/null || echo 0) )) -ge "${BLOCKER_POLL:-120}" ]; then
  touch "$CD/blocker-poll"
  while read -r _ p _; do PUSHED[$p]=1; done < <(BLK_TABS_JSON=$([ -z "$TABS_CHANGED" ] && printf '%s' "$tabs") blocker_idle_nudge "${!PUSHED[*]}" | grep '^SENT ')
fi

# 3 lead／Redo：有 Redo 時保留一個 swe 名額給 Redo 專用 dev（使用者 2026-12-06：「有 redo 要獨佔一個 dev，要保證 redo 要有人處理」）
s=$(role_count swe); p=$(pending_count); ra=$(redo_active); rn=$(redo_next || true)
read -r reserve _ < <(python3 -I "$ROOT/scripts/py/lead_slots.py" "$s" "$CAP" "$ra" "$rn"); reserve=${reserve:-0}   # Redo 保留名額：與 lib-roles.sh lead_msg 同一判定（lead_slots.py）
for i in $(python3 -I "$ROOT/scripts/py/redo_hold.py" --backlog "$BACKLOG" filter $(redo_clarify_ids)); do   # Redo 分類為需求待釐清：先推 PM 釐清（[no-redo-dispatch] 列略過，redo_hold.py）
  push "pm-clarify-$i" 1800 "$PM" "請執行 $HANDOFF_DIR/CLARIFY-procedure-pm.md，Task ID: $i，退回檔：$(acc_file "$i")（PM 判定分類為需求待釐清；釐清前不會派 Redo dev）。$NS"; break; done
for i in $(python3 -I "$ROOT/scripts/py/acc_stale.py" --root "$ROOT" pending $(python3 -I "$ROOT/scripts/py/redo_hold.py" --backlog "$BACKLOG" filter $(redo_ids))); do   # Redo 但 qa 已追加「## 重驗」段、最新一輪尚無判定行或已判 PASS：推 PM，判定前不派 Redo dev（acc_stale.py pending；2026-12-20 SA-113）
  push "pm-judge-$i" 1800 "$RPM" "請執行 $HANDOFF_DIR/ACCEPT-procedure-pm.md，Task ID: $i（backlog 為 Redo，但 qa 已在 $(acc_file "$i") 追加「## 重驗」段，最新一輪還沒有判定行或已判 PASS；請判定並依 §4.2 C.3 改 backlog，期間不會派 Redo dev）。$NS"; break; done
if [ -n "$rn" ] && [ -z "$ra" ] && [ "$s" -lt "$CAP" ]; then
  r=$(bash "$(dirname "$0")/swe-redo-start.sh" 2>&1 | tail -1); log pump "Redo：$r"; s=$(role_count swe)
fi
[ "$s" -lt $((CAP - reserve)) ] && [ "$p" -gt 0 ] && push "lead-spawn" 600 "$LEAD" "推進器：$(lead_msg)"
for f in $(find "$HANDOFF_DIR" -maxdepth 1 -name '*-deploy-fail.md' -newermt "$(date -d '-48 hours' +%FT%T)"); do
  push "lead-$(basename "$f" .md)" 1800 "$TRIAGE" "推進器：platform 部署失敗，請執行 $f（決定修正方式並指派新 swe-N）。$NS"
done
# 3c triage（使用者 2026-12-06）：交給 triage 的單（*-triage.md）Reply 區仍空白 → 推 triage 依 TRIAGE-procedure.md 處理
#    含 coordinator 轉交段「## 轉交 triage」的 *-lead.md 一併處理；Reply 區只算到下一個 ## 標題（其後的補充段不算回覆）
#    Reply 須含交接單絕對路徑（$HANDOFF_DIR/…）或「**不需修：**」；只寫 N/A／交 PM／交 lead 視為未處理（2026-12-06 05bfd4b 兩單只請 PM 登錄、無人修）
#    DEVELOP-TEST-fail／INTEGRATE-fail／RELEASE-fail 各只看最新一張（舊的已被後續版本取代）
latest() { ls -t "$HANDOFF_DIR"/$1 2>/dev/null | head -1; }
# 3d 出版阻斷優先（使用者 2026-12-07：「遇到這個卡出版的問題，優先處理」；起因 INTEGRATE-fail-8cb5941 d018 測試 04:58 交 triage，
#    triage 忙 SA-200 衝突 1.5 小時沒處理，v0.1.3 之後 6 小時無法出版）：
#    卡出版的單＝最新 RELEASE-fail-*-triage（2026-12-07 起）、最新 INTEGRATE-fail-*（舊流程）、最新 DEVELOP-TEST-fail-*-triage、BATCH-*-test-fail-triage、INTEGRATE-*-deploy-fail、REGRESS-*-triage 以外的部署失敗單。
#    ① 3c 推送時排在最前面；② 未回覆超過 RELEASE_BLOCK_GRACE（預設 900 秒）且 triage 正在做別的事 → esc 中斷 triage，逾時單合成一則訊息改推（1800 秒最多一次）。
is_reply_done() { awk -v h="$HANDOFF_DIR/" '/^## Reply/{r=1;next} /^## /{r=0} r&&(index($0,h)||/\*\*不需修(：|:)(\*\*|[^*]+\*\*)/){c++} END{exit !(c>0)}' "$1"; }   # bash-ok: 既有 awk 只放寬不需修（冒號全形／半形、粗體可包理由），與 work_audit NOFIX_RE 同步
#    檔名與時間視窗與規則 3e 共用（lib-roles.sh BLOCKER_LATEST_GLOBS 只取最新一張、BLOCKER_WINDOW_GLOBS 取視窗內全部〔*-deploy-fail 只取 INTEGRATE-*，roles.md triage 一節〕、BLOCKER_WINDOW_S）。
BLOCKERS=$( { for gl in "${BLOCKER_LATEST_GLOBS[@]}"; do latest "$gl"; done
              for gl in "${BLOCKER_WINDOW_GLOBS[@]}"; do find "$HANDOFF_DIR" -maxdepth 1 -name "$gl" -newermt "@$(( $(date +%s) - BLOCKER_WINDOW_S ))"; done \
                | awk -F/ '$NF !~ /-deploy-fail\.md$/ || $NF ~ /^INTEGRATE-/'; } | sort -u | while read -r f; do [ -f "$f" ] && ! is_reply_done "$f" && echo "$f"; done)
overdue=""; oldest=0
for f in $BLOCKERS; do
  case "${f##*/}" in RELEASE-fail-*|REGRESS-*) continue ;; esac   # 出版線阻斷單交 rel-triage（專用、不中斷功能 triage；3c 推送）
  age=$(( $(date +%s) - $(stat -c %Y "$f") ))
  [ "$age" -ge "${RELEASE_BLOCK_GRACE:-900}" ] || continue
  overdue+="$f "; [ "$age" -gt "$oldest" ] && oldest=$age
done
k=$CD/release-block-interrupt   # 每輪最多中斷一次，所有逾時單合在同一則訊息（各單分開中斷會互相打斷）
if [ -n "$overdue" ] && [ "$(status_of "$TRIAGE")" = working ] && [ $(( $(date +%s) - $(stat -c %Y "$k" 2>/dev/null || echo 0) )) -ge 1800 ]; then
  herdr agent send-keys "$TRIAGE" esc >/dev/null 2>&1; sleep 3; touch "$k"
  herdr agent prompt "$TRIAGE" "推進器【出版阻斷優先】：下列單卡住出版、最久 $((oldest/60)) 分鐘未處理：${overdue% }。先暫停目前工作（稍後再回來），立即依 $HANDOFF_DIR/TRIAGE-procedure.md 步驟 0 處理並派出修正，裁決寫在各單 Reply。$NS" >/dev/null 2>&1 \
    && { PUSHED[$TRIAGE]=1; log pump "release-block 中斷 triage → ${overdue% }（最久 $((oldest/60)) 分鐘）"; }
fi
for f in $BLOCKERS $( { find "$HANDOFF_DIR" -maxdepth 1 -name '*-triage.md' ! -name 'DEVELOP-TEST-fail-*' ! -name 'RELEASE-fail-*' -newermt "$(date -d '-72 hours' +%FT%T)"; rg -l '^## 轉交 triage' "$HANDOFF_DIR"/*.md 2>/dev/null; } | sort -u | grep -vxF -f <(printf '%s\n' $BLOCKERS)); do
  is_reply_done "$f" && continue
  case "${f##*/}" in RELEASE-fail-*|REGRESS-*|*-rel-triage.md) t=$RTRIAGE ;; *) t=$TRIAGE ;; esac   # *-rel-triage.md 也符合 *-triage.md，收件人是 rel-triage（2026-12-23 PUMP-rel-triage-misroute）
  m="請依 $HANDOFF_DIR/TRIAGE-procedure.md 處理 $f，裁決寫在該檔 Reply"; [[ $f == *-rel-triage.md ]] && m="請依 $f 的 Steps 執行（派給 rel-triage 的工作單，不是 TRIAGE-procedure 裁決單），進度與派出的交接單絕對路徑寫在該檔 Reply"
  push "triage-$(basename "$f" .md)" 1800 "$t" "推進器：$m。$NS"
done

# 4 pm：REQ 檔中尚未出現在 backlog 的
miss=$(for r in $(ls "$SA_DIR" 2>/dev/null | grep -oP '^REQ-\K[0-9]+' | sort -u); do
         rg -q "(REQ|SA)-$r\b" "$BACKLOG" || echo "REQ-$r"; done | tr '\n' ' ')
[ -n "$miss" ] && push "pm-${miss// /_}" 1800 "$PM" "推進器（事實核對）：以下 REQ 尚未出現在 backlog：$miss。請逐一 Read $SA_DIR/<REQ 檔>，排入 $BACKLOG（Source 欄填 sa、狀態 Pending、決定優先序），commit 只提交 backlog（skill reference/handoff.md §4.1 B.7），再 herdr agent prompt wD:pT 通知 lead。$NS"

# 5 sa
sa_rule5   # lib-roles.sh：cc-changelog.sh NEW → 900 秒；UPTODATE／FAIL → 6 小時（FAIL 推原訊息退路）

# 6 驗收（§4.2 C；使用者 2026-12-06：「調整為 qa 做執行驗收測試。pm 做判定」）
#   ①已部署、沒有驗收檔或驗收已過期（驗收後有帶 ID 的程式碼 commit，或該任務 <ID>-swe-… 的 PR 合併比最後一輪 qa 實測新＝修正後重新部署，或最後一輪實測的部署不含、目前部署含該任務程式 commit〔含 cherry-pick〕，或 PM 撤回判定〔ACCEPTANCE WITHDRAWN〕，acc_stale → scripts/py/acc_stale.py）→ 收集後由 qa 執行 ACCEPT-procedure-qa.md（重驗在原檔末尾追加「## 重驗」段；一次最多 QA_ACCEPT_MAX 項；qa tab 不存在時以 qa-start.sh 開）
#   ②有驗收檔但沒有判定行（qa 已實測）→ 推 PM 執行 ACCEPT-procedure-pm.md 判定
#   ③已判定 PASS／FAIL 但 backlog 仍是 Deployed → 推 PM 標 Done／Redo（SA-047、D-004 曾停在這裡）
#   backlog 標 Deployed 的項目一律納入（舊流程的任務沒有 swe 交接單、程式 commit 也未必帶 ID，如 SA-048、SA-059），不再要求 is_deployed。
#   但派 qa 前先核對部署內容（DEPLOYED-PRECHECK 2026-12-20：SA-251 合入 main 就標 Deployed，qa 測舊執行檔假 FAIL）：任務合併不在 deployed.json hash（祖先／合併清單／release 線 cherry-pick；scripts-only 免查）→ 不派 qa、推 lead 一次（6 小時冷卻），見 scripts/py/deploy_contains.py
#   主執行檔不含時再查各並行槽 lines/*/deployed.json（--any-slot，DEPLOYED-PRECHECK-side-slot 2026-12-23：SA-100／SA-064 在並行槽被誤推改回 In Progress）：只在並行槽 → 不派 qa（會測主執行檔）、推 PM 開寫明該槽執行檔的 qa 單（6 小時冷卻）；已有未結案 qa 單涵蓋 → 不派不推
dep_ids=$(rg -oP '^\|\s*\K[A-Za-z]+-[0-9A-Za-z-]+(?=\s*\|(?:[^|]*\|){2}\s*Deployed\s*\|)' "$BACKLOG" 2>/dev/null)
qa_ids=(); pm_pushed=0
#   逐 ID 的 backlog 狀態與驗收是否有效先以 accept_facts.py 一次查完（PUMP-perf 2026-12-24：逐 ID rg＋git＋acc_stale.py 一輪 180～550 秒）；陣列沒有的 ID 退回原函式
r6_ids=$(python3 -I "$ROOT/scripts/py/qa_gate.py" --root "$ROOT" order $dep_ids $(swe_task_ids))   # 去重＋正式版阻斷項排最前：PM 項目每輪只推一個，SA-248 不再排在 SEC-ommd-env 之後（2026-12-15 20:06～22:22 只推 pm-judge-SEC-ommd-env）
declare -A R6_ST=() R6_ACC=()   # bash-ok: 規則 6 批次查詢結果（accept_facts.py 輸出讀入的查表，PUMP-perf）
while IFS=$'\t' read -r r6i r6s r6a; do R6_ST[$r6i]=$r6s; R6_ACC[$r6i]=$r6a; done < <(python3 -I "$ROOT/scripts/py/accept_facts.py" --root "$ROOT" --backlog "$BACKLOG" $r6_ids)
declare -A R6_DM=() R6_DMRC=()   # bash-ok: 規則 6 批次 deploy_contains 結果（PUMP-perf；每行同逐 ID 呼叫，行首對應退出碼 MISSING 1、SLOT 3、SLOT-QA 4、其餘 0；沒有行的 ID 退回逐 ID 呼叫）
r6_dc=(); for id in $r6_ids; do [ "${R6_ST[$id]-}" = Deployed ] && [ "${R6_ACC[$id]-}" != fresh ] && r6_dc+=("$id"); done   # bash-ok: 批次範圍＝Deployed 且驗收非 fresh
while IFS= read -r dl; do read -r dk did _ <<<"$dl"; rc=0; case $dk in DEPLOY-MISSING) rc=1;; DEPLOY-SLOT-QA) rc=4;; DEPLOY-SLOT) rc=3;; esac; R6_DM[$did]=$dl; R6_DMRC[$did]=$rc; done < <(python3 -I "$ROOT/scripts/py/deploy_contains.py" --root "$ROOT" --any-slot --handoff "$HANDOFF_DIR" "${r6_dc[@]}" 2>/dev/null)   # bash-ok: 規則 6 批次（PUMP-perf）
for id in $r6_ids; do   # bash-ok: 既有迴圈改讀上一行先算好的 ID 清單（內容同原 qa_gate.py order）
  st=${R6_ST[$id]-$(backlog_status "$id")}; case "$st" in Deployed|Done) ;; *) continue ;; esac   # bash-ok: 既有行改先查 accept_facts.py 的結果，沒有才逐 ID rg
  if case ${R6_ACC[$id]-} in fresh) true ;; stale) false ;; *) accepted "$id" ;; esac; then   # bash-ok: 既有判斷改先查 accept_facts.py（fresh＝accepted 成立、stale＝不成立），其餘照舊呼叫 accepted
    [ "$st" = Deployed ] && [ $pm_pushed = 0 ] || continue
    case "$(acc_verdict "$id")" in
      PASS) push "pm-done-$id" 1800 "$RPM" "推進器（事實核對）：$id 的驗收檔最後一行是 ACCEPTANCE PASS，但 backlog 仍是 Deployed。請依 §4.2 C.3 把 $id 標為 Done（只改這一列），commit 後回覆 git log -1。$NS" ;;
      FAIL) push "pm-redo-$id" 1800 "$RPM" "推進器（事實核對）：$id 的驗收檔為 ACCEPTANCE FAIL，但 backlog 仍是 Deployed。請依 §4.2 C.3 標 Redo 並通知 lead 重新派工。$NS" ;;
      *)    push "pm-judge-$id" 1800 "$RPM" "請執行 $HANDOFF_DIR/ACCEPT-procedure-pm.md，Task ID: $id（qa 已實測並 commit 驗收檔，等 PM 判定）。$NS" ;;
    esac
    pm_pushed=1; continue
  fi
  [ "$st" = Deployed ] || is_deployed "$id" || continue
  if [ -n "${R6_DM[$id]-}" ]; then dm=${R6_DM[$id]} rc=${R6_DMRC[$id]}; else dm=$(python3 -I "$ROOT/scripts/py/deploy_contains.py" --root "$ROOT" --any-slot --handoff "$HANDOFF_DIR" "$id"); rc=$?; fi   # bash-ok: 既有行改讀上方批次結果（PUMP-perf）
  case $rc in 0) ;; 4) continue ;; 3) push "pm-slot-qa-$id" 21600 "$RPM" "推進器（事實核對）：${dm#DEPLOY-SLOT }。$id 的 Deployed 正確、不要改回 In Progress；qa 驗收不自動派（ACCEPT-procedure-qa.md 會測主執行檔而假 FAIL）。請開 qa 驗收單 $HANDOFF_DIR/<名>-qa.md，寫明 Task ID 與該槽執行檔絕對路徑；該單未結案前推進器不再提醒。$NS"; continue ;; *) push "lead-undeployed-$id" 21600 "$LEAD" "推進器（事實核對）：${dm#DEPLOY-MISSING }（主執行檔與各並行槽都不含）。qa 驗收暫不派。請依 lifecycle.md §4.2 C.1 把 $id 改回 In Progress（PR 合入 main 不標 Deployed；rc 部署 PASS 後才標）或安排進下一個 rc。$NS"; continue ;; esac
  qa_ids+=("$id")
done
#   qa 執行：qa tab 不存在、距上次派工 ≥ 10 分鐘 → 開 qa tab 派這批（qa 正在跑其他交接單時等它關 tab）
[ ${#qa_ids[@]} -gt 0 ] && mapfile -t qa_ids < <(python3 -I "$ROOT/scripts/py/qa_gate.py" --root "$ROOT" order "${qa_ids[@]}")   # 正式版阻斷項（1b PROMOTE WAIT）排最前
if [ ${#qa_ids[@]} -gt 0 ] && ! jq -e '.result.tabs[]|select(.label=="qa")' <<<"$tabs" >/dev/null \
   && [ $(( $(date +%s) - $(stat -c %Y "$COORD/.qa-accept-ids" 2>/dev/null || echo 0) )) -ge 600 ]; then
  printf '%s\n' "${qa_ids[@]:0:${QA_ACCEPT_MAX:-5}}" > "$COORD/.qa-accept-ids"
  re=$(while read -r i; do on_main "docs/acceptance/$i.md" && printf '%s ' "$i"; done < "$COORD/.qa-accept-ids")   # 已有驗收檔＝Redo 修正後重新部署，要重驗
  setsid bash "$(dirname "$0")/qa-start.sh" ACCEPT-procedure-qa.md "Task ID：$(paste -sd' ' "$COORD/.qa-accept-ids")${re:+（重驗：${re% }，在原驗收檔末尾追加「## 重驗」段，見步驟 5）}" >/dev/null 2>&1 < /dev/null &
  log pump "驗收實測交 qa：$(paste -sd' ' "$COORD/.qa-accept-ids")"
fi
python3 -I "$ROOT/scripts/py/qa_gate.py" --root "$ROOT" pump "${qa_ids[@]}" >/dev/null 2>&1   # 殘留 qa tab 不得永久擋規則 6：閒置且無未完成批次 → 關 tab；久無進展 → coordinator（2026-12-14 v0.6.0 卡 D-019／SA-248）
# 6b 驗收回歸（使用者 2026-12-06）：已部署 hash 還沒有回歸報告、且有 qa 納管的驗收腳本 → 背景跑 regress-acceptance.sh（自帶 lock，同一 hash 只跑一次）
#    多版號線（2026-12-07）：主執行檔之外，並行槽 ~/.local/state/oh-my-moda/lines/v*/deployed.json（較舊主線、hotfix）也要回歸；一輪只啟動一個
#    排序與停止（REGRESS-verdict-gate 第 4 點，2026-12-23：rc.3 部署後 rc.2 的回歸仍占鎖；正式版要從最舊的線依序發）：scripts/py/regress_ctl.py
python3 -I "$ROOT/scripts/py/regress_ctl.py" --root "$ROOT" supersede "$MAIN_STAMP" "$LINES"/v*/deployed.json >/dev/null   # 正在跑的回歸已被同線新 rc 取代 → SIGTERM（guard 轉送給 timeout 群組並完成比對／還原後主腳本不開下一支、EXIT 清理；不刪鎖檔）
for dj in $(python3 -I "$ROOT/scripts/py/regress_ctl.py" --root "$ROOT" order "$MAIN_STAMP" "$LINES"/v*/deployed.json); do   # 最舊的待正式線優先、暫緩（regress_ctl.py hold）的線不列
  [ -f "$dj" ] || continue
  if [ "$dj" = "$MAIN_STAMP" ]; then rh=$(jq -r '.hash // empty' "$dj" 2>/dev/null); sv=$(jq -r '.semver // ""' "$dj" 2>/dev/null); [[ $rh =~ ^[0-9a-f]{7,40}$ ]] || continue
  else ok=$(stamp_ok "$dj") || continue; read -r sv rh _ <<<"$ok"              # 並行槽：須通過驗證，且只回歸尚未正式的 rc
       git -C $ROOT rev-parse -q --verify "refs/tags/v${sv%-rc.*}" >/dev/null && continue; fi
  if [ -n "$rh" ] && compgen -G "$RSDIR/tests/acceptance/*.sh" >/dev/null && ! git -C $ROOT cat-file -e "main:$RS/docs/bootstrap/regress-$rh.md" 2>/dev/null \
     && flock -n "$COORD/.regress.lock" true && [ $(( $(date +%s) - $(stat -c %Y "$COORD/.regress-try-$rh" 2>/dev/null || echo 0) )) -ge 3600 ] \
     && python3 -I "$(dirname "$0")/py/mem_gate.py" --root "$ROOT" check regress >/dev/null; then   # 可用記憶體不足：不啟動、不寫戳記（mem_gate.py）
    touch "$COORD/.regress-try-$rh"   # 失敗（沒寫出報告）時 1 小時內不重試
    REGRESS_STAMP=$([ "$dj" != "$MAIN_STAMP" ] && echo "$dj") setsid bash "$(dirname "$0")/regress-acceptance.sh" >> "$COORD/regress-last.log" 2>&1 < /dev/null &
    log pump "驗收回歸 $rh（${sv:-?}）→ regress-acceptance.sh（背景）"; break
  fi
done

# 10d 非批次 PR（coordinator 以 pr-open.sh 開的 pr/<slug>；使用者 2026-12-08：「platform 應該是處理 PR merge 到 main」）：lib-roles.sh pr_land_pump
#   每 PR_POLL（預設 180）秒最多在背景（setsid，flock 防重入）啟動一次 pr-land.sh --scan，本輪讀上一輪的結果（同規則 10b 不阻塞推進器）。
#   READY（--scan 不帶 PRLAND_REVIEW，正常不會出現：pr-approve 與 GitHub Approve 已停用／移除）→ 推 platform 執行 pr-land.sh <n>（同一 head 900 秒一次）；
#   SYNC／SYNC-FAIL（已合入 GitHub、本機 main 未同步）→ 推 platform 重跑（1800 秒一次），連續 3 次失敗 → 以【上報使用者】推 coordinator；
#   FAIL 由 pr-land.sh 通知 coordinator（同一 head 一次），不推 platform；WAIT（含未核准）／ERROR 不動作。
#   觸發事件：CI 結論與核准狀態沒有本機事件來源，隨其他事件順帶檢查；備援間隔：推進器 600 秒定時。
pr_land_pump "$PLAT" "$COORD_PANE" "$CD"

# 7 lead QA 抽審（§4.2 D）：done-audit 抽中但尚無稽核檔
q=$(grep -oP '^\S+ \S+ sample \K[A-Z]+-[0-9]+[a-z]?(?=\s*$)' "$COORD/qa-sample.log" 2>/dev/null | tail -1)   # 只認 done-audit 寫的 sample 行；lead 追加的文字不算
[ -n "$q" ] && ! qa_audited "$q" && push "lead-qa-$q" 1800 "$LEAD" "請執行 $HANDOFF_DIR/QA-SAMPLE-procedure-lead.md，Task ID: $q（每日隨機抽審，§4.2 D）。$NS"

# 7b main 的程式碼只由 task／fix PR（pr-merge.sh，PR-PER-TASK 2026-12-09）或回退用的 batch-done.sh 合入（2026-12-07 起 main 為主幹；起因同 2026-12-06 swe-1082 自行合入 develop 繞過批次驗證）：
#    最近 24 小時 main 第一親代上動到程式碼、卻不是經 PR 合入（merge 的第二親代＝PR 紀錄的 head，或 pr-merge.sh 記錄的 merge commit／其本機同步 commit）或批次合併的 commit
#    → 彙整推 triage 裁決，以最新一筆 hash 為 key。判定在 scripts/py/pr_pump.py main-direct（2026-12-10 A6：不再比對 PR 合併的標題）
dd=$(python3 -I "$ROOT/scripts/py/pr_pump.py" --root "$ROOT" main-direct --since-epoch "$DEVELOP_RETIRED_EPOCH" 2>/dev/null)
if [ -n "$dd" ]; then
  k=$(grep -oP '^\S+ \K[0-9a-f]+' <<<"$dd")
  push "triage-maindirect-$k" 86400 "$TRIAGE" "推進器（事實核對）：main 的程式碼被非批次／非 task PR 方式變動：$dd（main 程式碼只由 task PR 經 pr-merge.sh 合入（或回退用的批次 batch-done.sh），skill reference/lifecycle.md §3）。請查是哪個角色，裁決保留或 revert（revert 也走批次），決定寫在 handoff/MAIN-DIRECT-$k-triage.md 的 ## Reply。$NS"
fi

# 8 主 working tree 不得有程式碼改動（swe 必須在自己的 worktree 工作；2026-12-04 swe-1035 在主 tree 改 crates）。收件人 triage（roles.md triage 收件：主 tree 未提交程式碼、main 非批次變動）；
#   派單名稱 2026-12-14 由 lead-* 改 triage-*（名稱寫 lead 卻送 triage，誤導收件判斷）
dirty=$(git -C $ROOT status --short -- oh-my-moda/crates oh-my-omda/crates 2>/dev/null | awk '{print $2}' | head -5 | tr '\n' ' ')
[ -n "$dirty" ] && push "triage-maintree-${dirty//[^A-Za-z0-9]/_}" 1800 "$TRIAGE" "推進器（事實核對）：主 working tree 有未提交的程式碼改動：$dirty。swe 必須在自己的 worktree 工作（skill reference/lifecycle.md 原 Git Worktree §1）。請找出是哪個 swe（看各 swe pane 的 cwd），先 git diff 備份到 handoff/backup/<TaskID>/，把改動搬回該 swe 的 worktree，再只還原這幾個檔。不得在主 tree commit 這些改動（git-guard 擋；2026-12-14 9fdbd920 被直接 commit 推上 main 致 CI 紅燈），程式碼只經 task PR 合入。$NS"

# 10c review tab（review-start.sh 開，非常駐、不重啟）：以開工紀錄 REVIEW_REC 的 pane 辨識（不看 label）
#   觸發事件：handoff/ 寫入（review 單寫回）與 herdr agent idle 事件叫醒推進器；備援間隔：推進器定時備援（600 秒）。
#   判斷在 scripts/py/pr_pump.py review-tab：該 PR head 的判定已成立 → 閒置時關 tab（判定寫入滿 REVIEW_CLOSE_GRACE 300 秒仍未閒置也關）；審查對象（批次單／pr/* PR 的 OPEN 與 head）已不在進行中且 tab 已開 ≥120 秒 → 閒置時關 tab；
#   還沒判定、已開 ≥120 秒且閒置 → 推它補完（15 分鐘一次）。紀錄的 pane 為 -（建立中）或已不存在 → 不動作。
if read -r rvn rvh rvp _ 2>/dev/null < "$REVIEW_REC" && [ "$rvp" != - ]; then
  rvtab=$(jq -r --arg p "$rvp" '.result.panes[]|select(.pane_id==$p)|.tab_id' <<<"$panes" | head -1)
  if [ -n "$rvtab" ]; then
    rva=$(python3 -I "$ROOT/scripts/py/pr_pump.py" --root "$ROOT" review-tab --batch-file "${bf:-}")   # close｜nudge｜none｜abort（abort：blocked ≥10 分或開工 ≥45 分無判定，review_stuck.py 已擷取畫面並關 tab）
    if [ "$rva" = close ]; then
      # 判定已寫入 PR-<n>-review.md 滿 300 秒仍未閒置（模型卡在思考，2026-12-14 wD:p0G 寫完 PASS 後卡 15 分，review 佇列停擺）→ 不等閒置直接關
      { is_idle "$rvp" || [ $(( $(date +%s) - $(stat -c %Y "$HANDOFF_DIR/PR-$rvn-review.md" 2>/dev/null || date +%s) )) -ge "${REVIEW_CLOSE_GRACE:-300}" ]; } && herdr tab close "$rvtab" >/dev/null 2>&1 && log pump "review PR #$rvn 已判定或審查對象已結束 → tab close"
    elif [ "$rva" = nudge ] && is_idle "$rvp"; then
      push "review-left-$rvn-${rvh:0:12}" 900 "$rvp" "推進器（事實核對）：$HANDOFF_DIR/PR-$rvn-review.md 的 Reply 區還沒有 PR head $rvh 成立的判定。格式：$REVIEW_FMT。請繼續執行該單步驟 3～6；只讀，不改其他檔案。"
    fi
  fi
fi

# 9 qa（原 boot-test）（2026-12-05 使用者：測完關 tab，lead 通知 release 後才以 scripts/qa-start.sh 重開）
#   開 tab（.qa-started）之後 main 有新的 docs/bootstrap/ 報告 commit（probe／usage／accept／tools-parity…，不含 ommd-watch.md），且 qa 閒置 → 關 tab
#   （不比對當下部署 hash：測試期間若又有新部署，仍以「本輪報告已交」為準）
bt=$(jq -r '.result.tabs[]|select(.label=="qa")|.tab_id' <<<"$tabs" | head -1)
if [ -n "$bt" ]; then
  btp=$(jq -r --arg t "$bt" '.result.panes[]|select(.tab_id==$t)|.pane_id' <<<"$panes" | head -1)
  st=$(stat -c %Y "$COORD/.qa-started" 2>/dev/null || echo 0)
  rt=$(git -C $ROOT log -1 --format=%ct main -- docs/bootstrap/ ':!docs/bootstrap/ommd-watch.md' 2>/dev/null || echo 0)   # ommd-watch.md 是 swe-ommd 監控 pane 的紀錄，不算 qa 報告
  # qa-start.sh 在寫 .qa-accept-ids 之後幾秒才 touch .qa-started：容許 120 秒誤差（2026-12-06 09:07 SA-059 差 6 秒，qa tab 閒置 10 小時沒關、規則 6 因此不再派驗收）
  if [ -s "$COORD/.qa-accept-ids" ] && [ "$(stat -c %Y "$COORD/.qa-accept-ids")" -ge $(( st - 120 )) ]; then
    # 驗收實測（規則 6 派的）：指派的 Task ID 都有驗收檔 commit 到 main 才關 tab；閒置但還有缺 → 推 qa 繼續
    left=$(while read -r i; do accepted "$i" || printf '%s ' "$i"; done < "$COORD/.qa-accept-ids")
    if [ -z "$left" ] && is_idle "$btp"; then
      herdr tab close "$bt" >/dev/null 2>&1 && { log pump "qa 驗收實測全數 commit → tab close"; : > "$COORD/.qa-accept-ids"; touch -d "1 hour ago" "$COORD/.qa-accept-ids"; }   # 清空會更新 mtime，退回時間以免規則 6 白等 10 分鐘
    elif [ -n "$left" ] && is_idle "$btp"; then
      push "qa-accept-left-${left// /_}" 900 "$btp" "推進器（事實核對）：以下 Task ID 的驗收檔還沒 commit 到 main：$left。請繼續執行 $HANDOFF_DIR/ACCEPT-procedure-qa.md，每完成一項就 commit 該檔。$NS"
    fi
  elif [ "${rt:-0}" -gt "$st" ] && is_idle "$btp"; then
    herdr tab close "$bt" >/dev/null 2>&1 && log pump "qa 本輪報告已 commit → tab close"
  fi
fi

# 9b 出版專用臨時 tab 收尾（使用者 2026-12-10：「release 專用的 用完即關 不要開著」）：rel-triage／rel-pm 閒置、距上次推送 ≥ REL_CLOSE_GRACE（600 秒）、
#    工作紀錄的交接單都已結（Reply 已裁決／歸檔）→ 關 tab；判斷見 scripts/py/rel_start.py close。rel-swe 由規則 2 在 TASKPR OPEN（wait／done）後關
python3 -I "$ROOT/scripts/py/rel_start.py" --root "$ROOT" close >/dev/null 2>&1   # 關 tab 記在 patrol.log [rel]

# 規則 11：交接單自動 commit（使用者 2026-12-05）。各角色寫交接單後常不 commit，主 tree 未追蹤檔持續累積。
# 只動 handoff/ 頂層 *.md（含子目錄 backup/ 除外）；只提交這些路徑（git commit -- <paths>），不碰其他人的改動；
#   handoff/PR-<n>-review.md 只在和 review 開工紀錄（.review-started 的 PR 編號與 head）對得上時才提交（pr_lib.py handoff-filter，2026-12-09 審查）；
# 每 HANDOFF_COMMIT_EVERY 秒（預設 300）最多一次；index.lock 存在（別人正在 commit）就留到下一輪。
#   pr-land.sh 執行中（持有 .pr-land.lock：推本機 main → GitHub 合併 → 本機 ff 之間）也留到下一輪，減少本機 main 與 merge commit 分岔（2026-12-08；分岔仍由 pr-land.sh 以同步 commit 處理）。
f=$COORD/.handoff-commit; now=$(date +%s); last=$(stat -c %Y "$f" 2>/dev/null || echo 0)
if [ $(( now - last )) -ge "${HANDOFF_COMMIT_EVERY:-300}" ] && [ ! -e "$ROOT/.git/index.lock" ] && flock -n "$COORD/.pr-land.lock" true 2>/dev/null; then
  mapfile -t hp < <(git -C $ROOT status --porcelain -uall -- handoff/ | awk '$1 ~ /^(\?\?|M|A)$/ {print $2}' | grep -E '^handoff/[^/]+\.md$')
  mapfile -t hp < <(python3 -I "$ROOT/scripts/py/pr_lib.py" --root "$ROOT" handoff-filter "${hp[@]}")   # 排除與開工紀錄對不上的 handoff/PR-<n>-review.md（防偽造判定進 main）
  if [ ${#hp[@]} -gt 0 ]; then
    touch "$f"
    if git -C $ROOT add -- "${hp[@]}" 2>/dev/null && git -C $ROOT commit -q -m "handoff: 自動提交 ${#hp[@]} 張交接單（pump 規則 11）" -- "${hp[@]}" 2>/dev/null; then
      log pump "handoff 自動 commit $(git -C $ROOT log -1 --format=%h)：${#hp[@]} 張"
    else
      git -C $ROOT reset -q -- "${hp[@]}" 2>/dev/null; log pump "handoff 自動 commit 失敗（下一輪重試）"
    fi
  fi
fi
# 11b 本機 main 領先 origin/main 且最舊未推 commit 超過 MAIN_PUSH_GRACE（120 秒）→ push-remote.sh 一般模式推（2026-12-23 changelog 未推、Release 頁落後 3 次）；
#     只推 main、不 force、遠端領先不 pull；失敗／分岔持續 → 通知 coordinator。判定見 scripts/py/main_push.py 檔頭
while IFS=$'\t' read -r mk mq mp mm; do push "$mk" "$mq" "$mp" "$mm"; done < <(python3 -I "$ROOT/scripts/py/main_push.py" --root "$ROOT" --every "${MAIN_PUSH_EVERY:-60}" 2>/dev/null)

# 12 swe-ommd 換版備援（使用者 2026-12-05：release 新版時 swe-ommd 換上新版並還原 session，正在跑的等完工）
#    即時觸發在 deploy-ommd.sh 部署 PASS；這裡補漏（例如部署當下腳本失敗）。reload 腳本自帶 flock 與「等完工」。
if [ -f "$COORD/.swe-ommd-session" ] && [ "$(jq -r '.hash // ""' "$HOME/.local/state/oh-my-moda/deployed.json" 2>/dev/null)" != "$(sed -n 's/^bin=//p' "$COORD/.swe-ommd-session")" ]; then
  setsid bash "$(dirname "$0")/swe-ommd-reload.sh" >/dev/null 2>&1 < /dev/null &
fi

# 12b swe-ommd 必須跑 ommd（使用者 2026-12-06：「swe-ommd 還是要用 ommd 跑。那個 tab 為的是驗證 ommd 的結果」）：被改跑 moda 或回到 shell → 背景換回 ommd
[ -f "$COORD/.swe-ommd-session" ] && setsid bash "$(dirname "$0")/swe-ommd-ensure.sh" >/dev/null 2>&1 < /dev/null &

# 14 changelog（使用者 2026-12-06：「changelog 統一只能讓 pm 改，在 main 裡面改完 commit」）：已部署 hash 在 main 的 docs/changelog.md 沒有「部署 <hash>」段落 → 推 PM 寫 changelog 並送【版本更新】
#    多版號線（2026-12-07）：並行槽（較舊主線、hotfix）的部署同樣要有 changelog 段落；一輪推一個
for dj in "$STAMP" "$LINES"/v*/deployed.json; do
  [ -f "$dj" ] || continue; [ "$dj" = "$STAMP" ] || stamp_ok "$dj" >/dev/null || continue
  dh=$(jq -r '.hash // empty' "$dj" 2>/dev/null); [[ $dh =~ ^[0-9a-f]{7,40}$ ]] || continue
  git -C $ROOT show main:docs/changelog.md 2>/dev/null | grep -q "部署 $dh" && continue
  push "pm-changelog-$dh" 1800 "$RPM" "請執行 $HANDOFF_DIR/RELEASE-NOTES-procedure-pm.md：部署 $dh（$(jq -r '.semver // ""' "$dj")；任務 $(jq -r '.tasks' "$dj")）尚未寫入 changelog。寫好在 main commit 後送 coordinator【版本更新】。$NS"; break   # bash-ok: 既有行只改推送對象為 rel-pm（出版專用）
done

# 13 主 tree 未追蹤／未提交檔案（使用者 2026-12-05：「gitignore … 這個 lead 直接處理就好。太多沒 trace 的」）
#    主 working tree 有超過 30 分鐘未處理的 ??／M 檔（handoff/*.md 由規則 11 處理，不計）→ 推 lead 直接裁決：commit、加 .gitignore 或移走；冷卻 1 小時。
mapfile -t untr < <(git -C $ROOT status --porcelain 2>/dev/null | sed -E 's/^.. //' | grep -vE '^handoff/[^/]+\.md$' \
  | while read -r f; do [ -e "$ROOT/$f" ] && [ $(( $(date +%s) - $(stat -c %Y "$ROOT/$f") )) -ge 1800 ] && echo "$f"; done)
if [ ${#untr[@]} -gt 0 ]; then
  push "lead-untracked" 3600 "$LEAD" "推進器（事實核對）：主 working tree 有 ${#untr[@]} 個超過 30 分鐘未處理的未追蹤／未提交檔案：$(printf '%s ' "${untr[@]:0:15}")。請直接裁決並處理（commit 只提交這些路徑／加 .gitignore／移到正確位置），不用問使用者；不屬於你的半成品先問原角色。$NS"
fi

# 15 工作歸屬稽核（使用者 2026-12-09：「怎麼加上確認：各項工作都有角色去確認是否有工作要做」；起因 PR-PER-TASK／PROMOTE-STALE-VERDICT 兩張 lead 單閒置未派工、hold-batch 下合併單無人負責）：
#    未結的交接單／出版阻斷單／合併單／PR／backlog 待派工超過門檻（預設 60 分、出版阻斷 30 分）沒有進展 → 推負責角色；推過仍逾時 ≥2 倍門檻（或 ≥4 倍）、
#    負責方不是 pane（使用者、推進器）、ORPHAN（沒有角色、tab 不存在、負責機制暫停如 hold-batch）→【回覆 coordinator】。判定、門檻與理由見 scripts/py/work_audit.py 檔頭。
#    觸發事件：同推進器（handoff 寫入、refs、agent 狀態）；備援：600 秒定時；work_audit.py 自帶 300 秒節流、gh 結果快取 600 秒。放最後：其他規則同一輪先推。
# 16 退回 PR 逾時重新裁決＋殘留遠端分支回收（使用者 2026-12-14：「要有自動機制去觸發處理。不是人工查」）：判定、門檻、刪除條件見 scripts/py/pr_gc.py 檔頭；去掉 herdr pane 變數同 pr_pump.worker_env（2026-12-20：pane 內執行被 review_merge_denied 拒，分支回收與磁碟清理從未執行）
while IFS=$'\t' read -r gk gq gp gm; do push "$gk" "$gq" "$gp" "$gm"; done < <(env -u HERDR_PANE_ID -u HERDR_TAB_ID -u HERDR_ENV OMMD_PUMP_WORKER=1 python3 -I "$ROOT/scripts/py/pr_gc.py" --root "$ROOT" pump)
while IFS=$'\t' read -r wk wq wp wm; do push "$wk" "$wq" "$wp" "$wm"; done < <(python3 -I "$ROOT/scripts/py/work_audit.py" --root "$ROOT" pump)
