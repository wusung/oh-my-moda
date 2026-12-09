#!/usr/bin/env bash
# release-golive-e2e.sh — e2e（上線驗證）：開放線第一次切 rc 即凍結（切點紀錄）
#
# 用法：
#   A 沙盒（預設）：bash scripts/tests/release-golive-e2e.sh
#        共用框架 scripts/tests/lib-e2e.sh：SRC=<repo 根> 可覆寫被測 scripts/ 來源（預設＝本腳本所在 repo 根，只讀）；
#        E2E_KEEP=1 保留暫存目錄（路徑印到 stderr）。工作目錄 mktemp -d 於 ${RUNNER_TEMP:-${TMPDIR:-/tmp}} 下、結束時刪除；
#        只用拋棄式 repo、假 HOME（GIT_CONFIG_GLOBAL 跟著指向假 HOME）、假 cargo／herdr／rg（scripts/tests/fake-bin/）；G5c 另用 lib-e2e.sh e2e_ci_on 的假 push-remote／ci-result／gh；
#        被測腳本複製後把內含的 /home/ubuntu/Workspace/oh-my-moda 改指向假 repo。不寫 SRC、不寫真 HOME。
#        SAFE：SRC 所在 repo（ZT-9* ref 數、含暫存目錄的 worktree 數、git status --porcelain 整份）、真 HOME 出版狀態、
#        真 repo /home/ubuntu/Workspace/oh-my-moda 的 e2e 特有痕跡（存在時）前後比對。
#        最後一行：E2E PASS <n> | E2E FAIL <失敗數>/<總數>；exit 0/1（2＝前置中止 ABORT 或參數錯誤）
#   B 上線後唯讀檢查（opt-in，必須明確給 --monitor；CI 不跑）：bash scripts/tests/release-golive-e2e.sh --monitor [--prelive] [--watch <秒>]
#        對真系統（預設 MON_REPO=$MON_DEFAULT_REPO、MON_HOME=$HOME）只執行 release.sh --lines（唯讀）、git 讀取、
#        讀狀態檔與 log；不寫 repo、不寫 ~/.local/state。自己的狀態檔預設 ${XDG_CACHE_HOME:-$HOME/.cache}/oh-my-moda/golive-monitor.state。
#        --prelive：預期尚未上線（open=v0.2.0、沒有切點紀錄）＝不判 ROLLBACK，只確認唯讀與可解析。
#        --watch <秒>：hold 解除後監看（事件：inotifywait patrol.log／release 狀態目錄／refs/tags；逾時即重查），任一 ROLLBACK 即停。
#        環境變數（沙盒自測用）：MON_REPO MON_HOME MON_VER(0.2.0) MON_CUT(c2050b72) MON_OPEN(0.3.0) MON_SINCE MON_STATE MON_RELEASE_SH
#        回滾判準（任一 → ROLLBACK <原因>）：--lines 失敗或不符 pump 規則 1e 的 ^LINES .*open=v 解析；v<VER> rc 含不在切點的任務合併
#          （或 rc 與 main 的 merge-base ≠ 切點）；開放線消失；切點紀錄 main 不符／被改寫；log 在上線後出現 v<VER> 開放線切分支；
#          pending 清單不含 <VER>（整項比對，10.2.0 不算含 0.2.0）。
#        最後一行：ROLLBACK-CHECK OK | ROLLBACK-CHECK ROLLBACK <n>；exit 0/3（2＝參數錯誤）
#   其他參數 → 印用法、exit 2。
# 相依：bash、git、jq、coreutils、GNU grep（-P）、sed、awk、util-linux（flock）。不需要 cargo、herdr、rg、python、~/.config。
#       rg 由假工具以 grep -P 模擬（只涵蓋被測腳本用到的子集）。--monitor --watch 另可選 inotifywait（沒有就改用 sleep）。
set -u
SCRIPT_DIR=$(cd "$(dirname "$0")" && pwd); SELF=$SCRIPT_DIR/$(basename "$0")
MON_DEFAULT_REPO=/home/ubuntu/Workspace/oh-my-moda   # 只用於 --monitor 的預設 MON_REPO

usage() {
  echo "用法：bash scripts/tests/release-golive-e2e.sh                                   # A 沙盒 e2e" >&2
  echo "      bash scripts/tests/release-golive-e2e.sh --monitor [--prelive] [--watch <秒>]  # B 上線後唯讀檢查" >&2
  exit 2
}

########################################################################
# B 上線後唯讀檢查
########################################################################
# 判定輸出；mon_rb 累計 monitor() 的 local nrb（bash 動態作用域：只在 monitor() 內呼叫）
mon_rb()   { nrb=$((nrb+1)); echo "ROLLBACK $*"; }
mon_ok()   { echo "OK   $*"; }
mon_warn() { echo "WARN $*"; }
mon_info() { echo "INFO $*"; }
# mon_snap <repo> <出版狀態目錄>：唯讀基準（release／hotfix 分支、v* tag、切點與 manifest 目錄）的 md5
mon_snap() { { git -C "$1" for-each-ref --format='%(refname) %(objectname)' refs/heads/release refs/heads/hotfix refs/tags; find "$2" -type f -printf '%P %s %T@\n' 2>/dev/null | sort; } | md5sum; }
# mon_has_ver <逗號或空白分隔清單> <版號>：整項比對（10.2.0 不匹配 0.2.0）
mon_has_ver() { tr ', ' '\n\n' <<<"$1" | grep -qxF -- "$2"; }

monitor() {
  local prelive="" watch=0
  while [ $# -gt 0 ]; do
    case $1 in
      --prelive) prelive=1 ;;
      --watch) [[ ${2:-} =~ ^[0-9]+$ ]] || { echo "--watch 需要秒數（非負整數）" >&2; usage; }; watch=$2; shift ;;
      *) echo "未知參數：$1" >&2; usage ;;
    esac; shift
  done
  local REPO=${MON_REPO:-$MON_DEFAULT_REPO} MH=${MON_HOME:-$HOME} VER=${MON_VER:-0.2.0} CUTX=${MON_CUT:-c2050b72} OPENX=${MON_OPEN:-0.3.0}
  local RF=${MON_HOME:-$HOME}/.local/state/oh-my-moda/release; local CUTFILE=$RF/cut/v$VER.txt LOGF=$REPO/docs/coordination/patrol.log
  local RSH=${MON_RELEASE_SH:-$REPO/scripts/release.sh} STATEF=${MON_STATE:-${XDG_CACHE_HOME:-$HOME/.cache}/oh-my-moda/golive-monitor.state}
  local deadline=$(( $(date +%s) + watch )) round=0 nrb
  local VRE=${VER//./\\.}
  local s0 s1 L rc ov pend line cutf cutmain hold cm prev cutfull tasksall allowed bad tg nrc since hit now w p f r paths
  while :; do
    round=$((round+1)); nrb=0; hold=""
    echo "── monitor 第 $round 輪 $(date '+%F %T') repo=$REPO ver=v$VER"
    [ -f "$RF/hold" ] && hold=1
    s0=$(mon_snap "$REPO" "$RF")
    L=$(cd "$REPO" && env -u RELEASE_WRITER HOME="$MH" bash "$RSH" --lines 2>&1); rc=$?
    s1=$(mon_snap "$REPO" "$RF")
    if [ "$s0" = "$s1" ]; then mon_ok "唯讀：--lines 前後 refs／出版狀態目錄不變"
    else mon_warn "--lines 前後 refs 或狀態目錄有變（可能是其他程序同時寫入；--lines 本身是唯讀模式）"; fi
    # 1 --lines 可執行、可被 pump 規則 1e 解析
    ov=$(grep -oP '^LINES .*\bopen=v\K[0-9]+\.[0-9]+\.[0-9]+' <<<"$L")
    if [ $rc -ne 0 ] || ! grep -qP '^LINES ' <<<"$L"; then mon_rb "--lines 失敗（exit $rc）：$(tail -2 <<<"$L" | paste -sd'｜')"
    elif [ -z "$ov" ]; then mon_rb "開放線消失：--lines 的 LINES 行不符 pump 規則 1e 的 ^LINES .*open=v 解析：$(grep '^LINES ' <<<"$L")"
    else mon_ok "--lines 可解析：$(grep '^LINES ' <<<"$L")"; fi
    pend=$(grep -oP '^LINES pending=\K\S+' <<<"$L")
    line=$(grep -P "^LINE $VRE mainline " <<<"$L")
    if [ -z "$line" ]; then
      if [ -n "$prelive" ]; then
        if [ "$ov" = "$VER" ]; then mon_ok "PRELIVE 尚未上線：open=v$VER、沒有 LINE $VER mainline（符合舊版行為）"
        else mon_warn "PRELIVE 但 open=v${ov:-?}（預期 v$VER）"; fi
        if [ -e "$CUTFILE" ]; then mon_warn "PRELIVE 但切點紀錄已存在：$CUTFILE"; else mon_ok "PRELIVE 沒有切點紀錄 $CUTFILE"; fi
      else mon_rb "v$VER 未凍結：--lines 沒有 LINE $VER mainline（新版未生效或切點紀錄失效，v$VER 會被當開放線從 main 重切）"; fi
    else
      [ -n "$prelive" ] && mon_info "指定 --prelive 但已上線（有 LINE $VER mainline），改以上線標準檢查"
      mon_ok "$line"
      if mon_has_ver "$pend" "$VER"; then mon_ok "pending 含 $VER"; else mon_rb "pending=${pend:-?} 不含 $VER"; fi
      if [ -n "$ov" ]; then
        if [ "$ov" = "$OPENX" ]; then mon_ok "open=v$OPENX"
        elif [ "$(printf '%s\n%s\n' "$ov" "$VER" | sort -V | tail -1)" = "$ov" ] && [ "$ov" != "$VER" ]; then mon_warn "open=v$ov（預期 v$OPENX；若 v$OPENX 已切 rc 則合理）"
        else mon_rb "open=v$ov 不大於凍結的 v$VER（開放線回到凍結版號）"; fi
      fi
      if [ "$(grep -oP ' cut=\K[0-9a-f]+' <<<"$line")" = "${CUTX:0:7}" ]; then mon_ok "LINE $VER cut=${CUTX:0:7}"
      else mon_rb "LINE $VER 切點 $(grep -oP ' cut=\K\S+' <<<"$line") ≠ ${CUTX:0:7}"; fi
      # 2 切點紀錄：存在（hold 中允許尚未寫）、main＝切點、是 main 的祖先、只寫一次
      cutf=""; [ -s "$CUTFILE" ] && cutf=1
      if [ -z "$cutf" ]; then
        if [ -n "$hold" ]; then mon_info "hold 中：切點紀錄尚未寫（預期；解除 hold 後第一次 release.sh 以 migrate 補寫）"
        else mon_warn "沒有 hold 但切點紀錄 $CUTFILE 尚未寫（release.sh 尚未在新版跑過？下一輪推進器後應出現）"; fi
      else
        cutmain=$(awk '$1=="#" && $2=="main" {print $3; exit}' "$CUTFILE")
        if [[ $cutmain == "$CUTX"* ]]; then mon_ok "切點紀錄 main=${cutmain:0:12}"; else mon_rb "切點紀錄 main=${cutmain:-?} ≠ $CUTX"; fi
        if git -C "$REPO" merge-base --is-ancestor "$cutmain" main 2>/dev/null; then mon_ok "切點紀錄 main 是 main 的祖先"
        else mon_rb "切點紀錄 main ${cutmain:0:12} 不是 main 的祖先"; fi
        mon_ok "切點紀錄 source=$(awk '$1=="#" && $2=="source" {print $3; exit}' "$CUTFILE") tasks=$(awk '$1=="#" && $2=="tasks" {$1=$2=""; print; exit}' "$CUTFILE" | xargs)"
        cm=$(md5sum < "$CUTFILE" | cut -d' ' -f1)
        prev=$(awk '$1=="cutmd5" {print $2}' "$STATEF" 2>/dev/null)
        if [ -z "$prev" ]; then mkdir -p "$(dirname "$STATEF")"; echo "cutmd5 $cm $(date '+%F %T')" >> "$STATEF"; mon_ok "切點紀錄首次記錄 md5 $cm（$STATEF，檢查腳本自己的狀態檔）"
        elif [ "$prev" = "$cm" ]; then mon_ok "切點紀錄只寫一次（md5 與首次相同）"
        else mon_rb "切點紀錄被改寫（md5 $prev → $cm）"; fi
      fi
      # 3 rc 內容：merge-base＝切點；cherry-pick 的任務合併須屬本線（切點任務）、已出版任務的修正、hotfix 或 納入
      cutfull=$(git -C "$REPO" rev-parse -q --verify "$CUTX^{commit}" 2>/dev/null)
      tasksall=$( { [ -n "$cutf" ] && awk '$1=="#" && $2=="tasks" {$1=$2=""; print; exit}' "$CUTFILE"; grep -oP 'tasks=\K\S*' <<<"$line" | tr ',' ' '; } | grep -oP '[A-Z]+-\d+[a-z]?' | sort -u)
      # shellcheck disable=SC2086   # $tasksall／$allowed 是以空白分隔的任務清單，刻意分詞
      allowed=$( { printf '%s\n' $tasksall
                   for f in $(git -C "$REPO" tag -l 'v*' | grep -P '^v\d+\.\d+\.\d+$'); do r=$(git -C "$REPO" tag -l "$f-rc.*" | sort -V | tail -1); [ -n "$r" ] && grep -hoP '^- 任務：\K.*' "$REPO/docs/releases/$r.md" 2>/dev/null; done
                   git -C "$REPO" show main:docs/releases/next.md 2>/dev/null | grep -P '^\*\*(Hotfix|納入)：' | grep -oP "[A-Z]+-\d+[a-z]?(?=@$VRE\b|[^@0-9a-z]|$)"; } | grep -oP '[A-Z]+-\d+[a-z]?' | sort -u)
      nrc=0
      for tg in $(git -C "$REPO" tag -l "v$VER-rc.*" | sort -V); do nrc=$((nrc+1))
        if [ "$(git -C "$REPO" merge-base "$tg^{commit}" main)" = "$cutfull" ]; then mon_ok "$tg merge-base main＝切點"
        else mon_rb "$tg 與 main 的 merge-base ≠ 切點 ${CUTX:0:7}（從 main 重切）"; fi
        # shellcheck disable=SC2086
        bad=$(git -C "$REPO" log --format=%s "$cutfull..$tg" 2>/dev/null | grep -v '^Revert' | grep -oP "^Merge branch '\K[^']+" \
              | grep -vP '^(REGRESS|RELEASE|DEVELOP|INTEGRATE)-' | grep -oP '^[A-Z]+-\d+[a-z]?(?=-)' | sort -u | comm -23 - <(printf '%s\n' $allowed) | paste -sd' ')
        if [ -z "$bad" ]; then mon_ok "$tg 的 cherry-pick 任務皆屬本線／已出版修正"; else mon_rb "$tg 含不在切點的任務合併：$bad"; fi
      done
      [ $nrc -eq 0 ] && mon_info "v$VER 尚無 rc（rc1=$(grep -oP 'rc1=\K\S+' <<<"$line")）"
    fi
    # 4 log：上線後不得出現 v<VER> 開放線切分支（舊版重切或新版誤當開放線）
    since="${MON_SINCE:-}"
    [ -z "$since" ] && since=$(git -C "$REPO" log -1 -S cut_record --format='%ci' main -- scripts/lib-release.sh 2>/dev/null | cut -c1-19)
    if [ -z "$since" ]; then mon_info "main 上的 lib-release.sh 尚無 cut_record（尚未上線）：略過 log 重切檢查"
    elif [ -f "$LOGF" ]; then
      hit=$(awk -v s="$since" 'substr($0,1,19) >= s' "$LOGF" | grep -P "\[release\].*(出版 v$VRE-rc\.\d+（開放線切分支|v$VRE 開放線切分支)")
      if [ -z "$hit" ]; then mon_ok "log（$since 之後）沒有 v$VER 開放線切分支"; else mon_rb "log 出現 v$VER 從 main 重切：$(tail -1 <<<"$hit")"; fi
    else mon_warn "找不到 $LOGF"; fi
    [ $nrb -gt 0 ] && { echo "ROLLBACK-CHECK ROLLBACK $nrb"; return 3; }
    now=$(date +%s)
    if [ "$watch" -gt 0 ] && [ "$now" -lt "$deadline" ]; then
      w=$(( deadline - now )); paths=(); [ $w -gt 300 ] && w=300
      for p in "$LOGF" "$RF" "$RF/cut" "$REPO/.git/refs/tags"; do [ -e "$p" ] && paths+=("$p"); done
      if command -v inotifywait >/dev/null && [ ${#paths[@]} -gt 0 ]; then inotifywait -qq -t "$w" -e modify,create,moved_to,close_write,delete "${paths[@]}" 2>/dev/null; sleep 2
      else sleep "$w"; fi
      continue; fi
    echo "ROLLBACK-CHECK OK"; return 0
  done
}

case "${1:-}" in
  --monitor) shift; monitor "$@"; exit $? ;;
  "") ;;
  *) echo "未知參數：$1" >&2; usage ;;
esac

########################################################################
# A 沙盒
########################################################################
# shellcheck source=scripts/tests/lib-e2e.sh
. "$SCRIPT_DIR/lib-e2e.sh"
e2e_init ommd-golive-e2e

# ── 本 e2e 專用 helper ──────────────────────────────────────────────────
HOLD()     { echo "$HOME/.local/state/oh-my-moda/release/hold"; }
pump_open(){ grep -oP '^LINES .*\bopen=v\K[0-9]+\.[0-9]+\.[0-9]+' <<<"$OUT"; }   # 與 pump.sh 規則 1e 相同的解析
rep()      { echo "$R/docs/releases/$1.md"; }
man_has()  { grep -q "^$2 " "$(MANIF "$1")" 2>/dev/null; }        # <rc tag> <main 合併>
man_lacks(){ [ -s "$(MANIF "$1")" ] && ! man_has "$@"; }
mb_is()    { [ "$(g merge-base "$1^{commit}" main)" = "$2" ]; }
nocut()    { [ ! -e "$(CUTF "$1")" ]; }
lines()    { rel --lines; }
mon()      { OUT=$(env MON_REPO="$R" MON_HOME="$HOME" MON_STATE="$G/mon.state" MON_CUT="${MCUT:-}" MON_OPEN="${MOPEN:-0.3.0}" "$@" bash "$SELF" --monitor 2>&1); echo "    \$ monitor → $(tail -1 <<<"$OUT")"; }
dash()     { rm -rf "$G/dash"; mkdir -p "$G/dash"; OUT=$(cd "$R" && bash scripts/dashboard-data.sh "$G/dash" 2>&1); VJ=$G/dash/versions.json; PJ=$G/dash/pipeline.json; }
vfield()   { jq -r --arg v "$1" ".[] | select(.version==\$v) | .$2" "$VJ"; }
pfield()   { jq -r --arg k "$1" ".[] | select(.key==\$k) | .$2" "$PJ"; }
# final014 <TaskID…>：模擬已出貨的 v0.1.4（rc.1＋正式版同一 commit、報告、主執行檔部署紀錄）
final014() {
  sleep 1   # tag 的 creatordate 與 v0.1.3 錯開（dashboard 以 creatordate 取「上次出版」）
  g tag -a v0.1.4-rc.1 -m "ommd v0.1.4-rc.1" main
  { echo "# 出版 v0.1.4-rc.1（候選版）"; echo; echo "- 任務：$*"; echo "- 排除：無"; } > "$(rep v0.1.4-rc.1)"
  g add "docs/releases/v0.1.4-rc.1.md"; g commit -q -m "release: v0.1.4-rc.1" -- docs/releases/v0.1.4-rc.1.md
  g tag -a v0.1.4 -m "ommd v0.1.4 正式版" "v0.1.4-rc.1^{commit}"
  mkdir -p "$(ST)"; printf '{"hash":"%s","bin":"ommd","semver":"0.1.4-rc.1","time":"2026-12-08 09:00","tasks":"%s"}\n' "$(g rev-parse --short v0.1.4-rc.1)" "$*" > "$(ST)/deployed.json"; }

########################################################################
echo "== G1 切點之前已在 main、不屬本線的任務合併：計畫排除→revert；已出貨（即使被排除）→保留；已出貨任務的修正→保留"
fresh g1
task ZT-905 swe-1 s5.rs "S5 v1"; task ZT-906 swe-1 s6.rs "S6 v1"
final014 ZT-905 ZT-906
task ZT-901 swe-1 fail.rs "BAD"                 # 本線任務（第一次 test 失敗）
task ZT-902 swe-1 x.rs "X v1"                   # 切點前已在 main、計畫排除
task ZT-906 swe-2 s6.rs "S6 v2 fix"             # 已出貨任務的修正（PRIOR）
setplan '**排除：** ZT-902 ZT-905'              # ZT-905 已出貨仍列排除 → 不收回
cutm=$(g rev-parse main)
rel
chk "G1 rc.1 FAIL 但已凍結"                                bash -c 'grep -q "RELEASE FAIL v0.2.0-rc.1" <<<"$1" && [ -s "$2" ]' _ "$OUT" "$(CUTF 0.2.0)"
chk "G1 切點 tasks＝ZT-901 ZT-902（含排除中的 ZT-902；已出貨的 ZT-905 與已出貨任務 ZT-906 的修正不算）（審查裁決 H1／H2／H3／M1 後改斷言）"  eq "$(cutfield 0.2.0 tasks)" "ZT-901 ZT-902"
chk "G1 切點紀錄不存合併清單；重算的切點合併含 ZT-902（審查裁決 H1／H2／H3／M1 後改斷言）"  bash -c '! grep -qv "^# " "$1" && (cd "$2" && . scripts/lib-roles.sh >/dev/null 2>&1; . scripts/lib-release.sh; cut_manifest 0.2.0) | grep -q "^$3 "' _ "$(CUTF 0.2.0)" "$R" "$(mergeof ZT-902 swe-1)"
rel --plan-picks 0.2.0
chk "G1 plan-picks：REVERT ZT-902｜計畫排除"               out_has "REVERT $(mergeof ZT-902 swe-1 | cut -c1-7) ZT-902｜計畫排除"
chk "G1 plan-picks：不 revert 已出貨的 ZT-905"             bash -c '! grep -q "^  REVERT .* ZT-905" <<<"$1"' _ "$OUT"
chk "G1 plan-picks：不 revert 已出貨任務的修正 ZT-906"     bash -c '! grep -q "^  REVERT .* ZT-906" <<<"$1"' _ "$OUT"
task ZT-901 swe-2 fail.rs "OK fixed"
rel
chk "G1 重試 PASS v0.2.0-rc.1"                             out_has "RELEASE PASS v0.2.0-rc.1"
chk "G1 rc.1 merge-base＝切點"                             mb_is v0.2.0-rc.1 "$cutm"
chk "G1 rc.1 不含排除的 ZT-902（revert）"                  not_in_tree v0.2.0-rc.1 x.rs
chk "G1 rc.1 保留已出貨的 ZT-905"                          tree_has v0.2.0-rc.1 s5.rs "S5 v1"
chk "G1 rc.1 保留已出貨任務修正 ZT-906 v2"                 tree_has v0.2.0-rc.1 s6.rs "S6 v2 fix"
chk "G1 manifest：不含 ZT-902、含 ZT-905 與 ZT-906 修正"   bash -c 'f=$1; ! grep -q "^$2 " "$f" && grep -q "^$3 " "$f" && grep -q "^$4 " "$f"' _ "$(MANIF v0.2.0-rc.1)" "$(mergeof ZT-902 swe-1)" "$(mergeof ZT-905 swe-1)" "$(mergeof ZT-906 swe-2)"
chk "G1 報告：任務 ZT-901、revert ZT-902（計畫排除）"      bash -c 'grep -qx -- "- 任務：ZT-901" "$1" && grep -q -- "- revert：.*ZT-902（計畫排除）" "$1"' _ "$(rep v0.2.0-rc.1)"
regress_ok "$(ST)/deployed.json"; setst ZT-901 Done
rel --promote-check
chk "G1 正式版條件②：promote-check 不因排除／revert 等待"  bash -c 'grep -q "^PCHECK 0.2.0 mainline " <<<"$1" && ! grep -q "計畫排除\|main 已 revert" <<<"$1"' _ "$OUT"
setplan '**排除：** ZT-905'                     # rc.1 成功後取消排除 ZT-902
lines
chk "G1 取消排除：ZT-902 回 v0.2.0（切點紀錄含它）、不在開放線（審查裁決 H1／H2／H3／M1 後改斷言）"  bash -c '! grep -qP "^LINE 0\.3\.0 open .*ZT-902" <<<"$1" && grep -qP "^LINE 0\.2\.0 mainline .*tasks=[^ ]*ZT-902" <<<"$1"' _ "$OUT"
rel --plan-picks 0.2.0
chk "G1 取消排除：v0.2.0 下一個 rc 挑回 ZT-902（審查裁決 H1／H2／H3／M1 後改斷言）"  bash -c 'grep -qP "^  PICK .* ZT-902" <<<"$1" && ! grep -qP "^  REVERT .* ZT-902" <<<"$1"' _ "$OUT"

echo "== G1b 凍結但 rc.1 未成功時取消排除：切點內的 ZT-902 程式碼與歸屬須一致"
fresh g1b
rm -f "$R/handoff/RELEASE-PLAN-v0.3.0-pm.md"     # 隔離 v0.3.0
task ZT-901 swe-1 fail.rs "BAD"; task ZT-902 swe-1 x.rs "X v1"
setplan '**排除：** ZT-902'
rel
chk "G1b 前置：凍結、tasks＝ZT-901 ZT-902（排除中的也記）（審查裁決 H1／H2／H3／M1 後改斷言）"  eq "$(cutfield 0.2.0 tasks)" "ZT-901 ZT-902"
setplan '（無排除）'
task ZT-901 swe-2 fail.rs "OK fixed"
rel; lines; L1b=$OUT
chk "G1b PASS v0.2.0-rc.1"                                 has_tag v0.2.0-rc.1
OUT="$L1b"$'\n'"rc.1 x.rs=$(in_tree v0.2.0-rc.1 x.rs && echo 有 || echo 無)；報告：$(grep '^- 任務' "$(rep v0.2.0-rc.1)")"
chk "G1b ZT-902 一致：rc.1 含其程式碼 ⇔ 歸 v0.2.0（報告列出、不在開放線）"  bash -c '
  if git -C "$1" cat-file -e v0.2.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/x.rs 2>/dev/null; then
    grep -q -- "^- 任務：.*ZT-902" "$2" && ! grep -qP "^LINE 0\.3\.0 open .*ZT-902" <<<"$3"
  else ! grep -q -- "^- 任務：.*ZT-902" "$2"; fi' _ "$R" "$(rep v0.2.0-rc.1)" "$L1b"

echo "== G2 兩條凍結線同時存在、rc.1 都沒成功"
fresh g2
rm -f "$R/handoff/RELEASE-PLAN-v0.4.0-pm.md"     # v0.4.0 不切（只看 0.2.0／0.3.0）
task ZT-901 swe-1 a.rs "A v1"; task ZT-902 swe-1 fail.rs "BAD"
cut20=$(g rev-parse main); rel
chk "G2 v0.2.0 凍結、rc.1 FAIL"                            bash -c 'grep -q "RELEASE FAIL v0.2.0-rc.1" <<<"$1" && [ -s "$2" ]' _ "$OUT" "$(CUTF 0.2.0)"
task ZT-903 swe-1 c.rs "C v1"
rel
chk "G2 v0.2.0 同一狀態不重跑"                             out_has "RELEASE SKIP v0.2.0 同一狀態"
chk "G2 v0.3.0 不切：等凍結線 v0.2.0 rc.1（M1，不增生版號）（審查裁決 H1／H2／H3／M1 後改斷言）"  bash -c 'grep -q "RELEASE SKIP v0.3.0 開放線等 v0.2.0 rc.1" <<<"$1" && [ ! -e "$2" ]' _ "$OUT" "$(CUTF 0.3.0)"
chk "G2 只有一張 triage 單（v0.2.0）（審查裁決 H1／H2／H3／M1 後改斷言）"  bash -c '[ -e "$1/RELEASE-fail-v0.2.0-rc.1-triage.md" ] && [ ! -e "$1/RELEASE-fail-v0.3.0-rc.1-triage.md" ]' _ "$R/handoff"
task ZT-904 swe-1 d.rs "D v1"
s0=$(snap); lines; s1=$(snap)
chk "G2 --lines 唯讀"                                      eq "$s0" "$s1"
chk "G2 --lines：pending=0.2.0 open=v0.3.0（審查裁決 H1／H2／H3／M1 後改斷言）"  bash -c 'grep -qP "^LINES pending=0\.2\.0 open=v0\.3\.0 " <<<"$1"' _ "$OUT"
chk "G2 pump 規則 1e 解析 open＝0.3.0（審查裁決 H1／H2／H3／M1 後改斷言）"  eq "$(pump_open)" 0.3.0
chk "G2 LINE 0.2.0 rc1=pending、slot=pending、基底＝切點" bash -c 'grep -qP "^LINE 0\.2\.0 mainline last=- slot=pending .*tasks=ZT-901,ZT-902 .*base=cut/v0\.2\.0 cut=$2 .*rc1=pending$" <<<"$1"' _ "$OUT" "${cut20:0:7}"
chk "G2 開放線 v0.3.0 收 ZT-903、ZT-904（照常收任務，只是不切）（審查裁決 H1／H2／H3／M1 後改斷言）"  bash -c 'grep -qP "^LINE 0\.3\.0 open .*tasks=ZT-903,ZT-904 " <<<"$1"' _ "$OUT"
rel --promote-check
chk "G2 promote-check：最舊線 v0.2.0 沒有候選版（已凍結）" out_has "PCHECK 0.2.0 mainline SKIP v0.2.0 沒有候選版（已凍結，rc.1 尚未成功）"
OUT=$(cd "$R" && bash scripts/backport-register.sh ZT-901 0.2.0 2>&1)
chk "G2 backport-register 0.2.0：從 v0.2.0 切點開（審查裁決 H1／H2／H3／M1 後改斷言）"  bash -c '[ "$(tail -1 <<<"$1")" = "BACKPORT OK ZT-901-backport-v0.2.0 $2" ]' _ "$OUT" "$cut20"
g worktree remove --force "$R-wt/ZT-901-backport-v0.2.0" 2>/dev/null; g branch -q -D ZT-901-backport-v0.2.0 2>/dev/null
OUT=$(cd "$R" && bash scripts/backport-register.sh ZT-903 0.3.0 2>&1)
chk "G2 backport-register 0.3.0（尚未切）→ FAIL（審查裁決 H1／H2／H3／M1 後改斷言）"  last_re '^BACKPORT FAIL v0\.3\.0 不是待正式線'
task ZT-902 swe-2 fail.rs "OK fixed"            # 0.2.0 任務的修正
fx=$(mergeof ZT-902 swe-2); cut30=$(g rev-parse main)
rel
chk "G2 修正後 v0.2.0-rc.1 PASS，同一輪接著切 v0.3.0-rc.1（審查裁決 H1／H2／H3／M1 後改斷言）"  last_re '^RELEASE PASS v0\.2\.0-rc\.1 v0\.3\.0-rc\.1$'
chk "G2 v0.3.0 切點＝當時 main（v0.2.0-rc.1 報告 commit 之後、其間沒有合併）、tasks＝ZT-903 ZT-904（審查裁決 H1／H2／H3／M1 後改斷言）"  bash -c 'git -C "$4" merge-base --is-ancestor "$2" "$1" && [ -z "$(git -C "$4" rev-list --merges "$2..$1")" ] && [ "$3" = "ZT-903 ZT-904" ]' _ "$(cutfield 0.3.0 main)" "$cut30" "$(cutfield 0.3.0 tasks)" "$R"
cut30=$(cutfield 0.3.0 main)
chk "G2 v0.2.0 切點紀錄未被第二條線改動"                   eq "$(cutfield 0.2.0 main)" "$cut20"
chk "G2 v0.2.0-rc.1：merge-base＝cut20、不含 C／D、含修正"  bash -c 'g(){ git -C "$1" "${@:2}"; }; [ "$(g "$1" merge-base v0.2.0-rc.1 main)" = "$2" ] && ! g "$1" cat-file -e v0.2.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/c.rs 2>/dev/null && ! g "$1" cat-file -e v0.2.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/d.rs 2>/dev/null && g "$1" show v0.2.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/fail.rs | grep -q OK' _ "$R" "$cut20"
chk "G2 v0.3.0-rc.1：merge-base＝cut30、含 A、C、D 與修正（切點內）（審查裁決 H1／H2／H3／M1 後改斷言）"  bash -c 'g(){ git -C "$1" "${@:2}"; }; [ "$(g "$1" merge-base v0.3.0-rc.1 main)" = "$2" ] && for f in a.rs c.rs d.rs; do g "$1" cat-file -e v0.3.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/$f || exit 1; done; g "$1" show v0.3.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/fail.rs | grep -q OK' _ "$R" "$cut30"
chk "G2 修正在 v0.2.0 cherry-pick 1 次、v0.3.0 在切點內（0 次）（審查裁決 H1／H2／H3／M1 後改斷言）"  bash -c '[ "$(git -C "$1" log --format=%B v0.2.0-rc.1 | grep -c "cherry picked from commit $2")" = 1 ] && [ "$(git -C "$1" log --format=%B v0.3.0-rc.1 | grep -c "cherry picked from commit $2")" = 0 ]' _ "$R" "$fx"
chk "G2 主執行檔＝v0.3.0-rc.1"                             prim_is 0.3.0-rc.1
chk "G2 v0.2.0-rc.1 有部署槽（並行槽或主執行檔），否則永遠無法打正式版"  bash -c '[ "$(jq -r .semver "$1" 2>/dev/null)" = 0.2.0-rc.1 ] || [ "$(jq -r .semver "$2" 2>/dev/null)" = 0.2.0-rc.1 ]' _ "$(ST)/lines/v0.2.0/deployed.json" "$(ST)/deployed.json"
rel --promote-check
chk "G2 promote-check v0.2.0 不是「尚未部署」"            out_lacks "SKIP v0.2.0-rc.1 尚未部署"

echo "== G3a 凍結（rc.1 未成功）後 main revert 本線任務 → 重試 rc.1 時在分支 revert"
fresh g3
task ZT-901 swe-1 a.rs "A v1"; task ZT-902 swe-1 fail.rs "BAD"
cutm=$(g rev-parse main); rel
task ZT-903 swe-1 c.rs "C v1"
m902=$(mergeof ZT-902 swe-1); g revert --no-edit -m 1 "$m902" >/dev/null
rel --plan-picks 0.2.0
chk "G3a plan-picks：REVERT ZT-902｜main已revert"          bash -c 'grep -q "^  REVERT .* ZT-902｜main已revert" <<<"$1"' _ "$OUT"
rel
chk "G3a v0.2.0-rc.1 PASS"                                 out_has "RELEASE PASS v0.2.0-rc.1"
chk "G3a rc.1 merge-base＝切點、不含 fail.rs、不含 C"      bash -c '[ "$(git -C "$1" merge-base v0.2.0-rc.1 main)" = "$2" ] && ! git -C "$1" cat-file -e v0.2.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/fail.rs 2>/dev/null && ! git -C "$1" cat-file -e v0.2.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/c.rs 2>/dev/null' _ "$R" "$cutm"
chk "G3a manifest 不含被 main revert 的 ZT-902 合併"       man_lacks v0.2.0-rc.1 "$m902"
chk "G3a v0.3.0 tasks＝ZT-903（ZT-902 仍歸 v0.2.0）"       eq "$(cutfield 0.3.0 tasks)" ZT-903
chk "G3a v0.3.0-rc.1 不含 fail.rs"                         not_in_tree v0.3.0-rc.1 fail.rs
regress_ok "$(ST)/lines/v0.2.0/deployed.json" 2>/dev/null; setst ZT-901 Done; setst ZT-902 Redo
rel --promote-check
chk "G3a 正式版條件②：不因 main 已 revert 等待"           out_lacks "main 已 revert"
echo "== G3b rc.1 成功後 main revert 本線任務 → 兩條線下一個 rc 都 revert"
m901=$(mergeof ZT-901 swe-1); g revert --no-edit -m 1 "$m901" >/dev/null
rel --promote-check
chk "G3b promote-check WAIT（含 main 已 revert 的合併 ZT-901）"  out_has "含 main 已 revert 的合併（ZT-901）"
rel
chk "G3b v0.2.0-rc.2 不含 a.rs、是 rc.1 的後代"            bash -c '! git -C "$1" cat-file -e v0.2.0-rc.2:oh-my-moda/crates/oh-my-moda-cli/src/a.rs 2>/dev/null && git -C "$1" merge-base --is-ancestor v0.2.0-rc.1 v0.2.0-rc.2' _ "$R"
chk "G3b v0.3.0-rc.2 不含 a.rs"                            not_in_tree v0.3.0-rc.2 a.rs
chk "G3b 切點紀錄不變（main 仍為原切點）"                  eq "$(cutfield 0.2.0 main)" "$cutm"

echo "== G4 計畫版號寫已凍結的 0.2.0"
fresh g4
task ZT-901 swe-1 fail.rs "BAD"; rel
ncut4=$(grep -c "開放線切分支" "$R/docs/coordination/patrol.log")   # 第一次切（合法）
cm4=$(md5sum < "$(CUTF 0.2.0)")
plan 0.2.0
chk "G4 release-plan 0.2.0 → PLAN FAIL（不大於既有最大版號 v0.2.0）"  last_re '^PLAN FAIL v0\.2\.0 不大於既有最大版號 v0\.2\.0'
plan --include ZT-901@0.2.0
chk "G4 --include @0.2.0 不再提示「還沒切 release 分支」"  out_lacks "還沒切 release 分支"
setplan '**版號：** 0.2.0'                      # 繞過 release-plan 手寫
task ZT-903 swe-1 c.rs "C v1"
lines
chk "G4 手寫版號 0.2.0 不生效：open=v0.3.0（自動 MINOR）"  eq "$(pump_open)" 0.3.0
chk "G4 v0.2.0 仍是凍結的待正式線"                         bash -c 'grep -qP "^LINE 0\.2\.0 mainline .*rc1=pending$" <<<"$1"' _ "$OUT"
rel
chk "G4 不會把 v0.2.0 當開放線重切，也不切 v0.3.0（M1；log 沒有新的切分支）（審查裁決 H1／H2／H3／M1 後改斷言）"  bash -c '[ "$(grep -c "開放線切分支" "$1")" = "$2" ]' _ "$R/docs/coordination/patrol.log" "$ncut4"
chk "G4 v0.2.0 切點紀錄不變"                               eq "$(md5sum < "$(CUTF 0.2.0)")" "$cm4"
chk "G4 v0.3.0 不切（等 v0.2.0 rc.1）（審查裁決 H1／H2／H3／M1 後改斷言）"  bash -c 'grep -q "RELEASE SKIP v0.3.0 開放線等 v0.2.0 rc.1" <<<"$1" && [ ! -e "$2" ]' _ "$OUT" "$(CUTF 0.3.0)"
plan 0.3.0
chk "G4 release-plan 0.3.0（尚未凍結）→ PLAN OK（審查裁決 H1／H2／H3／M1 後改斷言）"  last_re '^PLAN OK '
plan 0.5.0
chk "G4 release-plan 0.5.0 → PLAN OK"                      last_re '^PLAN OK '
lines
chk "G4 open=v0.5.0"                                       eq "$(pump_open)" 0.5.0

echo "== G5a hold 存在時不寫切點紀錄、不切分支"
fresh g5a
task ZT-901 swe-1 a.rs "A v1"
mkdir -p "$(dirname "$(HOLD)")"; echo "e2e hold" > "$(HOLD)"
rel
chk "G5a RELEASE SKIP 出版暫停中"                          out_has "RELEASE SKIP 出版暫停中"
chk "G5a 沒有切點紀錄、沒有 release 分支"                  bash -c '[ ! -e "$1" ] && ! git -C "$2" rev-parse -q --verify refs/heads/release/v0.2.0 >/dev/null' _ "$(CUTF 0.2.0)" "$R"
lines
chk "G5a hold 中 --lines：v0.2.0 仍是開放線"               eq "$(pump_open)" 0.2.0
rm -f "$(HOLD)"; rel
chk "G5a 解除 hold：寫切點紀錄（source release.sh）並 PASS"  bash -c '[ "$1" = release.sh ] && grep -q "RELEASE PASS v0.2.0-rc.1" <<<"$2"' _ "$(cutfield 0.2.0 source)" "$OUT"

echo "== G5c hold 中（CI 已設定）：release.sh／唯讀模式不推 release 分支、不等 CI；解除後出 rc 才推並以 CI 判定"
fresh g5c; e2e_ci_on
task ZT-901 swe-1 a.rs "A v1"
mkdir -p "$(dirname "$(HOLD)")"; echo "e2e hold" > "$(HOLD)"
rel; chk "G5c hold → RELEASE SKIP 出版暫停中"              out_has "RELEASE SKIP 出版暫停中"
rel --dry-check; lines; rel --plan-picks; rel --promote; rel --promote-check
chk "G5c hold 中：沒有推送、沒有呼叫 ci-result、沒有切點紀錄"  bash -c '[ ! -e "$1" ] && [ ! -e "$2" ] && [ ! -e "$3" ]' _ "$G/push.log" "$G/ci.log" "$(CUTF 0.2.0)"
rm -f "$(HOLD)"; rel
chk "G5c 解除 hold：推 release/v0.2.0、CI PASS 出 rc.1"   bash -c 'grep -q "RELEASE PASS v0.2.0-rc.1" <<<"$1" && grep -q -- "--branch release/v0.2.0 --quiet" "$2" && grep -q "^- build／test：CI PASS（GitHub Actions run 4242" "$3"' _ "$OUT" "$G/push.log" "$(rep v0.2.0-rc.1)"

echo "== G5b 上線演練（仿真實狀態）：v0.1.4 正式、release/v0.2.0 已切（無 rc、無紀錄）、計畫排除＋略過、hold 中、v0.3.0 未規劃"
fresh g5b
rm -f "$R"/handoff/RELEASE-PLAN-v0.[3-9].0-pm.md
mkdir -p "$R/.github/workflows"; printf 'on:\n  push:\n    # release/v*（只是註解）\n    branches: [main, '"'"'batch-*'"'"']\n' > "$R/.github/workflows/ci.yml"   # 有 ci.yml 但 on.push 沒有 release/v*
g add .github/workflows/ci.yml; g commit -q -m "ci: workflow（無出版分支觸發）" -- .github/workflows/ci.yml
task ZT-905 swe-1 s5.rs "S5 v1"; final014 ZT-905
task ZT-901 swe-1 a.rs "A v1"; task ZT-902 swe-1 x.rs "X v1"; task ZT-904 swe-1 y.rs "Y v1"
setplan '**排除：** ZT-902' "**略過：** $(mergeof ZT-904 swe-1 | cut -c1-12)"
cutm=$(g rev-parse main)
g worktree add -q -b release/v0.2.0 "$R-wt/release-v0.2.0" main          # 舊版 release.sh 開放線切分支後失敗留下的分支＋worktree
mkdir -p "$R/handoff/archive"; printf '**Task ID:** RELEASE-v0.2.0-rc.1\n（舊版開放線切分支失敗；遷移白名單證據，M3）\n' > "$R/handoff/archive/RELEASE-fail-v0.2.0-rc.1-triage.md"
task ZT-903 swe-1 c.rs "C v1"                                             # 切點之後的新任務
mkdir -p "$(dirname "$(HOLD)")"; echo "coordinator e2e：上線前暫停出版" > "$(HOLD)"
s0=$(snap); lines; s1=$(snap)
chk "G5b hold 中 --lines 唯讀、不寫切點紀錄"               bash -c '[ "$1" = "$2" ] && [ ! -e "$3" ]' _ "$s0" "$s1" "$(CUTF 0.2.0)"
chk "G5b --lines：pending=0.2.0 open=v0.3.0（pump 解析）"   bash -c 'grep -qP "^LINES pending=0\.2\.0 open=v0\.3\.0 " <<<"$1" && [ "$2" = 0.3.0 ]' _ "$OUT" "$(pump_open)"
chk "G5b LINE 0.2.0 frozen：cut＝release 分支 merge-base、tasks＝ZT-901,ZT-904、rc1=pending" bash -c 'grep -qP "^LINE 0\.2\.0 mainline last=- .*tasks=ZT-901,ZT-904 .*base=cut/v0\.2\.0 cut=$2 .*rc1=pending$" <<<"$1"' _ "$OUT" "${cutm:0:7}"
chk "G5b 開放線 v0.3.0 只有 ZT-903"                        bash -c 'grep -qP "^LINE 0\.3\.0 open .*tasks=ZT-903 " <<<"$1"' _ "$OUT"
rel
chk "G5b hold 中 release.sh → SKIP、不寫切點紀錄"          bash -c 'grep -q "RELEASE SKIP 出版暫停中" <<<"$1" && [ ! -e "$2" ]' _ "$OUT" "$(CUTF 0.2.0)"
plan --include ZT-903@0.3.0
chk "G5b hold 中 release-plan.sh 不寫切點紀錄"             nocut 0.2.0
dash
chk "G5b hold 中 dashboard-data 不寫切點紀錄"              nocut 0.2.0
chk "G5b dashboard 執行成功"                               out_has "DASHBOARD-DATA "
chk "G5b versions v0.2.0：候選中（rc.1 尚未成功，已凍結）、tasks ZT-901 ZT-904、無 rc" bash -c '[ "$1" = "候選中（rc.1 尚未成功，已凍結）" ] && [ "$2" = "ZT-901 ZT-904" ] && [ "$3" = "" ] && [ "$4" = 0 ]' _ "$(vfield v0.2.0 state)" "$(vfield v0.2.0 tasks)" "$(vfield v0.2.0 latest_rc)" "$(vfield v0.2.0 rc_count)"
chk "G5b versions v0.2.0：time 取切點（非空）"            ne "$(vfield v0.2.0 time)" ""
chk "G5b versions v0.3.0：開發中、tasks ZT-903、待規劃"    bash -c '[[ $1 == 開發中* ]] && [ "$2" = ZT-903 ] && [[ $3 == 待規劃* ]]' _ "$(vfield v0.3.0 state)" "$(vfield v0.3.0 tasks)" "$(vfield v0.3.0 plan)"
chk "G5b versions v0.1.4：正式版、主執行檔同一 commit"     bash -c '[ "$1" = 正式版 ] && [ "$2" = "主執行檔（正式版 v0.1.4＝0.1.4-rc.1 同一 commit）" ]' _ "$(vfield v0.1.4 state)" "$(vfield v0.1.4 deployed)"
chk "G5b versions 每個版號恰一列"                          bash -c '[ "$(jq -r ".[].version" "$1" | sort | uniq -d | wc -l)" = 0 ]' _ "$VJ"
chk "G5b pipeline 已部署版本＝v0.1.4"                      eq "$(pfield 已部署版本 value)" v0.1.4
chk "G5b pipeline 上次出版＝v0.1.4 或其 rc"                bash -c '[[ $1 == v0.1.4* ]]' _ "$(pfield 上次出版 value)"
chk "G5b pipeline 待出版 commit＝4（ZT-901 902 903 904）"  eq "$(pfield 待出版\ commit value)" 4
MCUT=$cutm; rm -f "$G/mon.state"; mon
chk "G5b monitor（hold 中）→ OK，提示尚未寫切點紀錄"       bash -c 'grep -qx "ROLLBACK-CHECK OK" <<<"$(tail -1 <<<"$1")" && grep -q "hold 中：切點紀錄尚未寫" <<<"$1"' _ "$OUT"
rm -f "$(HOLD)"
rel
chk "G5b 解除 hold：切點紀錄 source=migrate、main＝分支切點、tasks ZT-901 ZT-902 ZT-904（排除中的也記）（審查裁決 H1／H2／H3／M1 後改斷言）" bash -c '[ "$1" = migrate ] && [ "$2" = "$3" ] && [ "$4" = "ZT-901 ZT-902 ZT-904" ]' _ "$(cutfield 0.2.0 source)" "$(cutfield 0.2.0 main)" "$cutm" "$(cutfield 0.2.0 tasks)"
chk "G5b log 沒有 v0.2.0 開放線切分支"                     bash -c '! grep -q "v0.2.0 開放線切分支\|出版 v0.2.0-rc.1（開放線" "$1"' _ "$R/docs/coordination/patrol.log"
chk "G5b v0.2.0-rc.1 PASS、merge-base＝切點"               bash -c 'grep -q "RELEASE PASS v0.2.0-rc.1" <<<"$1" && [ "$(git -C "$2" merge-base v0.2.0-rc.1 main)" = "$3" ]' _ "$OUT" "$R" "$cutm"
chk "G5b rc.1：含 A、不含排除的 X、不含切點後的 C"         bash -c 'git -C "$1" cat-file -e v0.2.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/a.rs && ! git -C "$1" cat-file -e v0.2.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/x.rs 2>/dev/null && ! git -C "$1" cat-file -e v0.2.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/c.rs 2>/dev/null' _ "$R"
OUT="略過的 ZT-904 合併在切點內：rc.1 y.rs=$(in_tree v0.2.0-rc.1 y.rs && echo 有 || echo 無)"
chk "G5b 略過只影響 cherry-pick：切點內的 ZT-904 保留"      in_tree v0.2.0-rc.1 y.rs
chk "G5b v0.3.0 未規劃 → 不切"                             nocut 0.3.0
chk "G5b 主執行檔＝v0.2.0-rc.1（沒有更新且有 rc 的線）"    prim_is 0.2.0-rc.1
chk "G5b 切點的 ci.yml 沒有 release/v* push 觸發 → release.sh 自己的 log：本機 cargo、不推；報告寫明"  bash -c 'grep -q "本機 cargo build／test --workspace（release/v0.2.0 @ [0-9a-f]\{7\}；CI 退路：release/v0.2.0 的 .github/workflows/ci.yml 的 on.push.branches 沒有 release/v\*" "$1" && ! grep -q "推 release/v0.2.0 @" "$1" && grep -q "CI 退路：release/v0.2.0 的 .github/workflows/ci.yml 的 on.push.branches 沒有 release/v\*" "$2"' _ "$R/docs/coordination/patrol.log" "$(rep v0.2.0-rc.1)"
m5b=$(md5sum < "$(CUTF 0.2.0)"); rel
chk "G5b 重跑：切點紀錄只寫一次"                           eq "$(md5sum < "$(CUTF 0.2.0)")" "$m5b"
dash
chk "G5b 上線後 versions v0.2.0：待正式（功能凍結）、rc 0.2.0-rc.1" bash -c '[ "$1" = "待正式（功能凍結）" ] && [ "$2" = 0.2.0-rc.1 ]' _ "$(vfield v0.2.0 state)" "$(vfield v0.2.0 latest_rc)"
chk "G5b 上線後 pipeline 已部署版本＝v0.2.0-rc.1"          eq "$(pfield 已部署版本 value)" v0.2.0-rc.1
mon
chk "G5b monitor（上線後）→ OK"                            bash -c 'grep -qx "ROLLBACK-CHECK OK" <<<"$(tail -1 <<<"$1")" && grep -q "切點紀錄首次記錄 md5" <<<"$1"' _ "$OUT"
mon
chk "G5b monitor 第二次 → 切點紀錄只寫一次 OK"             bash -c 'grep -qx "ROLLBACK-CHECK OK" <<<"$(tail -1 <<<"$1")" && grep -q "切點紀錄只寫一次" <<<"$1"' _ "$OUT"

echo "== M monitor 回滾判準自測（在 G5b 沙盒注入故障；每項注入後復原）"
# M1 log 出現 v0.2.0 開放線切分支
cp "$R/docs/coordination/patrol.log" "$G/patrol.bak"
echo "$(date '+%F %T') [release] 出版 v0.2.0-rc.2（開放線切分支：main ${cutm:0:7}），任務：ZT-901" >> "$R/docs/coordination/patrol.log"
mon
chk "M1 log 重切 → ROLLBACK"                               bash -c 'grep -q "^ROLLBACK log 出現 v0.2.0 從 main 重切" <<<"$1" && grep -qx "ROLLBACK-CHECK ROLLBACK 1" <<<"$(tail -1 <<<"$1")"' _ "$OUT"
cp "$G/patrol.bak" "$R/docs/coordination/patrol.log"
# M2 從 main 重切的 rc（含切點後的 ZT-903）
g tag -a v0.2.0-rc.9 -m fake main
mon
chk "M2 rc 從 main 重切 → ROLLBACK（merge-base、含 ZT-903）"  bash -c 'grep -q "^ROLLBACK v0.2.0-rc.9 與 main 的 merge-base" <<<"$1" && grep -q "^ROLLBACK v0.2.0-rc.9 含不在切點的任務合併：ZT-903" <<<"$1"' _ "$OUT"
g tag -d v0.2.0-rc.9 >/dev/null
# M3 切點紀錄被改寫
cp "$(CUTF 0.2.0)" "$G/cut.bak"; sed -i 's/^# time .*/# time 2000-01-01T00:00:00+00:00/' "$(CUTF 0.2.0)"
mon
chk "M3 切點紀錄被改寫 → ROLLBACK"                         out_has "ROLLBACK 切點紀錄被改寫"
cp "$G/cut.bak" "$(CUTF 0.2.0)"
# M4 --lines 失敗、M5 LINES 沒有 open=
printf '#!/bin/sh\necho boom >&2; exit 1\n' > "$G/rs-fail.sh"
mon MON_RELEASE_SH="$G/rs-fail.sh"
chk "M4 --lines 失敗 → ROLLBACK"                           out_has "ROLLBACK --lines 失敗（exit 1）"
printf '#!/bin/sh\nbash %s/scripts/release.sh "$@" | sed "s/ open=v[0-9.]*//"\n' "$R" > "$G/rs-noopen.sh"
mon MON_RELEASE_SH="$G/rs-noopen.sh"
chk "M5 LINES 缺 open= → ROLLBACK 開放線消失"              out_has "ROLLBACK 開放線消失"
# M6 凍結失效（切點紀錄與 release 分支都不見 → v0.2.0 回到開放線）
printf '#!/bin/sh\nbash %s/scripts/release.sh "$@" | grep -v "^LINE 0.2.0 mainline"\n' "$R" > "$G/rs-nofreeze.sh"
mon MON_RELEASE_SH="$G/rs-nofreeze.sh"
chk "M6 沒有 LINE 0.2.0 mainline → ROLLBACK 未凍結"        out_has "ROLLBACK v0.2.0 未凍結"
# M8 pending 版號整項比對：pending=10.2.0 不得視為含 0.2.0
printf '#!/bin/sh\nbash %s/scripts/release.sh "$@" | sed "s/^LINES pending=[^ ]*/LINES pending=10.2.0/"\n' "$R" > "$G/rs-pend10.sh"
mon MON_RELEASE_SH="$G/rs-pend10.sh"
chk "M8 pending=10.2.0 → ROLLBACK 不含 0.2.0（整項比對，不做子字串匹配）"  out_has "ROLLBACK pending=10.2.0 不含 0.2.0"
mon
chk "M7 復原後 → OK"                                       bash -c 'grep -qx "ROLLBACK-CHECK OK" <<<"$(tail -1 <<<"$1")"' _ "$OUT"

e2e_safe_end
e2e_finish
