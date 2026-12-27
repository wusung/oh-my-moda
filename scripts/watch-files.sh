#!/usr/bin/env bash
# 第 1 層：檔案事件推送（inotify）。補「做完但忘了通知下一棒」。
# 路由固定單向：backlog.md → lead；sa/REQ-*.md → pm；handoff/T-*.md 更新 → 該單 From 的 lead。
# 防護：trailing debounce（檔案 45s 無新寫入才送）、破壞性寫入（佔位文字／行數驟減）只記錄並通知寫入者，不往下游推。
set -u
. "$(dirname "$0")/lib-roles.sh"
command -v inotifywait >/dev/null || { echo "inotifywait not found" >&2; exit 1; }
SEEN=$COORD/.watch-files; mkdir -p "$SEEN"
SETTLE=45

key()   { echo "$1" | sed 's#[/ ]#_#g'; }
pane_in() { # file field -> pane；欄位只寫角色名（如 lead）時用 RESIDENT 對照
  local p l
  p=$(rg -o -m1 "\*\*$2:\*\*.*\((wD:p[0-9A-Za-z]+)\)" -r '$1' "$1" 2>/dev/null)
  if [ -z "$p" ]; then l=$(rg -o -m1 "\*\*$2:\*\*\s*([a-z][a-z0-9-]*)" -r '$1' "$1" 2>/dev/null); p=${RESIDENT[$l]:-}; fi
  echo "$p"
}

damaged() { # path -> 0 if suspicious
  local f=$1 k n prev
  rg -q -i 'remains unchanged|rest of (the )?file|\[\.\.\.\]|TODO: fill' "$f" && return 0
  k=$SEEN/$(key "$f").lines; n=$(wc -l < "$f"); prev=$(cat "$k" 2>/dev/null || echo 0)
  if [ "$prev" -gt 20 ] && [ $(( n * 10 )) -lt $(( prev * 7 )) ]; then return 0; fi
  echo "$n" > "$k"; return 1
}

route() { # path
  local f=$1 base from
  base=$(basename "$f")
  if damaged "$f"; then
    case "$f" in
      "$BACKLOG") w=${RESIDENT[pm]} ;;
      "$SA_DIR"/*) w=${RESIDENT[sa]} ;;
      "$HANDOFF_DIR"/*) w=$(pane_in "$f" Assignee) ;;
    esac
    log files "疑似破壞性寫入 $f（佔位文字或行數減少 >30%），不推送"
    [ -n "${w:-}" ] && herdr agent prompt "$w" "監聽偵測：你剛寫入的 $f 疑似被截斷或含佔位文字。請用 git diff／備份比對並還原完整內容，不得以佔位文字取代既有段落。$NS" >/dev/null 2>&1
    return
  fi
  case "$f" in
    "$BACKLOG")
      CAP=$(cat "$COORD/.pump/swe-cap" 2>/dev/null); [[ $CAP =~ ^[1-9]$ ]] || CAP=2   # 常駐程序：每次 backlog 變更前重讀最新上限（PUMP-no-dispatch-while-throttled）
      if python3 -I "$ROOT/scripts/py/swe_cap.py" throttle-check "$CAP" >/dev/null 2>&1; then
        log files "backlog 更新：NIM 限流中（CAP=$CAP），不推 lead，只記 log"; return
      fi
      m=$(lead_msg); [[ "$m" == *"swe 有空位"* ]] || { log files "backlog 更新，Pending 可派 0（${m%%，backlog*}），不推 lead"; return; }   # 可派數 0（滿或只剩 Redo 保留名額，lead_slots.py）不送（2026-12-22 LEAD-MSG-redo-reserve）
      herdr agent prompt "${RESIDENT[lead]}" "推送：pm 已更新 $BACKLOG。$m" >/dev/null 2>&1
      log files "backlog 更新 → lead" ;;
    "$SA_DIR"/REQ-*.md)
      herdr agent prompt "${RESIDENT[pm]}" "推送：sa 新增／更新 $f。請 Read 後決定是否採用並更新 backlog 排序，再推送受影響的 lead。$NS" >/dev/null 2>&1
      log files "sa $base → pm" ;;
    "$HANDOFF_DIR"/T-*.md)
      from=$(pane_in "$f" From)
      [ -n "$from" ] || { log files "$base 無 From pane，略過"; return; }
      [ "$from" = wD:p12 ] && { log files "$base 更新（From=coordinator，僅記錄）"; return; }
      herdr agent prompt "$from" "推送：交接單 $f 有更新（可能是 Assignee 的 Reply 回報）。請 Read 並依 Acceptance Criteria 驗收；驗收後依推送規則從 $BACKLOG 取下一項。$NS" >/dev/null 2>&1
      log files "$base 更新 → $from" ;;
  esac
}

settle_then_route() { # path mtime
  sleep $SETTLE
  [ -f "$1" ] || return
  [ "$(stat -c %Y "$1")" = "$2" ] || return   # 期間又有寫入，交給較晚的那次
  route "$1"
}

for f in "$HANDOFF_DIR"/T-*.md "$BACKLOG" "$SA_DIR"/REQ-*.md; do  # 既有檔案視為已見，之後的修改才推送
  [ -f "$f" ] || continue; : > "$SEEN/$(key "$f").seen"; wc -l < "$f" > "$SEEN/$(key "$f").lines"
done
log files "watch-files 啟動"
inotifywait -m -r -q -e close_write -e moved_to --format '%w%f' \
  --exclude '/(backup|target|\.git)/' "$HANDOFF_DIR" "$(dirname "$BACKLOG")" |
while read -r f; do
  case "$f" in
    "$BACKLOG"|"$SA_DIR"/REQ-*.md|"$HANDOFF_DIR"/T-*.md) ;;
    *) continue ;;
  esac
  k=$SEEN/$(key "$f").seen
  if [ "$f" != "$BACKLOG" ] && [ ! -e "$k" ] && [ "${f#$HANDOFF_DIR}" != "$f" ]; then
    : > "$k"; wc -l < "$f" > "$SEEN/$(key "$f").lines"; continue  # 交接單新建＝指派者自己寫的，不推送
  fi
  : > "$k"
  settle_then_route "$f" "$(stat -c %Y "$f" 2>/dev/null)" &
done
