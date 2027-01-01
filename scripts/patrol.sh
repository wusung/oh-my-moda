#!/usr/bin/env bash
# 第 3 層：安全網輪詢（由 coordinator-watch.sh 每 30 分鐘呼叫）。
# 負責：空殼 pane 啟動 moda、權限模式非 bypass 時重啟恢復、blocked 記錄（不自動回答）、swe-N 閒置以事實核對（swe_facts）決定提示本人／關 tab／通知 lead、主 tree detached HEAD 自動接回、
#       常駐角色的 watch-idle 程序掛掉時代為提示。
# 規則：同一 pane 連續 2 次巡檢都是 idle/done 才提示一次，恢復 working 後重新計數。
set -u
. "$(dirname "$0")/lib-roles.sh"
STATE=$COORD/.patrol-state
touch "$STATE"

# swe-ommd 停滯檢查：左 pane 工作中但 worktree 久無進展 → 叫右 pane 查（scripts/py/ommd_progress.py 檔頭）
r=$(python3 -I "$ROOT/scripts/py/ommd_progress.py" --root "$ROOT" 2>&1 | tail -1); case "$r" in "OMMD-PROGRESS OK"|"OMMD-PROGRESS WAIT"*|"OMMD-PROGRESS SKIP"*) ;; *) log patrol "$r" ;; esac


tabs=$(herdr tab list --workspace $WS | jq -r '.result.tabs[] | "\(.tab_id)\t\(.label)"')
panes=$(herdr pane list --workspace $WS)
: > "$STATE.new"
while IFS=$'\t' read -r tab label; do
  case "$label" in lead|pm|sa|triage|architect|swe-*|rel-*|test-*|qa-*|qa|test|platform) ;; *) continue ;; esac   # rel-*：出版專用臨時 tab（同 qa）
  pane=$(jq -r --arg t "$tab" '[.result.panes[]|select(.tab_id==$t)][0].pane_id' <<<"$panes")
  agent=$(jq -r --arg p "$pane" '.result.panes[]|select(.pane_id==$p)|.agent // "null"' <<<"$panes")
  st=$(jq -r --arg p "$pane" '.result.panes[]|select(.pane_id==$p)|.agent_status // "none"' <<<"$panes")
  if [ "$agent" = null ] && [ -f "$COORD/.ommd-tab-$label" ]; then
    st=$(ommd_status "$pane"); [ "$st" = none ] && log patrol "$label $pane ommd 已結束、回到 shell（pump 規則 12b swe-ommd-ensure.sh 會重啟）"; continue
  fi
  # 空殼須連續 90 秒以上才補跑 moda：新開的 tab moda 仍在啟動時 herdr 尚未辨識 agent，立即補跑會把「moda」打進 moda 當提示詞（2026-12-06 swe-1116）
  em="$COORD/.empty-${pane//:/_}"
  if [ "$agent" = null ]; then
    [ -f "$em" ] || { date +%s > "$em"; continue; }
    [ $(( $(date +%s) - $(cat "$em") )) -ge 90 ] || continue
    cmd=moda; [[ $label =~ ^(architect|lead)$ ]] && cmd=moda-opus   # 固定用 Opus（使用者 2026-12-26 architect、2026-12-27 lead）
    rm -f "$em"; log patrol "$label $pane 空殼 → pane run $cmd"; herdr pane run "$pane" "$cmd" >/dev/null 2>&1; continue
  fi
  rm -f "$em"
  if [ "$st" = blocked ]; then log patrol "$label $pane blocked（不自動回答，需人工查看）"; continue; fi
  if [ "$st" != idle ] && [ "$st" != "done" ]; then continue; fi
  bash "$(dirname "$0")/bypass-guard.sh" "$label" "$pane" && continue   # 備援；即時處理在 event-watch.sh
  continue   # 閒置推進改由 pump.sh 依事實處理（swe-N、lead、pm、sa），巡邏只負責空殼／blocked／上限／主 tree／稽核
  if [ -n "${RESIDENT[$label]:-}" ] && pgrep -f "watch-idle\.sh $label\$" >/dev/null; then continue; fi
  prev=$(awk -v p="$pane" '$1==p{print $2}' "$STATE")
  n=$(( ${prev:-0} + 1 )); echo "$pane $n" >> "$STATE.new"
  [ "$n" -eq 2 ] || continue
  if [[ "$label" == swe-* ]]; then
    IFS=$'\t' read -r stage id fact <<<"$(swe_facts "$label")"
    if [ "$stage" = done ]; then
      herdr tab close "$tab" >/dev/null 2>&1 && log patrol "$label $id 事實核對完工 → tab close"
    elif [ "$stage" = unknown ]; then
      herdr agent prompt "${RESIDENT[triage]}" "巡檢（事實核對）：$label（$id）idle，狀態無法判定：$fact 請查明並處理。$NS" >/dev/null 2>&1 && log patrol "$label $id unknown → 通知 triage"
    else
      herdr agent prompt "$pane" "巡檢（事實核對，不依你的回報）：$id 目前卡在「$stage」。$fact 只做這一步，做完貼真實輸出。$NS" >/dev/null 2>&1 && log patrol "$label $id $stage → 提示本人"
    fi
  elif m=$(msg_for "$label"); then
    herdr agent prompt "$pane" "$m" >/dev/null 2>&1 && log patrol "$label $pane idle（watch-idle 未執行）→ 提示"
  elif o=$(owner_for "$label"); then
    herdr agent prompt "$o" "巡檢：$label（tab $tab, pane $pane）已 idle 兩次巡檢。請驗收其交付物；完成就 herdr tab close $tab，未完成就退回或改派。$NS" >/dev/null 2>&1 \
      && log patrol "$label $pane idle → 通知 $o"
  fi
done <<<"$tabs"
mv "$STATE.new" "$STATE"

# 主 working tree 必須在 main：detached HEAD 且 main 為其祖先 → 快轉並接回（不動工作檔）；否則只通知 lead。
if ! git -C $ROOT symbolic-ref -q HEAD >/dev/null; then
  h=$(git -C $ROOT rev-parse HEAD)
  if git -C $ROOT merge-base --is-ancestor main "$h"; then
    git -C $ROOT update-ref -m "patrol: ff main to detached HEAD" refs/heads/main "$h" && git -C $ROOT symbolic-ref HEAD refs/heads/main \
      && log patrol "主 tree detached HEAD $h → main 快轉並接回"
  else
    herdr agent prompt "${RESIDENT[triage]}" "巡檢：主 working tree 為 detached HEAD（$h），且與 main 分岔，無法自動接回。請決定合併方式；禁止 reset --hard。$NS" >/dev/null 2>&1 && log patrol "主 tree detached 且分岔 → 通知 triage"
  fi
fi

# 實例上限稽核：任一角色超過 CAP 即通知 lead（冷卻 1800s）
over=""
{ c=$(role_count swe); [ "$c" -gt "$CAP" ] && over+="swe=$c "; }
{ c=$(role_count rel-swe); [ "$c" -gt "$REL_CAP" ] && over+="rel-swe=$c/$REL_CAP "; }   # 出版專用名額另計（不計入 CAP）
for r in test qa; do c=$(role_count $r); [ "$c" -gt 0 ] && over+="$r=$c(已停用) "; done
if [ -n "$over" ]; then
  f=$COORD/.patrol-over; now=$(date +%s); last=$(stat -c %Y "$f" 2>/dev/null || echo 0)
  if [ $(( now - last )) -ge 1800 ]; then
    herdr agent prompt "${RESIDENT[lead]}" "巡檢（實測）：實例超過上限 $CAP：$over。請依 skill reference/roles.md（swe-N、原 §8）關閉多餘或已完工的實例（先保存 WIP），回覆 herdr tab list 實際輸出。不要 prompt 自己。$NS" >/dev/null 2>&1 \
      && { touch "$f"; log patrol "超量 $over → 通知 lead"; }
  else log patrol "超量 $over（冷卻中）"; fi
fi

# 每日 Done 稽核（24h 一次）：backlog Done 項目逐項以事實核對，不一致通知 lead。
f=$COORD/.done-audit; now=$(date +%s); last=$(stat -c %Y "$f" 2>/dev/null || echo 0)
if [ $(( now - last )) -ge 86400 ]; then touch "$f"; "$(dirname "$0")/done-audit.sh" >/dev/null 2>&1; log patrol "done-audit 執行"; fi

# 批次殘留（使用者 2026-12-08：批次 1854 撤下時只寫了報告、分支與 worktree 沒刪，triage 卻回報已撤下）：
#   ① main 已有 docs/batches/<id>.md、本機卻還有 batch-<id> 分支或 worktree → batch-abandon.sh <id> --cleanup-only（只清本機殘留；
#      PR 仍開著或狀態無法確認就不清，回 FAIL 交 triage；其他批次腳本持鎖中就 SKIP）。
#   ② 沒有報告、也沒有批次單（handoff/BATCH-<id>-platform.md）且超過 24 小時的 batch-* 分支／worktree（含名稱不合規者）→ 只告警 triage（每天一次），不刪。
#   觸發：本巡邏（PATROL_INTERVAL，時間型安全網；批次報告 commit 不另設事件，清理不急）。
for b in $( { git -C $ROOT for-each-ref --format='%(refname:short)' 'refs/heads/batch-*'; git -C $ROOT worktree list --porcelain | sed -n 's#^worktree .*/\(batch-[^/]*\)$#\1#p'; } | sort -u); do
  id=${b#batch-}
  if [[ $id =~ ^[0-9]{8}-[0-9]{4}$ ]] && git -C $ROOT cat-file -e "main:docs/batches/$id.md" 2>/dev/null; then
    r=$(bash "$(dirname "$0")/batch-abandon.sh" "$id" --cleanup-only 2>&1 | tail -1)
    case "$r" in "BATCH-ABANDON OK $id（報告已存在，沒有殘留）"|"BATCH-ABANDON SKIP"*) ;; "BATCH-ABANDON OK"*) log patrol "批次殘留清理 $id：$r" ;;
      *) log patrol "批次殘留清理失敗 $id：$r"
         m=$COORD/.patrol-batchleft-$id; [ $(( $(date +%s) - $(stat -c %Y "$m" 2>/dev/null || echo 0) )) -ge 86400 ] && { touch "$m"
           herdr agent prompt "${RESIDENT[triage]}" "巡邏（事實核對）：批次 $id 的報告已在 main，但本機 batch-$id 分支／worktree 清不掉：$r。請查明（不要宣稱已清除，附 git -C $ROOT worktree list | grep batch-$id 的真實輸出）。" >/dev/null 2>&1; } ;;
    esac
  elif [ ! -f "$HANDOFF_DIR/BATCH-$id-platform.md" ]; then
    t=$(git -C $ROOT log -1 --format=%ct "refs/heads/$b" 2>/dev/null || stat -c %Y "$ROOT-wt/$b" 2>/dev/null || echo 0)
    m=$COORD/.patrol-batchorphan-$id
    if [ $(( $(date +%s) - t )) -ge 86400 ] && [ $(( $(date +%s) - $(stat -c %Y "$m" 2>/dev/null || echo 0) )) -ge 86400 ]; then touch "$m"
      log patrol "批次孤兒 $b：沒有報告也沒有批次單，超過 24 小時"
      herdr agent prompt "${RESIDENT[triage]}" "巡邏（事實核對）：$b 沒有 main 上的批次報告、也沒有 handoff/BATCH-$id-platform.md，已超過 24 小時。請確認是否為廢棄批次：是 → git -C $ROOT worktree remove --force $ROOT-wt/$b（若存在）與 git -C $ROOT branch -D $b，附真實輸出；否 → Reply 寫明用途。" >/dev/null 2>&1
    fi
  fi
done
