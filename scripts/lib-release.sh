#!/usr/bin/env bash
# 出版共用函式（release.sh／release-plan.sh／release-status.sh／regress-acceptance.sh／pump.sh／dashboard-data.sh／backport-register.sh）。先 source lib-roles.sh。
# 計畫欄位、版號比較、任務狀態、部署紀錄驗證、合併清單（manifest）、切點紀錄（cut/）、main 上的批次合併只有這一份。
RSTATE=$HOME/.local/state/oh-my-moda
MAIN_STAMP=$RSTATE/deployed.json
LINES=$RSTATE/lines
RFLAGS=$RSTATE/release            # 出版狀態（hold、hotfix 帳本、manifest/、cut/、backports）放在 repo 外，agent 的檔案工具與 git-guard 擋寫入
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
# 任務落地方式：任務分支 --no-ff 合入 batch-<id>（「Merge branch '<分支>' into batch-…」），batch 分支再 ff 進 main 或以 PR merge commit 合入；
#   或（PR-PER-TASK 2026-12-09 起）任務分支直接經 task PR 合入 main：pr_merge.py 以 gh pr merge --subject「Merge pull request #<n> from <owner>/<TaskID>-…」
#   合併，該 merge commit 與批次合併同樣分類（第二親代＝任務分支）；本機同步 commit（「Merge PR #<n> merge … into main（本機 main 同步，pr_merge.py）」）不算，往第二親代找。
# 只認 main 第一父鏈上的批次合併；遇到非批次的合併（PR merge、Merge main into batch、Merge GitHub main…）才沿第二父的第一父鏈往下找。
# 任務分支內部的合併（Merge branch 'main' into SA-x-…、into SA-y）不在第一父鏈上，不算。
# 印「<合併 40 位> <分類> <鍵>」：task <TaskID>｜regress <hash>（REGRESS-<hash>-…）｜release <X.Y.Z>（RELEASE-v<X.Y.Z>…）｜other <分支名>
batch_merges() {
  [ -n "${_BM_CACHE+x}" ] || _BM_CACHE=$(git -C $ROOT log --topo-order --format='%H %P%x09%s' main 2>/dev/null | awk -F'\t' '
    { split($1, a, " "); h=a[1]; p1[h]=a[2]; p2[h]=a[3]; s[h]=$2; if (NR==1) tip=h }
    function cls(h,  b) {
      if (match(s[h], /^Merge pull request #[0-9]+ from [^ \/]+\/[A-Z]+-[0-9]+[a-z]?-/)) { b=substr(s[h], index(s[h], "/")+1); sub(/[ \t].*$/, "", b) }
      else if (!match(s[h], /^Merge branch \047[^\047]+\047 into batch-/)) return 0
      else { b=substr(s[h], 15); b=substr(b, 1, index(b, "\047")-1) }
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

# ── 切點紀錄：開放線第一次切 release 分支就凍結（使用者 2026-12-08：「有了 rc 表示該版不會再有新需求 commit，應建新的下一版號收 commits」）──
# 檔案 $CUTD/v<X.Y.0>.txt，只由 release.sh 寫（RELEASE_WRITER=1；暫存檔寫好、驗證後以 ln 原子換入，既有檔不覆寫）。只有表頭：
#   # cut v<X.Y.Z>
#   # main <切點 main commit 40 位>（須為 main 的祖先）
#   # time <ISO 8601>（不得晚於現在）
#   # source release.sh | migrate
#   # tasks <TaskID…>（切分支當時的開放線任務；任務歸屬以它為準，等同 rc 報告「- 任務：」）
# 不存合併清單（審查 H3：狀態檔在 repo 外、不可盡信）：cut_manifest 一律以 _replay <切點> 重算（承載＝合併本身）；
#   cut_tasks 只採用切點實際含有其任務批次合併的 TaskID（與 replay 取交集）。
# 開放線任務（open_line_tasks；write_cut 與遷移共用）：切點含的任務批次合併的 TaskID（在 backlog 中），
#   扣除最新主線正式版合併清單已出貨的合併（該正式版排除的任務除外：final_excluded）、已出貨任務（shipped_tasks，與 release.sh SHIPPED 同義；其修正屬 PRIOR）、計畫 Hotfix 任務、其他未正式且未放棄的待正式線擁有的任務（rc 報告「- 任務：」與其切點紀錄）；
#   計畫排除的任務照記（由 revert 處理，取消排除即回本線）。不以「曾在任何 rc 報告出現」排除。
# 有紀錄的版號＝凍結線：沒有 rc tag 時基底＝切點 main commit，有 rc 時基底＝最新 rc tag（rc.N≥2 規則）。
# 遷移（一次性，白名單）：release/v<X.Y.0> 分支存在、沒有 v<X.Y.Z>-rc.* tag、不是正式版／hotfix、沒有切點紀錄檔，
#   版號＝舊算法的開放線版號（計畫版號大於所有 tag 版號時用它，否則 tag 最大版號升 MINOR），
#   且有舊版開放線切分支的證據（patrol.log／release-last*.log 有「出版 v<X.Y.Z>-rc.1（開放線切分支」，或 handoff（含 archive）有
#   RELEASE-fail-v<X.Y.Z>-rc.1-triage.md）→ 以 merge-base(release/v<X.Y.Z>, main) 為切點補寫紀錄（source migrate；time＝分支 reflog
#   建立時間，取不到用分支 tip committer date；唯讀模式只在記憶體推算、不寫檔）。其他殘留 release/v* 分支不遷移（記一次 log）。
CUTD=$RFLAGS/cut
declare -gA _CUTC=()
cut_file() { echo "$CUTD/v$1.txt"; }
backlog_ids() { grep -oP '^\|\s*\K[A-Z]+-[0-9]+[a-z]?(?=\s*\|)' "$BACKLOG" 2>/dev/null | sort -u; }
cut_field() { awk -v k="$2" '$1=="#" && $2==k {$1=$2=""; sub(/^ +/, ""); print; exit}' <<<"$1"; }   # <紀錄全文> <欄位>
# cut_check <X.Y.Z> <紀錄全文> → 無效時印原因（return 1）
cut_check() {
  local v=$1 t=$2 m ts
  [ -n "$t" ] || { echo "空檔"; return 1; }
  [[ $v =~ ^[0-9]+\.[0-9]+\.0$ ]] || { echo "版號 $v 不是 X.Y.0"; return 1; }
  [ "$(cut_field "$t" cut)" = "v$v" ] || { echo "表頭 # cut 不是 v$v"; return 1; }
  m=$(cut_field "$t" main)
  [[ $m =~ ^[0-9a-f]{40}$ ]] && git -C $ROOT merge-base --is-ancestor "$m" main 2>/dev/null || { echo "# main「${m:0:40}」不是 main 的祖先"; return 1; }
  grep -q '^# tasks' <<<"$t" || { echo "缺 # tasks（檔案可能被截斷）"; return 1; }
  [ -n "$(cut_field "$t" time)" ] && ts=$(date -d "$(cut_field "$t" time)" +%s 2>/dev/null) || { echo "# time 缺少或無法解析"; return 1; }
  [ "$ts" -le $(( $(date +%s) + 60 )) ] || { echo "# time 晚於現在"; return 1; }
  grep -qx '# source \(release\.sh\|migrate\)' <<<"$t" || { echo "# source 不合格"; return 1; }; }
cut_invalid() { local f; f=$(cut_file "$1"); [ -e "$f" ] || return 1; cut_check "$1" "$(cat "$f" 2>/dev/null)" >/dev/null && return 1; cut_check "$1" "$(cat "$f" 2>/dev/null)"; return 0; }
# legacy_open：舊算法（只看 tag）的開放線版號
legacy_open() { local maxv=0.0.0 v p MA MI
  for v in $(git -C $ROOT tag -l 'v*' | grep -oP '^v\K\d+\.\d+\.\d+'); do vgt "$v" "$maxv" && maxv=$v; done
  p=$(plan_field 版號 | grep -oP '^v?\K[0-9]+\.[0-9]+\.0\b'); [ -n "$p" ] && vgt "$p" "$maxv" && { echo "$p"; return; }
  IFS=. read -r MA MI _ <<<"$maxv"; echo "$MA.$((MI+1)).0"; }
# cut_migratable <X.Y.Z>：0＝可遷移；1＝不適用；2＝殘留分支但不在白名單
cut_migratable() {
  local v=$1
  [ -e "$(cut_file "$v")" ] && return 1
  git -C $ROOT rev-parse -q --verify "refs/heads/release/v$v" >/dev/null || return 1
  [ -z "$(git -C $ROOT tag -l "v$v-rc.*")" ] || return 1
  git -C $ROOT rev-parse -q --verify "refs/tags/v$v" >/dev/null && return 1
  is_hotfix "$v" && return 1
  [[ $v =~ ^[0-9]+\.[0-9]+\.0$ ]] && [ "$v" = "$(legacy_open)" ] || return 2
  grep -qsF "出版 v$v-rc.1（開放線切分支" "$LOG" "$COORD/release-last-v$v.log" "$COORD/release-last.log" && return 0
  [ -e "$HANDOFF_DIR/RELEASE-fail-v$v-rc.1-triage.md" ] || [ -e "$HANDOFF_DIR/archive/RELEASE-fail-v$v-rc.1-triage.md" ] && return 0
  return 2; }
# open_line_tasks <X.Y.Z> <切點 commit>
open_line_tasks() {
  local v=$1 c=$2 ab others lf fx
  ab=$(plan_field 放棄 | grep -oP '\d+\.\d+\.\d+')
  others=$(for x in $( { git -C $ROOT tag -l 'v*-rc.*' | grep -oP '^v\K\d+\.\d+\.\d+(?=-rc\.\d+$)'
                          for f in "$CUTD"/v*.txt; do [ -f "$f" ] && basename "$f" .txt | grep -oP '^v\K\d+\.\d+\.\d+$'; done; } | sort -uV); do
             [ "$x" = "$v" ] && continue; git -C $ROOT rev-parse -q --verify "refs/tags/v$x" >/dev/null && continue
             is_hotfix "$x" && continue; grep -qxF "$x" <<<"$ab" && continue
             grep -hoP '^- 任務：\K.*' "$ROOT"/docs/releases/v$x-rc.*.md 2>/dev/null; cut_tasks "$x" 2>/dev/null
           done | grep -oP "$TASK_RE" | sort -u)
  lf=$(latest_mainline_final); fx=$(final_excluded "$lf")
  batch_merges | awk '$2=="task" {print $1, $3}' \
    | awk 'FILENAME==ARGV[1] {m[$1]=1; next} ($1 in m)' <(_replay "$c" | cut -d' ' -f1) - \
    | awk -v fx=" $fx " 'FILENAME==ARGV[1] {s[$1]=1; next} !($1 in s) || index(fx, " " $2 " ") {print $2}' <( [ -n "$lf" ] && tag_merges "v$lf"; true) - \
    | sort -u | comm -23 - <(printf '%s\n' $others $(shipped_tasks) $(plan_all Hotfix | grep -oP "$TASK_RE") | sort -u) | grep -xF -f <(backlog_ids) | paste -sd' '; }
# final_excluded <X.Y.Z>：該正式版（打成正式版的那個 rc）報告的排除／凍結排除任務＝未出貨（合併可能仍在其合併清單裡，以非標準 revert 拿掉）
final_excluded() { local r; [ -n "$1" ] || return 0; r=$(git -C $ROOT tag -l "v$1-rc.*" | sort -V | tail -1); [ -n "$r" ] || return 0
  grep -oP '^- (排除|凍結排除)：\K.*' "$ROOT/docs/releases/$r.md" 2>/dev/null | sed -E 's/（.*$//' | grep -oP "$TASK_RE" | sort -u | paste -sd' '; }
# shipped_tasks：已出貨任務＝各主線正式版（打成正式版的那個 rc）報告「- 任務：」列出的任務，扣除最新主線正式版排除的任務。
#   與 release.sh 的 SHIPPED 同義（任務層級）：已出貨任務在正式版之後的修正屬修補（PRIOR），不是本線任務。
shipped_tasks() { local f r all
  all=$(for f in $(git -C $ROOT tag -l 'v*' | grep -oP '^v\K\d+\.\d+\.\d+$'); do is_hotfix "$f" && continue
          r=$(git -C $ROOT tag -l "v$f-rc.*" | sort -V | tail -1); [ -n "$r" ] && grep -oP '^- 任務：\K.*' "$ROOT/docs/releases/$r.md" 2>/dev/null | sed -E 's/（.*$//'; done)
  comm -23 <(grep -oP "$TASK_RE" <<<"$all" | sort -u) <(final_excluded "$(latest_mainline_final)" | tr ' ' '\n' | grep . | sort -u); }
_cut_text() { # <X.Y.Z> <main commit> <source> <time ISO> <tasks…>
  local v=$1 c=$2 s=$3 t=$4; shift 4
  printf '# cut v%s\n# main %s\n# time %s\n# source %s\n# tasks %s\n' "$v" "$c" "$t" "$s" "$*"; }
# _cut_store <X.Y.Z> <紀錄全文>：暫存檔→驗證→ln 原子換入（既有檔不覆寫）；失敗印原因
_cut_store() {
  local v=$1 t=$2 f tmp why; f=$(cut_file "$v"); tmp=$f.tmp.$$
  [ -n "${RELEASE_WRITER:-}" ] || { echo "非寫入模式"; return 1; }
  why=$(cut_check "$v" "$t") || { echo "內容無效：$why"; return 1; }
  mkdir -p "$CUTD" && printf '%s\n' "$t" > "$tmp" || { rm -f "$tmp"; echo "無法寫暫存檔 $tmp"; return 1; }
  ln "$tmp" "$f" 2>/dev/null || { rm -f "$tmp"; echo "$f 已存在"; return 1; }
  rm -f "$tmp"
  why=$(cut_check "$v" "$(cat "$f")") || { echo "寫入後重讀無效：$why"; return 1; }
  unset "_CUTC[$v]"; return 0; }
# cut_record <X.Y.Z>：印切點紀錄（有效的檔案、或白名單遷移推算；RELEASE_WRITER 時把遷移結果寫檔）；沒有或無效 → return 1
cut_record() {
  local v=$1 f out mb tm r
  [ -n "${_CUTC[$v]+x}" ] && { [ -n "${_CUTC[$v]}" ] || return 1; printf '%s\n' "${_CUTC[$v]}"; return 0; }
  f=$(cut_file "$v")
  if [ -e "$f" ]; then out=$(cat "$f" 2>/dev/null); cut_check "$v" "$out" >/dev/null || { _CUTC[$v]=""; return 1; }
  else
    cut_migratable "$v"; r=$?
    if [ $r = 0 ] && mb=$(git -C $ROOT merge-base "refs/heads/release/v$v" main 2>/dev/null); then
      tm=$(git -C $ROOT log -g --date=unix --format=%gd "refs/heads/release/v$v" 2>/dev/null | tail -1 | grep -oP '@\{\K\d+(?=\})')
      tm=$( { [ -n "$tm" ] && date -d "@$tm" -Iseconds; } || git -C $ROOT log -1 --format=%cI "refs/heads/release/v$v")
      out=$(_cut_text "$v" "$mb" migrate "$tm" $(open_line_tasks "$v" "$mb"))
      cut_check "$v" "$out" >/dev/null || { _CUTC[$v]=""; return 1; }
      if [ -n "${RELEASE_WRITER:-}" ]; then
        if why=$(_cut_store "$v" "$out"); then log release "切點紀錄遷移 v$v：release/v$v 與 main 的 merge-base ${mb:0:7}（沒有 rc tag、沒有紀錄 → 視為已凍結）"
        else log release "切點紀錄遷移 v$v 失敗：$why"; fi; fi
    else
      if [ $r = 2 ] && [ -n "${RELEASE_WRITER:-}" ] && [ ! -e "$CUTD/.skip-v$v" ]; then mkdir -p "$CUTD" && : > "$CUTD/.skip-v$v"
        log release "release/v$v 殘留分支不遷移（不是舊算法的開放線版號 v$(legacy_open)，或沒有開放線切分支的紀錄）；不視為凍結線"; fi
      _CUTC[$v]=""; return 1; fi
  fi
  _CUTC[$v]=$out; printf '%s\n' "$out"; }
cut_main()     { local r; r=$(cut_record "$1") || return 1; cut_field "$r" main; }
# cut_manifest：切點 main commit 含的合併（重算；承載＝合併本身）
cut_manifest() { local c; c=$(cut_main "$1") || return 1; _replay "$c"; }
# cut_tasks：紀錄的 # tasks 與切點實際含有的任務批次合併取交集
cut_tasks() {
  local r c; r=$(cut_record "$1") || return 1; c=$(cut_field "$r" main)
  comm -12 <(cut_field "$r" tasks | grep -oP "$TASK_RE" | sort -u) \
           <(batch_merges | awk '$2=="task" {print $1, $3}' | awk 'FILENAME==ARGV[1] {m[$1]=1; next} ($1 in m) {print $2}' <(_replay "$c" | cut -d' ' -f1) - | sort -u) | paste -sd' '; }
# cut_versions：有效切點紀錄（或白名單遷移）的版號
cut_versions() {
  local v
  while read -r v; do cut_record "$v" >/dev/null && echo "$v"; done < <(
    { for f in "$CUTD"/v*.txt; do [ -f "$f" ] && basename "$f" .txt | grep -oP '^v\K\d+\.\d+\.0$'; done
      git -C $ROOT for-each-ref --format='%(refname:short)' 'refs/heads/release/v*' | grep -oP '^release/v\K\d+\.\d+\.0$'; } 2>/dev/null | sort -uV); }
# write_cut <X.Y.Z> <main commit>：release.sh 切開放線 release 分支前寫入；失敗印原因
write_cut() { local v=$1 c=$2; _cut_store "$v" "$(_cut_text "$v" "$c" release.sh "$(date -Iseconds)" $(open_line_tasks "$v" "$c"))"; }
# known_versions：所有既有版號（tag＋切點紀錄）——開放線版號與計畫版號要大於它們
known_versions() { { git -C $ROOT tag -l 'v*' | grep -oP '^v\K\d+\.\d+\.\d+'; cut_versions; } | sort -uV; }

# ── 切點：main 上最新一個 release 切點（各 rc／正式版 tag 與 main 的 merge-base、有效切點紀錄檔的 main commit 中最新者）───────────
#   推進器每輪呼叫：只讀現成的切點紀錄檔（不做遷移推算）
release_cut() {
  local t b best="" bn=-1 n f v
  for b in $(for t in $(git -C $ROOT for-each-ref --sort=-creatordate --count=20 --format='%(refname:short)' 'refs/tags/v*'); do git -C $ROOT merge-base "$t^{commit}" main 2>/dev/null; done
             for f in "$CUTD"/v*.txt; do [ -f "$f" ] || continue; v=$(basename "$f" .txt); v=${v#v}; cut_check "$v" "$(cat "$f")" >/dev/null && cut_field "$(cat "$f")" main; done); do
    n=$(git -C $ROOT rev-list --count "$b"); [ "$n" -gt "$bn" ] && { best=$b; bn=$n; }
  done; echo "$best"; }

# ── backport 登記（backport-register.sh 寫入；release.sh 只採用已封存且 head 相符的）──────────────
# 格式：<分支> <鍵（TaskID 或 main 合併 sha12）> <版號> <head|-> <登記時 main> <flags|->
bp_entry() { awk -v b="$1" '$1==b' "$BPREG" 2>/dev/null | tail -1; }
SENSITIVE_RE='^(scripts/|\.claude/|\.github/)|(^|/)build\.rs$|(^|/)Cargo\.lock$'

# 下一版規劃（使用者 2026-12-08：「新增推進器規則『正式版後規劃下一版』」「有 rc 的時候，就可以規畫新版本了」）
# 開放線 vX.Y.Z（尚未切 rc；上一條線第一次切 rc 即凍結）一出現，推進器規則 1e 建 handoff/RELEASE-PLAN-vX.Y.Z-pm.md 並推 PM；
# PM 在 Reply 區寫 `**規劃完成：**` 後，release.sh 才為該版切 rc.1（待正式線與 hotfix 不受影響）。
plan_review_file() { echo "$HANDOFF_DIR/RELEASE-PLAN-v$1-pm.md"; }
plan_review_done() { # <X.Y.Z>：規劃單最後一個 ## Reply 區（``` 區塊與 > 引用以外）有 **規劃完成：** 行
  local f; f=$(plan_review_file "$1"); [ -f "$f" ] || return 1
  awk '/^## Reply/{r=1; ok=0; next} r && /^```/{fe=!fe; next} r && !fe && !/^[[:space:]]*>/ && /^[[:space:]]*(- )?\*\*規劃完成(：|:)\*\*/{ok=1} END{exit !ok}' "$f"
}

# 推進器規則 1f 凍結上限（使用者 2026-12-09；起因 v0.2.0 FIX-LOOP：凍結線修正一再 cherry-pick 衝突，rc.1 卡十多小時）：
#   待正式線（release.sh --lines 的 LINE … mainline）滿足任一條件 → 每條線每個條件只推 PM 一次：
#     rc1 ：已凍結（切點紀錄 # time）超過 FREEZE_MAX_S（預設 86400＝24 小時）仍 rc1=pending
#     bp  ：已登記的 backport 分支（$BPREG，不分是否封存）≥ FREEZE_MAX_BP（預設 3）
#   狀態＝push 的 key 檔 $COORD/.pump/freeze-<條件>-v<X.Y.Z>（冷卻 FREEZE_ONCE_S 約 10 年＝只推一次；PM 忙碌時不推、不記，下輪再試）。
#   訊息依 main 的 CI build-test：ci-result.sh --sha main --timeout 0 --require ''（只看 build-test）最後一行 CI PASS → 建議
#     release-plan.sh --abandon <X.Y.Z> 後由 release.sh 從 main 重切新線；否則（FAIL／PENDING／ERROR）→ 先修 main 再考慮放棄重切。
#   放在 lib-release.sh（用 cut_record／cut_field／BPREG；lib-roles.sh source 時不得有 date -d，smoke Q9）；需要呼叫端的 push。觸發事件：同規則 1e（release refs、handoff 寫入）；備援：推進器 600 秒定時。
freeze_limit_pump() {   # <release.sh --lines 輸出> <PM pane>
  local rl=$1 pm=$2 v r ts n cond key ci why now; now=$(date +%s)
  mkdir -p "$COORD/.pump"
  while read -r v; do
    [ -n "$v" ] || continue
    for cond in rc1 bp; do
      key=freeze-$cond-v${v//./_}; [ -f "$COORD/.pump/$key" ] && continue   # push 的 key 檔名把 . 換成 _
      case $cond in
        rc1) grep -qP "^LINE ${v//./\\.} mainline .*\brc1=pending\b" <<<"$rl" || continue
             r=$(cut_record "$v" 2>/dev/null) || continue
             ts=$(date -d "$(cut_field "$r" time)" +%s 2>/dev/null) || continue
             [ $(( now - ts )) -ge "${FREEZE_MAX_S:-86400}" ] || continue
             why="凍結 $(( (now - ts) / 3600 )) 小時（切點 $(cut_field "$r" time)）仍沒有成功的 rc.1" ;;
        bp)  n=$(awk -v v="$v" '!/^#/ && NF>=6 && $3==v && !b[$1]++ {n++} END {print n+0}' "$BPREG" 2>/dev/null)
             [ "${n:-0}" -ge "${FREEZE_MAX_BP:-3}" ] || continue
             why="已登記 $n 個 backport 分支（$(awk -v v="$v" '!/^#/ && NF>=6 && $3==v && !s[$1]++ {printf "%s ", $1}' "$BPREG")）" ;;
      esac
      is_idle "$pm" || continue
      ci=$(timeout 120 bash "$ROOT/scripts/ci-result.sh" --sha main --timeout 0 --require '' 2>/dev/null </dev/null | tail -1)
      if [[ $ci == "CI PASS"* ]]; then
        push "$key" "${FREEZE_ONCE_S:-315360000}" "$pm" "推進器（事實核對，規則 1f 凍結上限）：待正式線 v$v $why。main 的 CI build-test 成功（$ci），建議放棄本線、從 main 重切：Bash \`bash $ROOT/scripts/release-plan.sh --abandon $v\`（任務歸下一條較新的待正式線，沒有就回開放線，release.sh 下一輪從 main 切新線），並在 $ROOT/docs/releases/next.md 記理由；不放棄就在 Reply 寫明繼續修本線的理由與期限。$NS"
      else
        push "$key" "${FREEZE_ONCE_S:-315360000}" "$pm" "推進器（事實核對，規則 1f 凍結上限）：待正式線 v$v $why。main 的 CI build-test 目前不是成功（${ci:-ci-result.sh 沒有輸出}），從 main 重切也出不了版：先請 lead 修好 main（交接單寫明 CI run），main 綠了再評估 \`bash $ROOT/scripts/release-plan.sh --abandon $v\` 重切。$NS"
      fi
      [ -f "$COORD/.pump/$key" ] && log pump "凍結上限 v$v（$cond）→ PM：$why；main CI：${ci:-無輸出}"
    done
  done < <(grep -oP '^LINE \K[0-9]+\.[0-9]+\.[0-9]+(?= mainline )' <<<"$rl")
}
