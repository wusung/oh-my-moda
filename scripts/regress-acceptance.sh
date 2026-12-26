#!/usr/bin/env bash
# 驗收回歸（使用者 2026-12-06：「好，照建議改，回歸和沙盒清理一起做」）。
# 部署 PASS 後，用已部署的 ommd 在新沙盒重跑 qa 納管的所有驗收腳本 oh-my-moda/tests/acceptance/<TaskID>.sh，
# 抓出已驗收功能被後來的改動弄壞（例：2026-12-06 34f2efa 起每次送出都回 model=moda）。
# 觸發：推進器規則 6b（事件帶動 pump，600 秒定時備援；skill reference/automation.md「事件觸發為主、loop 備援」）在
#       deployed.json 的 hash 尚無回歸報告時以 setsid 背景執行；同一部署 hash 只跑一次（--force 可重跑）。
# 腳本介面（handoff/ACCEPT-procedure-qa.md）：bash <腳本> <沙盒路徑> <執行檔名>；每條條件印一行 PASS|FAIL|SKIP <#> <說明>；
#       有 FAIL 時 exit 1。
# 產出：oh-my-moda/docs/bootstrap/regress-<hash>.md（main，只提交此檔）；相對上一個正式版的回歸報告新出現、且該任務已驗收通過的 FAIL → handoff/REGRESS-<hash>-triage.md。
# 最後一行：REGRESS PASS <hash> | REGRESS FAIL <hash> <n> | REGRESS SKIP <原因>
set -uo pipefail
export SHELL=/bin/bash   # REGRESS-shell-fish（2026-12-23）：推進器環境 SHELL=/usr/bin/fish，驗收腳本的 `script -qec` 以 $SHELL 執行指令 → 互動項目假失敗；固定 bash（moda_env.py 同設）
. "$(dirname "$0")/lib-roles.sh"
exec 8>"$COORD/.regress.lock"; flock -n 8 || { echo "REGRESS SKIP 另一個回歸執行中"; exit 0; }
. "$(dirname "$0")/lib-release.sh"
# REGRESS_STAMP：並行版號線的部署紀錄（~/.local/state/oh-my-moda/lines/v<X.Y.Z>/deployed.json；2026-12-07 多版號線）。
# 部署紀錄一律經 stamp_ok 驗證（semver／hash 須對上 rc tag），執行檔由版號推導，不讀紀錄裡的路徑（安全審查）。
DJ=${REGRESS_STAMP:-$MAIN_STAMP}
if ok=$(stamp_ok "$DJ"); then read -r _ H BIN <<<"$ok"
elif [ "$DJ" = "$MAIN_STAMP" ]; then   # 主執行檔的手動部署（非 rc）：hash 須為十六進位、bin 只允許 [a-z0-9-]
  H=$(jq -r '.hash // empty' "$DJ" 2>/dev/null); BIN=$(jq -r '.bin // "ommd"' "$DJ" 2>/dev/null)
  [[ $H =~ ^[0-9a-f]{7,40}$ && $BIN =~ ^[a-z0-9-]+$ ]] || { echo "REGRESS SKIP 部署紀錄格式不符"; exit 0; }
else echo "REGRESS SKIP $DJ 驗證不過（semver／hash 與 rc tag 不符）"; exit 0; fi
TD=${REGRESS_DIR:-$RSDIR/tests/acceptance}; REL=$RS/docs/bootstrap/regress-$H.md; REP=$ROOT/$REL
# HOME 防護（INCIDENT-claude-json-purge）：每支腳本經 regress_home_guard.py run 執行，以隔離 HOME 執行（$TD/.regress-realhome 例外），前後比對真 HOME 設定檔與新增路徑；命中 → exit 86、不還原、中止本輪（HGSTOP）；假 HOME 下的設定改動無法歸因 → 只印 HOME-GUARD NOTE（報告「## HOME 改動（未歸因）」），不算失敗；$TD/.regress-skip 列的腳本 SKIP
HG=(python3 -I "$ROOT/scripts/py/regress_home_guard.py" run --log "$LOG" --accdir "$TD" --tag)
# 時間上限（SA-196-regress-timeout，2026-12-23）：每支腳本由 scripts/py/regress_timeout.py 清單決定（一行一筆附理由；SA-196 600 秒，其餘 300 秒）。
#   優先順序：明確設定的 REGRESS_TIMEOUT（正整數）＞ 清單 ＞ 300；REGRESS_TIMEOUT 無效 → 警告並照清單。受測與基準執行檔（base_fails）以同一支腳本路徑查，同一值。
mkdir -p "$(dirname "$REP")"   # 2026-12-07：目錄不存在時報告寫不出、同一 hash 每輪重跑
[ -n "${REGRESS_DRY:-}" ] && REP=$REGRESS_DRY   # 測試用：報告寫到指定檔，不 commit、不寫 triage 單
[ "${1:-}" = --force ] || ! git -C $ROOT cat-file -e "main:$REL" 2>/dev/null || { echo "REGRESS SKIP $H 已有回歸報告"; exit 0; }
mapfile -t S < <(find "$TD" -maxdepth 1 -type f \( -name "*.sh" -o -name "*.py" \) ! -name "*_*" 2>/dev/null | sort)   # bash-ok: Task ID 不含底線，含底線者是輔助檔（qa_lib.py、sa210_pty.py 等），不當驗收腳本執行
[ ${#S[@]} -gt 0 ] || { echo "REGRESS SKIP 沒有驗收腳本（$TD）"; exit 0; }
# 固定執行檔（REGRESS-ecabb7cb9，2026-12-20：回歸途中部署換掉執行檔，後半段腳本測到別版）：開始時複製到私有暫存目錄、驗 --version（＝部署紀錄 semver）與 sha256，
#   整輪只用副本 $PBIN；副本目錄放 PATH 最前面（腳本以名稱呼叫 ommd／ommd-moda 也拿到副本）。結束時 finish 把固定版本寫進報告首行，來源中途被換則註明。
PIN=$(python3 -I "$ROOT/scripts/py/regress_pin.py" pin --stamp "$DJ" "$BIN") && read -r PD PBIN _ <<<"$PIN" || { echo "REGRESS SKIP ${PIN:-固定執行檔失敗}"; exit 1; }
trap 'python3 -I "$ROOT/scripts/py/regress_pin.py" clean "$PD"' EXIT
# 停止（regress_ctl.py stop／supersede 對本行程群組送 SIGTERM；PR-670 review）：bash 等前景指令結束才跑 trap → 正在跑的驗收腳本由 regress_home_guard.py
#   轉送訊號給 timeout 群組並完成比對／還原／清理後才回來；之後 stopped 不開下一支、不做失敗歸因（不以基準執行檔重跑）、不寫報告與 triage 單，經 EXIT 清理結束（鎖隨行程釋放）
#   guard 以 exec 取代命令替換子 shell（子 shell 會把 TERM trap 重設為預設、被群組 SIGTERM 結束而只回 143；PR-670 review 第 2 輪），並以輸出的
#   `FAIL HOME-GUARD …中止本輪回歸` 行再判一次命中（rc=86）：停止時命中 Claude Code 設定仍照常寫報告與 triage 單
STOPSIG=""; trap 'STOPSIG=TERM' TERM; trap 'STOPSIG=INT' INT; trap 'STOPSIG=HUP' HUP
stopped() { [ -n "$STOPSIG" ] || return 1; log regress "停止 $H（收到 SIG$STOPSIG；${id:+停在 $id，}不開下一支、不寫報告）"; echo "REGRESS SKIP $H 已停止（SIG$STOPSIG）"; exit 0; }   # bash-ok: 停止檢查在 4 處呼叫（沙盒、每支腳本前、腳本結束後失敗歸因前、迴圈後），只讀變數與既有 log，無新文字處理
python3 -I "$ROOT/scripts/py/regress_ctl.py" --root "$ROOT" started $$ "$H" "$DJ"   # 記錄本輪（pid／hash／semver），供 regress_ctl.py supersede／stop 停止
export PATH="$PD:$PATH"
SB=$(bash "$ROOT/scripts/boot-sandbox.sh" 2>/dev/null | tail -1 | grep -oP '^SANDBOX \K/\S+?(?=（|\s|$)')
[ -d "$SB" ] || { stopped; echo "REGRESS SKIP 建沙盒失敗"; exit 1; }
log regress "開始 $H（${#S[@]} 支腳本，沙盒 $SB）"
# 基準：上一個正式版那個 commit 的回歸報告（審查 C4：以「上一份報告」為基準時，rc.1 的新失敗到 rc.2 就不算新而被洗白）；沒有時退回上一份報告
#   退回時只取同一版號線（REGRESS-verdict-gate 第 10 點，2026-12-23：v0.8.0-rc.20 比到 v0.9.0-rc.8 多報 13 項）：regress_line.py base＝同線版本小於本次的最新一份，同線沒有取較低的最高線，再沒有才是全部最新一份
# 多版號線（2026-12-07）：基準＝H 歷史裡最新的正式版（hotfix 線＝其基底），否則版號小於本線的最新主線正式版
SVL=$(jq -r '.semver // ""' "$DJ" 2>/dev/null); SVL=${SVL%-rc.*}
lf=$(git -C $ROOT tag -l 'v*' | grep -xP 'v\d+\.\d+\.\d+' | sort -rV | while read -r f; do
       git -C $ROOT merge-base --is-ancestor "$f^{commit}" "$H" 2>/dev/null && { echo "$f"; break; }
       git -C $ROOT rev-parse -q --verify "refs/heads/hotfix/$f" >/dev/null && continue
       { [ -z "$SVL" ] || [ "$(printf '%s\n%s\n' "${f#v}" "$SVL" | sort -V | head -1)" = "${f#v}" ] && [ "${f#v}" != "$SVL" ]; } && { echo "$f"; break; }; done)
[[ $SVL == *-main.g* ]] && lf=""   # main 部署（不再管理版本）：沒有版號基準，基準由 regress_line.py base 以 commit 祖先決定
base=$( [ -n "$lf" ] && git -C $ROOT rev-parse --short=${#H} "$lf^{commit}" 2>/dev/null )
if [ -n "$base" ] && git -C $ROOT cat-file -e "main:$RS/docs/bootstrap/regress-$base.md" 2>/dev/null; then prev=$RS/docs/bootstrap/regress-$base.md; else
prev=$(python3 -I "$ROOT/scripts/py/regress_line.py" --root "$ROOT" base --exclude "$H" --line "$SVL" --stamp "$DJ"); fi
prevtxt=$( [ -n "$prev" ] && git -C $ROOT show "main:$prev" 2>/dev/null )
# 基準執行檔（2026-12-09 REGRESS-63125722 誤判：新納管的腳本在基準報告「未列」就被當成新失敗）：
#   上一個正式版 $lf 的執行檔＝<BIN>.prev（BIN 為相對名稱時在 ~/.cargo/bin）且其 --version（ommd_version.py 解析，「oh-my-moda-cli <版號>」或「<版號> (oh my jet)」）的版號 tag 與 $lf 指向同一 commit（REGRESS_BASEBIN 可覆寫，測試用）。
#   基準報告未列的任務 FAIL 時，用基準執行檔在新沙盒重跑；基準也 FAIL → 既有缺口，不算新失敗。找不到基準執行檔 → 照舊算新失敗。
BASEBIN=${REGRESS_BASEBIN:-}
case $BIN in /*) pbin=$BIN.prev ;; *) pbin=$HOME/.cargo/bin/$BIN.prev ;; esac
if [ -z "$BASEBIN" ] && { [ -n "$lf" ] || [[ $SVL == *-main.g* ]]; } && [ -x "$pbin" ]; then
  bv=$(env -i PATH=/usr/bin:/bin HOME="$HOME" timeout 10 "$pbin" --version 2>/dev/null | awk 'NR==1{print $2}')
  bv=$(env -i PATH=/usr/bin:/bin HOME="$HOME" timeout 10 "$pbin" --version 2>/dev/null | python3 -I "$ROOT/scripts/py/ommd_version.py" parse)   # 以此為準：兩種格式完全比對（REBRAND-version-check），覆寫上一行的第 2 欄
  { [[ $bv =~ ^[0-9]+\.[0-9]+\.[0-9]+(-rc\.[0-9]+)?$ ]] && [ "$(git -C $ROOT rev-parse -q --verify "refs/tags/v$bv^{commit}" 2>/dev/null)" = "$(git -C $ROOT rev-parse -q --verify "$lf^{commit}" 2>/dev/null)" ]; } \
    || [[ $bv == *-main.g* && "$(basename "$prev" .md)" == "regress-${bv##*-main.g}"* ]] && BASEBIN=$pbin
fi
# 基準執行檔同樣固定（副本名＝受測執行檔名稱，base_fails 以 PATH 最前面的 $BPD 讓腳本以名稱呼叫也拿到基準版）；固定失敗 → 視同找不到基準執行檔
[ -z "$BASEBIN" ] || { BPIN=$(python3 -I "$ROOT/scripts/py/regress_pin.py" pin --into "$PD" --name "$(basename "$BIN")" --expect "${bv:-}" "$BASEBIN") && read -r BPD BASEBIN _ <<<"$BPIN" || BASEBIN=""; }
base_fails() { # <腳本> → 0＝基準執行檔也 FAIL（既有缺口）
  [ -n "$BASEBIN" ] && [ -z "$STOPSIG" ] || return 1   # 已收到停止訊號：不建沙盒、不重跑
  [ "${rc:-}" = 86 ] && return 1   # HOME-GUARD 已命中（rc=86）：不以基準執行檔重跑同一支腳本（避免二次破壞真 HOME；review PR-452）
  local bsb out; bsb=$(bash "$ROOT/scripts/boot-sandbox.sh" 2>/dev/null | tail -1 | grep -oP '^SANDBOX \K/\S+?(?=（|\s|$)')
  [ -d "$bsb" ] && [ -z "$STOPSIG" ] || return 1   # 建沙盒期間收到停止：不重跑
  out=$(cd "$bsb" && PATH="$BPD:$PATH" exec "${HG[@]}" "base:$(basename "$1")" -- timeout "$(python3 -I "$ROOT/scripts/py/regress_timeout.py" get "$1" || echo 300)" python3 -I "$ROOT/scripts/py/moda_env.py" bash "$1" "$bsb" "$BASEBIN" </dev/null 2>&1) && return 1
  { [ $? = 86 ] || grep -q '^FAIL HOME-GUARD .*中止本輪回歸' <<<"$out"; } && { HGSTOP="$HGSTOP 基準:$(basename "$1")"; return 1; }   # 基準重跑也改了 Claude Code 設定（exit 86 或命中行）：算新失敗、中止本輪
  grep -q '^FAIL' <<<"$out"; }
rows=""; detail=""; nfail=0; newfail=""; HGSTOP=""; flaky=""; hgnote=""
# 本版不含的任務 → 跳過，不算失敗。rc 部署以該 tag 的合併清單判斷（release 分支上 revert 掉的、計畫排除的都算不含）；
#   main 上沒有該任務的批次合併 → 照跑；非出版部署（無 rc tag）退回歷史判斷（合併在 H 的歷史且未在 H 裡 revert，或有 cherry-pick 紀錄）
RTAG=""; [ -n "${SVL:-}" ] && [ "$(git -C $ROOT rev-parse -q --verify "refs/tags/v$(jq -r '.semver // ""' "$DJ" 2>/dev/null)^{commit}" 2>/dev/null)" = "$(git -C $ROOT rev-parse -q --verify "$H^{commit}" 2>/dev/null)" ] && RTAG=v$(jq -r .semver "$DJ")
contained() { local c ms r
  if [ -n "$RTAG" ]; then task_in_tag "$1" "$RTAG"; r=$?; [ "$r" = 2 ] && return 0; return "$r"; fi
  ms=$(git -C $ROOT log --merges --format=%H --grep "^Merge branch '$1-" main 2>/dev/null); [ -n "$ms" ] || return 0
  for c in $ms; do
    git -C $ROOT log --format=%H --grep "cherry picked from commit $c" "$H" 2>/dev/null | grep -q . && return 0
    git -C $ROOT merge-base --is-ancestor "$c" "$H" 2>/dev/null && ! git -C $ROOT log --format=%H --grep "This reverts commit $c" "$H" 2>/dev/null | grep -q . && return 0
  done; return 1; }
for s in "${S[@]}"; do
  stopped
  id=$(basename "$s"); id=${id%.sh}; id=${id%.py}; t0=$(date +%s)
  sk=$(python3 -I "$ROOT/scripts/py/regress_home_guard.py" skip "$TD" "$id") && { rows+="| $id | SKIP（.regress-skip：$sk） | - | - | - | - | - |"$'\n'; echo "SKIP $id $sk"; log regress "SKIP $id：$sk"; continue; }
  contained "$id" || { rows+="| $id | 不在此版 | - | - | - | - | - |"$'\n'; continue; }
  if [[ "$s" == *.py ]]; then
    out=$(cd "$SB" && exec "${HG[@]}" "$id" -- timeout "$(python3 -I "$ROOT/scripts/py/regress_timeout.py" get "$s" || echo 300)" python3 -I "$ROOT/scripts/py/moda_env.py" python3 -I "$s" "$SB" "$PBIN" </dev/null 2>&1)
  else
    out=$(cd "$SB" && exec "${HG[@]}" "$id" -- timeout "$(python3 -I "$ROOT/scripts/py/regress_timeout.py" get "$s" || echo 300)" python3 -I "$ROOT/scripts/py/moda_env.py" bash "$s" "$SB" "$PBIN" </dev/null 2>&1)
  fi
  rc=$?; [ "$rc" = 86 ] || ! grep -q '^FAIL HOME-GUARD .*中止本輪回歸' <<<"$out" || rc=86   # guard 的命中行＝86（保險：rc 不是 guard 的時）
  while IFS= read -r l; do hgnote+="- $id：${l#HOME-GUARD NOTE }"$'\n'; done < <(grep '^HOME-GUARD NOTE ' <<<"$out")   # 假 HOME 下真 HOME 設定改動（無法歸因，不算失敗）→ 報告另列
  p=$(grep -c '^PASS' <<<"$out"); f=$(grep -c '^FAIL' <<<"$out"); k=$(grep -c '^SKIP' <<<"$out")
  case $rc in 0) r=PASS ;; 124) r=TIMEOUT ;; 86) r=FAIL; HGSTOP="$HGSTOP $id" ;; *) r=FAIL ;; esac
  [ -z "$HGSTOP" ] && stopped   # 停止：在失敗歸因前結束（不以基準執行檔重跑，PR-670 review 第 2 輪）；HOME-GUARD 命中時照常寫報告與 triage 單（不吞掉命中）
  rows+="| $id | $r | $p | $f | $k | $(( $(date +%s) - t0 ))s | $(git -C $ROOT log -1 --format=%h main -- "${s#$ROOT/}" 2>/dev/null) |"$'\n'
  if [ "$r" != PASS ]; then
    nfail=$((nfail+1))
    detail+="### $id（$r，exit $rc）"$'\n''```'$'\n'"$(tail -20 <<<"$out")"$'\n''```'$'\n'
    # 單一任務驗收沒通過 → 只標 Redo、不算整版新失敗（skill reference/release.md「正式版」，原 Git Worktree §6；審查 P0-2）。看適用本線的最新判定（regress_line.py verdict；第 10 點：SA-173、SA-221 早先 PASS、PM 對 v0.8.0 最新判 FAIL）
    if ! av=$(python3 -I "$ROOT/scripts/py/regress_line.py" --root "$ROOT" verdict "$id" --line "$SVL"); then detail+="（$av，不擋正式版）"$'\n'
    # 前一輪 regress 報告中該列已為 FAIL/TIMEOUT → 已判讀過的既有失敗，不重判為新失敗（coordinator REGRESS-baseline-dedup：prev 納入最近一份 regress 報告基線）
    elif grep -qE "^\| $id \| (FAIL|TIMEOUT) " <<<"$prevtxt"; then :
    # 基準 FAIL 但同線先前同一版腳本曾 PASS → 仍算新失敗（rel-triage 09:10：較低正式版報告當基準、同線 rc.N 的新失敗到 rc.N+1 被洗白）
    elif rf=$(python3 -I "$ROOT/scripts/py/regress_line.py" --root "$ROOT" regressed "$id" --base "$prev" --exclude "$H" --line "$SVL" --stamp "$DJ" --script "$s"); then newfail+="$id "; detail+="（$rf）"$'\n'
    # 不穩定（rel-triage 2026-12-23 08:28 第 1 點）：只看同線、同一版腳本最近 REGRESS_FLAKY_N（預設 5）份報告，PASS／FAIL 至少交替兩次 → 不算新失敗、報告另列「## 不穩定」；不足 2 份照舊
    elif fk=$(python3 -I "$ROOT/scripts/py/regress_line.py" --root "$ROOT" flaky "$id" --exclude "$H" --line "$SVL" --script "$s" --stamp "$DJ"); then flaky+="$id "; detail+="（$fk，不算新失敗）"$'\n'
    elif ! grep -qP "^\| $id \| " <<<"$prevtxt" && base_fails "$s"; then detail+="（$id 基準報告未列；上一個正式版 $lf 的執行檔同樣 FAIL → 既有缺口，不算新失敗）"$'\n'
    else newfail+="$id "; fi
  fi
  [ -n "$HGSTOP" ] && { [[ " $newfail" == *" $id "* ]] || newfail+="$id "; log regress "HOME-GUARD 中止本輪（${HGSTOP# } 改動 Claude Code 設定）"; break; }   # 一定寫 triage 單（腳本未隔離 HOME → 交 qa）
done
[ -z "$HGSTOP" ] && stopped
{ echo "# 驗收回歸 $H（$BIN $(jq -r '.semver // ""' "$DJ")；$(date '+%F %T')；沙盒 $SB）"
  echo "上一份：${prev:-（無）}。腳本：$TD（${#S[@]} 支）。"
  echo; echo "| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |"; echo "|---|---|---|---|---|---|---|"; printf '%s' "$rows"
  [ -n "$detail" ] && { echo; echo "## 失敗明細"; printf '%s' "$detail"; }
  [ -n "$flaky" ] && { echo; echo "## 不穩定（同線同一版腳本最近 ${REGRESS_FLAKY_N:-5} 份報告時好時壞，不算新失敗）"; echo "${flaky% }"; }
  [ -n "$hgnote" ] && { echo; echo "## HOME 改動（未歸因）"; printf '%s' "$hgnote"; }
  echo; [ $nfail -eq 0 ] && echo "REGRESS PASS" || echo "REGRESS FAIL $nfail（新出現：${newfail:-無}）${HGSTOP:+ HOME-GUARD 中止於${HGSTOP}，其餘腳本未跑}"; } > "$REP"
python3 -I "$ROOT/scripts/py/regress_pin.py" finish "$PD" "$REP" --log "$LOG"   # 首行改記固定副本的版本；來源中途被換 → 報告註明
# 正式版由 release.sh --promote 打（依序；回歸沒有新失敗＋任務皆已判定），本腳本只產報告（2026-12-07 審查 P0-1）
[ -n "${REGRESS_DRY:-}" ] || { git -C $ROOT add "$REL" && git -C $ROOT commit -q -m "驗收回歸 $H: $([ $nfail -eq 0 ] && echo PASS || echo "FAIL $nfail")" -- "$REL" >/dev/null 2>&1 \
  || log regress "報告 commit 失敗（$REL）"; }
if [ -n "$newfail" ] && [ -z "${REGRESS_DRY:-}" ]; then
  T=$HANDOFF_DIR/REGRESS-$H-triage.md
  cat > "$T" <<EOF
**Task ID:** REGRESS-$H（驗收回歸：已驗收功能在部署 $H 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 $H（$BIN）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 ${prev:-無} 中為 PASS 或未列）：${newfail% }。報告：$REP。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（\`rel-swe-<n>\`，上限 REL_CAP）從 main 修、走批次（修正分支命名 \`REGRESS-$H-<swe>\` 會自動 cherry-pick 到部署 $H 的待正式線與更新的線；用 \`<TaskID>-…\` 命名時該 TaskID 須屬於該線，或請 PM \`release-plan.sh --include <TaskID>@<版號>\`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：\`cd <新沙盒> && bash $TD/<TaskID>.sh <沙盒> $BIN\`。

## Reply
EOF
  log regress "$H 新失敗 ${newfail% } → $T"
fi
log regress "結束 $H：$([ $nfail -eq 0 ] && echo PASS || echo "FAIL $nfail")"
[ $nfail -eq 0 ] && echo "REGRESS PASS $H" || echo "REGRESS FAIL $H $nfail${HGSTOP:+ HOME-GUARD 中止於${HGSTOP}}"
