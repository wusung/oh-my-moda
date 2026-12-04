#!/usr/bin/env bash
# 第 5 層：事實驅動推進器（由 coordinator-watch.sh 每 PUMP_INTERVAL 秒呼叫）。
# 目的：工作流不停在任何一個 tab。不靠 agent 記得交棒，也不靠定時催促；
#       每輪從 git／檔案／交棒紀錄算出「下一步卡在誰」，只推那個角色，並附具體動作。
# 規則：只推 idle/done 的 agent；同一件事有冷卻（避免重複轟炸）；沒有可做的事就不推。
#   1 platform：release 交接單已寫、platform 未收到、DEPLOYMENTS.md 未記錄 → 直接送「請執行 <交接單>」
#   2 swe-N  ：依 swe_facts 階段推本人；完工（done）→ 關 tab、通知 lead
#   3 lead   ：swe 有空位且 backlog 有 Pending → 推 lead 開新 swe；有 deploy-fail 交接單 → 推 lead 處理
#   4 pm     ：有 REQ 尚未出現在 backlog（REQ-NNN 或 SA-NNN 皆算）→ 推 pm 吸收
#   5 sa     ：閒置即推繼續寫下一份 REQ（sa 永遠有事做）
#   6 pm     ：任務已部署但無驗收檔 → 推 pm 執行 ACCEPT-procedure（§4.2 C）
#   7 lead   ：done-audit 抽中的任務尚無 QA 稽核檔 → 推 lead 執行 QA-SAMPLE-procedure（§4.2 D）
#   8 lead   ：主 working tree 的 crates/ 有未提交改動（swe 越界）→ 推 lead 搬回 worktree
set -u
. "$(dirname "$0")/lib-roles.sh"
CD=$COORD/.pump; mkdir -p "$CD"
LEAD=${RESIDENT[lead]}; PM=${RESIDENT[pm]}; SA=${RESIDENT[sa]}; PLAT=wD:pZ
declare -A PUSHED=()
is_idle() { local s; s=$(status_of "$1"); [ "$s" = idle ] || [ "$s" = "done" ]; }
push() { # key cooldown_s pane msg
  local f=$CD/${1//[^A-Za-z0-9_-]/_} now; now=$(date +%s)
  [ $(( now - $(stat -c %Y "$f" 2>/dev/null || echo 0) )) -lt "$2" ] && return 0
  [ -n "${PUSHED[$3]:-}" ] && return 0   # 同一輪同一 pane 只推一次
  is_idle "$3" || return 0
  herdr agent prompt "$3" "$4" >/dev/null 2>&1 && { touch "$f"; PUSHED[$3]=1; log pump "$1 → $3"; }
}

# 1 platform：未送達且未部署的 release（只看 48 小時內的交接單，一次一張）
for rel in $(find "$HANDOFF_DIR" -maxdepth 1 -name '*-release.md' -newermt '-48 hours' -printf '%T@ %p\n' | sort -n | cut -d' ' -f2); do
  id=$(basename "$rel" -release.md)
  grep -qw -- "$id" "$ROOT/DEPLOYMENTS.md" 2>/dev/null && continue
  release_received "$rel" && continue
  push "plat-$id" 1800 "$PLAT" "請執行 $rel"
  break
done

# 2 swe-N
tabs=$(herdr tab list --workspace $WS); panes=$(herdr pane list --workspace $WS)
while IFS=$'\t' read -r tab label; do
  pane=$(jq -r --arg t "$tab" '[.result.panes[]|select(.tab_id==$t)][0].pane_id' <<<"$panes")
  is_idle "$pane" || continue
  IFS=$'\t' read -r stage id fact <<<"$(swe_facts "$label")"
  case "$stage" in
    done)    herdr tab close "$tab" >/dev/null 2>&1 && { log pump "$label $id 完工 → tab close";
             herdr agent prompt "$LEAD" "推進器（事實核對）：$label（$id）已 merge、已清理、platform 已收 release，已關閉；swe 名額 +1。" >/dev/null 2>&1; } ;;
    unknown) push "swe-$label-unknown" 1800 "$LEAD" "推進器（事實核對）：$label（$id）閒置且狀態無法判定：$fact 請查明處理。$NS" ;;
    *)       push "swe-$label-$stage" 600 "$pane" "推進器（事實核對，不依你的回報）：$id 目前在「$stage」。$fact 只做這一步，做完貼真實輸出，然後繼續下一步直到 release。$NS" ;;
  esac
done < <(jq -r '.result.tabs[]|select(.label|test("^swe-[0-9]+$"))|"\(.tab_id)\t\(.label)"' <<<"$tabs")

# 3 lead
s=$(role_count swe); p=$(pending_count)
[ "$s" -lt "$CAP" ] && [ "$p" -gt 0 ] && push "lead-spawn" 600 "$LEAD" "推進器：$(lead_msg)"
for f in $(find "$HANDOFF_DIR" -maxdepth 1 -name '*-deploy-fail.md' -newermt '-48 hours'); do
  push "lead-$(basename "$f" .md)" 1800 "$LEAD" "推進器：platform 部署失敗，請執行 $f（決定修正方式並指派新 swe-N）。$NS"
done

# 4 pm：REQ 檔中尚未出現在 backlog 的
miss=$(for r in $(ls "$SA_DIR" 2>/dev/null | grep -oP '^REQ-\K[0-9]+' | sort -u); do
         rg -q "(REQ|SA)-$r\b" "$BACKLOG" || echo "REQ-$r"; done | tr '\n' ' ')
[ -n "$miss" ] && push "pm-${miss// /_}" 1800 "$PM" "推進器（事實核對）：以下 REQ 尚未出現在 backlog：$miss。請逐一 Read $SA_DIR/<REQ 檔>，排入 $BACKLOG（Source 欄填 sa、狀態 Pending、決定優先序），commit 只提交 backlog（AGENTS.md §4.1 B.7），再 herdr agent prompt wD:pT 通知 lead。$NS"

# 5 sa
push "sa-continue" 900 "$SA" "$(msg_for sa)"

# 6 pm 驗收（§4.2 C）：程式碼已部署、沒有驗收檔、不是 Redo → 一次推一個（最舊的先）
for id in $(swe_task_ids); do
  st=$(backlog_status "$id"); case "$st" in Deployed|Done) ;; *) continue ;; esac
  accepted "$id" && continue
  is_deployed "$id" || continue
  push "pm-accept-$id" 1800 "$PM" "請執行 $HANDOFF_DIR/ACCEPT-procedure-pm.md，Task ID: $id（backlog 狀態 $st，程式碼已部署 $(jq -r '.bin+" @ "+.hash' "$STAMP")，尚無驗收檔）。$NS"
  break
done

# 7 lead QA 抽審（§4.2 D）：done-audit 抽中但尚無稽核檔
q=$(grep -oP '^\S+ \S+ sample \K[A-Z]+-[0-9]+[a-z]?(?=\s*$)' "$COORD/qa-sample.log" 2>/dev/null | tail -1)   # 只認 done-audit 寫的 sample 行；lead 追加的文字不算
[ -n "$q" ] && ! qa_audited "$q" && push "lead-qa-$q" 1800 "$LEAD" "請執行 $HANDOFF_DIR/QA-SAMPLE-procedure-lead.md，Task ID: $q（每日隨機抽審，§4.2 D）。$NS"

# 8 主 working tree 不得有程式碼改動（swe 必須在自己的 worktree 工作；2026-12-04 swe-1035 在主 tree 改 crates）
dirty=$(git -C $ROOT status --short -- oh-my-moda/crates oh-my-omda/crates 2>/dev/null | awk '{print $2}' | head -5 | tr '\n' ' ')
[ -n "$dirty" ] && push "lead-maintree-${dirty//[^A-Za-z0-9]/_}" 1800 "$LEAD" "推進器（事實核對）：主 working tree 有未提交的程式碼改動：$dirty。swe 必須在自己的 worktree 工作（AGENTS.md Git Worktree §1）。請找出是哪個 swe（看各 swe pane 的 cwd），先 git diff 備份到 handoff/backup/<TaskID>/，把改動搬回該 swe 的 worktree，再只還原這幾個檔。$NS"
