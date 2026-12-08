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
cp "$SRC/scripts/ci-result.sh" "$R/scripts/"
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
  "run view") j=""; while [ $# -gt 0 ]; do [ "$1" = --job ] && j=$2; shift; done; cat "$FX/log_$j.txt" 2>/dev/null || exit 1 ;;
  "run download") d=""; while [ $# -gt 0 ]; do [ "$1" = -D ] && d=$2; shift; done; [ -f "$FX/artifact" ] || exit 1; mkdir -p "$d"; printf '#!/bin/sh\n' > "$d/ommd" ;;
  api*) p=$2
    if [ -s "$FX/fail" ]; then n=$(cat "$FX/fail"); if [ "$n" -gt 0 ]; then echo $((n-1)) > "$FX/fail"; exit 1; fi; fi
    case "$p" in
      *head_sha=*) s=${p#*head_sha=}; s=${s%%&*}; cat "$FX/runs_$s.json" 2>/dev/null || echo '{"workflow_runs":[]}' ;;
      *branch=main*) cat "$FX/runs_main.json" 2>/dev/null || echo '{"workflow_runs":[]}' ;;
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
  printf '{"jobs":[{"id":1,"name":"runner-check","status":"completed","conclusion":"success","steps":[]},{"id":%s,"name":"build-test","status":"completed","conclusion":"x","steps":[{"name":"cargo build","status":"completed","conclusion":"%s"},{"name":"cargo test","status":"completed","conclusion":"%s"}]},{"id":3,"name":"lint","status":"completed","conclusion":"%s"},{"id":4,"name":"scripts-e2e","status":"completed","conclusion":"%s"}]}' \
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
sed -i 's/"name":"runner-check"/"name":"runner`id`-check"/' "$FX/jobs_40.json"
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

echo
[ "$NF" -eq 0 ] || { echo "失敗摘要："; printf '  - %s\n' "${FAILS[@]}"; }
echo "通過 $NP，失敗 $NF"
if [ "$NF" -eq 0 ]; then echo "E2E PASS $NP"; exit 0; else echo "E2E FAIL $NF/$((NP+NF))"; exit 1; fi
