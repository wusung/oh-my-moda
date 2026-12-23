#!/usr/bin/env bash
# scripts/coordinator-watch.sh 的 pump_once 離線測試：暫存目錄放本次的 coordinator-watch.sh 複本、假 lib-roles.sh（COORD／log 指向暫存目錄）、
#   假 pump.sh（依環境變數決定結束碼、是否留下背景子程序）。不啟動 watchdog 本體、不碰真 docs/coordination。
# 覆蓋：pump 成功不記 log；pump.sh exit≠0（含 1，與 flock 拿不到鎖的碼相同）記「執行失敗（exit <碼>）」；
#       鎖被別的程序持有 → 記「略過（上一輪執行中）」、不記失敗、pump.sh 沒有執行；pump.sh 留下的背景子孫不持有鎖（下一輪照跑）。
#       單輪上限 PUMP_MAX 逾時 → 強制結束並記「pump 逾時…停在 規則 <n>（pump.sh:<行>…）」；≥ PUMP_SLOW 記「pump 本輪 <n>s（慢…）」（6b／6c，2026-12-19）。
# 用法：bash scripts/tests/coordinator-watch-test.sh   最後一行：E2E PASS <n> | E2E FAIL <失敗數>/<總數>
set -u
SRC=$(cd "$(dirname "$0")/../.." && pwd)
T=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/ommd-cwatch-test.XXXXXX") || { echo "E2E FAIL mktemp"; exit 2; }
BGP=()
trap 'for p in "${BGP[@]}"; do kill -9 "$p" 2>/dev/null; done; rm -rf "$T"' EXIT
NP=0; NF=0; FAILS=()
ok() { NP=$((NP+1)); echo "  PASS $1"; }
ng() { NF=$((NF+1)); FAILS+=("$1"); echo "  FAIL $1：$2"; }
eq() { if [ "$2" = "$3" ]; then ok "$1"; else ng "$1" "期望 [$3] 實得 [$2]"; fi; }

S=$T/scripts; mkdir -p "$S/py" "$T/coord/.pump"
cp "$SRC/scripts/coordinator-watch.sh" "$S/"; cp "$SRC/scripts/py/pump_step.py" "$S/py/"
cat > "$S/lib-roles.sh" <<EOF
ROOT=$T
COORD=$T/coord
log() { echo "[\$1] \${*:2}" >> "$T/patrol.log"; }
EOF
cat > "$S/pump.sh" <<'EOF'
#!/usr/bin/env bash
trap 'printf "%s %s\n" "$LINENO" "$EPOCHSECONDS" > "$COORD_DIR/.pump/round-step"' DEBUG
echo run >> "$PUMP_MARK"
# 6 驗收（假規則標題：逾時時 pump_step.py 應回報規則 6）
[ -n "${PUMP_SLEEP:-}" ] && { sleep "$PUMP_SLEEP" & echo $! > "$PUMP_SLEEP_PID"; wait; }
# 模擬 pump 背景啟動的子孫（release.sh、push-remote.sh 等）：輸出關掉，記下 pid
[ -n "${PUMP_ORPHAN:-}" ] && { sleep "$PUMP_ORPHAN" >/dev/null 2>&1 & echo $! > "$PUMP_ORPHAN_PID"; }
exit "${PUMP_RC:-0}"
EOF
chmod +x "$S/pump.sh"
export PUMP_MARK=$T/mark COORD_DIR=$T/coord
once() { : > "$T/patrol.log"; rm -f "$PUMP_MARK"; ( COORD_WATCH_LIB=1; . "$S/coordinator-watch.sh"; pump_once ); }
runs() { [ -f "$PUMP_MARK" ] && wc -l < "$PUMP_MARK" || echo 0; }

echo "== 1 pump 成功：不記 log"
PUMP_RC=0 once; eq "pump.sh 有執行" "$(runs)" 1; eq "沒有 log" "$(cat "$T/patrol.log")" ""
echo "== 2 pump.sh exit 3 → 執行失敗（exit 3）"
PUMP_RC=3 once; eq "記執行失敗與 pump.sh 的結束碼" "$(cat "$T/patrol.log")" "[watch] pump 執行失敗（exit 3）"
echo "== 3 pump.sh exit 1（與 flock 拿不到鎖同碼）→ 仍是執行失敗，不是略過"
PUMP_RC=1 once; eq "exit 1 記執行失敗" "$(cat "$T/patrol.log")" "[watch] pump 執行失敗（exit 1）"
echo "== 4 鎖被上一輪持有 → 略過（上一輪執行中），pump.sh 不執行、不記失敗"
( exec 9>>"$T/coord/.pump.lock"; flock 9; exec sleep 30 ) & BGP+=($!)   # 單一行程持鎖（kill 即釋放）
for _ in $(seq 50); do flock -n "$T/coord/.pump.lock" true 2>/dev/null || break; sleep 0.1; done
PUMP_RC=0 once
eq "記略過" "$(cat "$T/patrol.log")" "[watch] pump 略過（上一輪執行中）"
eq "pump.sh 沒有執行" "$(runs)" 0
kill "${BGP[-1]}" 2>/dev/null; wait "${BGP[-1]}" 2>/dev/null
echo "== 5 pump.sh 留下背景子孫 → 子孫不持有鎖，下一輪照跑"
PUMP_RC=0 PUMP_ORPHAN=30 PUMP_ORPHAN_PID=$T/orphan.pid once; op=$(cat "$T/orphan.pid" 2>/dev/null); BGP+=("$op")
eq "子孫仍在（測試前提）" "$(kill -0 "$op" 2>/dev/null && echo alive)" alive
eq "子孫沒有 .pump.lock 的 fd" "$(for f in /proc/"$op"/fd/*; do readlink "$f"; done 2>/dev/null | grep -c '\.pump\.lock$')" 0
eq "鎖已釋放" "$(flock -n "$T/coord/.pump.lock" true && echo free)" free
PUMP_RC=0 once; eq "下一輪照跑、不記略過" "$(runs)|$(cat "$T/patrol.log")" "1|"
echo "== 6 watchdog 的 pump runner 呼叫 pump_once（不再直接 flock … || log 失敗）"
eq "pump runner 呼叫 pump_once" "$(grep -c '^    pump_once$' "$SRC/scripts/coordinator-watch.sh")" 1
eq "沒有舊寫法" "$(grep -c 'pump.lock" "$D/pump.sh" ||' "$SRC/scripts/coordinator-watch.sh")" 0

echo "== 6b 單輪上限 PUMP_MAX（2026-12-19 一輪 88 分）：逾時 → 強制結束 pump.sh 與前景子程序、記停在哪條規則"
# 機制：GNU timeout（未帶 --foreground）先 setpgid 自成程序組，逾時以 kill(0, sig) 送整組；pump.sh 背景＋wait 的 sleep 同組，一併結束（不是只送 pump.sh）。
t0=$SECONDS; PUMP_MAX=2 PUMP_SLEEP=60 PUMP_SLEEP_PID=$T/sleep.pid once; el=$((SECONDS - t0)); sp=$(cat "$T/sleep.pid" 2>/dev/null)
eq "2 秒上限：pump_once 在 10 秒內返回" "$([ "$el" -lt 10 ] && echo ok || echo "${el}s")" ok
eq "記 pump 逾時與規則 6、pump.sh 行號" "$(grep -cP '^\[watch\] pump 逾時（2s 強制結束）：停在 規則 6（pump\.sh:[0-9]+，[0-9]+s 前：' "$T/patrol.log")" 1
eq "pump.sh 的前景子程序（sleep 60）一併結束" "$(kill -0 "$sp" 2>/dev/null && echo alive || echo gone)" gone
eq "鎖已釋放、下一輪照跑" "$(PUMP_RC=0 once; runs)|$(cat "$T/patrol.log")" "1|"
echo "== 6c 本輪 ≥ PUMP_SLOW 秒 → 記 pump 本輪 <n>s（慢，最後步驟 …），未逾時不記失敗"
PUMP_SLOW=1 PUMP_SLEEP=2 PUMP_SLEEP_PID=$T/sleep.pid once
eq "記慢與最後步驟" "$(grep -cP '^\[watch\] pump 本輪 [0-9]+s（慢，最後步驟 規則 6（pump\.sh:' "$T/patrol.log")" 1
eq "沒有逾時／失敗" "$(grep -c '逾時\|執行失敗' "$T/patrol.log")" 0
eq "推進器 push 的 herdr agent prompt 有逾時（timeout 60）" "$(grep -c '^  timeout 60 herdr agent prompt "\$3"' "$SRC/scripts/pump.sh")" 1
eq "pump.sh 頂層 DEBUG trap 寫 round-step" "$(grep -c "^trap 'printf \"%s %s\\\\n\" \"\$LINENO\" \"\$EPOCHSECONDS\" > \"\$CD/round-step\"; " "$SRC/scripts/pump.sh")" 1
eq "同一 trap 追加 round-trace（各規則耗時，2026-12-23）" "$(grep -c "^trap .*>> \"\$CD/round-trace\"' DEBUG" "$SRC/scripts/pump.sh")" 1
eq "pump_once 傳 --trace／--timing-log 給 pump_step.py" "$(grep -c -- '--trace "$COORD/.pump/round-trace" --timing-log "$COORD/pump-timing.log"' "$SRC/scripts/coordinator-watch.sh")" 1
eq "審查快速路徑 runner 呼叫 review_next.py run" "$(grep -c 'scripts/py/review_next.py" --root "$ROOT" run' "$SRC/scripts/coordinator-watch.sh")" 1

echo "== 7 event-watch.sh herdr_events：socat 已結束（Broken pipe）→ 不報 SOC_PID unbound、不以 exit 1 中止（2026-12-12）"
mkdir -p "$T/bin"; sed -n '/^herdr_events() {/,/^}/p' "$SRC/scripts/event-watch.sh" > "$T/hev.sh"
# 假 socat：EW_SOCAT_OUT 有值就先吐一行事件再結束；否則立刻以 Broken pipe 結束
printf '#!/usr/bin/env bash\n[ -n "${EW_SOCAT_OUT:-}" ] && printf "%%s\\n" "$EW_SOCAT_OUT"\necho "socat E write(5): Broken pipe" >&2; exit 1\n' > "$T/bin/socat"; chmod +x "$T/bin/socat"
hev() { PATH="$T/bin:$PATH" bash -c 'set -u; WS=wD; SELF=wD:p0; herdr() { echo "{\"result\":{\"panes\":[{\"pane_id\":\"wD:p1\"}]}}"; }
  log() { echo "[$1] ${*:2}" >> "$0.log"; }; trigger() { echo "TRIG $*" >> "$0.log"; }; guard_bypass() { :; }
  . "$0"; for i in 1 2 3; do herdr_events; done; echo "rc=$?"' "$T/hev.sh" 2>"$T/hev.err"; }
: > "$T/hev.sh.log"; out=$(hev)
eq "socat 立即結束：herdr_events 正常返回" "$out" "rc=0"
eq "socat 立即結束：stderr 沒有 unbound variable" "$(grep -c 'unbound variable' "$T/hev.err")" 0
: > "$T/hev.sh.log"; out=$(EW_SOCAT_OUT='{"event":"tab_created","data":{"tab":{"label":"swe-9"}}}' hev)
eq "收到 tab_created 後 socat 結束：kill 已結束的 coproc 不中止" "$out" "rc=0"
eq "收到 tab_created 後：stderr 沒有 unbound variable" "$(grep -c 'unbound variable' "$T/hev.err")" 0
eq "收到 tab_created 後：仍觸發推進器" "$(grep -c 'TRIG herdr tab_created swe-9' "$T/hev.sh.log")" 3
eq "event-watch.sh 不再直接引用 \$SOC_PID 做 kill" "$(grep -c 'kill "\$SOC_PID"' "$SRC/scripts/event-watch.sh")" 0
# #69 回歸（2026-12-12）：訂閱請求在子 shell 寫入 coproc fd 必失敗 → 每 6 秒重連、事件全失效。假 socat 讀到請求才回事件
mkdir -p "$T/bin2"; printf '#!/usr/bin/env bash\nIFS= read -r req; printf "%%s\\n" "$req" > "%s/req.txt"\nprintf "%%s\\n" "{\\"event\\":\\"pane.agent_status_changed\\",\\"data\\":{\\"pane_id\\":\\"wD:p1\\",\\"agent_status\\":\\"idle\\"}}"\n' "$T" > "$T/bin2/socat"; chmod +x "$T/bin2/socat"
: > "$T/hev.sh.log"; rm -f "$T/req.txt"; out=$(PATH="$T/bin2:$PATH" timeout 10 bash -c 'set -u; WS=wD; SELF=wD:p0; herdr() { echo "{\"result\":{\"panes\":[{\"pane_id\":\"wD:p1\"}]}}"; }
  log() { echo "[$1] ${*:2}" >> "$0.log"; }; trigger() { echo "TRIG $*" >> "$0.log"; }; guard_bypass() { :; }
  . "$0"; herdr_events; echo "rc=$?"' "$T/hev.sh" 2>"$T/hev.err")
eq "訂閱請求確實送到 socat（events.subscribe）" "$(grep -c 'events.subscribe' "$T/req.txt" 2>/dev/null || echo 0)" 1
eq "訂閱請求寫入不報失敗" "$(grep -c '寫入失敗' "$T/hev.sh.log")" 0
eq "socat 回的 idle 事件觸發推進器" "$(grep -c 'TRIG herdr wD:p1 → idle' "$T/hev.sh.log")" 1
eq "event-watch.sh 不在子 shell 寫 coproc fd" "$(grep -c '( echo "\$req" >&' "$SRC/scripts/event-watch.sh")" 0

echo
[ "$NF" -eq 0 ] || { echo "失敗摘要："; printf '  - %s\n' "${FAILS[@]}"; }
if [ "$NF" -eq 0 ]; then echo "E2E PASS $NP"; exit 0; fi
echo "E2E FAIL $NF/$((NP+NF))"; exit 1
