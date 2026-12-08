#!/usr/bin/env bash
# 出版共用函式（release.sh／release-plan.sh／release-status.sh／regress-acceptance.sh／pump.sh／dashboard-data.sh／backport-register.sh）。先 source lib-roles.sh。
# 計畫欄位、版號比較、任務狀態、部署紀錄驗證、合併清單（manifest）、main 上的批次合併只有這一份。
RSTATE=$HOME/.local/state/oh-my-moda
MAIN_STAMP=$RSTATE/deployed.json
LINES=$RSTATE/lines
RFLAGS=$RSTATE/release            # 出版狀態（hold、hotfix 帳本、manifest/、backports）放在 repo 外，agent 的檔案工具與 git-guard 擋寫入
MANI=$RFLAGS/manifest             # 每個 rc／正式版 tag 含哪些 main 合併（release.sh 建 tag 時寫入）
BPREG=$RFLAGS/backports           # backport 分支登記（backport-register.sh 寫入）
mkdir -p "$RFLAGS" "$LINES"
PLAN=${PLAN:-$ROOT/docs/releases/next.md}
TASK_RE='\b[A-Z]+-[0-9]+[a-z]?\b'
SEMVER_RE='^[0-9]+\.[0-9]+\.[0-9]+$'

# 計畫欄位。設了 PLAN_TEXT（release.sh：main 上已 commit 的計畫）就讀它，否則讀檔案 $PLAN（release-plan.sh 寫入用）
plan_re()    { printf '^\\s*(?:[-*]\\s*)?\\*\\*%s(?:：\\*\\*|:\\*\\*|\\*\\*\\s*[：:])' "$1"; }
plan_all()   { if [ -z "${2:-}" ] && [ -n "${PLAN_TEXT+x}" ]; then grep -oP "$(plan_re "$1")\s*\K.*" <<<"$PLAN_TEXT" 2>/dev/null
               else grep -oP "$(plan_re "$1")\s*\K.*" "${2:-$PLAN}" 2>/dev/null; fi; }
plan_field() { plan_all "$@" | head -1; }
vgt() { # $1 > $2（X.Y.Z）
  local IFS=. i; local -a a=($1) b=($2)
  for i in 0 1 2; do ((10#${a[i]:-0} > 10#${b[i]:-0})) && return 0; ((10#${a[i]:-0} < 10#${b[i]:-0})) && return 1; done; return 1; }
task_status() { grep -m1 -P "^\|\s*$1\s*\|" "$BACKLOG" | grep -oP '\|\s*\K(Done|Redo|Deployed|Pending|In Progress|Pending-Impact)(?=\s*\|)' | head -1; }
is_hotfix() { grep -qxF "$1" "$RFLAGS/hotfix-lines" 2>/dev/null; }   # hotfix 版號帳本（release.sh 建 hotfix 線時寫入；不靠可被刪的分支）
latest_mainline_final() { git -C $ROOT tag -l 'v*' | grep -oP '^v\K\d+\.\d+\.\d+$' | sort -V | while read -r f; do is_hotfix "$f" || echo "$f"; done | tail -1; }
is_merge()   { [ "$(git -C $ROOT rev-list --parents -n1 "$1" 2>/dev/null | wc -w)" -ge 3 ]; }
# main_merge <sha>：sha 是 main 上的合併 commit → 印完整 hash
main_merge() { local c; c=$(git -C $ROOT rev-parse -q --verify "$1^{commit}" 2>/dev/null) && is_merge "$c" && git -C $ROOT merge-base --is-ancestor "$c" main 2>/dev/null && echo "$c"; }
# 部署紀錄驗證（審查：lines/*/deployed.json 可被寫入，不可信）：semver 是 rc 格式、v<semver> tag 存在、hash 指向同一 commit。
# 成立時印「<semver> <hash> <執行檔>」；執行檔由版號推導（主執行檔＝~/.cargo/bin/<bin>；並行槽＝$LINES/v<X.Y.Z>/bin/<bin>），bin 只允許 [a-z0-9-]。
stamp_ok() {
  local dj=$1 sv h bin c1 c2 exe
  sv=$(jq -r '.semver // ""' "$dj" 2>/dev/null); h=$(jq -r '.hash // ""' "$dj" 2>/dev/null); bin=$(jq -r '.bin // "ommd"' "$dj" 2>/dev/null)
  [[ $sv =~ ^[0-9]+\.[0-9]+\.[0-9]+-rc\.[0-9]+$ && $h =~ ^[0-9a-f]{7,40}$ && $bin =~ ^[a-z0-9-]+$ ]] || return 1
  c1=$(git -C $ROOT rev-parse -q --verify "refs/tags/v$sv^{commit}" 2>/dev/null) && c2=$(git -C $ROOT rev-parse -q --verify "$h^{commit}" 2>/dev/null) && [ "$c1" = "$c2" ] || return 1
  if [ "$dj" = "$MAIN_STAMP" ]; then exe=$HOME/.cargo/bin/$bin; else
    [ "$(realpath -m "$dj")" = "$(realpath -m "$LINES/v${sv%-rc.*}/deployed.json")" ] || return 1; exe=$LINES/v${sv%-rc.*}/bin/$bin; fi
  echo "$sv $h $exe"; }

# ── main 上的批次合併 ────────────────────────────────────────────────────
# 任務落地方式：任務分支 --no-ff 合入 batch-<id>（「Merge branch '<分支>' into batch-…」），batch 分支再 ff 進 main 或以 PR merge commit 合入。
# 只認 main 第一父鏈上的批次合併；遇到非批次的合併（PR merge、Merge main into batch、Merge GitHub main…）才沿第二父的第一父鏈往下找。
# 任務分支內部的合併（Merge branch 'main' into SA-x-…、into SA-y）不在第一父鏈上，不算。
# 印「<合併 40 位> <分類> <鍵>」：task <TaskID>｜regress <hash>（REGRESS-<hash>-…）｜release <X.Y.Z>（RELEASE-v<X.Y.Z>…）｜other <分支名>
batch_merges() {
  [ -n "${_BM_CACHE+x}" ] || _BM_CACHE=$(git -C $ROOT log --topo-order --format='%H %P%x09%s' main 2>/dev/null | awk -F'\t' '
    { split($1, a, " "); h=a[1]; p1[h]=a[2]; p2[h]=a[3]; s[h]=$2; if (NR==1) tip=h }
    function cls(h,  b) {
      if (!match(s[h], /^Merge branch \047[^\047]+\047 into batch-/)) return 0
      b=substr(s[h], 15); b=substr(b, 1, index(b, "\047")-1)
      if (b=="main" || b ~ /\/main$/) return 0
      if (match(b, /^REGRESS-[0-9a-f]+-/) && RLENGTH>=16) print h, "regress", substr(b, 9, RLENGTH-9)
      else if (match(b, /^RELEASE-v[0-9]+\.[0-9]+\.[0-9]+/)) print h, "release", substr(b, 10, RLENGTH-9)
      else if (match(b, /^[A-Z]+-[0-9]+[a-z]?-/)) print h, "task", substr(b, 1, RLENGTH-1)
      else print h, "other", b
      return 1 }
    END { n=0; for (h=tip; h!=""; h=p1[h]) { fp[h]=1; q[++n]=h }
      for (i=1; i<=n; i++) { h=q[i]; if (cls(h) || p2[h]=="") continue
        for (x=p2[h]; x!="" && !(x in fp) && !(x in seen); x=p1[x]) { seen[x]=1; if (!cls(x) && p2[x]!="") q[++n]=x } } }' | sort -u -k1,1)
  [ -n "$_BM_CACHE" ] && printf '%s\n' "$_BM_CACHE"; }
task_merges_of() { batch_merges | awk -v t="$1" '$2=="task" && $3==t {print $1}'; }   # <TaskID> → 該任務在 main 上的批次合併

# ── 合併清單（manifest）：某個 tag 含哪些 main 合併 ───────────────────────
# 檔案 $MANI/<tag>.txt，每行「<main 合併> <承載它的 commit>」（祖先＝合併本身；cherry-pick＝分支上的提交；backport＝分支上的合併）。
# release.sh 建 rc／正式版 tag 時寫入（RELEASE_WRITER=1），其他腳本只讀。
# 沒有記錄的 tag（舊模型：rc tag 打在 main 上或 main＋revert 上）在第一次需要時由歷史推算：祖先合併扣除標準 revert；
#   cherry-pick 紀錄只認 release 分支上（merge-base(tag, main)..tag）的提交。release.sh 執行時把推算結果快取成檔案。
_replay() { # <commit> [cut]
  local c=$1 cut=${2:-}
  { git -C $ROOT rev-list --merges "$c" | sed 's/^/M /'
    [ -n "$cut" ] && git -C $ROOT rev-list "$cut..$c" | sed 's/^/B /'
    echo '@@END'
    git -C $ROOT log --reverse --topo-order --format='@@COMMIT %H%n%B' "$c"; } | awk '
    !e && /^@@END$/ { e=1; next }
    !e { if ($1=="M") { p[$2]=1; car[$2]=$2 } else br[$2]=1; next }
    /^@@COMMIT / { h=$2; next }
    (h in br) && match($0, /\(cherry picked from commit [0-9a-f]+\)/) { x=substr($0, RSTART+27, RLENGTH-28); p[x]=1; car[x]=h; al[h]=al[h] " " x; next }
    match($0, /This reverts commit [0-9a-f]+/) { y=substr($0, RSTART+20, RLENGTH-20)
      if (y in rv) { n=split(rv[y], a, " "); for (i=1; i<=n; i++) p[a[i]]=1; next }
      l=(y in al) ? al[y] : y; n=split(l, a, " ")
      for (i=1; i<=n; i++) if (p[a[i]]) { p[a[i]]=0; rv[h]=rv[h] " " a[i] } }
    END { for (x in p) if (p[x]) print x, car[x] }'; }
tag_manifest() { # <tag>
  local t=$1 f=$MANI/$1.txt c out
  [ -s "$f" ] && { cat "$f"; return 0; }
  c=$(git -C $ROOT rev-parse -q --verify "refs/tags/$t^{commit}") || return 1
  out=$(_replay "$c" "$(git -C $ROOT merge-base "$c" main)")
  [ -n "${RELEASE_WRITER:-}" ] && [ -n "$out" ] && mkdir -p "$MANI" && printf '%s\n' "$out" > "$f"
  [ -n "$out" ] && printf '%s\n' "$out"; return 0; }
main_state()  { _replay "$(git -C $ROOT rev-parse main)"; }     # main 目前含的合併（扣除 main 上的標準 revert）
tag_merges()  { tag_manifest "$1" | cut -d' ' -f1; }
contains()    { local c; c=$(git -C $ROOT rev-parse -q --verify "$1^{commit}") || return 1; tag_manifest "$2" | awk -v c="$c" '$1==c {f=1} END {exit !f}'; }
# task_in_tag <TaskID> <tag> [all]：0＝含該任務（預設：至少一個批次合併在 tag 裡；all：全部都在＝最新修正也在）；1＝不含；
#   2＝main 上沒有該任務的批次合併（無法判定）
task_in_tag() { local ms; ms=$(task_merges_of "$1"); [ -n "$ms" ] || return 2
  tag_manifest "$2" | awk -v all="${3:-}" 'NR==FNR {m[$1]=1; n++; next} ($1 in m) && !s[$1]++ {f++} END {exit !(all ? f==n : f>0)}' <(printf '%s\n' $ms) - ; }

# ── 切點：main 上最新一個 release 切點（各 rc／正式版 tag 與 main 的 merge-base 中最新者）───────────
release_cut() {
  local t b best="" bn=-1 n
  for t in $(git -C $ROOT for-each-ref --sort=-creatordate --count=20 --format='%(refname:short)' 'refs/tags/v*'); do
    b=$(git -C $ROOT merge-base "$t^{commit}" main 2>/dev/null) || continue
    n=$(git -C $ROOT rev-list --count "$b"); [ "$n" -gt "$bn" ] && { best=$b; bn=$n; }
  done; echo "$best"; }

# ── backport 登記（backport-register.sh 寫入；release.sh 只採用已封存且 head 相符的）──────────────
# 格式：<分支> <鍵（TaskID 或 main 合併 sha12）> <版號> <head|-> <登記時 main> <flags|->
bp_entry() { awk -v b="$1" '$1==b' "$BPREG" 2>/dev/null | tail -1; }
SENSITIVE_RE='^(scripts/|\.claude/)|(^|/)build\.rs$|(^|/)Cargo\.lock$'

# 下一版規劃（使用者 2026-12-08：「新增推進器規則『正式版後規劃下一版』」「有 rc 的時候，就可以規畫新版本了」）
# 開放線 vX.Y.Z（尚未出 rc）一出現，推進器規則 1e 建 handoff/RELEASE-PLAN-vX.Y.Z-pm.md 並推 PM；
# PM 在 Reply 區寫 `**規劃完成：**` 後，release.sh 才為該版切 rc.1（待正式線與 hotfix 不受影響）。
plan_review_file() { echo "$HANDOFF_DIR/RELEASE-PLAN-v$1-pm.md"; }
plan_review_done() { # <X.Y.Z>：規劃單最後一個 ## Reply 區（``` 區塊與 > 引用以外）有 **規劃完成：** 行
  local f; f=$(plan_review_file "$1"); [ -f "$f" ] || return 1
  awk '/^## Reply/{r=1; ok=0; next} r && /^```/{fe=!fe; next} r && !fe && !/^[[:space:]]*>/ && /^[[:space:]]*(- )?\*\*規劃完成(：|:)\*\*/{ok=1} END{exit !ok}' "$f"
}
