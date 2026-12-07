#!/usr/bin/env bash
# 驗收回歸（使用者 2026-12-06：「好，照建議改，回歸和沙盒清理一起做」）。
# 部署 PASS 後，用已部署的 ommd 在新沙盒重跑 qa 納管的所有驗收腳本 oh-my-moda/tests/acceptance/<TaskID>.sh，
# 抓出已驗收功能被後來的改動弄壞（例：2026-12-06 34f2efa 起每次送出都回 model=moda）。
# 觸發：推進器規則 6b（事件帶動 pump，600 秒定時備援；AGENTS.md「事件觸發為主、loop 備援」）在
#       deployed.json 的 hash 尚無回歸報告時以 setsid 背景執行；同一部署 hash 只跑一次（--force 可重跑）。
# 腳本介面（handoff/ACCEPT-procedure-qa.md）：bash <腳本> <沙盒路徑> <執行檔名>；每條條件印一行 PASS|FAIL|SKIP <#> <說明>；
#       有 FAIL 時 exit 1。
# 產出：oh-my-moda/docs/bootstrap/regress-<hash>.md（main，只提交此檔）；相對上一個正式版的回歸報告新出現、且該任務已驗收通過的 FAIL → handoff/REGRESS-<hash>-triage.md。
# 最後一行：REGRESS PASS <hash> | REGRESS FAIL <hash> <n> | REGRESS SKIP <原因>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
exec 8>"$COORD/.regress.lock"; flock -n 8 || { echo "REGRESS SKIP 另一個回歸執行中"; exit 0; }
DJ=$HOME/.local/state/oh-my-moda/deployed.json
H=$(jq -r '.hash // empty' "$DJ" 2>/dev/null); BIN=$(jq -r '.bin // "ommd"' "$DJ" 2>/dev/null)
[ -n "$H" ] || { echo "REGRESS SKIP 沒有部署紀錄"; exit 0; }
TD=${REGRESS_DIR:-$RSDIR/tests/acceptance}; REL=$RS/docs/bootstrap/regress-$H.md; REP=$ROOT/$REL
mkdir -p "$(dirname "$REP")"   # 2026-12-07：目錄不存在時報告寫不出、同一 hash 每輪重跑
[ -n "${REGRESS_DRY:-}" ] && REP=$REGRESS_DRY   # 測試用：報告寫到指定檔，不 commit、不寫 triage 單
[ "${1:-}" = --force ] || ! git -C $ROOT cat-file -e "main:$REL" 2>/dev/null || { echo "REGRESS SKIP $H 已有回歸報告"; exit 0; }
mapfile -t S < <(ls "$TD"/*.sh 2>/dev/null | sort)
[ ${#S[@]} -gt 0 ] || { echo "REGRESS SKIP 沒有驗收腳本（$TD）"; exit 0; }
SB=$(bash "$ROOT/scripts/boot-sandbox.sh" 2>/dev/null | tail -1 | grep -oP '^SANDBOX \K/\S+?(?=（|\s|$)')
[ -d "$SB" ] || { echo "REGRESS SKIP 建沙盒失敗"; exit 1; }
log regress "開始 $H（${#S[@]} 支腳本，沙盒 $SB）"
# 基準：上一個正式版那個 commit 的回歸報告（審查 C4：以「上一份報告」為基準時，rc.1 的新失敗到 rc.2 就不算新而被洗白）；沒有時退回上一份報告
lf=$(git -C $ROOT tag -l 'v*' | grep -xP 'v\d+\.\d+\.\d+' | sort -V | tail -1)
base=$( [ -n "$lf" ] && git -C $ROOT rev-parse --short=${#H} "$lf^{commit}" 2>/dev/null )
if [ -n "$base" ] && git -C $ROOT cat-file -e "main:$RS/docs/bootstrap/regress-$base.md" 2>/dev/null; then prev=$RS/docs/bootstrap/regress-$base.md; else
prev=$(git -C $ROOT ls-tree --name-only main "$RS/docs/bootstrap/" | grep -P 'regress-[0-9a-f]+\.md$' | grep -v "regress-$H.md" \
       | while read -r f; do printf '%s %s\n' "$(git -C $ROOT log -1 --format=%ct main -- "$f")" "$f"; done | sort -n | tail -1 | cut -d' ' -f2); fi
prevtxt=$( [ -n "$prev" ] && git -C $ROOT show "main:$prev" 2>/dev/null )
rows=""; detail=""; nfail=0; newfail=""
for s in "${S[@]}"; do
  id=$(basename "$s" .sh); t0=$(date +%s)
  out=$(cd "$SB" && timeout "${REGRESS_TIMEOUT:-300}" bash "$s" "$SB" "$BIN" </dev/null 2>&1); rc=$?
  p=$(grep -c '^PASS' <<<"$out"); f=$(grep -c '^FAIL' <<<"$out"); k=$(grep -c '^SKIP' <<<"$out")
  case $rc in 0) r=PASS ;; 124) r=TIMEOUT ;; *) r=FAIL ;; esac
  rows+="| $id | $r | $p | $f | $k | $(( $(date +%s) - t0 ))s | $(git -C $ROOT log -1 --format=%h main -- "${s#$ROOT/}" 2>/dev/null) |"$'\n'
  if [ "$r" != PASS ]; then
    nfail=$((nfail+1))
    detail+="### $id（$r，exit $rc）"$'\n''```'$'\n'"$(tail -20 <<<"$out")"$'\n''```'$'\n'
    # 單一任務驗收沒通過（驗收檔沒有 ACCEPTANCE PASS）→ 只標 Redo、不算整版新失敗（AGENTS.md §6；審查 P0-2）
    if ! git -C $ROOT show "main:$RS/docs/acceptance/$id.md" 2>/dev/null | grep -q 'ACCEPTANCE PASS'; then detail+="（$id 尚未驗收通過，不擋正式版）"$'\n'
    else grep -qP "^\| $id \| (FAIL|TIMEOUT) " <<<"$prevtxt" || newfail+="$id "; fi
  fi
done
{ echo "# 驗收回歸 $H（$BIN $(jq -r '.semver // ""' "$DJ")；$(date '+%F %T')；沙盒 $SB）"
  echo "上一份：${prev:-（無）}。腳本：$TD（${#S[@]} 支）。"
  echo; echo "| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |"; echo "|---|---|---|---|---|---|---|"; printf '%s' "$rows"
  [ -n "$detail" ] && { echo; echo "## 失敗明細"; printf '%s' "$detail"; }
  echo; [ $nfail -eq 0 ] && echo "REGRESS PASS" || echo "REGRESS FAIL $nfail（新出現：${newfail:-無}）"; } > "$REP"
# 正式版改由 release.sh --promote 打（每天一次；回歸沒有新失敗＋本版任務皆已驗收判定），本腳本只產報告（2026-12-07 審查 P0-1）
[ -n "${REGRESS_DRY:-}" ] || { git -C $ROOT add "$REL" && git -C $ROOT commit -q -m "驗收回歸 $H: $([ $nfail -eq 0 ] && echo PASS || echo "FAIL $nfail")" -- "$REL" >/dev/null 2>&1 \
  || log regress "報告 commit 失敗（$REL）"; }
if [ -n "$newfail" ] && [ -z "${REGRESS_DRY:-}" ]; then
  T=$HANDOFF_DIR/REGRESS-$H-triage.md
  cat > "$T" <<EOF
**Task ID:** REGRESS-$H（驗收回歸：已驗收功能在部署 $H 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** triage（wD:pF8）
**Background:** 部署 $H（$BIN）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 ${prev:-無} 中為 PASS 或未列）：${newfail% }。報告：$REP。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 PM 登錄 defect 並派 swe 修；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill；重現：\`cd <新沙盒> && bash $TD/<TaskID>.sh <沙盒> $BIN\`。

## Reply
EOF
  log regress "$H 新失敗 ${newfail% } → $T"
fi
log regress "結束 $H：$([ $nfail -eq 0 ] && echo PASS || echo "FAIL $nfail")"
[ $nfail -eq 0 ] && echo "REGRESS PASS $H" || echo "REGRESS FAIL $H $nfail"
