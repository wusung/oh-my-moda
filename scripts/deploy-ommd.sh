#!/usr/bin/env bash
# platform 用：從 main 建置並安裝 CLI（ommd；改名前為 ommd），留下可驗證的部署紀錄。
# 用法：deploy-ommd.sh <TaskID>...      部署 DEPLOY_REF（預設 main；release.sh 傳 release/v<版號>），記錄涵蓋的 Task ID
#       SEMVER_SET=<x.y.z-rc.N>          指定版號（release.sh 依版號線決定：新功能 MINOR、hotfix PATCH）
#       deploy-ommd.sh --rollback      還原上一版（依上一筆部署紀錄的執行檔名，~/.cargo/bin/<bin>.prev）
#       deploy-ommd.sh --status         顯示目前部署的 main hash
#       DEPLOY_LINE=<X.Y.Z>              並行版號線（使用者 2026-12-07：「併行做 0.1.5」）：較舊、穩定中的版號線候選版不佔主執行檔，
#                                        改裝到 ~/.local/state/oh-my-moda/lines/v<X.Y.Z>/bin/（紀錄 lines/v<X.Y.Z>/deployed.json），供回歸與正式版判定；
#                                        不備份 .prev、不換 swe-ommd、不能 --rollback（失敗時主執行檔不受影響）。
# 執行檔來源（使用者 2026-12-08：「部署改用 CI 執行檔」，降低本機編譯負載；coordinator 審查 A1～A3、B、C）：
#   (a) 該 commit 的 GitHub Actions job release-bin（GitHub 代管一次性 runner ubuntu-latest 建置、附 build provenance attestation）的 artifact ommd-release
#       （ommd＋BUILDINFO＋SHA256SUMS）。只在出版部署（SEMVER_SET＝X.Y.Z-rc.N、DEPLOY_REF＝40 位 hash）時找；手動部署 main／不帶 SEMVER_SET 一律本機、不呼叫 gh。
#       信任依據＝`gh attestation verify`（--repo、--cert-identity＝https://github.com/<repo>/.github/workflows/ci.yml@refs/heads/<分支>〔憑證 SAN 完全比對〕、
#       --source-digest＝本 commit、--source-ref＝refs/heads/<分支>〔必帶〕、--deny-self-hosted-runners）；gh 版本須 ≥ 2.63.1，且 verify 須支援
#       --source-ref 與 --cert-identity（不支援 → 退回本機建置、ci_why 記原因，不省略）。SHA256SUMS／BUILDINFO 只做完整性檢查。全部條件：
#       run：repository 與 head_repository 皆 wusung/oh-my-moda、event=push、head_sha＝本 commit、path＝.github/workflows/ci.yml、
#            head_branch＝DEPLOY_BRANCH（未給時＝release|hotfix/v<SEMVER_SET 的 X.Y.Z>）；DEPLOY_CI_RUN 有給時只認那個 run（不查 run 清單），
#            沒給時只看最新的那個 run（未完成就等，不退回較舊的 run）；
#       jobs：build-test、lint、release-bin 的 head_sha／run_id 相符且 conclusion=success；
#       artifact：名稱 ommd-release、未過期、workflow_run.id／head_sha 相符、恰好一個、size_in_bytes ≤ 200 MiB；下載解壓在 ulimit -f（200 MiB＋1 MiB）下執行、
#            解壓後 ommd ≤ 200 MiB；
#       內容：只有 ommd／BUILDINFO／SHA256SUMS 三個一般檔（無子目錄、symlink、隱藏檔）；SHA256SUMS 恰好兩行且相符；
#       BUILDINFO 恰好 commit／run／version／lock_sha256 四鍵各一次（commit、run、version 相符）；ELF 64 位元 little-endian x86-64；
#       `ommd --version` 在 bwrap 隔離環境（--unshare-all、唯讀 /usr /lib /lib64、無 HOME）執行且完全等於「<package> <SEMVER_SET>」。
#       release-bin 未完成就等：DEPLOY_CI_WAIT 秒（預設 600；release.sh 傳 min(600, CI 剩餘預算)）、每 DEPLOY_CI_POLL 秒（預設 30）查一次；
#       gh 呼叫各自 timeout＝min(60, 剩餘)、連續 3 次失敗才放棄，總時間 ≤ DEPLOY_CI_WAIT＋60 秒。gh 只做唯讀查詢、run download、attestation verify。
#   (b) 任一項不成立 → 本機 cargo install（原流程）。DEPLOY_CI=0＝只用本機（release.sh 在 CI 沒有 PASS 時傳）。
#       退路原因寫在輸出、deployed.json（ci_why）與 ~/.local/state/oh-my-moda/deploy-ci.log；出版部署連續 3 次（原因不是 DEPLOY_CI=0）退回本機 →
#       寫 handoff/DEPLOY-CI-FALLBACK-lead.md 並印「DEPLOY-CI-NOTIFY <檔>」（release.sh 據此通知 lead；每累計 3 次一次）。
# 環境變數：DEPLOY_REF、SEMVER_SET、DEPLOY_LINE、DEPLOY_CI（0＝只用本機）、DEPLOY_CI_RUN（CI run id）、DEPLOY_BRANCH（release|hotfix/vX.Y.Z）、
#           DEPLOY_CI_WAIT、DEPLOY_CI_POLL
# 結果：最後一行為 "DEPLOY PASS <hash>（來源：CI run <id>｜本機 cargo install（<原因>）；sha256 <前 16 碼>）" 或 "DEPLOY FAIL <原因>"（非 0 結束碼）。
set -uo pipefail
ROOT=/home/ubuntu/Workspace/oh-my-moda
# 部署建置不用 agent 共用的 sccache 快取（信任邊界：快取可被任何 agent 的建置寫入；cargo-limit.sh 看到此變數就不設 RUSTC_WRAPPER，2026-12-08 審查 H6）
export OMMD_NO_SCCACHE=1; unset RUSTC_WRAPPER   # 外層（例：巢狀呼叫）帶進來的 sccache wrapper 也不沿用
STATE=$HOME/.local/state/oh-my-moda; mkdir -p "$STATE"
STAMP=$STATE/deployed.json                    # 部署紀錄固定位置（不隨執行檔名變動）
[ -f "$STAMP" ] || { [ -f "$HOME/.cargo/bin/ommd.deployed" ] && cp -p "$HOME/.cargo/bin/ommd.deployed" "$STAMP"; }
CURBIN=$HOME/.cargo/bin/$(jq -r '.bin // "ommd"' "$STAMP" 2>/dev/null || echo ommd)   # 目前已部署的執行檔（.prev 備份來源）
[ -x "$CURBIN" ] || CURBIN=$HOME/.cargo/bin/ommd
LROOT=""
if [ -n "${DEPLOY_LINE:-}" ]; then
  [[ $DEPLOY_LINE =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "DEPLOY FAIL DEPLOY_LINE 格式錯誤：$DEPLOY_LINE"; exit 1; }
  case "${1:-}" in --rollback|--status) echo "DEPLOY FAIL DEPLOY_LINE 不支援 $1（並行槽失敗不影響主執行檔）"; exit 1 ;; esac
  LROOT=$STATE/lines/v$DEPLOY_LINE; mkdir -p "$LROOT"; STAMP=$LROOT/deployed.json
fi
fail() { echo "DEPLOY FAIL $*"; exit 1; }
CIDIR=""; tmpb=""

case "${1:-}" in
  --status)   [ -f "$STAMP" ] && cat "$STAMP" || echo "尚無部署紀錄"; exit 0 ;;
  --rollback) pb=$(jq -r '.bin // "ommd"' "$STAMP.prev" 2>/dev/null || echo ommd); P=$HOME/.cargo/bin/$pb
              [ -f "$P.prev" ] || fail "沒有 $P.prev 可還原"
              cp -p "$P.prev" "$P" && cp -p "$STAMP.prev" "$STAMP"
              "$P" --version >/dev/null 2>&1 || fail "還原後 $pb --version 失敗"
              echo "DEPLOY PASS rollback $(cat "$STAMP" 2>/dev/null)"; exit 0 ;;
  ""|-*)      fail "用法：deploy-ommd.sh <TaskID>... | --rollback | --status" ;;
esac

REF=${DEPLOY_REF:-main}
# 2026-12-07 安全審查：release.sh 傳的是已測過的完整 commit hash（不傳分支名，避免測試後被改動）；版號只接受 X.Y.Z 或 X.Y.Z-rc.N
[[ $REF == main || $REF =~ ^[0-9a-f]{40}$ ]] || { echo "DEPLOY FAIL DEPLOY_REF 只接受 main 或完整 commit hash：$REF"; exit 1; }
[ -z "${SEMVER_SET:-}" ] || [[ $SEMVER_SET =~ ^[0-9]+\.[0-9]+\.[0-9]+(-rc\.[0-9]+)?$ ]] || { echo "DEPLOY FAIL SEMVER_SET 格式錯誤：$SEMVER_SET"; exit 1; }
# 先解析成 40 位 commit 再以它建 worktree（審查 C1：DEPLOY_REF=main 時 main 可能在途中前進）
full=$(git -C $ROOT rev-parse -q --verify "$REF^{commit}") || fail "讀不到 $REF"
hash=$(git -C $ROOT rev-parse --short "$full") || fail "讀不到 $REF"
wt=$ROOT-wt/.deploy-$hash
echo "== 部署 $REF $hash（Task: $*）"
git -C $ROOT worktree add --detach "$wt" "$full" >/dev/null 2>&1 || [ -d "$wt" ] || fail "無法建立建置用 worktree $wt"
trap 'rm -rf "$CIDIR"; [ -n "$tmpb" ] && rm -f "$tmpb"; git -C $ROOT worktree remove --force "$wt" >/dev/null 2>&1' EXIT
[ "$(git -C "$wt" rev-parse HEAD 2>/dev/null)" = "$full" ] || fail "建置用 worktree $wt 不在 $REF（${full:0:12}）"

RS=oh-my-moda; [ -d "$wt/$RS/crates" ] || RS=oh-my-moda   # 改名期間兩者皆可
crate=$wt/$RS/crates/$RS-cli
name=$(awk '/^\[\[bin\]\]/{b=1} b&&/^name/{gsub(/[" ]/,"",$3);print $3;exit}' "$crate/Cargo.toml"); [ -n "$name" ] || fail "讀不到 $crate/Cargo.toml 的 [[bin]] name"
BIN=$HOME/.cargo/bin/$name; [ -n "$LROOT" ] && BIN=$LROOT/bin/$name   # 這次要裝的位置
if [ -n "$LROOT" ]; then keep="並行槽，主執行檔不受影響"; else keep="舊版仍在 $CURBIN.prev，可 --rollback"; fi
# 版號（2026-12-07 起由 release.sh 決定，見 skill reference/release.md 原 Git Worktree §6）：只有帶 SEMVER_SET（X.Y.Z-rc.N）時才以 OMMD_VERSION 帶入並打 v tag。
#   手動部署（不帶 SEMVER_SET）不打 v tag、不算版號——正式版 vX.Y.Z 只由 release.sh --promote 在 qa 通過後打（審查 P0-4：手動部署曾自動打出正式版格式的 tag）。
semver=${SEMVER_SET:-}
if [ -n "$semver" ]; then
  grep -q 'OMMD_VERSION' "$crate/src/main.rs" 2>/dev/null || fail "SEMVER_SET=$semver 但 $crate/src/main.rs 不支援 OMMD_VERSION"
  echo "== semver v$semver（release.sh 指定）"
else
  echo "== 未指定 SEMVER_SET：不打 v tag（版號由 release.sh 決定）"
fi
ci_run_in=${DEPLOY_CI_RUN:-}; ci_br_in=${DEPLOY_BRANCH:-}; ci_wait_in=${DEPLOY_CI_WAIT:-600}
[ -n "$ci_run_in" ] && echo "== 指定 CI run ${ci_run_in//[^0-9]/}（release.sh 已判定 CI PASS；分支 ${ci_br_in//[^A-Za-z0-9.\/_-]/}；等 release-bin 上限 ${ci_wait_in//[^0-9]/}s）"
# 預期的 --version（clap：<package name> <SEMVER_SET>）；兩條來源路徑都比對（審查 C10）
pkg=$(awk -F'"' '/^\[/{p=($0=="[package]")} p&&/^name *=/{print $2; exit}' "$crate/Cargo.toml")
want="$pkg $semver"

# ── 執行檔來源 (a)：CI artifact（規則見檔頭）──────────────────────────────────────
CI_REPO_FULL=wusung/oh-my-moda; CI_WF=.github/workflows/ci.yml; CI_JOB=release-bin; CI_ART=ommd-release; CI_NEED="build-test lint"
CI_MAX_BYTES=$(( 200 * 1024 * 1024 )); GH_MIN=2.63.1
CI_FSIZE_KIB=$(( (CI_MAX_BYTES + 1024 * 1024) / 1024 ))   # ulimit -f：上限＋1 MiB 餘裕（審查 C11）。bash 的 ulimit -f 單位是 1024 位元組（只有 POSIX 模式是 512）
ELF_MAGIC=7f454c46; ELF_CLASS64=02; ELF_DATA_LE=01; ELF_MACH_X86_64=3e00; EI_CLASS=4; EI_DATA=5; E_MACHINE=18   # ELF 標頭位移（位元組）
DEPLOY_CI_WAIT=${DEPLOY_CI_WAIT:-600}; DEPLOY_CI_POLL=${DEPLOY_CI_POLL:-30}
CIRUN=""; CISHA=""; CIWHY=""; CIT0=0; CIDL=0
ci_left() { echo $(( CIDL - $(date +%s) )); }   # 距 gh 總期限（DEPLOY_CI_WAIT＋60 秒）
# cig <變數> <gh 參數…>：每次 timeout＝min(60, 剩餘)；連續 3 次失敗才放棄（審查 C2、C3）
cig() { local __v=$1 __o __i __t; shift
  for __i in 1 2 3; do
    __t=$(ci_left); [ "$__t" -gt 60 ] && __t=60; [ "$__t" -gt 0 ] || return 1
    if __o=$(timeout "$__t" gh "$@" 2>/dev/null </dev/null); then printf -v "$__v" '%s' "$__o"; return 0; fi
    [ "$__i" = 3 ] || sleep 1
  done; return 1; }
sum_of() { awk -v f="$2" '$2==f && $1 ~ /^[0-9a-f]{64}$/ {print $1}' "$1"; }
byte_at() { od -An -v -tx1 -j "$2" -N "$3" "$1" | tr -d ' \n'; }
# run_ok：stdin＝run 物件（一個或多個）；符合來源條件才印 "<created_at> <id> <status> <head_branch>"（分支須符合 $BRRE）
run_ok() { jq -r --arg s "$full" --arg r "$CI_REPO_FULL" --arg p "$CI_WF" --arg br "$BRRE" '
  select(.head_sha==$s and .event=="push" and .path==$p and .head_repository.full_name==$r and .repository.full_name==$r
         and ((.head_branch // "") | test($br))) | "\(.created_at) \(.id) \(.status) \(.head_branch)"' 2>/dev/null; }
# job_state <jobs JSON> <run id> <job 名>：none｜mismatch｜pending｜<conclusion>
job_state() { jq -r --arg j "$3" --arg s "$full" --argjson id "$2" '[.jobs[]? | select(.name==$j)]
  | if length==0 then "none" elif length>1 then "mismatch" else .[0] | if .head_sha!=$s or .run_id!=$id then "mismatch"
    elif .status!="completed" then "pending" else (.conclusion // "null") end end' <<<"$1" 2>/dev/null | tr -cd 'a-z_'; }
ci_fetch() {
  local rl rj c id st jb s j note pend bad art n size h v bv ghv bw a line_ver dl ahelp i
  [ "${DEPLOY_CI:-1}" != 0 ] || { CIWHY="DEPLOY_CI=0"; return 1; }
  [ -n "$semver" ] || { CIWHY="未指定 SEMVER_SET（手動部署），不找 CI 執行檔"; return 1; }
  [ "$REF" != main ] || { CIWHY="DEPLOY_REF=main（手動部署），不找 CI 執行檔"; return 1; }
  [[ $semver == *-rc.* ]] || { CIWHY="SEMVER_SET=$semver 不是候選版，不找 CI 執行檔"; return 1; }
  [[ $DEPLOY_CI_WAIT =~ ^[0-9]+$ && $DEPLOY_CI_POLL =~ ^[1-9][0-9]*$ ]] || { CIWHY="DEPLOY_CI_WAIT／DEPLOY_CI_POLL 格式錯誤"; return 1; }
  [ -z "${DEPLOY_CI_RUN:-}" ] || [[ $DEPLOY_CI_RUN =~ ^[1-9][0-9]*$ ]] || { CIWHY="DEPLOY_CI_RUN 格式錯誤"; return 1; }
  CIBR=""; line_ver=${semver%-rc.*}; BRRE="^(release|hotfix)/v${line_ver//./\\.}\$"
  if [ -n "${DEPLOY_BRANCH:-}" ]; then [[ $DEPLOY_BRANCH =~ $BRRE ]] || { CIWHY="DEPLOY_BRANCH 與 SEMVER_SET 不符"; return 1; }
    BRRE="^${DEPLOY_BRANCH//./\\.}\$"; fi
  [ "$name" = ommd ] || { CIWHY="執行檔名 $name 不是 CI artifact 的 ommd"; return 1; }
  [ -n "$pkg" ] || { CIWHY="讀不到 $crate/Cargo.toml 的 package name"; return 1; }
  command -v gh >/dev/null || { CIWHY="沒有 gh"; return 1; }
  bw=$(command -v bwrap) || { CIWHY="沒有 bwrap（--version 預檢需要隔離環境）"; return 1; }
  ghv=$(timeout 30 gh --version 2>/dev/null | sed -nE '1s/^gh version ([0-9]+\.[0-9]+\.[0-9]+).*/\1/p')
  [ -n "$ghv" ] && [ "$(printf '%s\n' "$GH_MIN" "$ghv" | sort -V | head -1)" = "$GH_MIN" ] \
    || { CIWHY="gh 版本 ${ghv:-?} 低於 $GH_MIN（attestation verify 需要）"; return 1; }
  CIT0=$(date +%s); CIDL=$(( CIT0 + DEPLOY_CI_WAIT + 60 ))
  while :; do
    # 1. 決定 run：DEPLOY_CI_RUN（release.sh 已判定 CI PASS 的那個）或最新的一個
    if [ -n "${DEPLOY_CI_RUN:-}" ]; then   # 不查 run 清單
      cig rj api "repos/$CI_REPO_FULL/actions/runs/$DEPLOY_CI_RUN" || { CIWHY="gh api 查 run $DEPLOY_CI_RUN 失敗（3 次）"; return 1; }
      c=$(run_ok <<<"$rj")
      [ "$(cut -d' ' -f2 <<<"$c")" = "$DEPLOY_CI_RUN" ] || { CIWHY="run $DEPLOY_CI_RUN 不符來源條件（本 repo、push、ci.yml、commit ${full:0:12}、分支 ${DEPLOY_BRANCH:-release|hotfix/v$line_ver}）"; return 1; }
    else
      cig rl api "repos/$CI_REPO_FULL/actions/workflows/ci.yml/runs?head_sha=$full&event=push&per_page=30" || { CIWHY="gh api 查 run 失敗（3 次）"; return 1; }
      c=$(jq -c '.workflow_runs[]?' <<<"$rl" 2>/dev/null | run_ok | LC_ALL=C sort | tail -1)   # 只看最新的一個（審查 B2：不退回較舊的 run）
      [ -n "$c" ] || { CIWHY="commit ${full:0:12} 沒有符合來源條件的 run（本 repo、push、ci.yml、${DEPLOY_BRANCH:-release|hotfix/v$line_ver}）"; return 1; }
    fi
    read -r _ id st CIBR <<<"$c"
    # 2. 同一個 run 的 build-test、lint、release-bin
    note=""; pend=0; bad=0
    if cig jb api "repos/$CI_REPO_FULL/actions/runs/$id/jobs?per_page=100"; then
      for j in $CI_NEED $CI_JOB; do
        s=$(job_state "$jb" "$id" "$j")
        case $s in
          success) ;;
          pending) note+="$j 未完成 "; pend=1 ;;
          none) if [ "$st" = completed ] || [ "$j" != "$CI_JOB" ]; then note+="沒有 $j job "; bad=1; else note+="$j 未開始 "; pend=1; fi ;;
          *) note+="$j ${s:-?} "; bad=1 ;;
        esac
      done
    else CIWHY="gh api 查 run $id 的 jobs 失敗（3 次）"; return 1; fi
    [ -z "$note" ] && { CIRUN=$id; break; }
    [ "$bad" = 0 ] && [ "$pend" = 1 ] || { CIWHY="run $id 不可用（${note% }）"; return 1; }
    if [ $(( $(date +%s) + DEPLOY_CI_POLL - CIT0 )) -le "$DEPLOY_CI_WAIT" ]; then echo "== 等 CI run $id（${note% }）"; sleep "$DEPLOY_CI_POLL"; continue; fi
    CIWHY="run $id 等待逾時（${note% }；已等 $(( $(date +%s) - CIT0 ))s，上限 ${DEPLOY_CI_WAIT}s）"; return 1
  done
  # 3. artifact（大小上限、恰好一個）→ 下載到 $XDG_RUNTIME_DIR（沒有就 mktemp -d）
  cig art api "repos/$CI_REPO_FULL/actions/runs/$CIRUN/artifacts?per_page=100" || { CIWHY="gh api 查 run $CIRUN 的 artifact 失敗（3 次）"; return 1; }
  a=$(jq -c --arg a "$CI_ART" --arg s "$full" --argjson id "$CIRUN" '[.artifacts[]? | select(.name==$a and .expired==false
        and .workflow_run.id==$id and .workflow_run.head_sha==$s)]' <<<"$art" 2>/dev/null)
  n=$(jq length <<<"$a" 2>/dev/null)
  [ "$n" = 1 ] || { CIWHY="run $CIRUN 沒有恰好一個可用的 $CI_ART artifact（符合 ${n:-?} 個；過期、未上傳或不符）"; return 1; }
  size=$(jq -r '.[0].size_in_bytes' <<<"$a")
  [[ $size =~ ^[0-9]+$ ]] && [ "$size" -le "$CI_MAX_BYTES" ] || { CIWHY="run $CIRUN artifact 大小 ${size:-?} 超過上限 $CI_MAX_BYTES"; return 1; }
  if [ -n "${XDG_RUNTIME_DIR:-}" ] && [ -d "$XDG_RUNTIME_DIR" ]; then CIDIR=$(mktemp -d "$XDG_RUNTIME_DIR/ommd-ci.XXXXXX"); else CIDIR=$(mktemp -d); fi \
    || { CIWHY="mktemp 失敗"; return 1; }
  # 解壓寫檔上限（2026-12-09 審查 C11）：子程序 ulimit -f＝CI_MAX_BYTES＋1 MiB 餘裕（bash 單位 1 KiB）；超過就寫不出去（gh 得 EFBIG、
  #   其他程式收 SIGXFSZ），高壓縮比的 zip 在解壓途中就中止，不會先寫滿磁碟；解壓後仍以 stat 檢查大小（下方第 4 步）。
  dl=""
  for i in 1 2 3; do
    find "$CIDIR" -mindepth 1 -delete 2>/dev/null
    h=$(ci_left); [ "$h" -gt 60 ] && h=60; [ "$h" -gt 0 ] || break
    ( ulimit -f "$CI_FSIZE_KIB" && exec timeout "$h" gh run download "$CIRUN" -R "$CI_REPO_FULL" -n "$CI_ART" -D "$CIDIR" >/dev/null 2>&1 </dev/null ) && { dl=ok; break; }
    # 超過上限不重試：exit 153（SIGXFSZ，128＋25）或已寫到上限的檔（gh 是 Go，忽略 SIGXFSZ、寫到上限得 EFBIG）
    [ $? = 153 ] || [ -n "$(find "$CIDIR" -type f -size +"$CI_MAX_BYTES"c -print -quit 2>/dev/null)" ] && { dl=big; break; }
    sleep 1
  done
  [ "$dl" = big ] && { CIWHY="run $CIRUN 解壓途中超過上限 $CI_MAX_BYTES（ulimit -f 中止下載）"; return 1; }
  [ "$dl" = ok ] || { CIWHY="gh run download run $CIRUN 失敗（3 次）"; return 1; }
  # 4. 完整性：內容清單、SHA256SUMS、BUILDINFO（嚴格）、ELF
  [ "$(cd "$CIDIR" && find . -mindepth 1 -printf '%y %P\n' | LC_ALL=C sort | paste -sd,)" = "f BUILDINFO,f SHA256SUMS,f ommd" ] \
    || { CIWHY="run $CIRUN artifact 內容不符（只能有 ommd、BUILDINFO、SHA256SUMS 三個一般檔）"; return 1; }
  # 解壓後大小也要在上限內（壓縮前的 size_in_bytes 擋不住高壓縮比的檔，審查 e2e F30b）
  size=$(stat -c %s "$CIDIR/ommd" 2>/dev/null)
  [[ $size =~ ^[0-9]+$ ]] && [ "$size" -le "$CI_MAX_BYTES" ] || { CIWHY="run $CIRUN 解壓後 ommd 大小 ${size:-?} 超過上限 $CI_MAX_BYTES"; return 1; }
  CISHA=$(sha256sum "$CIDIR/ommd" | cut -d' ' -f1)
  [ "$(wc -l < "$CIDIR/SHA256SUMS")" = 2 ] && [ "$(sum_of "$CIDIR/SHA256SUMS" ommd)" = "$CISHA" ] \
    && [ "$(sum_of "$CIDIR/SHA256SUMS" BUILDINFO)" = "$(sha256sum "$CIDIR/BUILDINFO" | cut -d' ' -f1)" ] \
    || { CIWHY="run $CIRUN 的 sha256 與 SHA256SUMS 不符"; return 1; }
  awk -F= '!/^(commit|run|version|lock_sha256)=[A-Za-z0-9._-]+$/ {bad=1} {c[$1]++} END {for (k in c) if (c[k] != 1) bad=1; exit (bad || length(c) != 4)}' "$CIDIR/BUILDINFO" \
    || { CIWHY="run $CIRUN BUILDINFO 格式不符（commit、run、version、lock_sha256 四鍵各恰好一次）"; return 1; }
  bi() { sed -n "s/^$1=//p" "$CIDIR/BUILDINFO"; }
  [ "$(bi commit)" = "$full" ] || { CIWHY="run $CIRUN BUILDINFO commit 不符"; return 1; }
  [ "$(bi run)" = "$CIRUN" ] || { CIWHY="run $CIRUN BUILDINFO run 不符"; return 1; }
  [[ $(bi lock_sha256) =~ ^[0-9a-f]{64}$ ]] || { CIWHY="run $CIRUN BUILDINFO lock_sha256 格式不符"; return 1; }
  bv=$(bi version)
  if [ "$bv" != "$semver" ]; then
    if [ "${bv%-rc.*}" = "${semver%-rc.*}" ] && [[ ${bv##*-rc.} =~ ^[0-9]+$ ]] && [ "${bv##*-rc.}" -lt "${semver##*-rc.}" ]; then
      CIWHY="GitHub tag 落後：CI 推算 v$bv，本次 v$semver（上一個 rc tag 未在 origin）"
    else CIWHY="run $CIRUN 版本不符（CI v$bv，本次 v$semver）"; fi
    return 1; fi
  [ "$(byte_at "$CIDIR/ommd" 0 4)" = $ELF_MAGIC ] && [ "$(byte_at "$CIDIR/ommd" $EI_CLASS 1)" = $ELF_CLASS64 ] \
    && [ "$(byte_at "$CIDIR/ommd" $EI_DATA 1)" = $ELF_DATA_LE ] && [ "$(byte_at "$CIDIR/ommd" $E_MACHINE 2)" = $ELF_MACH_X86_64 ] \
    || { CIWHY="run $CIRUN ommd 不是 ELF 64 位元 little-endian x86-64"; return 1; }
  # 5. 信任依據：build provenance attestation（GitHub 代管 runner、本 repo ci.yml、本 commit、本分支）
  #   2026-12-09 審查 S6：--source-ref 必帶（gh 不支援 → 退回本機建置並記 ci_why，不得默默省略）；簽署 workflow 以 --cert-identity
  #   完全比對憑證 SAN（https://github.com/<repo>/<ci.yml 路徑>@refs/heads/<分支>）——--signer-workflow 只是前綴比對，ci.yml 之後接任何字都會過。
  cig ahelp attestation verify --help || { CIWHY="gh attestation verify --help 失敗（3 次）"; return 1; }
  grep -q -- '--source-ref' <<<"$ahelp" && grep -q -- '--cert-identity ' <<<"$ahelp" \
    || { CIWHY="gh ${ghv} 的 attestation verify 不支援 --source-ref／--cert-identity（無法驗分支與簽署 workflow）"; return 1; }
  a=(attestation verify "$CIDIR/ommd" --repo "$CI_REPO_FULL" --cert-identity "https://github.com/$CI_REPO_FULL/$CI_WF@refs/heads/$CIBR"
     --source-digest "$full" --source-ref "refs/heads/$CIBR" --deny-self-hosted-runners)
  cig v "${a[@]}" || { CIWHY="run $CIRUN ommd 的 attestation 驗證失敗"; return 1; }
  # 6. --version：bwrap 隔離（無網路、無 HOME、唯讀系統目錄）
  chmod 0755 "$CIDIR/ommd"
  v=$(env -i PATH=/usr/bin:/bin timeout 30 "$bw" --unshare-all --die-with-parent --ro-bind /usr /usr --ro-bind /lib /lib --ro-bind /lib64 /lib64 \
        --ro-bind "$CIDIR/ommd" /ommd --tmpfs /tmp /ommd --version 2>&1 </dev/null) || { CIWHY="run $CIRUN ommd --version（bwrap 隔離）執行失敗"; return 1; }
  [ "$v" = "$want" ] || { CIWHY="run $CIRUN ommd --version 不符（預期「$want」，實得「$(head -1 <<<"$v" | tr -cd 'A-Za-z0-9._ -' | cut -c1-80)」）"; return 1; }
}
if ci_fetch; then SRCNOTE="CI run $CIRUN"; echo "== 執行檔來源：$SRCNOTE（artifact $CI_ART，sha256 ${CISHA:0:16}，attestation 與完整性驗證通過）"
else rm -rf "$CIDIR"; CIDIR=""; SRCNOTE="本機 cargo install（$CIWHY）"; echo "== 執行檔來源：$SRCNOTE"; fi
printf '%s %s v%s %s\n' "$(date '+%F %T')" "$hash" "${semver:--}" "$SRCNOTE" >> "$STATE/deploy-ci.log"

[ -z "$LROOT" ] && [ -f "$CURBIN" ] && { cp -p "$CURBIN" "$CURBIN.prev"; [ -f "$STAMP" ] && cp -p "$STAMP" "$STAMP.prev"; }
if [ -n "$CIDIR" ]; then
  echo "== 安裝 CI 執行檔 → $BIN"
  # 原子替換：同目錄暫存檔 → 0755 → 再驗 sha256（擋驗證後被換檔）→ mv
  mkdir -p "${BIN%/*}" && tmpb=$(mktemp "${BIN%/*}/.$name.new.XXXXXX") && cp "$CIDIR/ommd" "$tmpb" && chmod 0755 "$tmpb" \
    && [ "$(sha256sum "$tmpb" | cut -d' ' -f1)" = "$CISHA" ] && mv -f "$tmpb" "$BIN" \
    || fail "安裝 CI 執行檔失敗（$keep）"
  tmpb=""
else
  echo "== cargo install"
  OMMD_VERSION=$semver CARGO_LIMIT_CLASS=release CARGO_TARGET_DIR=$ROOT/target-deploy \
    cargo install --locked --force ${LROOT:+--root "$LROOT"} --path "$crate" 2>&1 | tail -5
  [ "${PIPESTATUS[0]}" = 0 ] || fail "cargo install 失敗（$keep）"
fi

echo "== 驗證"
# 安裝後的 --version／--help 也不帶呼叫端環境（不外漏 TOKEN／KEY；CI 與本機兩條路徑都是，審查 e2e 資訊項）
v=$(env -i PATH=/usr/bin:/bin HOME="$HOME" "$BIN" --version 2>&1) || fail "$name --version 失敗：$v"
[ -z "$semver" ] || [ "$v" = "$want" ] || fail "$name --version 不符（預期「$want」）"
env -i PATH=/usr/bin:/bin HOME="$HOME" "$BIN" --help >/dev/null 2>&1 || fail "$name --help 失敗"
# 改名後：移除舊執行檔 ommd 與舊套件註冊（新版已驗證可用才移除）
if [ -z "$LROOT" ] && [ "$name" != ommd ] && cargo install --list | grep -q '^oh-my-moda-cli '; then cargo uninstall oh-my-moda-cli >/dev/null 2>&1 && echo "已移除舊版 ommd（oh-my-moda-cli）"; fi
sha64=$(sha256sum "$BIN" | cut -d' ' -f1); sha=${sha64:0:16}; now=$(date '+%F %T')
srcj=local; [ -n "$CIDIR" ] && srcj="ci-run-$CIRUN"
jq -nc --arg hash "$hash" --arg time "$now" --arg bin "$name" --arg path "$BIN" --arg sha256 "$sha64" --arg version "$v" --arg semver "$semver" \
  --arg tasks "$*" --arg source "$srcj" --arg ci_run "${CIDIR:+$CIRUN}" --arg ci_why "$CIWHY" \
  '{hash:$hash,time:$time,bin:$bin,path:$path,sha256:$sha256,version:$version,semver:$semver,tasks:$tasks,source:$source,ci_run:$ci_run,ci_why:$ci_why}' > "$STAMP"
echo "$v；sha256 $sha；來源 $SRCNOTE"

printf '\n## %s%s%s\n- Commit: %s\n- Tasks: %s\n- %s\n- sha256: %s\n- 來源: %s\n' "$now" "${semver:+ v$semver}" "${LROOT:+（並行版號線，$BIN）}" "$hash" "$*" "$name $v" "$sha" "$SRCNOTE" >> $ROOT/DEPLOYMENTS.md
git -C $ROOT commit -q -m "deploy: $name @ $hash ($*)" -- DEPLOYMENTS.md || echo "（DEPLOYMENTS.md commit 失敗，部署本身已完成）"
# deploy-<時間>-<hash> tag 2026-12-07 起停用：出版部署以 vX.Y.Z-rc.N 標記，每次部署（含手動、--rollback）記在 DEPLOYMENTS.md 與 deployed.json；既有 deploy-* tag 保留不刪
[ -n "$semver" ] && { OMMD_RELEASE_TAG=1 git -C $ROOT tag -a "v$semver" -m "ommd v$semver（$REF @ $hash）" "$hash" >/dev/null 2>&1 && echo "== tag v$semver → $hash" || echo "（v$semver tag 已存在，未覆寫）"; }
# 出版部署連續退回本機（原因不是 DEPLOY_CI=0）→ 每累計 3 次寫交接單給 lead（審查 C12；release.sh 見到 DEPLOY-CI-NOTIFY 行即通知 lead）
if [ -n "$semver" ]; then
  sf=$STATE/deploy-ci-streak; n=$(cat "$sf" 2>/dev/null); [[ $n =~ ^[0-9]+$ ]] || n=0
  inc=0   # 只有這次真的 +1 才判斷是否通知（DEPLOY_CI=0 不計、不重發，審查 e2e A7.2）
  if [ -n "$CIDIR" ]; then n=0; elif [ "$CIWHY" != DEPLOY_CI=0 ]; then n=$(( n + 1 )); inc=1; fi
  echo "$n" > "$sf"
  if [ "$inc" = 1 ] && [ "$n" -ge 3 ] && [ $(( n % 3 )) = 0 ]; then
    hf=$ROOT/handoff/DEPLOY-CI-FALLBACK-lead.md; mkdir -p "$ROOT/handoff"
    { echo "**Task ID:** DEPLOY-CI-FALLBACK（出版部署連續 $n 次沒用到 CI 執行檔）"
      echo "**From:** deploy-ommd.sh（自動）"; echo "**To:** lead"
      echo "**Background:** 出版部署應優先採用 CI release-bin 執行檔（GitHub 代管 runner＋attestation），最近 $n 次都退回本機 cargo install（原因不是 DEPLOY_CI=0）。最近 3 筆（~/.local/state/oh-my-moda/deploy-ci.log）："
      grep -F '本機 cargo install（' "$STATE/deploy-ci.log" | grep -vF -e 'DEPLOY_CI=0' -e ' v- ' | tail -3 | tr -d '`' | sed 's/^/> /'
      echo "**Scope:** 判斷原因（release-bin job、attestation、gh 版本、bwrap、GitHub tag 落後…）並決定修正；部署本身已成功（本機建置）。"
      echo; echo "## Reply"; } > "$hf"
    echo "DEPLOY-CI-NOTIFY $hf"
  fi
fi
# 常駐 swe-ommd 換上新版並還原 session（等該輪完工；背景執行，不影響部署結果）
[ -n "$LROOT" ] || setsid bash "$(dirname "$0")/swe-ommd-reload.sh" >/dev/null 2>&1 < /dev/null &
echo "DEPLOY PASS $hash（來源：$SRCNOTE；sha256 $sha）"
