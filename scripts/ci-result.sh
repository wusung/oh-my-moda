#!/usr/bin/env bash
# 讀 GitHub Actions「ci」workflow 的結果。只讀：gh auth status／repo view／pr view／api GET／run view／run download（下載到本機目錄），
#   不改 GitHub 狀態。用途：platform 批次以 CI 判定 build／test（skill reference/lifecycle.md §3.4）；本機 cargo 只在 CI 不可用時當退路。
# 用法：bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh (--pr <n> | --sha <commit|分支> [--branch <分支>]) [--timeout <秒>]
#         [--baseline <commit>|main] [--require <job,…>] [--download-bin <dir>]
#   --pr <n>          PR head 的 run：event=pull_request、head 分支＝PR 分支、head repo＝本 repo（fork PR → CI ERROR）
#   --sha <x>         該 commit 的 run，只認本 repo 的 run；給分支名（如 batch-<id>）時優先 event=push 且 head 分支＝該分支
#   --branch <B>      嚴格模式（release.sh 出版用，2026-12-08 審查 H1）：只認 event=push、head_branch＝B、head_sha＝該 commit、本 repo 的 run；
#                     依新到舊，最新一個還沒有結果就等（不往較舊的 run 或其他分支／main 的同 commit run 退）
#   --timeout <秒>    等 run 出現並可判定的上限（預設 CI_TIMEOUT 或 5400；0＝只看現況）；每 CI_POLL（預設 60）秒查一次
#   --baseline <c>    基準＝main 的 push run 中，headSha 是 <c>（批次傳 `git merge-base main batch-<id>`）祖先或本身、最新的一個；
#                     它還沒跑完就等（同一個 --timeout），cancelled／沒有 build-test 結果才往更舊找。`main`＝本機 main。
#                     搜尋由 scripts/py/ci_baseline.py 做：往回最多 CI_BASE_PAGES（預設 10）頁×100 個 run，只改文件的 run 不查 jobs；
#                     仍找不到 → CI ERROR 無基準：…（exit 3；merge-base 太舊，要 PR 分支合入最新 main，pr-land.sh 據此判 FAIL 不重試）。
#   --require <jobs>  另外必須不是 failure 的 job（預設 scripts-e2e,lint；skipped 不算失敗；空字串＝不要求）
#   --download-bin <dir>  判定後下載該 run 的 artifact（CI_BIN_ARTIFACT，預設 ommd-bin）到 <dir>，印 BIN OK <路徑>｜BIN FAIL <原因>
# 判定：
#   - 同一 commit 有多個 run：任一 run 的 build-test（與 --require 的 job）已有結果就判定（依上面的優先序、新到舊）；
#     queued 超過 CI_STALE（預設 1800）秒的 run 標 STALE 略過。gh 查詢連續失敗 3 次才 CI ERROR。
#   - run 已完成且 --require 的 job 有 failure／timed_out：build-test 被取消（concurrency 或前置失敗）或沒有結果也判定 → CI FAIL <run> job=…；
#     沒有失敗 job 的 cancelled run 才往較舊的 run 找（2026-12-21 PR #552 run 50731995702：lint failure＋build-test cancelled 曾判 CI ERROR）。
#   - build-test job 的步驟名固定為「cargo build」「cargo test」「略過：只改文件」（不可覆寫；改 ci.yml 時一起改本腳本）。
#   - 只改文件（ci.yml changes job，2026-12-09）：build-test job success、「cargo build」「cargo test」都 skipped、「略過：只改文件」步驟 success
#     → 視為 PASS（印 SKIPPED 行；加 --baseline 時為 CI NOREGRESS run=<run> base=- known=0；--download-bin 印 BIN FAIL）。
#     少了「略過」步驟的 skipped（例：前一步失敗、job 被取消）不算，照舊是沒有結果。
#   - 「cargo test」步驟＝cargo nextest run＋cargo test --doc（2026-12-09）：log 有「ommd-ci: nextest」標記行之後到「ommd-ci: doctest」之前
#     以 nextest 格式解析（狀態行 FAIL／FAIL + LEAK／LEAK-FAIL／SIG*／ABORT／TIMEOUT `[時間] [重試] (計數) <binary-id> <測試名>`；
#     每個測試獨立行程，訊號中止也歸到該測試），其餘（doctest 段、沒有標記的舊 log）以 cargo test（libtest）格式解析。
#   - gh 對不上步驟時回整個 job log、步驟欄一律「UNKNOWN STEP」（2026-12-20 run 50623227639）：解析前先以 scripts/py/ci_log_parse.py 把標記段改回「cargo test」。
#   - log 由 ci_log_parse.py fetch 取：gh run view --log-failed 失敗（run 還有其他 job 在跑時 gh 拒給 log，2026-12-22 run 51045014782）
#     → 改讀 jobs/<id>/logs API（job 已完成即有完整 log），兩者都失敗才 CI ERROR。
#   - 失敗測試鍵＝<測試執行檔名>::<測試名>（libtest：執行檔名取自 cargo 的「Running … (…/<bin>-<hash>)」，去 hash；
#     nextest：binary-id <crate> → crate 名（- 換 _）、<crate>::bin/<名> → <名>、<crate>::<整合測試> → <整合測試>（- 換 _），與 libtest 的鍵相同；
#     整合測試合併成單一執行檔 it（tests/it/main.rs，2026-12-27）後，測試名本身即 <檔名>::<測試名>，不加執行檔名，與合併前的鍵相同；
#     doctest 為 <crate>-doc::<名稱>，去「(line N)」）。名稱不符白名單 → 計為 <invalid>。
#   - 執行檔被訊號／exit 中止（libtest：區塊沒有「test result:」就出現「error: test failed, to rerun pass …」，或「N targets failed」多於可歸因的目標）
#     → CI FAIL <run> abort=<目標>，不比對基準（失敗會被遮蔽）。
# 輸出：資訊行 RUN／SKIPRUN／JOB／SKIPPED／FAILED／ABORT／BASE／BASEFAIL／FIXED／BIN；最後一行：
#   CI PASS <run> | CI FAIL <run> build <說明> | CI FAIL <run> abort=<目標,…> | CI FAIL <run> job=<job,…>
#   | CI FAIL <run> tests=<n> <鍵,…> | CI PENDING <原因> | CI ERROR <原因>
#   加 --baseline（build／abort／job 失敗與 PENDING／ERROR 同上）：CI NOREGRESS run=<run> base=<run> known=<n> | CI NEWFAIL <n> <鍵,…> run=<run> base=<run>
# exit：PASS／NOREGRESS 0；FAIL／NEWFAIL 1；PENDING 2；ERROR 3
set -uo pipefail
WF=${CI_WORKFLOW:-ci.yml}; JOB=${CI_JOB:-build-test}; POLL=${CI_POLL:-60}; TIMEOUT=${CI_TIMEOUT:-5400}; STALE=${CI_STALE:-1800}
ART=${CI_BIN_ARTIFACT:-ommd-bin}; SB="cargo build"; ST="cargo test"; SK="略過：只改文件"
PR=""; SHA=""; BASE=""; REQ="scripts-e2e,lint"; BIN=""; STRICT=""
clean() { tr -d '`\000-\010\013-\037\177' | cut -c1-300; }   # GitHub 來的自由文字：去反引號與控制字元
usage() { echo "CI ERROR 用法：ci-result.sh (--pr <n> | --sha <commit> [--branch <分支>]) [--timeout <秒>] [--baseline <commit>|main] [--require <job,…>] [--download-bin <dir>]"; exit 3; }
while [ $# -gt 0 ]; do
  case "$1" in
    --pr) PR=${2:-}; shift 2 || usage ;;
    --sha) SHA=${2:-}; shift 2 || usage ;;
    --branch) STRICT=${2:-}; shift 2 || usage ;;
    --timeout) TIMEOUT=${2:-}; shift 2 || usage ;;
    --baseline) BASE=${2:-}; shift 2 || usage ;;
    --require) REQ=${2-}; shift 2 || usage ;;
    --download-bin) BIN=${2:-}; shift 2 || usage ;;
    *) usage ;;
  esac
done
if [ -z "$PR$SHA" ] || { [ -n "$PR" ] && [ -n "$SHA" ]; }; then usage; fi   # --pr 與 --sha 恰好一個
[[ $TIMEOUT =~ ^[0-9]+$ && $POLL =~ ^[0-9]+$ && $STALE =~ ^[0-9]+$ ]] || usage
[ -z "$PR" ] || [[ $PR =~ ^[0-9]+$ ]] || usage
[ -z "$STRICT" ] || { [ -z "$PR" ] && [[ $STRICT =~ ^[A-Za-z0-9_.][A-Za-z0-9_./-]*$ ]]; } || usage   # --branch 只配 --sha
[[ $REQ =~ ^[A-Za-z0-9_,.-]*$ ]] || usage
cd "$(dirname "$0")/.." 2>/dev/null || { echo "CI ERROR 找不到 repo 目錄"; exit 3; }
command -v gh >/dev/null || { echo "CI ERROR 沒有 gh"; exit 3; }
command -v jq >/dev/null || { echo "CI ERROR 沒有 jq"; exit 3; }
au=$(gh auth status 2>&1) || { case $au in *"rate limit"*) echo "CI ERROR GitHub API 限流" ;; *) echo "CI ERROR gh 未登入" ;; esac; exit 3; }
REPO=${CI_REPO:-$(gh repo view --json nameWithOwner -q .nameWithOwner 2>/dev/null)} || REPO=""
[[ $REPO =~ ^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$ ]] || { echo "CI ERROR 取不到 repo 名稱"; exit 3; }

t0=$(date +%s); GHFAIL=0; f0=0; p=""; rl=""; lg=""; bl=""; blg=""; S=""; RS=""   # ghq 以變數名回傳
elapsed() { echo $(( $(date +%s) - t0 )); }
ghq() { # <變數> <gh 參數…>：結果存進變數；失敗累計，連續 3 次 → CI ERROR（不在 $(…) 內呼叫，計數才會保留）
  local __v=$1 __o; shift
  if __o=$(gh "$@" 2>/dev/null); then printf -v "$__v" '%s' "$__o"; return 0; fi   # 歸零由輪詢迴圈在「整輪沒有失敗」時做
  GHFAIL=$((GHFAIL+1)); [ "$GHFAIL" -ge 3 ] && { echo "CI ERROR gh 連續 $GHFAIL 次失敗（gh $1 $(cut -d'?' -f1 <<<"$2" | clean)）"; exit 3; }
  return 1; }
wait_or() { # <PENDING 原因>：還有時間就睡一輪，否則 CI PENDING
  local el; el=$(elapsed); [ "$GHFAIL" = "${f0:-0}" ] && GHFAIL=0   # 這一輪 gh 都成功 → 連續失敗歸零
  [ "$el" -lt "$TIMEOUT" ] || { echo "CI PENDING $1（已等 ${el}s）"; exit 2; }
  sleep "$(( POLL < TIMEOUT - el ? POLL : TIMEOUT - el ))"; }
resolve() { [[ $1 =~ ^[0-9a-f]{40}$ ]] && { echo "$1"; return; }; git rev-parse -q --verify "$1^{commit}" 2>/dev/null; }

run_state() { # <run_id> <run status>：設定 S＝{st: decided|wait|none, build, test, skip, test_job, req_open, req_fail:[…], jobs:[…]}（jobs 只抓一次）
  local j; ghq j api "repos/$REPO/actions/runs/$1/jobs?per_page=100" || return 1
  S=$(jq -c --arg j "$JOB" --arg sb "$SB" --arg st "$ST" --arg sk "$SK" --arg req "$REQ" --arg rs "$2" '
    def step($n): ([.steps[]?|select(.name==$n)][0] // {}) | (.conclusion // .status // "");
    ($req|split(",")|map(select(length>0))) as $rq
    | ([.jobs[]|select(.name==$j)][0] // {}) as $b
    | [.jobs[]|select(.name as $n|$rq|index($n))] as $r
    | {build: ($b|step($sb)), test: ($b|step($st)), test_job: ($b.id // null),
       skip: (($b.conclusion // "")=="success" and ($b|step($sb))=="skipped" and ($b|step($st))=="skipped" and ($b|step($sk))=="success"),
       req_open: ([$r[]|select(.status!="completed")]|length),
       req_fail: [$r[]|select(.conclusion=="failure" or .conclusion=="timed_out")|.name],
       jobs: [.jobs[]|"\(.name) \(.conclusion // .status)"]}
    | .st = (if .skip then (if .req_open>0 then "wait" else "decided" end)
             elif .build=="failure" then "decided"
             elif .build=="success" and (.test=="success" or .test=="failure") then (if .req_open>0 then "wait" else "decided" end)
             elif $rs=="completed" and .req_open==0 and (.req_fail|length)>0 then "decided"   # build-test 被取消（因 lint 等失敗）→ 判 job=
             elif $rs=="completed" or ($b.status // "")=="completed" then "none"
             else "wait" end)' <<<"$j")
}

# 2. 目標 commit 與 run 篩選條件
BR=""; EVPREF=push
if [ -n "$PR" ]; then
  ghq p pr view "$PR" -R "$REPO" --json headRefOid,headRefName,isCrossRepository || { echo "CI ERROR gh pr view $PR 失敗（PR 不存在？）"; exit 3; }
  [ "$(jq -r .isCrossRepository <<<"$p")" = false ] || { echo "CI ERROR PR #$PR 來自 fork，不納入判定（只認本 repo 分支的 PR）"; exit 3; }
  SHA=$(jq -r .headRefOid <<<"$p"); BR=$(jq -r .headRefName <<<"$p"); EVPREF=pull_request
else
  git show-ref -q --verify "refs/heads/$SHA" && BR=$SHA
  [ -n "$STRICT" ] && BR=$STRICT
  s=$(resolve "$SHA") || { echo "CI ERROR 無法解析 commit $SHA"; exit 3; }; SHA=$s
fi
[[ $SHA =~ ^[0-9a-f]{40}$ ]] || { echo "CI ERROR commit 不是 40 位 hash"; exit 3; }

# 3. 等到有可判定的 run（依優先序、新到舊，取第一個可判定的）
while :; do f0=$GHFAIL
  ghq rl api "repos/$REPO/actions/workflows/$WF/runs?head_sha=$SHA&per_page=50" || { wait_or "gh 查詢失敗"; continue; }
  now=$(date +%s)
  cands=$(jq -r --arg repo "$REPO" --arg br "$BR" --arg ev "$EVPREF" --arg sha "$SHA" --arg strict "${STRICT:+1}" --argjson now "$now" --argjson stale "$STALE" '
    [.workflow_runs[]|select(.head_repository.full_name==$repo)
     |select(if $ev=="pull_request" then .event=="pull_request" and .head_branch==$br else true end)
     |select(if $strict=="1" then .event=="push" and .head_branch==$br and .head_sha==$sha else true end)
     |. + {rank: (if .event==$ev and ($br=="" or .head_branch==$br) then 0 elif .event=="push" then 1 else 2 end),
           stale: (.status=="queued" and ($now - (.created_at|fromdateiso8601)) > $stale)}]
    | sort_by(.rank, (-(.created_at|fromdateiso8601))) | .[] | "\(.id) \(.stale) \(.status)"' <<<"$rl")
  RUN=""; notes=""; nwait=0; nstale=0
  while read -r id stale st; do
    [ -n "$id" ] || continue
    [ "$stale" = true ] && { notes+="$id=STALE "; nstale=$((nstale+1)); continue; }
    run_state "$id" "$st" || { notes+="$id=查詢失敗 "; nwait=$((nwait+1)); break; }   # 不退回較舊的 run：查詢失敗計入重試（連續 3 次 ERROR），下一輪再查
    case "$(jq -r .st <<<"$S")" in
      decided) RUN=$id; RS=$S; break ;;
      none) notes+="$id=無結果 " ;;
      *) notes+="$id=$st "; nwait=$((nwait+1)); [ -n "$STRICT" ] && break ;;   # 嚴格模式：較新的 run 還在跑就等它，不往下採用
    esac
  done <<<"$cands"
  [ -n "$RUN" ] && break
  notes=$(clean <<<"$notes")
  if [ -z "$cands" ]; then wait_or "無 run（commit ${SHA:0:12}）"
  elif [ "$nwait" -eq 0 ] && [ "$nstale" -eq 0 ]; then echo "CI ERROR commit ${SHA:0:12} 的 run 都沒有 build／test 結果（cancelled？）：$notes"; exit 3
  elif [ "$nwait" -eq 0 ]; then wait_or "只有 STALE run（queued 超過 ${STALE}s，runner 不可用？）：$notes"
  else wait_or "逾時（commit ${SHA:0:12}：$notes）"; fi
done
echo "RUN $RUN commit=$SHA${BR:+ branch=$BR}" | clean
[ -n "${notes:-}" ] && echo "SKIPRUN $notes"
jq -r '.jobs[]' <<<"$RS" | tr -cd 'A-Za-z0-9_. \n-' | sed 's/^/JOB /'
# 4. 解析 cargo test 的 log
parse_log() { # stdin：gh run view --log-failed；輸出 F <鍵>｜A <目標>｜T <失敗目標總數>（nextest 段與 libtest 段見檔頭）
  awk -F'\t' -v st="$ST" '$2==st{print $3}' | sed -E 's/^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:.]+Z //; s/\r$//' | awk '
    function nxbin(b) { if (b ~ /::bin\//) sub(/^.*::bin\//, "", b); else if (b ~ /::/) { sub(/^[^:]*::/, "", b); sub(/^(test|example|bench)\//, "", b) }
                        gsub(/-/, "_", b); return (b ~ /^[A-Za-z0-9_]+$/) ? b : "<invalid>" }
    function pre(b) { return b == "it" ? "" : b "::" }   # bash-ok: 既有 awk 解析器內的一行前綴規則；合併的整合測試執行檔 it，測試名開頭已是檔名
    /^ommd-ci: nextest$/ { nx=1; next }
    /^ommd-ci: (doctest|end)/ { nx=0; cur=""; res=0; doc=0; next }
    nx && /^ *(FAIL|FAIL \+ LEAK|LEAK-FAIL|SIG[A-Z0-9]+|ABORT|ABORT SIG [0-9]+|TIMEOUT) \[[^]]*\] / {
                               l=$0; sub(/^ *(FAIL \+ LEAK|LEAK-FAIL|ABORT SIG [0-9]+|FAIL|SIG[A-Z0-9]+|ABORT|TIMEOUT) \[[^]]*\] /, "", l)
                               sub(/^\[[^]]*\] /, "", l); sub(/^\([^)]*\) /, "", l)
                               n=split(l, a, " "); if (n != 2) { print "F <invalid>::<invalid>"; next }
                               print "F " pre(nxbin(a[1])) ((a[2] ~ /^[A-Za-z0-9_:]+$/) ? a[2] : "<invalid>"); next }
    nx { next }   # nextest 段的其他行（含失敗測試的 STDOUT／STDERR，其中有 libtest 的「test … FAILED」）不解析
    function tgt(s) { gsub(/`/,"",s); sub(/^-p /,"",s); gsub(/ --?/,":",s); gsub(/ /,":",s); if (s !~ /^[A-Za-z0-9_.:-]+$/) s="<invalid>"; return s }
    /^ *Running .* \(.*\)$/ { p=$0; sub(/.*\(/,"",p); sub(/\)$/,"",p); n=split(p,a,"/"); b=a[n]; sub(/-[0-9a-f]+$/,"",b)
                              if (b !~ /^[A-Za-z0-9_-]+$/) b="<invalid>"; cur=b; res=0; doc=0; next }
    /^ *Doc-tests / { c=$0; sub(/^ *Doc-tests /,"",c); if (c !~ /^[A-Za-z0-9_-]+$/) c="<invalid>"; cur=c "-doc"; res=0; doc=1; next }
    /^test result: / { res=1; next }
    /^test .* \.\.\. FAILED$/ { t=$0; sub(/^test /,"",t); sub(/ \.\.\. FAILED$/,"",t)
                               if (doc) { sub(/ \(line [0-9]+\)$/,"",t); gsub(/ - /,"::",t); ok = (t ~ /^[A-Za-z0-9_.\/:-]+$/) }
                               else ok = (t ~ /^[A-Za-z0-9_:]+$/)
                               print "F " pre(cur) (ok ? t : "<invalid>"); hadf[cur]=1; next }
    /^error: (doc)?test failed, to rerun pass `/ { x=$0; sub(/^error: (doc)?test failed, to rerun pass /,"",x)
                               if (!res) { print "A " tgt(x); na++ } else nf++; res=1; next }
    /^error: [0-9]+ targets? failed:?$/ { n=$0; gsub(/[^0-9]/,"",n); print "T " n; next }
    END { print "N " nf+0 " " na+0 }'
}
B_=$(jq -r .build <<<"$RS"); T_=$(jq -r .test <<<"$RS")
FT=""; AB=""
if [ "$(jq -r .skip <<<"$RS")" = true ]; then   # 只改文件：build／test 以 if: 略過、job success（ci.yml changes job）
  echo "SKIPPED $RUN build-test 只改文件（handoff／docs／tasks／*.md），cargo build／test 未執行"
  [ -n "$BIN" ] && echo "BIN FAIL run $RUN 只改文件，沒有建置執行檔"
  rf=$(jq -r '.req_fail[]' <<<"$RS" | tr -cd 'A-Za-z0-9_.\n-')
  [ -n "$rf" ] && { echo "CI FAIL $RUN job=$(paste -sd, - <<<"$rf")"; exit 1; }
  if [ -z "$BASE" ]; then echo "CI PASS $RUN"; else echo "CI NOREGRESS run=$RUN base=- known=0"; fi
  exit 0
fi
if [ "$B_" = failure ]; then echo "CI FAIL $RUN build cargo build 失敗"; exit 1; fi
if [ "$T_" = failure ]; then
  # run view --log-failed 失敗（run 還有 job 在跑）→ 改讀 jobs/<id>/logs API；gh 對不上步驟時整個 job 標 UNKNOWN STEP（見該檔）
  lg=$(python3 -I scripts/py/ci_log_parse.py fetch "$REPO" "$ST" <<<"$RS" 2>&1) || { echo "CI ERROR 讀不到 run $RUN 的 cargo test log（$(clean <<<"$lg" | tr '\n' ' ')）"; exit 3; }
  pl=$(parse_log <<<"$lg")
  FT=$(sed -n 's/^F //p' <<<"$pl" | sort -u); AB=$(sed -n 's/^A //p' <<<"$pl" | sort -u)
  tot=$(sed -n 's/^T //p' <<<"$pl" | tail -1); read -r _ nf na < <(grep '^N ' <<<"$pl")
  # 失敗目標總數多於「有 test result 的失敗目標＋已辨識的中止目標」→ 有沒歸因到的中止
  [ -n "$tot" ] && [ "$tot" -gt $(( nf + na )) ] && AB+="${AB:+$'\n'}<unattributed:$(( tot - nf - na ))>"
  [ -n "$FT" ] && sed 's/^/FAILED /' <<<"$FT"
  [ -n "$AB" ] && sed 's/^/ABORT /' <<<"$AB"
  [ -z "$FT$AB" ] && { echo "CI FAIL $RUN build cargo test 失敗但 log 沒有失敗測試或中止目標（測試編譯失敗？）"; exit 1; }
fi
csv() { paste -sd, - <<<"$1"; }
cnt() { if [ -n "$1" ]; then grep -c . <<<"$1"; else echo 0; fi; }
if [ -n "$BIN" ]; then
  mkdir -p "$BIN" && gh run download "$RUN" -R "$REPO" -n "$ART" -D "$BIN" >/dev/null 2>&1 && [ -f "$BIN/ommd" ] \
    && chmod +x "$BIN/ommd" && echo "BIN OK $BIN/ommd" || echo "BIN FAIL 下載 run $RUN 的 artifact $ART 失敗（過期或未上傳）"
fi
[ -n "$AB" ] && { echo "CI FAIL $RUN abort=$(csv "$AB")"; exit 1; }
rf=$(jq -r '.req_fail[]' <<<"$RS" | tr -cd 'A-Za-z0-9_.\n-')
[ -n "$rf" ] && { echo "CI FAIL $RUN job=$(csv "$rf")"; exit 1; }

# 5. 不比較基準
if [ -z "$BASE" ]; then
  [ -z "$FT" ] && { echo "CI PASS $RUN"; exit 0; }
  echo "CI FAIL $RUN tests=$(cnt "$FT") $(csv "$FT")"; exit 1
fi

# 6. 基準：main push run 中 headSha 為 <BASE> 祖先（或本身）、有 build／test 結果的最新一個（scripts/py/ci_baseline.py 往回分頁搜尋）
bs=$(resolve "$BASE") || { echo "CI ERROR 無法解析基準 commit $BASE"; exit 3; }
while :; do f0=$GHFAIL
  BRUN=""; bnote=""
  if bl=$(python3 -I scripts/py/ci_baseline.py "$REPO" "$WF" "$bs" "$JOB" "$SB" "$ST"); then   # 往回分頁、跳過只改文件的 run（見該檔）
    while read -r id hs st; do
      [ -n "$id" ] || continue
      git merge-base --is-ancestor "$hs" "$bs" 2>/dev/null || continue
      if [ "$st" != completed ]; then bnote="基準 run $id（${hs:0:12}）$st"; break; fi
      run_state "$id" "$st" || { bnote="基準 run $id 查詢失敗"; break; }; s=$S
      case "$(jq -r '.build+" "+.test' <<<"$s")" in
        "success success"|"success failure") BRUN=$id; BS=$s; break ;;
      esac   # cancelled／build 失敗／沒有 build-test：往更舊找
    done < <(jq -r --arg repo "$REPO" '.workflow_runs|sort_by(.created_at)|reverse|.[]|select(.head_repository.full_name==$repo)|"\(.id) \(.head_sha) \(.status)"' <<<"$bl")
    [ -n "$BRUN" ] && break
    [ -n "$bnote" ] || { echo "CI ERROR 無基準：main 往回 ${CI_BASE_PAGES:-10} 頁的 push run 中沒有 ${bs:0:12} 祖先且有 build／test 結果的 run（merge-base 太舊，不是暫時性錯誤）：請在 PR 分支合入最新 main 後重推"; exit 3; }
    wait_or "等基準：$bnote"
  else GHFAIL=$((GHFAIL+1)); [ "$GHFAIL" -ge 3 ] && { echo "CI ERROR gh 連續 $GHFAIL 次失敗（基準查詢 ci_baseline.py）"; exit 3; }; wait_or "gh 查詢失敗（基準）"; fi   # 計入連續失敗（同 ghq）
done
BT=""; bab=""
if [ "$(jq -r .test <<<"$BS")" = failure ]; then
  blg=$(python3 -I scripts/py/ci_log_parse.py fetch "$REPO" "$ST" <<<"$BS" 2>&1) || { echo "CI ERROR 讀不到基準 run $BRUN 的 log（$(clean <<<"$blg" | tr '\n' ' ')）"; exit 3; }
  bpl=$(parse_log <<<"$blg"); BT=$(sed -n 's/^F //p' <<<"$bpl" | sort -u); bab=$(sed -n 's/^A //p' <<<"$bpl" | sort -u)
fi
echo "BASE $BRUN failed=$(cnt "$BT")${bab:+ abort=$(csv "$bab")}"
[ -n "$BT" ] && sed 's/^/BASEFAIL /' <<<"$BT"
NEW=$(comm -23 <(printf '%s\n' "$FT" | sed '/^$/d') <(printf '%s\n' "$BT" | sed '/^$/d'))
FIXED=$(comm -13 <(printf '%s\n' "$FT" | sed '/^$/d') <(printf '%s\n' "$BT" | sed '/^$/d'))
[ -n "$FIXED" ] && sed 's/^/FIXED /' <<<"$FIXED"
if [ -n "$NEW" ]; then echo "CI NEWFAIL $(cnt "$NEW") $(csv "$NEW") run=$RUN base=$BRUN"; exit 1; fi
echo "CI NOREGRESS run=$RUN base=$BRUN known=$(cnt "$BT")"
