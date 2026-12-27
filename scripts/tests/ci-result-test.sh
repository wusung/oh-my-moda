#!/usr/bin/env bash
# ci-result.sh 的離線測試：假 gh（fixture 驅動）＋拋棄式 git repo，覆蓋各判定分支。
# 用法：bash scripts/tests/ci-result-test.sh     相依：bash、git、jq、coreutils
# 最後一行：E2E PASS <n> | E2E FAIL <失敗數>/<總數>；exit 0／1
set -u
SRC=$(cd "$(dirname "$0")/../.." && pwd)
T=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/ommd-ci-result-test.XXXXXX") || exit 2
trap 'rm -rf "$T"' EXIT
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
R=$T/repo; FX=$T/fx; FB=$T/bin; mkdir -p "$R/scripts" "$FX" "$FB"
cp "$SRC/scripts/ci-result.sh" "$R/scripts/"; mkdir -p "$R/scripts/py"; cp "$SRC/scripts/py/ci_log_parse.py" "$SRC/scripts/py/ci_baseline.py" "$R/scripts/py/"
g() { git -C "$R" -c user.name=t -c user.email=t@example.invalid "$@"; }
g init -q -b main; for i in 1 2 3 4; do g commit -q --allow-empty -m "c$i"; done
C2=$(g rev-parse HEAD~2); C3=$(g rev-parse HEAD~1); C4=$(g rev-parse HEAD)
REPO=me/repo; export CI_REPO=$REPO FX
NOW=$(date -u +%Y-%m-%dT%H:%M:%SZ); M1=$(date -u -d "-1 min" +%Y-%m-%dT%H:%M:%SZ); M2=$(date -u -d "-2 min" +%Y-%m-%dT%H:%M:%SZ); OLD=$(date -u -d "-3 hours" +%Y-%m-%dT%H:%M:%SZ)

cat > "$FB/gh" <<'EOF'
#!/usr/bin/env bash
# 假 gh：讀 $FX 下的 fixture；$FX/fail 內的數字＝接下來要失敗的 api 呼叫次數
case "$1 $2" in
  "auth status") exit 0 ;;
  "pr view") cat "$FX/pr_$3.json" 2>/dev/null || exit 1 ;;
  "run view") j=""; while [ $# -gt 0 ]; do [ "$1" = --job ] && j=$2; shift; done
    [ -f "$FX/inprog" ] && { echo "run $(cat "$FX/inprog") is still in progress; logs will be available when it is complete" >&2; exit 1; }
    cat "$FX/log_$j.txt" 2>/dev/null || exit 1 ;;
  "run download") d=""; while [ $# -gt 0 ]; do [ "$1" = -D ] && d=$2; shift; done; [ -f "$FX/artifact" ] || exit 1; mkdir -p "$d"; printf '#!/bin/sh\n' > "$d/ommd" ;;
  api*) p=${!#}   # 最後一個參數＝路徑（jobs logs 前面有 --allow-escape-sequences）
    if [ -s "$FX/fail" ]; then n=$(cat "$FX/fail"); if [ "$n" -gt 0 ]; then echo $((n-1)) > "$FX/fail"; exit 1; fi; fi
    case "$p" in
      *head_sha=*) s=${p#*head_sha=}; s=${s%%&*}; cat "$FX/runs_$s.json" 2>/dev/null || echo '{"workflow_runs":[]}' ;;
      *branch=main*) pg=${p##*page=}; pg=${pg%%&*}; f=$FX/runs_main.json; [ "${pg:-1}" -gt 1 ] 2>/dev/null && f=$FX/runs_main_p$pg.json   # 分頁：第 N 頁＝runs_main_pN.json
        if [ -s "$FX/failmain" ]; then n=$(cat "$FX/failmain"); if [ "$n" -gt 0 ]; then echo $((n-1)) > "$FX/failmain"; exit 1; fi; fi   # 基準查詢專用失敗次數
        echo "$pg" >> "$FX/pages.log"; cat "$f" 2>/dev/null || echo '{"workflow_runs":[]}' ;;
      */actions/jobs/*/logs) [ "$2" = --allow-escape-sequences ] || exit 1; id=${p#*jobs/}; id=${id%%/*}; cat "$FX/apilog_$id.txt" 2>/dev/null || exit 1 ;;
      */jobs*) id=${p#*runs/}; id=${id%%/*}
        if [ -s "$FX/failjobs_$id" ]; then n=$(cat "$FX/failjobs_$id"); if [ "$n" -gt 0 ]; then echo $((n-1)) > "$FX/failjobs_$id"; exit 1; fi; fi
        cat "$FX/jobs_$id.json" 2>/dev/null || exit 1 ;;
      *) exit 1 ;;
    esac ;;
  *) echo "fake gh: $*" >&2; exit 1 ;;
esac
EOF
chmod +x "$FB/gh"; export PATH=$FB:$PATH

run() { # <id> <sha> <status> <event> <branch> [created] [repo]
  printf '{"id":%s,"head_sha":"%s","status":"%s","conclusion":null,"event":"%s","head_branch":"%s","created_at":"%s","head_repository":{"full_name":"%s"}}' \
    "$1" "$2" "$3" "$4" "$5" "${6:-$NOW}" "${7:-$REPO}"; }
runs() { local f=$1; shift; { printf '{"workflow_runs":['; local IFS=,; printf '%s' "$*"; printf ']}'; } > "$FX/$f"; }
jobs() { # <run> <build> <test> [lint concl] [e2e concl] [build-test job id]
  local jid=${6:-$1}
  printf '{"jobs":[{"id":1,"name":"changes","status":"completed","conclusion":"success","steps":[]},{"id":%s,"name":"build-test","status":"completed","conclusion":"x","steps":[{"name":"cargo build","status":"completed","conclusion":"%s"},{"name":"cargo test","status":"completed","conclusion":"%s"}]},{"id":3,"name":"lint","status":"completed","conclusion":"%s"},{"id":4,"name":"scripts-e2e","status":"completed","conclusion":"%s"}]}' \
    "$jid" "$2" "$3" "${4:-success}" "${5:-skipped}" > "$FX/jobs_$1.json"; }
logf() { # <job id> <cargo test 輸出行…>：轉成 gh run view --log 格式
  local id=$1; shift; printf '%s\n' "$@" | sed 's/^/build-test\tcargo test\t2026-12-08T09:28:44.4067819Z /' > "$FX/log_$id.txt"; }
reset() { rm -f "$FX"/*; }

NP=0; NF=0; FAILS=()
OUT=""; RC=0
ci() { OUT=$(CI_POLL=${POLL:-1} bash "$R/scripts/ci-result.sh" "$@" 2>&1); RC=$?; }
chk() { local n=$1 want=$2 rc=$3
  if [[ $(tail -1 <<<"$OUT") =~ $want ]] && [ "$RC" = "$rc" ]; then NP=$((NP+1)); echo "  PASS $n"
  else NF=$((NF+1)); FAILS+=("$n"); echo "  FAIL $n（期望 /$want/ exit $rc，實得 exit $RC）"; sed 's/^/      | /' <<<"$OUT" | tail -12; fi; }
has() { local n=$1 pat=$2; if grep -qE -- "$pat" <<<"$OUT"; then NP=$((NP+1)); echo "  PASS $n"; else NF=$((NF+1)); FAILS+=("$n"); echo "  FAIL $n（輸出沒有 /$pat/）"; fi; }
lacks() { local n=$1 pat=$2; if ! grep -qE -- "$pat" <<<"$OUT"; then NP=$((NP+1)); echo "  PASS $n"; else NF=$((NF+1)); FAILS+=("$n"); echo "  FAIL $n（輸出不該有 /$pat/）"; fi; }

echo "== 1 PASS（--require 預設：lint 成功、scripts-e2e skipped）"
reset; runs "runs_$C4.json" "$(run 10 "$C4" completed push batch-x)"; jobs 10 success success
ci --sha "$C4" --timeout 0; chk "PASS" '^CI PASS 10$' 0

echo "== 2 C3 同名測試跨執行檔、C2 基準取 merge-base 祖先中最新有結果的 main run"
reset; runs "runs_$C4.json" "$(run 11 "$C4" completed push batch-x)"; jobs 11 success failure
logf 11 '     Running unittests src/lib.rs (target/debug/deps/a-0123456789abcdef)' 'test x ... FAILED' 'test result: FAILED. 0 passed; 1 failed' \
        'error: test failed, to rerun pass `-p a --lib`' '     Running tests/t.rs (target/debug/build/b/aa/out/b-fedcba9876543210)' 'test x ... FAILED' 'test result: FAILED. 0 passed; 1 failed' \
        'error: test failed, to rerun pass `-p b --test t`' 'error: 2 targets failed:'
runs runs_main.json "$(run 22 "$C4" completed push main)" "$(run 21 "$C3" completed push main "$M1")" "$(run 20 "$C2" completed push main "$M2")"
jobs 21 cancelled skipped; jobs 20 success failure; logf 20 '     Running unittests src/lib.rs (target/debug/deps/a-0123456789abcdef)' 'test x ... FAILED' 'test result: FAILED.' 'error: test failed, to rerun pass `-p a --lib`'
ci --sha "$C4" --timeout 0 --baseline "$C3"; chk "NEWFAIL 只有 b::x，基準跳過 C4（非祖先）與 cancelled 的 21" '^CI NEWFAIL 1 b::x run=11 base=20$' 1
has "FAILED 帶執行檔前綴" '^FAILED a::x$'
echo "== 3 C2 基準 run 未完成就等（不退回更舊）"
runs runs_main.json "$(run 20 "$C2" completed push main "$M2")" "$(run 21 "$C3" in_progress push main "$M1")"
ci --sha "$C4" --timeout 0 --baseline "$C3"; chk "PENDING 等基準" '^CI PENDING 等基準：基準 run 21' 2

echo "== 4 C1 訊號中止的執行檔不被其他 FAILED 遮蔽"
reset; runs "runs_$C4.json" "$(run 12 "$C4" completed push batch-x)"; jobs 12 success failure
logf 12 '     Running unittests src/lib.rs (target/debug/build/a/cb/out/a-cbda5849e776c463)' 'test tests::dup ... FAILED' 'test result: FAILED. 1 passed; 1 failed' \
  'error: test failed, to rerun pass `-p a --lib`' '     Running unittests src/lib.rs (target/debug/build/b/01/out/b-01f2dd0b60075a0d)' 'running 3 tests' \
  'error: test failed, to rerun pass `-p b --lib`' '' 'Caused by:' "  process didn't exit successfully: \`x\` (signal: 6, SIGABRT: process abort signal)" \
  'error: 2 targets failed:' '    `-p a --lib`' '    `-p b --lib`'
runs runs_main.json "$(run 20 "$C2" completed push main)"; jobs 20 success failure; logf 20 '     Running unittests src/lib.rs (target/debug/deps/a-0123456789abcdef)' 'test tests::dup ... FAILED' 'test result: FAILED.' 'error: test failed, to rerun pass `-p a --lib`'
ci --sha "$C4" --timeout 0 --baseline "$C3"; chk "abort=b:lib（不走基準）" '^CI FAIL 12 abort=b:lib$' 1
echo "== 4b 只有「N targets failed」能看出少了一個目標"
logf 12 '     Running unittests src/lib.rs (target/debug/deps/a-0123456789abcdef)' 'test t ... FAILED' 'test result: FAILED.' 'error: test failed, to rerun pass `-p a --lib`' 'error: 2 targets failed:'
ci --sha "$C4" --timeout 0; chk "unattributed 中止" '^CI FAIL 12 abort=<unattributed:1>$' 1
echo "== 4c doctest 名稱去 (line N)"
logf 12 '   Doc-tests a' 'test src/lib.rs - foo::bar (line 12) ... FAILED' 'test result: FAILED.' 'error: doctest failed, to rerun pass `-p a --doc`'
ci --sha "$C4" --timeout 0; chk "doctest 鍵" '^CI FAIL 12 tests=1 a-doc::src/lib.rs::foo::bar$' 1

echo "== 5 C4 STALE 略過、其他 run 可判定就判定；只有 STALE → PENDING"
reset; runs "runs_$C4.json" "$(run 31 "$C4" queued push batch-x "$OLD")" "$(run 30 "$C4" completed pull_request batch-x "$OLD")"; jobs 30 success success
ci --sha "$C4" --timeout 0; chk "STALE 略過、取 30" '^CI PASS 30$' 0
has "SKIPRUN 標 STALE" 'SKIPRUN .*31=STALE'
runs "runs_$C4.json" "$(run 31 "$C4" queued push batch-x "$OLD")"
ci --sha "$C4" --timeout 0; chk "只有 STALE" '^CI PENDING 只有 STALE run' 2
echo "== 5b 他 repo（fork）同 sha 的 run 不納入"
runs "runs_$C4.json" "$(run 32 "$C4" in_progress pull_request batch-x "$NOW" evil/fork)"
ci --sha "$C4" --timeout 0; chk "fork run 不等" '^CI PENDING 無 run' 2

echo "== 6 S1 注入名稱 → <invalid>、JOB 名過濾"
reset; runs "runs_$C4.json" "$(run 40 "$C4" completed push batch-x)"; jobs 40 success failure
logf 40 '     Running unittests src/lib.rs (target/debug/deps/a-0123456789abcdef)' 'test evil`rm -rf ~`::x ... FAILED' "$(printf 'test bad\033[31m ... FAILED')" 'test result: FAILED.' 'error: test failed, to rerun pass `-p a --lib`'
sed -i 's/"name":"changes"/"name":"chan`id`ges"/' "$FX/jobs_40.json"
ci --sha "$C4" --timeout 0; chk "<invalid>" '^CI FAIL 40 tests=1 a::<invalid>$' 1
lacks "沒有反引號" '`'; lacks "沒有 ESC" $'\033'

echo "== 7 C8 lint／scripts-e2e failure → job=；skipped 不算；--require '' 不要求"
reset; runs "runs_$C4.json" "$(run 50 "$C4" completed push batch-x)"; jobs 50 success success failure skipped
ci --sha "$C4" --timeout 0; chk "job=lint" '^CI FAIL 50 job=lint$' 1
ci --sha "$C4" --timeout 0 --require ''; chk "--require 空" '^CI PASS 50$' 0
jobs 50 success success success failure
ci --sha "$C4" --timeout 0; chk "job=scripts-e2e" '^CI FAIL 50 job=scripts-e2e$' 1

echo "== 8 build 失敗、無 run、cancelled"
reset; runs "runs_$C4.json" "$(run 60 "$C4" completed push batch-x)"; jobs 60 failure skipped
ci --sha "$C4" --timeout 0; chk "build" '^CI FAIL 60 build ' 1
reset; ci --sha "$C4" --timeout 0; chk "無 run" '^CI PENDING 無 run' 2
runs "runs_$C4.json" "$(run 61 "$C4" completed push batch-x)"; jobs 61 cancelled skipped
ci --sha "$C4" --timeout 0; chk "cancelled → ERROR" '^CI ERROR .*沒有 build／test 結果' 3
echo "== 8b run 完成、lint failure 使 build-test cancelled → job=lint（不是 ERROR）；較舊 run 不被採用"
runs "runs_$C4.json" "$(run 62 "$C4" completed push batch-x)" "$(run 63 "$C4" completed push batch-x "$M2")"; jobs 62 cancelled skipped failure; jobs 63 success success
ci --sha "$C4" --timeout 0; chk "lint failure＋cancelled → job=lint" '^CI FAIL 62 job=lint$' 1
jobs 62 cancelled skipped success success; ci --sha "$C4" --timeout 0; chk "沒有失敗 job 的 cancelled → 往較舊的 run 63" '^CI PASS 63$' 0
has "SKIPRUN 標 62 無結果" 'SKIPRUN .*62=無結果'

echo "== 9 --pr：fork PR → ERROR；本 repo PR 只取 pull_request"
reset; echo '{"headRefOid":"'"$C4"'","headRefName":"batch-x","isCrossRepository":true}' > "$FX/pr_7.json"
ci --pr 7 --timeout 0; chk "fork PR" '^CI ERROR PR #7 來自 fork' 3
echo '{"headRefOid":"'"$C4"'","headRefName":"batch-x","isCrossRepository":false}' > "$FX/pr_8.json"
runs "runs_$C4.json" "$(run 71 "$C4" completed push batch-x)" "$(run 70 "$C4" completed pull_request batch-x "$OLD")"; jobs 71 failure skipped; jobs 70 success success
ci --pr 8 --timeout 0; chk "PR 取 pull_request run 70" '^CI PASS 70$' 0

echo "== 10 C5 gh 連續失敗 3 次才 ERROR；失敗 2 次後恢復可判定"
reset; runs "runs_$C4.json" "$(run 80 "$C4" completed push batch-x)"; jobs 80 success success
echo 2 > "$FX/fail"; POLL=1 ci --sha "$C4" --timeout 20; chk "失敗 2 次後 PASS" '^CI PASS 80$' 0
echo 5 > "$FX/fail"; POLL=1 ci --sha "$C4" --timeout 20; chk "連續 3 次 ERROR" '^CI ERROR gh 連續 3 次失敗' 3
rm -f "$FX/fail"


echo "== 10b 最新 run 的 jobs 查詢暫時失敗：不得退回較舊 run 的結果（計入重試）"
reset; runs "runs_$C4.json" "$(run 91 "$C4" completed push batch-x "$NOW")" "$(run 90 "$C4" completed push batch-x "$M1")"
jobs 91 success success; jobs 90 success failure
logf 90 '     Running unittests src/lib.rs (target/debug/deps/a-0123456789abcdef)' 'test x ... FAILED' 'test result: FAILED.' 'error: test failed, to rerun pass `-p a --lib`'
echo 1 > "$FX/failjobs_91"; ci --sha "$C4" --timeout 0; chk "不退回 run 90（PENDING）" '^CI PENDING ' 2
lacks "沒有採用 run 90" '^RUN 90 '
echo 2 > "$FX/failjobs_91"; POLL=1 ci --sha "$C4" --timeout 20; chk "失敗 2 次後取 run 91" '^CI PASS 91$' 0
echo 9 > "$FX/failjobs_91"; POLL=1 ci --sha "$C4" --timeout 30; chk "連續 3 次 ERROR（不退回 90）" '^CI ERROR gh 連續 3 次失敗' 3
rm -f "$FX/failjobs_91"
echo "== 9b --pr：比 pull_request run 更新的 push run 不得被選中"
echo '{"headRefOid":"'"$C4"'","headRefName":"batch-x","isCrossRepository":false}' > "$FX/pr_8.json"
runs "runs_$C4.json" "$(run 93 "$C4" completed push batch-x "$NOW")" "$(run 92 "$C4" completed pull_request batch-x "$M2")"; jobs 93 success success; jobs 92 success failure
logf 92 '     Running unittests src/lib.rs (target/debug/deps/a-0123456789abcdef)' 'test x ... FAILED' 'test result: FAILED.' 'error: test failed, to rerun pass `-p a --lib`'
ci --pr 8 --timeout 0; chk "--pr 取 pull_request run 92" '^CI FAIL 92 tests=1 a::x$' 1
echo "== 11 P1 --download-bin"
reset; runs "runs_$C4.json" "$(run 80 "$C4" completed push batch-x)"; jobs 80 success success
touch "$FX/artifact"; ci --sha "$C4" --timeout 0 --download-bin "$T/bin-dl"; chk "PASS" '^CI PASS 80$' 0
has "BIN OK" "^BIN OK $T/bin-dl/ommd$"
rm -f "$FX/artifact"; ci --sha "$C4" --timeout 0 --download-bin "$T/bin-dl2"; has "BIN FAIL 不影響判定" '^BIN FAIL '

echo "== 12 H1 --branch 嚴格模式（release.sh）：同 commit 有 main 已完成的 run，出版分支自己的 run 還在跑 → 等它，不採用 main"
RB=release/v0.3.0
reset; runs "runs_$C4.json" "$(run 101 "$C4" in_progress push "$RB" "$NOW")" "$(run 100 "$C4" completed push main "$M2")"
printf '{"jobs":[{"id":101,"name":"build-test","status":"in_progress","conclusion":null,"steps":[{"name":"cargo build","status":"in_progress","conclusion":null}]}]}' > "$FX/jobs_101.json"
jobs 100 success failure; logf 100 '     Running unittests src/lib.rs (target/debug/deps/a-0123456789abcdef)' 'test x ... FAILED' 'test result: FAILED.' 'error: test failed, to rerun pass `-p a --lib`'
ci --sha "$C4" --timeout 0 --branch "$RB" --require ''; chk "嚴格：出版分支 run 在跑 → PENDING" '^CI PENDING ' 2
lacks "嚴格：沒有採用 main 的 run 100" '^RUN 100 '
ci --sha "$C4" --timeout 0 --require ''; chk "對照（不加 --branch，既有行為）：採用 main 已完成的 run 100" '^CI FAIL 100 tests=1 a::x$' 1
jobs 101 success success; runs "runs_$C4.json" "$(run 101 "$C4" completed push "$RB" "$NOW")" "$(run 100 "$C4" completed push main "$M2")"
ci --sha "$C4" --timeout 0 --branch "$RB" --require ''; chk "嚴格：出版分支 run 完成 → 取 101" '^CI PASS 101$' 0
has "RUN 行帶分支" "^RUN 101 commit=$C4 branch=$RB$"
echo "== 12b 嚴格：只有 main／他分支／他 commit／pull_request 的 run → 無 run；較新的同分支 run 在跑時不退回較舊的同分支 run"
runs "runs_$C4.json" "$(run 100 "$C4" completed push main)" "$(run 102 "$C4" completed pull_request "$RB")" "$(run 103 "$C3" completed push "$RB")"; jobs 102 success success; jobs 103 success success
ci --sha "$C4" --timeout 0 --branch "$RB"; chk "嚴格：不符條件的 run 都不算" '^CI PENDING 無 run' 2
runs "runs_$C4.json" "$(run 105 "$C4" in_progress push "$RB" "$NOW")" "$(run 104 "$C4" completed push "$RB" "$M2")"; jobs 104 success success
printf '{"jobs":[{"id":105,"name":"build-test","status":"in_progress","conclusion":null,"steps":[]}]}' > "$FX/jobs_105.json"
ci --sha "$C4" --timeout 0 --branch "$RB" --require ''; chk "嚴格：較新 run 105 在跑 → PENDING（不退回 104）" '^CI PENDING ' 2
ci --branch "$RB" --pr 8 --timeout 0; chk "--branch 不能配 --pr" '^CI ERROR 用法' 3
ci --sha "$C4" --branch 'a b' --timeout 0; chk "--branch 名稱白名單" '^CI ERROR 用法' 3

echo "== 13 只改文件（ci.yml changes job）：build-test job success、cargo build／test skipped、「略過：只改文件」success → PASS"
jobs_skip() { # <run> [略過步驟 conclusion，none＝沒有這一步] [job conclusion] [lint concl] [e2e concl]
  local mk=""; [ "${2:-success}" = none ] || mk=$(printf ',{"name":"略過：只改文件","status":"completed","conclusion":"%s"}' "${2:-success}")
  printf '{"jobs":[{"id":%s,"name":"build-test","status":"completed","conclusion":"%s","steps":[{"name":"Set up job","status":"completed","conclusion":"success"}%s,{"name":"cargo build","status":"completed","conclusion":"skipped"},{"name":"cargo test","status":"completed","conclusion":"skipped"}]},{"id":3,"name":"lint","status":"completed","conclusion":"%s"},{"id":4,"name":"scripts-e2e","status":"completed","conclusion":"%s"}]}' \
    "$1" "${3:-success}" "$mk" "${4:-success}" "${5:-success}" > "$FX/jobs_$1.json"; }
reset; runs "runs_$C4.json" "$(run 110 "$C4" completed push batch-x)"; jobs_skip 110
ci --sha "$C4" --timeout 0; chk "只改文件 → CI PASS" '^CI PASS 110$' 0
has "SKIPPED 資訊行" '^SKIPPED 110 build-test 只改文件'
ci --sha "$C4" --timeout 0 --baseline "$C3"; chk "只改文件＋--baseline → NOREGRESS（不找基準）" '^CI NOREGRESS run=110 base=- known=0$' 0
ci --sha "$C4" --timeout 0 --download-bin "$T/bin-skip"; chk "只改文件＋--download-bin 仍 PASS" '^CI PASS 110$' 0
has "只改文件沒有執行檔 → BIN FAIL" '^BIN FAIL run 110 只改文件'
jobs_skip 110 success success failure
ci --sha "$C4" --timeout 0; chk "只改文件但 lint failure → job=lint" '^CI FAIL 110 job=lint$' 1
jobs_skip 110 none
ci --sha "$C4" --timeout 0; chk "沒有「略過」步驟的 skipped → 沒有結果（ERROR）" '^CI ERROR .*沒有 build／test 結果' 3
jobs_skip 110 success failure
ci --sha "$C4" --timeout 0; chk "job 不是 success（前一步失敗造成的 skipped）→ 沒有結果" '^CI ERROR .*沒有 build／test 結果' 3
echo "== 13b 只改文件的 main run 不當基準（往更舊找有 build／test 結果的 run）"
reset; runs "runs_$C4.json" "$(run 111 "$C4" completed push batch-x)"; jobs 111 success failure
logf 111 'ommd-ci: nextest' '        FAIL [   0.004s] (1/9) a t::x' 'ommd-ci: doctest' 'ommd-ci: end nextest=100 doctest=0'
runs runs_main.json "$(run 121 "$C3" completed push main "$M1")" "$(run 120 "$C2" completed push main "$M2")"
jobs_skip 121; jobs 120 success failure; logf 120 '     Running unittests src/lib.rs (target/debug/deps/a-0123456789abcdef)' 'test t::x ... FAILED' 'test result: FAILED.' 'error: test failed, to rerun pass `-p a --lib`'
ci --sha "$C4" --timeout 0 --baseline "$C3"; chk "基準跳過只改文件的 121、取 120；libtest 舊鍵與 nextest 新鍵相同 → NOREGRESS" '^CI NOREGRESS run=111 base=120 known=1$' 0

echo "== 14 nextest 格式（ommd-ci: nextest 標記後）：狀態行、計數／重試欄、binary-id 對應、STDOUT 內的 libtest 行不算"
reset; runs "runs_$C4.json" "$(run 130 "$C4" completed push batch-x)"; jobs 130 success failure
logf 130 '    Starting 40 tests across 9 binaries' 'ommd-ci: nextest' \
  '        PASS [   0.010s] (  1/40) oh-my-moda-agent tests::ok' \
  '        FAIL [   0.004s] (  2/40) oh-my-moda-agent tests::bad' \
  '──── STDOUT:             oh-my-moda-agent tests::bad' '' 'running 1 test' 'test tests::bad ... FAILED' 'test result: FAILED. 0 passed; 1 failed' \
  '     SIGSEGV [   0.100s] (  3/40) oh-my-moda-cli::bin/ommd t::crash' \
  '        FAIL [   1.000s] [2/2] ( 4/40) oh-my-moda-cli::boot2_tool_loop loop::runs' \
  '     TIMEOUT [ 120.001s] oh-my-moda-skills::skills-test s::slow' \
  '   FLAKY 2/2 [   2.000s] oh-my-moda-agent tests::flaky' \
  '        LEAK [   0.200s] oh-my-moda-agent tests::leak' \
  '     Summary [   5.000s] 40 tests run: 35 passed, 4 failed, 1 skipped' \
  '        FAIL [   0.004s] (  2/40) oh-my-moda-agent tests::bad' \
  '        FAIL [   0.004s] oh-my-moda-agent evil`id`' \
  'error: test run failed' 'ommd-ci: doctest' \
  '   Doc-tests oh_my_moda_agent' 'test src/lib.rs - foo (line 3) ... FAILED' 'test result: FAILED.' 'error: doctest failed, to rerun pass `-p oh-my-moda-agent --doc`' \
  'ommd-ci: end nextest=100 doctest=101'
ci --sha "$C4" --timeout 0
chk "nextest＋doctest 失敗 6 個（排序依 locale，逐一檢查）" '^CI FAIL 130 tests=6 ' 1
for k in boot2_tool_loop::loop::runs oh_my_moda_agent-doc::src/lib.rs::foo 'oh_my_moda_agent::<invalid>' oh_my_moda_agent::tests::bad ommd::t::crash skills_test::s::slow; do
  has "nextest 鍵 $k" "^FAILED $k\$"; done
lacks "STDOUT 內的 libtest 行不產生空執行檔鍵" '^FAILED ::'
lacks "FLAKY／LEAK／PASS 不算失敗" 'tests::(ok|flaky|leak)'
lacks "nextest 段不算中止" '^ABORT '
echo "== 14a 合併的整合測試執行檔 it：鍵與合併前（各檔一個執行檔）相同"
reset; runs "runs_$C4.json" "$(run 131 "$C4" completed push batch-x)"; jobs 131 success failure
logf 131 'ommd-ci: nextest' '        FAIL [   1.000s] (4/40) oh-my-moda-cli::it boot2_tool_loop::loop::runs' 'ommd-ci: doctest' 'ommd-ci: end nextest=100 doctest=0'
runs runs_main.json "$(run 120 "$C2" completed push main "$M2")"; jobs 120 success failure
logf 120 'ommd-ci: nextest' '        FAIL [   1.000s] (4/40) oh-my-moda-cli::boot2_tool_loop loop::runs' 'ommd-ci: doctest' 'ommd-ci: end nextest=100 doctest=0'
ci --sha "$C4" --timeout 0 --baseline "$C3"; chk "nextest 新舊鍵相同 → NOREGRESS" '^CI NOREGRESS run=131 base=120 known=1$' 0
logf 131 '     Running tests/it/main.rs (target/debug/deps/it-0123456789abcdef)' 'test boot2_tool_loop::loop::runs ... FAILED' 'test result: FAILED.' 'error: test failed, to rerun pass `-p oh-my-moda-cli --test it`'
ci --sha "$C4" --timeout 0 --baseline "$C3"; chk "libtest 格式同樣 → NOREGRESS" '^CI NOREGRESS run=131 base=120 known=1$' 0
reset; runs "runs_$C4.json" "$(run 130 "$C4" completed push batch-x)"; jobs 130 success failure
echo "== 14b 沒有標記的舊 log 照 libtest 解析（基準 run 可能是改版前的）"
logf 130 '     Running unittests src/lib.rs (target/debug/deps/a-0123456789abcdef)' '        FAIL [   0.004s] a t::y' 'test t::x ... FAILED' 'test result: FAILED.' 'error: test failed, to rerun pass `-p a --lib`'
ci --sha "$C4" --timeout 0; chk "無標記：只認 libtest 行" '^CI FAIL 130 tests=1 a::t::x$' 1

echo "== 14c gh 對不上步驟：整個 job log 標 UNKNOWN STEP（真 log run 50623227639 節錄）→ 只取 ommd-ci 標記段、其後 grep 步驟重印的 FAIL 行不重算"
reset; runs "runs_$C4.json" "$(run 140 "$C4" completed push batch-x)"; jobs 140 success failure
cp "$SRC/scripts/tests/fixtures/ci-log-unknown-step-50623227639.txt" "$FX/log_140.txt"
ci --sha "$C4" --timeout 0; chk "UNKNOWN STEP log：nextest 失敗 5 個（不是「測試編譯失敗？」）" '^CI FAIL 140 tests=5 ' 1
for k in a_cli_default_is_32000 b_cli_claude_code_max_output_tokens d_cli_flag_wins_over_both_env_vars f_moda_claude_code_max_output_tokens_used f_moda_default_is_32000; do
  has "UNKNOWN STEP 鍵 d060_max_tokens::$k" "^FAILED d060_max_tokens::$k\$"; done
lacks "UNKNOWN STEP log 不算中止" '^ABORT '
runs runs_main.json "$(run 141 "$C3" completed push main "$M1")"; jobs 141 success failure
cp "$SRC/scripts/tests/fixtures/ci-log-unknown-step-50623906373.txt" "$FX/log_141.txt"   # 真基準 run（b4655e2c9，PR #522 誤判 BASE failed=0）
ci --sha "$C4" --timeout 0 --baseline "$C3"; chk "基準 log 也是 UNKNOWN STEP → 同一批失敗 NOREGRESS（不是 NEWFAIL 5）" '^CI NOREGRESS run=140 base=141 known=5$' 0
has "基準 UNKNOWN STEP log 失敗集合＝5" '^BASE 141 failed=5$'
{ cat "$FX/log_141.txt"; printf 'build-test\tUNKNOWN STEP\t2026-12-20T12:21:37.0000000Z %s\n' 'ommd-ci: nextest' '        FAIL [   0.010s] (9/9) oh-my-moda-cli::d061_new brand_new' 'ommd-ci: end nextest=100 doctest=0'; } > "$FX/log_140.txt"
ci --sha "$C4" --timeout 0 --baseline "$C3"; chk "PR log 多一個失敗（基準 UNKNOWN STEP）→ NEWFAIL 只列新增的" '^CI NEWFAIL 1 d061_new::brand_new run=140 base=141$' 1
cp "$SRC/scripts/tests/fixtures/ci-log-unknown-step-50623906373.txt" "$FX/log_140.txt"
ci --sha "$C4" --timeout 0; chk "run 50623906373 的 log 當 PR run 解析也是 tests=5" '^CI FAIL 140 tests=5 d060_max_tokens::a_cli_default_is_32000,' 1

echo "== 14d run 還有 job 在跑（scripts-e2e in_progress）、build-test 已失敗：gh run view 拒給 log → 改讀 jobs API（無 job／步驟欄），不是 CI ERROR"
reset; runs "runs_$C4.json" "$(run 150 "$C4" in_progress push release/v9.9.9)"
printf '{"jobs":[{"id":157,"name":"build-test","status":"completed","conclusion":"failure","steps":[{"name":"cargo build","status":"completed","conclusion":"success"},{"name":"cargo test","status":"completed","conclusion":"failure"}]},{"id":3,"name":"lint","status":"completed","conclusion":"failure"},{"id":4,"name":"scripts-e2e","status":"in_progress","conclusion":null}]}' > "$FX/jobs_150.json"
echo 150 > "$FX/inprog"
{ printf '\xef\xbb\xbf2026-12-22T11:24:14.0524632Z Current runner version\n'
  printf '2026-12-22T11:27:20.6355398Z %s\n' '##[group]Run echo "ommd-ci: nextest" | tee "$RUNNER_TEMP/test.log"' 'ommd-ci: nextest' \
    '        FAIL [   0.014s] ( 716/1488) oh-my-moda-cli::sa013_tool_allowlist help_lists_flags' \
    '        FAIL [   0.062s] ( 728/1488) oh-my-moda-cli::sa039_forward_subagent_text sa039_forward_subagent_command_stdout' \
    'ommd-ci: doctest' 'ommd-ci: end nextest=100 doctest=0' '        FAIL [   0.014s] ( 716/1488) oh-my-moda-cli::summary_reprint not_a_test'; } > "$FX/apilog_157.txt"
ci --sha "$C4" --branch release/v9.9.9 --timeout 0 --require ''
chk "in_progress run 的失敗測試照判（tests=2）" '^CI FAIL 150 tests=2 sa013_tool_allowlist::help_lists_flags,sa039_forward_subagent_text::sa039_forward_subagent_command_stdout$' 1
has "FAILED 行來自 jobs API" '^FAILED sa013_tool_allowlist::help_lists_flags$'; lacks "不是 CI ERROR" '^CI ERROR'; lacks "標記段外的重印行不算" 'summary_reprint'
ci --sha "$C4" --branch release/v9.9.9 --timeout 0 --require 'lint'; chk "--require lint 失敗仍判 job=（測試名照列）" '^CI FAIL 150 job=lint$' 1
has "job= 之前仍列 FAILED" '^FAILED sa039_forward_subagent_text::sa039_forward_subagent_command_stdout$'
rm -f "$FX/apilog_157.txt"; ci --sha "$C4" --branch release/v9.9.9 --timeout 0 --require ''
chk "兩種方式都取不到 → CI ERROR 附 gh 原因" '^CI ERROR 讀不到 run 150 的 cargo test log（run view：run 150 is still in progress' 3

echo "== 16 基準往回分頁（2026-12-23 PR #616／#602：最近一頁都是只改文件或非祖先的 run → 舊版 CI ERROR 無基準、每輪重試）"
reset; runs "runs_$C4.json" "$(run 160 "$C4" completed push batch-x)"; jobs 160 success success
runs runs_main.json "$(run 203 "$C4" completed push main)" "$(run 202 "$C3" completed push main "$M1")"; jobs_skip 202
runs runs_main_p2.json "$(run 201 "$C3" completed push main "$M2")" "$(run 200 "$C2" completed push main "$OLD")"; jobs_skip 201; jobs 200 success success
CI_BASE_PER_PAGE=2 ci --sha "$C4" --timeout 0 --baseline "$C3"; chk "第 1 頁沒有可用基準 → 往第 2 頁找到 200" '^CI NOREGRESS run=160 base=200 known=0$' 0
has "讀了第 2 頁" '^BASE 200 failed=0$'
grep -qx 2 "$FX/pages.log" && { NP=$((NP+1)); echo "  PASS 有查第 2 頁"; } || { NF=$((NF+1)); FAILS+=("查第 2 頁"); echo "  FAIL 沒有查第 2 頁"; }
CI_BASE_PER_PAGE=2 CI_BASE_PAGES=1 ci --sha "$C4" --timeout 0 --baseline "$C3"
chk "頁數用完仍無基準 → CI ERROR 無基準（附合入最新 main 的指示）" '^CI ERROR 無基準：main 往回 1 頁的 push run 中沒有 [0-9a-f]{12} 祖先.*請在 PR 分支合入最新 main 後重推$' 3
jobs_skip 200; CI_BASE_PER_PAGE=2 ci --sha "$C4" --timeout 0 --baseline "$C3"; chk "所有頁都只改文件 → CI ERROR 無基準" '^CI ERROR 無基準：main 往回 10 頁' 3
runs runs_main_p2.json "$(run 201 "$C3" in_progress push main "$M2")" "$(run 200 "$C2" completed push main "$OLD")"; jobs 200 success success
CI_BASE_PER_PAGE=2 ci --sha "$C4" --timeout 0 --baseline "$C3"; chk "第 2 頁的祖先 run 未完成 → 等它（不越過往更舊）" '^CI PENDING 等基準：基準 run 201' 2
rm -f "$FX/pages.log"; runs runs_main.json "$(run 202 "$C3" completed push main "$M1")"; jobs 202 success success
ci --sha "$C4" --timeout 0 --baseline "$C3"; chk "第 1 頁就有基準 → 照舊、不查第 2 頁" '^CI NOREGRESS run=160 base=202 known=0$' 0
grep -qx 2 "$FX/pages.log" && { NF=$((NF+1)); FAILS+=("不查第 2 頁"); echo "  FAIL 查了第 2 頁"; } || { NP=$((NP+1)); echo "  PASS 沒有查第 2 頁"; }
echo "== 16b 基準查詢（ci_baseline.py）gh 失敗計入連續失敗：失敗 2 次後恢復照常判定；連續 3 次 → CI ERROR（不是「無基準：」、不等到逾時）"
echo 2 > "$FX/failmain"; POLL=1 ci --sha "$C4" --timeout 20 --baseline "$C3"; chk "基準查詢失敗 2 次後恢復 → NOREGRESS" '^CI NOREGRESS run=160 base=202 known=0$' 0
echo 9 > "$FX/failmain"; POLL=1 ci --sha "$C4" --timeout 30 --baseline "$C3"; chk "基準查詢連續 3 次失敗 → CI ERROR" '^CI ERROR gh 連續 3 次失敗（基準查詢' 3; rm -f "$FX/failmain"

echo "== 15 ci-changes.sh（changes job）：只改文件 → code=false；scripts／deps 依路徑；出版分支、無基準、pr/ PR 的規則"
CR=$T/chg; mkdir -p "$CR/scripts/py"; cp "$SRC/scripts/ci-changes.sh" "$SRC/scripts/ci-diff-base.sh" "$CR/scripts/"
cp "$SRC/scripts/py/ci_tested_base.py" "$SRC/scripts/py/ci_baseline.py" "$CR/scripts/py/"
gc() { git -C "$CR" -c user.name=t -c user.email=t@example.invalid "$@"; }
gc init -q -b main; gc add -A; gc commit -q -m base; gc update-ref refs/remotes/origin/main HEAD; CB=$(gc rev-parse HEAD)
chg() { # <檔案…>：在新分支上改這些檔，跑 ci-changes.sh（EVENT/REF/HEAD_REF 由呼叫端環境給）→ OUT＝code/scripts/deps 三行合併
  gc checkout -q -B "t$RANDOM" "$CB"; local f; for f in "$@"; do mkdir -p "$CR/$(dirname "$f")"; echo "$RANDOM" >> "$CR/$f"; done
  gc add -A; gc commit -q -m c; OUT=$(cd "$CR" && GITHUB_OUTPUT=$T/gho bash scripts/ci-changes.sh | grep -v '^#' | paste -sd' '); }
cchk() { if [ "$OUT" = "$2" ]; then NP=$((NP+1)); echo "  PASS $1"; else NF=$((NF+1)); FAILS+=("$1"); echo "  FAIL $1（期望 [$2] 實得 [$OUT]）"; fi; }
export EVENT=push REF=refs/heads/batch-x HEAD_REF=""
chg handoff/A-1-lead.md docs/x.md tasks/t.md README.md oh-my-moda/docs/u.md; cchk "只改文件 → code=false" "code=false scripts=false deps=false"
eq_gho=$(grep -c '^code=false$' "$T/gho" 2>/dev/null); rm -f "$T/gho"
[ "$eq_gho" -ge 1 ] && { NP=$((NP+1)); echo "  PASS GITHUB_OUTPUT 也寫入"; } || { NF=$((NF+1)); FAILS+=("GITHUB_OUTPUT"); echo "  FAIL GITHUB_OUTPUT 沒寫入"; }
chg docs/x.md oh-my-moda/crates/a/README.md; cchk "crates/ 內的 .md 不算文件" "code=true scripts=false deps=false"
chg docs/x.md oh-my-moda/crates/a/src/lib.rs; cchk "文件＋程式碼 → code=true" "code=true scripts=false deps=false"
chg .claude/skills/x/SKILL.md; cchk "skill 文件：code=false、scripts=true" "code=false scripts=true deps=false"
chg scripts/x.sh; cchk "scripts → code=true、scripts=true" "code=true scripts=true deps=false"
chg oh-my-moda/Cargo.toml; cchk "Cargo.toml → deps=true" "code=true scripts=false deps=true"
REF=refs/heads/release/v9.9.9 chg docs/x.md; cchk "出版分支只改文件仍 code=true" "code=true scripts=false deps=false"
EVENT=pull_request REF=refs/pull/1/merge HEAD_REF=pr/fix-a chg docs/x.md; cchk "pr/ PR：scripts 一律 true" "code=false scripts=true deps=false"
EVENT=workflow_dispatch chg docs/x.md; cchk "workflow_dispatch → 全跑" "code=true scripts=true deps=true"
gc checkout -q -B empty "$CB"; OUT=$(cd "$CR" && bash scripts/ci-changes.sh | grep -v '^#' | paste -sd' '); cchk "沒有差異 → 全跑" "code=true scripts=true deps=true"
reset; EVENT=push REF=refs/heads/main BEFORE=0000000000000000000000000000000000000000 chg docs/x.md; cchk "push main、查不到實跑通過的 run → 全跑" "code=true scripts=true deps=true"
echo "== 15b push main 的基準＝最近實跑 cargo test 通過的祖先（ci_tested_base.py；2026-12-24 #775／#779 被取代的 run 漏測）"
mc() { gc add -A; gc commit -q -m "$1"; gc rev-parse HEAD; }
gc checkout -q -B mainx "$CB"; mkdir -p "$CR/oh-my-moda/crates/a" "$CR/docs"; echo 1 >> "$CR/oh-my-moda/crates/a/lib.rs"; P=$(mc p)
echo 2 >> "$CR/oh-my-moda/crates/a/lib.rs"; CC=$(mc c)
echo d >> "$CR/docs/d.md"; D1=$(mc d1)
reset; runs runs_main.json "$(run 302 "$CC" completed push main)" "$(run 301 "$P" completed push main "$M1")"; jobs 302 cancelled skipped; jobs 301 success success
OUT=$(cd "$CR" && EVENT=push REF=refs/heads/main BEFORE=$CC bash scripts/ci-changes.sh 2>/dev/null | grep -v '^#' | paste -sd' ')
cchk "程式碼 push 的 run 被取代、接著只改文件 → 基準＝P、補跑（不用 before）" "code=true scripts=false deps=false"
echo e >> "$CR/docs/e.md"; D2=$(mc d2)
reset; runs runs_main.json "$(run 303 "$D1" completed push main)" "$(run 302 "$CC" completed push main "$M1")" "$(run 301 "$P" completed push main "$M2")"
jobs 303 skipped skipped; jobs 302 success success; jobs 301 success success
OUT=$(cd "$CR" && EVENT=push REF=refs/heads/main BEFORE=$D1 bash scripts/ci-changes.sh 2>/dev/null | grep -v '^#' | paste -sd' ')
cchk "程式碼 commit 已測過、連續只改文件 → 仍略過" "code=false scripts=false deps=false"
echo 9 > "$FX/fail"; OUT=$(cd "$CR" && EVENT=push REF=refs/heads/main BEFORE=$D1 bash scripts/ci-changes.sh 2>/dev/null | grep -v '^#' | paste -sd' '); rm -f "$FX/fail"
cchk "gh 查詢失敗 → 全跑（寧可多跑）" "code=true scripts=true deps=true"
unset P CC D1 D2
unset EVENT REF HEAD_REF

echo
[ "$NF" -eq 0 ] || { echo "失敗摘要："; printf '  - %s\n' "${FAILS[@]}"; }
echo "通過 $NP，失敗 $NF"
if [ "$NF" -eq 0 ]; then echo "E2E PASS $NP"; exit 0; else echo "E2E FAIL $NF/$((NP+NF))"; exit 1; fi
