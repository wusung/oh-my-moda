#!/usr/bin/env bash
# 出版現況（唯讀）：列出正式版 promote 的每個條件與目前候選版的狀態，不打 tag、不改任何檔案。
# 用途：查「為什麼還沒出正式版」時用這支，不要用 release.sh --promote（條件成立時會真的打 tag）。
# 最後一行：STATUS READY v<X.Y.Z> | STATUS WAIT <未滿足條件數> | STATUS NONE <說明>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
RS=oh-my-moda; STAMP=$HOME/.local/state/oh-my-moda/deployed.json; CAD=$ROOT/docs/releases/cadence.md; PLAN=$ROOT/docs/releases/next.md
field() { grep -oP "^\s*(?:[-*]\s*)?\*\*$1(?:：\*\*|:\*\*|\*\*\s*[：:])\s*\K.*" "$2" 2>/dev/null | head -1; }
AFTER=$(field 正式版時間（每天幾點後） "$CAD" | grep -oP '^\d+' || echo 18); GAP=$(field 候選版最短間隔（分鐘） "$CAD" | grep -oP '^\d+' || echo 120)
SV=$(jq -r '.semver // ""' "$STAMP" 2>/dev/null); H=$(jq -r '.hash // ""' "$STAMP" 2>/dev/null)
lf=$(git -C $ROOT tag -l 'v*' | grep -xP 'v\d+\.\d+\.\d+' | sort -V | tail -1)
echo "部署中：${SV:-無} @ ${H:-?}｜最新正式版：${lf:-無}｜cadence：候選版間隔 ${GAP} 分、正式版 ${AFTER} 點後"
[ -f "$PLAN" ] && echo "計畫檔：版號 $(field 版號 "$PLAN")｜排除 $(field 排除 "$PLAN")" || echo "計畫檔：無（沿用未正式的版號或自動 PATCH）"
[[ $SV =~ ^([0-9]+\.[0-9]+\.[0-9]+)-rc\.[0-9]+$ ]] || { echo "STATUS NONE 部署中的不是候選版"; exit 0; }
FV=${BASH_REMATCH[1]}; wait=0
ck() { if [ "$1" = ok ]; then echo "  ✅ $2"; else echo "  ❌ $2"; wait=$((wait+1)); fi; }
echo "v$FV 正式版條件："
git -C $ROOT rev-parse -q --verify "refs/tags/v$FV" >/dev/null && { echo "STATUS NONE v$FV 已是正式版"; exit 0; }
[ "$(date +%-H)" -ge "$AFTER" ] && ck ok "時間：已過 $AFTER:00" || ck no "時間：每天 $AFTER:00 後（現在 $(date +%H:%M)）"
td=""; for t in $(git -C $ROOT tag -l 'v*' | grep -xP 'v\d+\.\d+\.\d+'); do [ "$(git -C $ROOT for-each-ref --format='%(taggerdate:short)' refs/tags/$t)" = "$(date +%F)" ] && td=$t; done
[ -z "$td" ] && ck ok "今天尚未打過正式版" || ck no "今天已打過正式版 $td"
rt=$(git -C $ROOT show "main:$RS/docs/bootstrap/regress-$H.md" 2>/dev/null | tail -1)
if [ -z "$rt" ]; then ck no "回歸：$H 的報告還沒產生（推進器規則 6b 會跑）"
elif [[ $rt == "REGRESS PASS" || $rt == *"新出現：無）" ]]; then ck ok "回歸：$rt"; else ck no "回歸有新失敗：$rt"; fi
ids=$(grep -oP '^- 任務：\K.*' "$ROOT/docs/releases/v$SV.md" 2>/dev/null | grep -oP '\b[A-Z]+-[0-9]+[a-z]?\b' | sort -u)
open=""; sum=""; for i in $ids; do st=$(grep -m1 -P "^\|\s*$i\s*\|" "$BACKLOG" | grep -oP '\|\s*\K(Done|Redo|Deployed|Pending|In Progress|Pending-Impact)(?=\s*\|)' | head -1)
  acc=""; [ -f "$ROOT/$RS/docs/acceptance/$i.md" ] && acc=$(tail -1 "$ROOT/$RS/docs/acceptance/$i.md" | grep -oP 'ACCEPTANCE (PASS|FAIL)|QA 實測：\w+') || acc="無驗收檔"
  sum+="    $i ${st:-?}（${acc:-驗收中}）"$'\n'; [[ $st == Done || $st == Redo ]] || open+="$i "; done
[ -z "$open" ] && ck ok "本版任務皆已判定 Done／Redo" || ck no "本版任務尚未判定：${open% }"
printf '%s' "$sum"
r=$(bash "$ROOT/scripts/backlog-check.sh" | tail -1); [[ $r == "BACKLOG OK"* ]] || echo "  ⚠ backlog 損壞（$r），推進器讀到的狀態不可信"
ls "$HANDOFF_DIR"/RELEASE-fail-*-triage.md "$HANDOFF_DIR"/REGRESS-*-triage.md 2>/dev/null | sed 's#.*/#  ⚠ 未結的出版阻斷單：#'
[ $wait -eq 0 ] && echo "STATUS READY v$FV（推進器規則 1b 下一輪會打正式版）" || echo "STATUS WAIT $wait"
