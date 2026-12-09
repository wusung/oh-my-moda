#!/usr/bin/env bash
# 非批次 PR 流程（pr-open.sh／pr-approve.sh／pr-land.sh／push-remote.sh --branch pr/／lib-roles.sh pr_path_class・pr_land_actions・pr_land_pump）沙盒測試。
#   假 repo（被測腳本複製後改指向它）＋本機 bare repo 當 origin＋有狀態的假 gh（PR 存在 $L/gh/pr-<n>.json；OPEN PR 的 head 取 origin 分支現值；
#   pr merge 在 bare repo 建真的 merge commit、檢查 --match-head-commit；可模擬 squash、合併當下被推新 commit、合併後 index.lock、gh 斷線）
#   ＋假 ci-result.sh（驗參數：--baseline 必須＝merge-base origin/main <head>；結果依 commit 個別設定，沒設定＝PENDING）＋假 gitleaks（stdin 含 LEAKME＝命中）／herdr。
# 覆蓋：開 PR／重推更新／pr-open 拒絕（slug、moda、crates、說明檔範圍外／過大、gitleaks 命中／沒有 gitleaks）；核准（未登記、head 變動失效、登記後 READY、REQUIRES-USER）；
#       CI（PENDING、ERROR、NEWFAIL＋快取＋通知一次、job skipped／不存在、run commit≠head）；head 在 CI 判定或合併當下變動；fork／batch-*／非 pr/／base≠main／
#       CLOSED／不存在；mergeable；含空白路徑的重疊；本機 main 與 PR 衝突（合併前擋下）；合併（先推本機 main、merge commit、ff、刪遠端分支、保留他人暫存檔、清通知）；
#       冪等；SYNC-FAIL（squash、index.lock、主 tree 擋住、寫標記失敗、衝突）；分岔自動同步 commit（S11b、S27）；合併前 index.lock → WAIT（S06）；pr-open 先推 main（S26）；同步期間 main 再前進 → 重算（S28）；--scan（FAIL 通知、暫時性錯誤連續 3 輪才通知、SYNC 列表）；
#       推進器規則 10d 接線（節流、只推已核准、SYNC-FAIL 3 次上報）；e2e S11（合併後寫標記前被 kill → --scan 仍列 SYNC、MERGED 兜底）；SAFE：真 repo 與真 HOME 的相關狀態前後相同。
# 用法：bash scripts/tests/pr-flow-test.sh     相依：bash、git（≥2.38）、jq、coreutils、flock、GNU grep -P
# 最後一行：E2E PASS <n> | E2E FAIL <失敗數>/<總數>；exit 0／1；前置中止 exit 2
set -u
SRC=$(cd "$(dirname "$0")/../.." && pwd)
REAL=/home/ubuntu/Workspace/oh-my-moda; REALHOME=$HOME
safe_snap() { { git -C "$REAL" for-each-ref --format='%(refname) %(objectname)' refs/heads/pr/ 2>/dev/null
  ls -la "$REALHOME/.local/state/oh-my-moda/pr-approved" /home/ubuntu/.local/state/oh-my-moda/pr-approved 2>/dev/null
  ls -la "$REAL/docs/coordination/.pr-land-sync" "$REAL/docs/coordination/.pr-land-cache" 2>/dev/null
  ls "$REAL/docs/coordination" 2>/dev/null | grep -E '^\.pr-land-(notified|err)'; } | md5sum; }
SAFE0=$(safe_snap)
T=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/ommd-pr-flow-test.XXXXXX") || exit 2
OUTSIDE=$(mktemp /dev/shm/ommd-pr-flow-body.XXXXXX 2>/dev/null || mktemp /var/tmp/ommd-pr-flow-body.XXXXXX) || exit 2
trap 'export HOME=$REALHOME; rm -rf "$T" "$OUTSIDE"' EXIT
export HOME=$T/home GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=$T/home/.gitconfig
mkdir -p "$HOME"; printf '[user]\n\tname = t\n\temail = t@example.invalid\n[init]\n\tdefaultBranch = main\n' > "$GIT_CONFIG_GLOBAL"
unset ANTHROPIC_BASE_URL OMMD_BASE_URL OMMD_PR_PUSH
for t in git jq flock timeout setsid pkill; do command -v "$t" >/dev/null || { echo "ABORT 缺少 $t"; exit 2; }; done
R=$T/repo; O=$T/origin.git; FB=$T/bin; L=$T/log; W=$R-wt; mkdir -p "$R/scripts" "$FB" "$L/gh" "$L/ci" "$W"
APD=/home/ubuntu/.local/state/oh-my-moda/pr-approved; AP=$T/approved   # 核准登記目錄寫死絕對路徑（不從 $HOME 推）：沙盒改指向 $AP
for s in pr-open.sh pr-approve.sh pr-land.sh push-remote.sh lib-roles.sh lib-batch.sh; do sed "s#$REAL#$R#g; s#$APD#$AP#g" "$SRC/scripts/$s" > "$R/scripts/$s"; done
grep -q "$REAL\|$APD" "$R"/scripts/*.sh && { echo "ABORT 複製的腳本仍指向真 repo／真核准登記目錄"; exit 2; }
cat > "$R/scripts/ci-result.sh" <<EOF
#!/usr/bin/env bash
# 假 ci-result.sh：驗參數；判定的 commit＝當下 PR head（或 ci.sha）；結果由 $L/ci/<commit>（第 1 行 exit、第 2 行結果、第 3 行 run id）決定，沒有＝PENDING
echo "\$*" >> "$L/ci.args"
[ "\$1 \$3 \$5 \$7 \$8" = "--pr --timeout --baseline --require scripts-e2e,lint" ] && [ \$# -eq 8 ] || { echo "CI ERROR 假 ci-result：參數不符：\$*"; exit 3; }
sha=\$(cat "$L/ci.sha" 2>/dev/null) || sha=\$(gh pr view "\$2" --json headRefOid -q .headRefOid)
[ "\$6" = "\$(git -C "$R" merge-base refs/remotes/origin/main "\$sha")" ] || { echo "CI ERROR 假 ci-result：--baseline \$6 不是 merge-base origin/main \$sha"; exit 3; }
[ -f "$L/ci.advance" ] && { bash "$L/ci.advance"; rm -f "$L/ci.advance"; }
f="$L/ci/\$sha"; [ -f "\$f" ] || { echo "CI PENDING 無 run（commit \${sha:0:12}）"; exit 2; }
echo "RUN \$(sed -n 3p "\$f" | grep . || echo 99) commit=\$sha"; sed -n 2p "\$f"; exit "\$(sed -n 1p "\$f")"
EOF
git init -q --bare "$O"
g() { git -C "$R" "$@"; }
og() { git --git-dir="$O" "$@"; }
mkdir -p "$R/docs/coordination" "$R/handoff" "$R/oh-my-moda/crates/x/src" "$R/tools"
printf 'docs/coordination/\n' > "$R/.gitignore"; echo 'fn main(){}' > "$R/oh-my-moda/crates/x/src/main.rs"
echo base > "$R/scripts/foo.sh"; echo base > "$R/scripts/conf.sh"; echo base > "$R/scripts/release.sh"
g init -q; g add -A; g commit -qm base; g remote add origin "$O"; g push -q origin main 2>/dev/null; g fetch -q origin
cat > "$FB/gh" <<EOF
#!/usr/bin/env bash
L="$L"; O="$O"; S="$L/gh"; R="$R"
echo "gh \$*" >> "\$L/gh.log"
[ -f "\$L/gh-down" ] && { echo "connection refused" >&2; exit 1; }
cur() { local f=\$S/pr-\$1.json j h; [ -f "\$f" ] || return 1; j=\$(cat "\$f")
  if [ "\$(jq -r .state <<<"\$j")" = OPEN ] && [ "\$(jq -r .isCrossRepository <<<"\$j")" = false ] \\
     && h=\$(git --git-dir="\$O" rev-parse -q --verify "refs/heads/\$(jq -r .headRefName <<<"\$j")"); then j=\$(jq -c --arg h "\$h" '.headRefOid=\$h' <<<"\$j"); fi
  echo "\$j"; }
opt() { local k=\$1; shift; while [ \$# -gt 0 ]; do [ "\$1" = "\$k" ] && { echo "\$2"; return 0; }; shift; done; return 1; }
upd() { jq -c "\$2" "\$S/pr-\$1.json" > "\$S/t" && mv "\$S/t" "\$S/pr-\$1.json"; }
case "\$1 \$2" in
  "auth status") exit 0 ;;
  "repo view") echo me/repo ;;
  "pr view") j=\$(cur "\$3") || { echo "no pull requests found for branch \"\$3\"" >&2; exit 1; }
    if e=\$(opt -q "\$@"); then jq -r "\$e" <<<"\$j"; else echo "\$j"; fi ;;
  "pr list") h=\$(opt --head "\$@"); s=\$(opt --state "\$@" | tr a-z A-Z); for f in "\$S"/pr-*.json; do [ -f "\$f" ] && cur "\$(jq -r .number "\$f")"; done \\
    | jq -sc --arg h "\$h" --arg s "\${s:-OPEN}" '[.[]|select(.state==\$s)|select(\$h=="" or .headRefName==\$h)]' ;;
  "pr create") n=\$(cat "\$S/next" 2>/dev/null || echo 1); echo \$((n+1)) > "\$S/next"; br=\$(opt --head "\$@"); cp "\$(opt --body-file "\$@")" "\$L/body-\$n"
    jq -nc --argjson n "\$n" --arg br "\$br" --arg t "\$(opt --title "\$@")" --arg b "\$(opt --base "\$@")" \\
      '{number:\$n,state:"OPEN",baseRefName:\$b,headRefName:\$br,headRefOid:"",isCrossRepository:false,mergeable:"MERGEABLE",mergeCommit:null,title:\$t,url:"https://github.com/me/repo/pull/\(\$n)"}' > "\$S/pr-\$n.json"
    echo "https://github.com/me/repo/pull/\$n" ;;
  "pr edit") cp "\$(opt --body-file "\$@")" "\$L/body-\$3"; upd "\$3" ".title=\"\$(opt --title "\$@")\"" ;;
  "pr merge") [ -f "\$L/advance-on-merge" ] && { bash "\$L/advance-on-merge"; rm -f "\$L/advance-on-merge"; }
    j=\$(cur "\$3") || exit 1; [ "\$(jq -r .state <<<"\$j")" = OPEN ] || { echo "not open" >&2; exit 1; }
    h=\$(jq -r .headRefOid <<<"\$j"); br=\$(jq -r .headRefName <<<"\$j")
    if mh=\$(opt --match-head-commit "\$@") && [ "\$mh" != "\$h" ]; then echo "Head branch was modified. Review and try the merge again." >&2; exit 1; fi
    t=\$(git --git-dir="\$O" merge-tree --write-tree main "\$h" | head -1) || { echo "merge conflict" >&2; exit 1; }
    if [ -f "\$L/merge-squash" ]; then m=\$(git --git-dir="\$O" commit-tree "\$t" -p main -m "squash #\$3")
    else m=\$(git --git-dir="\$O" commit-tree "\$t" -p main -p "\$h" -m "Merge pull request #\$3 from me/\$br"); fi
    git --git-dir="\$O" update-ref refs/heads/main "\$m"; upd "\$3" ".state=\"MERGED\"|.headRefOid=\"\$h\"|.mergeCommit={oid:\"\$m\"}"
    [ -f "\$L/after-merge" ] && { mv "\$L/after-merge" "\$L/after-merge.run"; bash "\$L/after-merge.run"; }
    [ -f "\$L/lock-on-merge" ] && { touch "\$R/.git/index.lock"; rm -f "\$L/lock-on-merge"; }
    [ -f "\$L/kill-after-merge" ] && { rm -f "\$L/kill-after-merge"; pkill -9 -f "scripts/pr-land.sh \$3\$"; } ;;
  "api -X") p=\$4; case "\$p" in repos/me/repo/git/refs/heads/pr/*) git --git-dir="\$O" update-ref -d "refs/\${p#repos/me/repo/git/refs/}" ;; *) exit 1 ;; esac ;;
  "api repos/me/repo/actions/runs/"*) id=\${2#repos/me/repo/actions/runs/}; id=\${id%%/*}
    if [ -f "\$L/jobs-\$id.json" ]; then cat "\$L/jobs-\$id.json"
    else echo '{"jobs":[{"name":"build-test","status":"completed","conclusion":"failure"},{"name":"scripts-e2e","status":"completed","conclusion":"success"},{"name":"lint","status":"completed","conclusion":"success"}]}'; fi ;;
  *) exit 1 ;;
esac
EOF
REALGIT=$(command -v git)   # git 包裝：只在 $L/ct-on 存在時記錄 pr-land.sh 的 commit-tree 次數，ct-hook 在第一次 commit-tree 之後、ff 之前執行一次（e2e S28）
cat > "$FB/git" <<EOF
#!/usr/bin/env bash
if [ "\${1:-}" = commit-tree ] && [ -f "$L/ct-on" ]; then
  out=\$("$REALGIT" "\$@") || exit \$?
  echo commit-tree >> "$L/ct.log"
  [ -f "$L/ct-hook" ] && { mv "$L/ct-hook" "$L/ct-hook.run"; bash "$L/ct-hook.run"; }
  printf '%s\n' "\$out"; exit 0
fi
exec "$REALGIT" "\$@"
EOF
cat > "$FB/gitleaks" <<'EOF'
#!/usr/bin/env bash
[ "${1:-}" = stdin ] && { grep -q LEAKME && exit 1; exit 0; }
exit 0
EOF
printf '#!/usr/bin/env bash\necho "herdr $*" >> "%s/herdr.log"\n' "$L" > "$FB/herdr"
chmod +x "$FB"/*; export PATH=$FB:$PATH
git -C "$R" merge-tree --write-tree HEAD HEAD >/dev/null 2>&1 || { echo "ABORT git 不支援 merge-tree --write-tree（需 ≥2.38）"; exit 2; }

NP=0; NF=0; FAILS=(); OUT=""; RC=0
ok() { local n=$1; shift; if "$@"; then NP=$((NP+1)); echo "  PASS $n"; else NF=$((NF+1)); FAILS+=("$n"); echo "  FAIL $n"; tail -5 <<<"$OUT" | sed 's/^/      | /'; fi; }
last() { [[ $(tail -1 <<<"$OUT") =~ $1 ]]; }
has() { grep -qF -- "$1" <<<"$OUT"; }
open_() { OUT=$(bash "$R/scripts/pr-open.sh" "$@" 2>&1); RC=$?; }
approve() { OUT=$(bash "$R/scripts/pr-approve.sh" "$@" 2>&1); RC=$?; }
land() { OUT=$(bash "$R/scripts/pr-land.sh" "$@" 2>&1); RC=$?; }
cires() { printf '%s\n%s\n%s\n' "$2" "$3" "${4:-99}" > "$L/ci/$1"; }   # <commit> <exit> <結果行> [run id]
rhead() { og rev-parse -q --verify "refs/heads/$1"; }
omain() { og rev-parse main; }
merges() { grep -c "^gh pr merge ${1:-}" "$L/gh.log" 2>/dev/null || true; }
cicalls() { grep -c "^--pr $1 " "$L/ci.args" 2>/dev/null || true; }
coordn() { grep -c 'agent prompt wD:p12' "$L/herdr.log" 2>/dev/null || true; }
mkpr() { # <分支> <檔> <內容>：拋棄式 worktree 建 pr/ 分支並 commit
  local w=$T/wt-${1//\//_}; [ -d "$w" ] || g worktree add -q -b "$1" "$w" main
  mkdir -p "$(dirname "$w/$2")"; echo "$3" > "$w/$2"; git -C "$w" add -A; git -C "$w" commit -qm "$1: $2"; }
fakepr() { jq -nc --argjson n "$1" "$2"' + {number:$n,url:"https://github.com/me/repo/pull/\($n)"}' > "$L/gh/pr-$1.json"; }
prset() { jq -c "$2" "$L/gh/pr-$1.json" > "$L/t" && mv "$L/t" "$L/gh/pr-$1.json"; }
lcommit() { echo "# $2" > "$R/$1"; g add -- "$1"; g commit -qm "handoff: $2（pump 規則 11）" -- "$1"; }   # <檔> <內容>：模擬規則 11 自動提交
BODY=$W/body.md; echo "改 scripts/foo.sh" > "$BODY"
OKCI="CI NOREGRESS run=99 base=98 known=3"

echo "== 1 pr-open：開 PR"
mkpr pr/fix-a scripts/foo.sh v1
open_ pr/fix-a "fix a" "$BODY"; ok "PR OPEN #1 <url> <head>" last "^PR OPEN #1 https://github.com/me/repo/pull/1 $(g rev-parse pr/fix-a)$"
ok "提示下一步 pr-approve.sh" has "scripts/pr-approve.sh 1 "
ok "遠端 pr/fix-a＝本機" [ "$(rhead pr/fix-a)" = "$(g rev-parse pr/fix-a)" ]
ok "gh pr create --base main --head pr/fix-a" grep -q '^gh pr create --base main --head pr/fix-a ' "$L/gh.log"
ok "說明結尾附 Generated with Claude Code" bash -c "tail -1 '$L/body-1' | grep -qF '🤖 Generated with [Claude Code](https://claude.com/claude-code)'"

echo "== 2 重推更新：沿用同一 PR（edit，不重開）"
mkpr pr/fix-a scripts/foo.sh v2; : > "$L/gh.log"
open_ pr/fix-a "fix a v2" "$BODY"; ok "PR OPEN #1（同一號）" last "^PR OPEN #1 .* $(g rev-parse pr/fix-a)$"
ok "呼叫 gh pr edit 1、沒有 create" bash -c "grep -q '^gh pr edit 1 ' '$L/gh.log' && ! grep -q '^gh pr create' '$L/gh.log'"
ok "遠端前進到新 head" [ "$(rhead pr/fix-a)" = "$(g rev-parse pr/fix-a)" ]
ok "Generated 行不重複" [ "$(grep -c 'Generated with \[Claude Code\]' "$L/body-1")" = 1 ]

echo "== 3 pr-open 拒絕"
open_ pr/A "x" "$BODY"; ok "拒絕 pr/A" last '^PR FAIL 分支名須為 pr/<slug>'
open_ main "x" "$BODY"; ok "拒絕 main" last '^PR FAIL 分支名須為 pr/<slug>'
OUT=$(ANTHROPIC_BASE_URL=http://127.0.0.1:4000 bash "$R/scripts/pr-open.sh" pr/fix-a "x" "$BODY" 2>&1); ok "moda 工作階段拒絕" last '^PR FAIL pr-open.sh 只由 coordinator 執行'
mkpr pr/code oh-my-moda/crates/x/src/main.rs 'fn main(){println!();}'
open_ pr/code "code" "$BODY"; ok "動 crates 拒絕" last '^PR FAIL pr/code 動到程式碼'
ok "動 crates：沒推上遠端" bash -c "! git --git-dir='$O' rev-parse -q --verify refs/heads/pr/code"
echo x > "$OUTSIDE"; open_ pr/fix-a "x" "$OUTSIDE"; ok "說明檔在範圍外 → 拒絕" last "^PR FAIL 說明檔須在 /tmp/claude-$(id -u)/ 或 .*-wt/ 底下"
ln -sf "$OUTSIDE" "$W/link.md"; open_ pr/fix-a "x" "$W/link.md"; ok "符號連結指到範圍外 → 拒絕（realpath）" last '^PR FAIL 說明檔須在'
head -c 70000 /dev/zero | tr '\0' a > "$W/big.md"; open_ pr/fix-a "x" "$W/big.md"; ok "說明檔超過 64KB → 拒絕" last '^PR FAIL 說明檔超過 64KB'
echo "token LEAKME" > "$W/leak.md"; open_ pr/fix-a "x" "$W/leak.md"; ok "gitleaks 命中說明 → 拒絕" last '^PR FAIL gitleaks 在標題或說明發現疑似憑證'
open_ pr/fix-a "title LEAKME" "$BODY"; ok "gitleaks 命中標題 → 拒絕" last '^PR FAIL gitleaks'
mv "$FB/gitleaks" "$FB/gitleaks.off"; OUT=$(PATH=$FB:/usr/bin:/bin bash "$R/scripts/pr-open.sh" pr/fix-a "x" "$BODY" 2>&1); mv "$FB/gitleaks.off" "$FB/gitleaks"
ok "沒有 gitleaks → 拒絕" last '^PR FAIL 沒有 gitleaks'
ok "以上拒絕都沒有再呼叫 gh pr create／edit" bash -c "[ \$(grep -cE '^gh pr (create|edit)' '$L/gh.log') = 1 ]"

H1=$(g rev-parse pr/fix-a); M0=$(omain)
echo "== 4 核准：未登記 → WAIT、登記後 READY、head 變動後失效"
cires "$H1" 0 "$OKCI"
land --check 1; ok "未登記 → PR WAIT #1 未核准" last '^PR WAIT #1 未核准（沒有登記'
OUT=$(ANTHROPIC_BASE_URL=http://127.0.0.1:4000 bash "$R/scripts/pr-approve.sh" 1 "ok" 2>&1); ok "pr-approve：moda 工作階段拒絕" last '^PR FAIL pr-approve.sh 只由 coordinator 執行'
approve 1 "審查 OK"; ok "PR APPROVED #1 <head>" last "^PR APPROVED #1 $H1$"
ok "登記檔（寫死的登記目錄）：第一行 head、第二行摘要" bash -c "[ \"\$(sed -n 1p '$AP/1')\" = '$H1' ] && [ \"\$(sed -n 2p '$AP/1')\" = '審查 OK' ]"
ok "登記不寫到 \$HOME 底下" [ ! -e "$HOME/.local/state/oh-my-moda/pr-approved/1" ]
land --check 1; ok "登記後 → PR READY #1 <head>" last "^PR READY #1 $H1$"
mkpr pr/fix-a scripts/foo.sh v3; open_ pr/fix-a "fix a v3" "$BODY"; H2=$(g rev-parse pr/fix-a)
land --check 1; ok "新 head 沒有 CI 結果 → WAIT CI PENDING" last '^PR WAIT #1 CI PENDING'
cires "$H2" 0 "$OKCI"
land --check 1; ok "head 變動 → 登記失效 → WAIT 未核准" last "^PR WAIT #1 未核准（登記的 head ${H1:0:12} 不是目前 head ${H2:0:12}"
approve 1 "審查 v3"; land --check 1; ok "重新核准 → READY" last "^PR READY #1 $H2$"
ok "--check 沒有合併" [ "$(omain)" = "$M0" ]

echo "== 5 CI：PENDING／ERROR／NEWFAIL（快取、通知一次）"
mkpr pr/ci-fail scripts/ci.sh c1; open_ pr/ci-fail "ci" "$BODY"; HC=$(g rev-parse pr/ci-fail); approve 2 "ok" >/dev/null
land 2; ok "沒有 CI 結果 → PR WAIT #2 CI PENDING（exit 2）" bash -c '[[ $(tail -1 <<<"$1") =~ ^PR\ WAIT\ #2\ CI\ PENDING ]] && [ "$2" = 2 ]' _ "$OUT" "$RC"
cires "$HC" 3 "CI ERROR gh 連續 3 次失敗"; land 2; ok "CI ERROR → PR ERROR（exit 4）" bash -c '[[ $(tail -1 <<<"$1") =~ ^PR\ ERROR\ #2\ CI\ ERROR ]] && [ "$2" = 4 ]' _ "$OUT" "$RC"
cires "$HC" 1 "CI NEWFAIL 1 scripts::x run=99 base=98"; : > "$L/herdr.log"
land 2; ok "CI NEWFAIL → PR FAIL（exit 1）" bash -c '[[ $(tail -1 <<<"$1") =~ ^PR\ FAIL\ #2\ CI\ NEWFAIL\ 1\ scripts::x ]] && [ "$2" = 1 ]' _ "$OUT" "$RC"
ok "沒有呼叫 gh pr merge 2" [ "$(merges 2)" = 0 ]
ok "通知 coordinator（wD:p12，【回覆 coordinator】）" grep -q '^herdr agent prompt wD:p12 【回覆 coordinator】pr-land.sh：PR #2' "$L/herdr.log"
n0=$(cicalls 2); land 2
ok "同一 head 重跑：走快取、不再呼叫 ci-result" bash -c '[ "$1" = "$2" ] && [[ $(tail -1 <<<"$3") =~ ^PR\ FAIL\ #2\ CI\ NEWFAIL.*未重跑 ]]' _ "$n0" "$(cicalls 2)" "$OUT"
ok "同一 head 不重複通知" [ "$(coordn)" = 1 ]
ok "原 merge 沒有變動" [ "$(omain)" = "$M0" ]

echo "== 6 CI job：skipped／不存在 → FAIL；--scan 的 FAIL 通知"
mkpr pr/jobs scripts/jobs.sh j1; open_ pr/jobs "jobs" "$BODY"; HJ=$(g rev-parse pr/jobs); approve 3 "ok" >/dev/null
cires "$HJ" 0 "$OKCI" 501
echo '{"jobs":[{"name":"scripts-e2e","status":"completed","conclusion":"skipped"},{"name":"lint","status":"completed","conclusion":"success"}]}' > "$L/jobs-501.json"
: > "$L/herdr.log"; land --scan
ok "--scan：PR #3 scripts-e2e skipped → FAIL" grep -qP '^PR FAIL #3 CI job 未成功（scripts-e2e=skipped）' <<<"$OUT"
ok "--scan 的 FAIL 通知 coordinator" grep -q '^herdr agent prompt wD:p12 【回覆 coordinator】pr-land.sh：PR #3' "$L/herdr.log"
land --scan; ok "--scan 重跑不重複通知" [ "$(coordn)" = 1 ]
mkpr pr/jobs scripts/jobs.sh j2; open_ pr/jobs "jobs" "$BODY"; HJ2=$(g rev-parse pr/jobs); approve 3 "ok" >/dev/null
cires "$HJ2" 0 "$OKCI" 502; echo '{"jobs":[{"name":"scripts-e2e","status":"completed","conclusion":"success"}]}' > "$L/jobs-502.json"
land --check 3; ok "lint job 不存在 → FAIL" last '^PR FAIL #3 CI job 未成功（lint=不存在）'
mkpr pr/jobs scripts/jobs.sh j3; open_ pr/jobs "jobs" "$BODY"; HJ3=$(g rev-parse pr/jobs); approve 3 "ok" >/dev/null
cires "$HJ3" 0 "$OKCI" 503; echo '{"jobs":[{"name":"scripts-e2e","status":"completed","conclusion":"cancelled"},{"name":"lint","status":"completed","conclusion":"success"}]}' > "$L/jobs-503.json"
land --check 3; ok "scripts-e2e cancelled → FAIL" last '^PR FAIL #3 CI job 未成功（scripts-e2e=cancelled）'

echo "== 7 head 變動：CI 判定期間、合併當下；run commit≠head"
printf 'cd %q && echo v4 > scripts/foo.sh && git commit -qam v4 && OMMD_PR_PUSH=1 bash %q --branch pr/fix-a --quiet >/dev/null\n' "$T/wt-pr_fix-a" "$R/scripts/push-remote.sh" > "$L/ci.advance"
: > "$L/gh.log"; land 1; ok "CI 判定期間被推新 commit → 合併前重新驗證不符 → WAIT" last '^PR WAIT #1 合併前重新驗證不符'
ok "沒有呼叫 gh pr merge" [ "$(merges 1)" = 0 ]
H3=$(g rev-parse pr/fix-a); cires "$H3" 0 "$OKCI"; approve 1 "v4" >/dev/null
printf 'cd %q && echo v5 > scripts/foo.sh && git commit -qam v5 && OMMD_PR_PUSH=1 bash %q --branch pr/fix-a --quiet >/dev/null\n' "$T/wt-pr_fix-a" "$R/scripts/push-remote.sh" > "$L/advance-on-merge"
land 1; ok "合併當下被推新 commit → GitHub 拒絕（match-head-commit）→ WAIT" last '^PR WAIT #1 PR head 在判定後變動'
ok "gh pr merge 帶 --merge --match-head-commit <核准的 head>" grep -q "^gh pr merge 1 --merge --match-head-commit $H3$" "$L/gh.log"
ok "沒有合併" [ "$(omain)" = "$(g rev-parse main)" ]
H4=$(g rev-parse pr/fix-a); cires "$H4" 0 "$OKCI"; approve 1 "v5" >/dev/null
echo "$H3" > "$L/ci.sha"; land --check 1; rm -f "$L/ci.sha"; ok "CI 判定的 commit 不是目前 head → WAIT" last '^PR WAIT #1 CI 判定的 commit'

echo "== 8 拒絕：fork、batch-*、非 pr/、base≠main、動 crates、CLOSED、不存在、mergeable"
fakepr 20 '{state:"OPEN",baseRefName:"main",headRefName:"pr/forky",headRefOid:"'"$H1"'",isCrossRepository:true,mergeable:"MERGEABLE",mergeCommit:null}'
land 20; ok "fork PR → FAIL" last '^PR FAIL #20 PR 來自 fork'
fakepr 21 '{state:"OPEN",baseRefName:"main",headRefName:"batch-20261208-1200",headRefOid:"'"$H1"'",isCrossRepository:false,mergeable:"MERGEABLE",mergeCommit:null}'
land 21; ok "batch-* PR → FAIL（走 batch-done／pr-merge）" last '^PR FAIL #21 批次 PR（batch-20261208-1200）走 batch-done.sh'
fakepr 22 '{state:"OPEN",baseRefName:"main",headRefName:"feature-x",headRefOid:"'"$H1"'",isCrossRepository:false,mergeable:"MERGEABLE",mergeCommit:null}'
land 22; ok "非 pr/ PR → FAIL" last '^PR FAIL #22 head 分支 feature-x 不是 pr/<slug>'
g push -q origin pr/fix-a:refs/heads/pr/based 2>/dev/null
fakepr 23 '{state:"OPEN",baseRefName:"release/v0.2.0",headRefName:"pr/based",headRefOid:"",isCrossRepository:false,mergeable:"MERGEABLE",mergeCommit:null}'
land 23; ok "base≠main → FAIL" last '^PR FAIL #23 base 不是 main（release/v0.2.0）'
g push -q origin pr/code 2>/dev/null
fakepr 24 '{state:"OPEN",baseRefName:"main",headRefName:"pr/code",headRefOid:"",isCrossRepository:false,mergeable:"MERGEABLE",mergeCommit:null}'
land 24; ok "動 crates 的 PR → FAIL" last '^PR FAIL #24 PR 動到程式碼'
fakepr 25 '{state:"CLOSED",baseRefName:"main",headRefName:"pr/closed",headRefOid:"'"$H1"'",isCrossRepository:false,mergeable:"MERGEABLE",mergeCommit:null}'
land 25; ok "CLOSED → FAIL" last '^PR FAIL #25 PR 已關閉'
land 99; ok "不存在的 PR → FAIL" last '^PR FAIL #99 PR 不存在'
land abc; ok "非數字 → FAIL 用法" last '^PR FAIL #\? 用法'
ok "以上都沒有呼叫 gh pr merge 2x" bash -c "! grep -qE '^gh pr merge 2[0-9] ' '$L/gh.log'"
for p in 20 21 22 23 24; do prset $p '.state="CLOSED"'; done; og update-ref -d refs/heads/pr/code; og update-ref -d refs/heads/pr/based
prset 1 '.mergeable="UNKNOWN"'; land --check 1; ok "mergeable UNKNOWN → WAIT" last '^PR WAIT #1 GitHub 尚未算出能否合併'
prset 1 '.mergeable="CONFLICTING"'; land --check 1; ok "mergeable CONFLICTING → FAIL" last '^PR FAIL #1 與 main 衝突'
prset 1 '.mergeable="MERGEABLE"'

echo "== 9 REQUIRES-USER（白名單外路徑）"
mkpr pr/rel scripts/release.sh r1; open_ pr/rel "rel" "$BODY"; ok "pr-open 提示 REQUIRES-USER" has "REQUIRES-USER scripts/release.sh"
HR=$(g rev-parse pr/rel); cires "$HR" 0 "$OKCI"
approve 4 "ok"; ok "pr-approve 沒加 --user-approved → 提示 REQUIRES-USER" bash -c 'grep -q "^REQUIRES-USER scripts/release.sh（未加 --user-approved" <<<"$1" && [[ $(tail -1 <<<"$1") =~ ^PR\ APPROVED\ #4 ]]' _ "$OUT"
land --check 4; ok "沒有 user-approved → WAIT 未核准 REQUIRES-USER" last '^PR WAIT #4 未核准 REQUIRES-USER scripts/release.sh'
approve 4 "使用者 2026-12-08 核准" --user-approved; ok "PR APPROVED #4 … user-approved" last "^PR APPROVED #4 $HR user-approved$"
land --check 4; ok "user-approved → READY … REQUIRES-USER" last "^PR READY #4 $HR REQUIRES-USER$"
mkpr pr/root README.md r; open_ pr/root "root" "$BODY"; HT=$(g rev-parse pr/root); cires "$HT" 0 "$OKCI"; approve 5 "ok" >/dev/null
land --check 5; ok "根目錄檔（白名單外）→ REQUIRES-USER" last '^PR WAIT #5 未核准 REQUIRES-USER README.md'
prset 4 '.state="CLOSED"'; prset 5 '.state="CLOSED"'

echo "== 10 主 tree 有和 PR 重疊的未提交改動（含空白路徑）→ WAIT"
mkpr pr/space "docs/a b.md" s1; open_ pr/space "space" "$BODY"; HS=$(g rev-parse pr/space); cires "$HS" 0 "$OKCI"; approve 6 "ok" >/dev/null
mkdir -p "$R/docs"; echo local > "$R/docs/a b.md"
land --check 6; ok "未追蹤的 'docs/a b.md' → WAIT 重疊" last '^PR WAIT #6 主 working tree 有和 PR 重疊的未提交改動（docs/a b.md）'
rm -f "$R/docs/a b.md"; land --check 6; ok "清掉後 → READY" last "^PR READY #6 $HS$"

echo "== 11 本機 main 與 PR 衝突 → 合併前擋下（不呼叫 gh pr merge）"
mkpr pr/conf scripts/conf.sh pr-side; open_ pr/conf "conf" "$BODY"; HK=$(g rev-parse pr/conf); approve 7 "ok" >/dev/null
echo main-side > "$R/scripts/conf.sh"; g commit -qm "main 改 conf" -- scripts/conf.sh; cires "$HK" 0 "$OKCI"
land 7; ok "PR FAIL #7 本機 main 與 PR head 合併有衝突" last '^PR FAIL #7 本機 main（[0-9a-f]+）與 PR head 合併有衝突'
ok "沒有呼叫 gh pr merge 7" [ "$(merges 7)" = 0 ]
ok "判定（merge-tree 衝突）先於推送：沒有推本機 main（C5）" [ "$(omain)" != "$(g rev-parse main)" ]
prset 7 '.state="CLOSED"'

echo "== 12 合併：本機 main 領先 origin（規則 11 自動提交）＋他人暫存檔"
echo "# x" > "$R/handoff/X-lead.md"; g add handoff/X-lead.md; g commit -qm "handoff: 自動提交 1 張交接單（pump 規則 11）" -- handoff/X-lead.md
L0=$(g rev-parse main); echo staged > "$R/handoff/Y-pm.md"; g add handoff/Y-pm.md
touch "$R/docs/coordination/.pr-land-notified-1-old"
: > "$L/gh.log"; land 1; M1=$(omain)
ok "PR MERGED #1 <merge commit>（exit 0）" bash -c '[[ $(tail -1 <<<"$1") == "PR MERGED #1 $3" ]] && [ "$2" = 0 ]' _ "$OUT" "$RC" "$M1"
ok "合併前先推本機 main（交接單 commit 在 merge commit 的第一親代上）" bash -c "[ \"\$(git --git-dir='$O' rev-parse '$M1^1')\" = '$L0' ]"
ok "gh pr merge --merge --match-head-commit <head>" grep -q "^gh pr merge 1 --merge --match-head-commit $H4$" "$L/gh.log"
ok "merge commit 兩個親代且含 PR head" bash -c "[ \$(git --git-dir='$O' rev-list --parents -n1 '$M1' | wc -w) = 3 ] && git --git-dir='$O' merge-base --is-ancestor '$H4' '$M1'"
ok "本機 main＝merge commit（只 ff，沒有同步 commit）" [ "$(g rev-parse main)" = "$M1" ]
ok "主 tree 檔案已更新（scripts/foo.sh＝v5）" [ "$(cat "$R/scripts/foo.sh")" = v5 ]
ok "他人暫存檔保留在 index" bash -c "git -C '$R' diff --cached --name-only | grep -qx handoff/Y-pm.md"
ok "遠端 pr/fix-a 已刪除" bash -c "! git --git-dir='$O' rev-parse -q --verify refs/heads/pr/fix-a"
ok "同步標記與通知紀錄已清除" bash -c "[ ! -e '$R/docs/coordination/.pr-land-sync/1' ] && ! ls '$R/docs/coordination/'.pr-land-notified-1-* >/dev/null 2>&1"
g reset -q -- handoff/Y-pm.md; rm -f "$R/handoff/Y-pm.md"

echo "== 13 已合併重跑：冪等"
n0=$(merges 1); land 1; ok "PR MERGED #1 <merge commit>（已合入）" last "^PR MERGED #1 $M1（已合入）$"
ok "沒有再呼叫 gh pr merge、本機 main 不變" bash -c "[ '$(merges 1)' = '$n0' ] && [ \"\$(git -C '$R' rev-parse main)\" = '$M1' ]"
land --check 1; ok "--check 已合併 → PR MERGED" last "^PR MERGED #1 $M1$"

echo "== 14 SYNC-FAIL：合併後 index.lock → 照實回報；移除後重跑完成"
touch "$L/lock-on-merge"; : > "$L/herdr.log"; land 6
ok "PR SYNC-FAIL #6 index.lock（exit 3）" bash -c '[[ $(tail -1 <<<"$1") =~ ^PR\ SYNC-FAIL\ #6\ index\.lock\ 存在 ]] && [ "$2" = 3 ]' _ "$OUT" "$RC"
ok "通知 coordinator：已合入 GitHub，本機同步失敗" grep -q 'wD:p12 【回覆 coordinator】pr-land.sh：PR #6 已合入 GitHub.*本機同步失敗：index.lock' "$L/herdr.log"
ok "同步標記：count=1" [ "$(sed -n 2p "$R/docs/coordination/.pr-land-sync/6")" = 1 ]
land --scan; ok "--scan 列出 PR SYNC-FAIL #6 count=1" has "PR SYNC-FAIL #6 count=1 index.lock"
rm -f "$R/.git/index.lock"; land 6; ok "移除後重跑 → PR MERGED #6（已合入）" last "^PR MERGED #6 $(omain)（已合入）$"
ok "本機 main 有 'docs/a b.md'" [ -f "$R/docs/a b.md" ]

echo "== 15 SYNC-FAIL：squash 合併（親代不足）"
mkpr pr/sq scripts/sq.sh q1; open_ pr/sq "sq" "$BODY"; HQ=$(g rev-parse pr/sq); cires "$HQ" 0 "$OKCI"; approve 8 "ok" >/dev/null
touch "$L/merge-squash"; land 8; rm -f "$L/merge-squash"
ok "PR SYNC-FAIL #8 不是以 merge commit 合併" last '^PR SYNC-FAIL #8 PR 不是以 merge commit 合併'
land 8; ok "重跑仍 SYNC-FAIL、count=2" bash -c '[[ $(tail -1 <<<"$1") =~ ^PR\ SYNC-FAIL\ #8 ]] && [ "$(sed -n 2p "$2")" = 2 ]' _ "$OUT" "$R/docs/coordination/.pr-land-sync/8"
rm -f "$R/docs/coordination/.pr-land-sync/8"; g fetch -q origin; g merge -q --ff-only origin/main   # 測試收尾：本機跟上

echo "== 16 SYNC-FAIL：使用者在 GitHub 合併，主 tree 未追蹤檔擋住 ff；寫標記失敗"
mkpr pr/user scripts/user.sh u1; open_ pr/user "user" "$BODY"
gh pr merge 9 --merge >/dev/null 2>&1; M9=$(omain); echo local > "$R/scripts/user.sh"
land 9; ok "PR SYNC-FAIL #9 主 tree 未提交改動擋住 ff" last '^PR SYNC-FAIL #9 主 working tree 未提交改動擋住本機 main 同步'
land --scan; ok "--scan 列出 SYNC-FAIL #9" has "PR SYNC-FAIL #9 count=1"
rm -f "$R/scripts/user.sh"; land 9; ok "清理後重跑 → PR MERGED #9（已合入）" last "^PR MERGED #9 $M9（已合入）$"
mkpr pr/mark scripts/mark.sh m1; open_ pr/mark "mark" "$BODY"; gh pr merge 10 --merge >/dev/null 2>&1
rmdir "$R/docs/coordination/.pr-land-sync" 2>/dev/null; rm -rf "$R/docs/coordination/.pr-land-sync"; touch "$R/docs/coordination/.pr-land-sync"
: > "$L/herdr.log"; land 10; ok "寫標記前失敗 → 仍回 SYNC-FAIL（不是 FAIL）" last '^PR SYNC-FAIL #10 寫同步標記失敗'
ok "寫標記前失敗也通知 coordinator" grep -q 'PR #10 已合入 GitHub' "$L/herdr.log"
rm -f "$R/docs/coordination/.pr-land-sync"; land 10; ok "恢復後重跑 → MERGED" last '^PR MERGED #10 .*（已合入）$'

echo "== 17 --scan 暫時性錯誤：連續 3 輪才通知"
: > "$L/herdr.log"; touch "$L/gh-down"
land --scan; ok "gh 失敗 → PRLAND SCAN FAIL（第 1 輪）" last '^PRLAND SCAN FAIL gh pr list 失敗（連續 1 輪）'
land --scan; ok "第 2 輪不通知" [ "$(coordn)" = 0 ]
land --scan; ok "第 3 輪通知 coordinator" bash -c '[ "$1" = 1 ] && grep -q "gh pr list 連續 3 輪失敗" "$2"' _ "$(coordn)" "$L/herdr.log"
rm -f "$L/gh-down"; land --scan; ok "恢復 → PRLAND SCAN <n>" last '^PRLAND SCAN [0-9]+$'
NG=$T/nogh; mkdir -p "$NG"; for x in /usr/bin/* /bin/*; do b=${x##*/}; [ "$b" = gh ] || [ -e "$NG/$b" ] || ln -s "$x" "$NG/$b"; done
OUT=$(PATH=$NG bash "$R/scripts/pr-land.sh" --scan 2>&1)
ok "沒有 gh → PRLAND SCAN FAIL" last '^PRLAND SCAN FAIL 沒有 gh'

echo "== 18 本機 main 分岔（本機有 GitHub 沒有的 commit，規則 11 常態）、無衝突 → 同步 commit 後 ff"
mkpr pr/div scripts/div.sh d1; open_ pr/div "div" "$BODY"; gh pr merge 11 --merge >/dev/null 2>&1; M11=$(omain)
lcommit handoff/D.md d; Ld=$(g rev-parse main)
land 11; ok "PR MERGED #11（已合入）" last "^PR MERGED #11 $M11（已合入）$"
ok "同步 commit：第一親代＝原本機 main、第二親代＝merge commit" bash -c '[ "$(git -C "$1" rev-parse main^1)" = "$2" ] && [ "$(git -C "$1" rev-parse main^2)" = "$3" ]' _ "$R" "$Ld" "$M11"
ok "本機 commit 不遺失、主 tree 有 PR 的檔" bash -c '[ -f "$1/handoff/D.md" ] && [ "$(cat "$1/scripts/div.sh")" = d1 ]' _ "$R"

echo "== 19 推進器規則 10d：pr_land_actions、pr_land_pump（節流、只推已核准）"
ACT=$(cd "$R" && bash -c '. scripts/lib-roles.sh; push() { printf "PUSH %s %s %s %s\n" "$1" "$2" "$3" "$4"; }; pr_land_actions wD:pZ wD:p12' <<<"PR READY #4 $HR REQUIRES-USER
PR WAIT #5 未核准（沒有登記）
PR FAIL #6 y
PR ERROR #7 z
PR SYNC #12
PR SYNC-FAIL #13 count=2 index.lock 存在
PR SYNC-FAIL #14 count=3 主 working tree 未提交改動擋住 ff
PR READY #x bad" 2>&1)
OUT=$ACT
ok "READY → 推 platform 執行 pr-land.sh 4（key 含 head）" grep -q "^PUSH platform-prland-4-${HR:0:12} 900 wD:pZ .*scripts/pr-land.sh 4 " <<<"$ACT"
ok "SYNC → 推 platform 重跑（1800 秒）" grep -q "^PUSH platform-prsync-12 1800 wD:pZ .*scripts/pr-land.sh 12 " <<<"$ACT"
ok "SYNC-FAIL count=2 → 推 platform" grep -q "^PUSH platform-prsync-13 1800 wD:pZ " <<<"$ACT"
ok "SYNC-FAIL count=3 → 【上報使用者】推 coordinator" grep -q "^PUSH coord-prsync-14 86400 wD:p12 【上報使用者】" <<<"$ACT"
ok "WAIT（未核准）／FAIL／ERROR／格式不符 → 不推" [ "$(grep -c '^PUSH' <<<"$ACT")" = 4 ]
rm -rf "$R/docs/coordination/.pr-land-sync"
mkpr pr/pump1 scripts/p1.sh p; open_ pr/pump1 "p1" "$BODY"; HP1=$(g rev-parse pr/pump1); cires "$HP1" 0 "$OKCI"; approve 12 "ok" >/dev/null
mkpr pr/pump2 scripts/p2.sh p; open_ pr/pump2 "p2" "$BODY"; HP2=$(g rev-parse pr/pump2); cires "$HP2" 0 "$OKCI"   # 未核准
CDX=$T/pumpstate; mkdir -p "$CDX"; : > "$L/gh.log"
pump() { (cd "$R" && bash -c '. scripts/lib-roles.sh; push() { printf "PUSH %s %s %s\n" "$1" "$2" "$3"; }; pr_land_pump wD:pZ wD:p12 "$1"' _ "$CDX" 2>&1); }
pump >/dev/null; for _ in $(seq 100); do [ -f "$CDX/prland-scan" ] && break; sleep 0.1; done
ok "第一輪：背景啟動 --scan（結果檔出現）" [ -f "$CDX/prland-scan" ]
P2=$(pump); OUT=$P2; sleep 0.5
ok "第二輪：讀結果 → 只推已核准的 PR #12" bash -c 'grep -q "^PUSH platform-prland-12-" <<<"$1" && ! grep -q "prland-13" <<<"$1"' _ "$P2"
ok "PR_POLL 內第二輪不重跑 --scan（gh pr list 只一次）" [ "$(grep -c '^gh pr list --state open' "$L/gh.log")" = 1 ]
OUT=$(cat "$CDX/prland-scan"); ok "未核准的 #13 在結果中是 WAIT 未核准" grep -q '^PR WAIT #13 未核准' <<<"$OUT"

echo "== 19b e2e S11：gh pr merge 成功後、寫標記前被 kill → --scan 仍列 SYNC；沒有標記也由 MERGED 兜底"
mkpr pr/kill scripts/kill.sh k1; open_ pr/kill "kill" "$BODY"; HX=$(g rev-parse pr/kill); cires "$HX" 0 "$OKCI"; approve 14 "ok" >/dev/null
touch "$L/kill-after-merge"; land 14
ok "pr-land 被 kill（沒有 MERGED 輸出）、GitHub 已合併" bash -c '! grep -q "^PR MERGED" <<<"$1" && [ "$(jq -r .state "$2")" = MERGED ]' _ "$OUT" "$L/gh/pr-14.json"
ok "合併前已寫同步標記（第 4 行 head）" [ "$(sed -n 4p "$R/docs/coordination/.pr-land-sync/14" 2>/dev/null)" = "head $HX" ]
land --scan; ok "--scan 列出 PR SYNC #14" grep -qx 'PR SYNC #14' <<<"$OUT"
rm -f "$R/docs/coordination/.pr-land-sync/14"
land --scan; ok "沒有標記：--scan 由 MERGED 且不在本機 main 兜底列出 PR SYNC #14" grep -qx 'PR SYNC #14' <<<"$OUT"
land 14; ok "重跑 → PR MERGED #14（已合入）" last "^PR MERGED #14 $(omain)（已合入）$"
land --scan; ok "同步後 --scan 不再列 #14" bash -c '! grep -q "#14" <<<"$1"' _ "$OUT"
mkpr pr/kill2 scripts/kill2.sh k2; open_ pr/kill2 "kill2" "$BODY"; HX2=$(g rev-parse pr/kill2); cires "$HX2" 0 "$OKCI"; approve 15 "ok" >/dev/null
mkdir -p "$R/docs/coordination/.pr-land-sync"; printf '\n0\n合併中\nhead %s\n' "$HX2" > "$R/docs/coordination/.pr-land-sync/15"   # 模擬：寫標記後、gh pr merge 前被 kill
land --scan; ok "PR 仍 OPEN 的殘留標記不列 SYNC（只列判定行）" bash -c '! grep -q "^PR SYNC #15" <<<"$1" && grep -q "^PR READY #15" <<<"$1"' _ "$OUT"
land 15; ok "重跑 → 正常合併、殘留標記清除" bash -c '[[ $(tail -1 <<<"$1") =~ ^PR\ MERGED\ #15\  ]] && [ ! -e "$2" ]' _ "$OUT" "$R/docs/coordination/.pr-land-sync/15"

echo "== 19c e2e S11b：合併成功後被 kill、重跑前規則 11 又 commit → 重跑以同步 commit 完成（不永久 SYNC-FAIL）"
mkpr pr/kill3 docs/k3.md k3; open_ pr/kill3 "kill3" "$BODY"; HK3=$(g rev-parse pr/kill3); cires "$HK3" 0 "$OKCI"; approve 16 "ok" >/dev/null
touch "$L/kill-after-merge"; land 16; M16=$(omain)
lcommit handoff/K-lead.md k; Lk=$(g rev-parse main)
land 16; ok "S11b 重跑 → PR MERGED #16（已合入）" last "^PR MERGED #16 $M16（已合入）$"
ok "S11b 本機 main＝同步 commit（親代：本機 main、merge commit），K-lead 保留" bash -c '[ "$(git -C "$1" rev-parse main^1)" = "$2" ] && [ "$(git -C "$1" rev-parse main^2)" = "$3" ] && [ -f "$1/handoff/K-lead.md" ]' _ "$R" "$Lk" "$M16"
land 16; ok "S11b 再跑：冪等（本機 main 不變）" bash -c '[[ $(tail -1 <<<"$1") =~ ^PR\ MERGED\ #16 ]] && [ "$(git -C "$2" rev-parse main^1)" = "$3" ]' _ "$OUT" "$R" "$Lk"

echo "== 19d e2e S27：使用者在 GitHub 合併 #17 時本機有交接單 commit → #18 合併前先同步 GitHub main 再推；#17 重跑只確認"
mkpr pr/btn docs/btn.md b; open_ pr/btn "btn" "$BODY"; mkpr pr/next docs/next.md nx; open_ pr/next "next" "$BODY"
HN=$(g rev-parse pr/next); cires "$HN" 0 "$OKCI"; approve 18 "ok" >/dev/null
gh pr merge 17 --merge >/dev/null 2>&1; M17=$(omain); lcommit handoff/H-lead.md h; Lh=$(g rev-parse main)
land 18; M18=$(omain)
ok "S27 #18 → PR MERGED（沒有卡在推 main）" last "^PR MERGED #18 $M18$"
ok "S27 本機 main＝GitHub main，含 H-lead commit、#17 與 #18 的 merge commit" bash -c '[ "$(git -C "$1" rev-parse main)" = "$5" ] && for c in "$2" "$3" "$4"; do git -C "$1" merge-base --is-ancestor "$c" main || exit 1; done' _ "$R" "$Lh" "$M17" "$M18" "$M18"
ok "S27 合併前同步 commit：第一親代＝本機 main（H-lead）、第二親代＝GitHub 的 #17 merge commit" bash -c 'p=$(git -C "$1" rev-parse "$4^1"); [ "$(git -C "$1" rev-parse "$p^1")" = "$2" ] && [ "$(git -C "$1" rev-parse "$p^2")" = "$3" ]' _ "$R" "$Lh" "$M17" "$M18"
land 17; ok "S27 #17 重跑 → PR MERGED #17（已合入）、本機 main 不變" bash -c '[[ $(tail -1 <<<"$1") == "PR MERGED #17 $2（已合入）" ]] && [ "$(git -C "$3" rev-parse main)" = "$4" ]' _ "$OUT" "$M17" "$R" "$M18"
land --scan; ok "S27 --scan 不再列 #17、#18" bash -c '! grep -qE "#1[78]( |$)" <<<"$1"' _ "$OUT"

echo "== 19e e2e S06：合併前 index.lock 已存在 → WAIT、不先在 GitHub 合併、不刪他人 lock"
mkpr pr/lk docs/lk.md l; open_ pr/lk "lk" "$BODY"; HL=$(g rev-parse pr/lk); cires "$HL" 0 "$OKCI"; approve 19 "ok" >/dev/null
: > "$R/.git/index.lock"; land 19
ok "S06 → PR WAIT #19 index.lock 存在（exit 2）" bash -c '[ "$2" = 2 ] && [[ $(tail -1 <<<"$1") == "PR WAIT #19 index.lock 存在"* ]]' _ "$OUT" "$RC"
ok "S06 沒有呼叫 gh pr merge 19、lock 未被刪" bash -c '[ "$1" = 0 ] && [ -e "$2/.git/index.lock" ]' _ "$(merges 19)" "$R"
rm -f "$R/.git/index.lock"; land 19; ok "S06 lock 消失後 → PR MERGED #19" last "^PR MERGED #19 $(omain)$"

echo "== 19f 本機 main 與 merge commit 真正衝突 → SYNC-FAIL（不 reset、不建同步 commit）"
mkpr pr/cf docs/cf.md pr-side; open_ pr/cf "cf" "$BODY"; gh pr merge 20 --merge >/dev/null 2>&1
mkdir -p "$R/docs"; echo main-side > "$R/docs/cf.md"; g add docs/cf.md; g commit -qm "main 改 cf" -- docs/cf.md; Lc=$(g rev-parse main)
land 20; ok "PR SYNC-FAIL #20 衝突（exit 3）" bash -c '[ "$2" = 3 ] && [[ $(tail -1 <<<"$1") =~ ^PR\ SYNC-FAIL\ #20\ 本機\ main\ 與\ .*衝突 ]]' _ "$OUT" "$RC"
ok "衝突時本機 main 不變" [ "$(g rev-parse main)" = "$Lc" ]
g reset -q --hard origin/main; rm -f "$R/docs/coordination/.pr-land-sync/20"   # 測試收尾（沙盒）：丟掉衝突的本機 commit，後續案例從 GitHub main 開始

echo "== 19g e2e S26：本機 main 領先 → pr-open 先推 main，交接單 commit 不進 PR diff"
lcommit handoff/G-lead.md g; mkpr pr/after docs/after.md a; open_ pr/after "after" "$BODY"
ok "S26 pr-open 後 GitHub main＝本機 main" [ "$(omain)" = "$(g rev-parse main)" ]
ok "S26 PR 不因 handoff/ 被標 REQUIRES-USER" bash -c '[[ $(tail -1 <<<"$1") == "PR OPEN #21 "* ]] && ! grep -q REQUIRES-USER <<<"$1"' _ "$OUT"

echo "== 19h e2e S28：同步期間 main 再前進（合併後 commit X；第一個同步 commit 建好、ff 前 commit Y）→ 重算同步 commit"
mkpr pr/race docs/race.md r; open_ pr/race "race" "$BODY"; HRC=$(g rev-parse pr/race); cires "$HRC" 0 "$OKCI"; approve 22 "ok" >/dev/null
printf 'cd %q && echo x > handoff/X28.md && git add handoff/X28.md && git commit -qm "handoff: S28-X" -- handoff/X28.md\n' "$R" > "$L/after-merge"
printf 'cd %q && echo y > handoff/Y28.md && git add handoff/Y28.md && git commit -qm "handoff: S28-Y" -- handoff/Y28.md\n' "$R" > "$L/ct-hook"
: > "$L/ct.log"; touch "$L/ct-on"; land 22; M22=$(omain)
ok "S28 → PR MERGED #22" last "^PR MERGED #22 $M22$"
ok "S28 main^1＝Y、Y^1＝X、main^2＝merge commit" bash -c '[ "$(git -C "$1" log -1 --format=%s main^1)" = "handoff: S28-Y" ] && [ "$(git -C "$1" log -1 --format=%s main^1^1)" = "handoff: S28-X" ] && [ "$(git -C "$1" rev-parse main^2)" = "$2" ]' _ "$R" "$M22"
ok "S28 commit-tree 共 2 次（第一個同步 commit 作廢、重算一次）" [ "$(wc -l < "$L/ct.log")" = 2 ]
L28=$(g rev-parse main); land 22
ok "S28 重跑冪等：PR MERGED #22（已合入）、本機 main 不變、沒有再 commit-tree" bash -c '[[ $(tail -1 <<<"$1") == "PR MERGED #22 $2（已合入）" ]] && [ "$(git -C "$3" rev-parse main)" = "$4" ] && [ "$(wc -l < "$5")" = 2 ]' _ "$OUT" "$M22" "$R" "$L28" "$L/ct.log"
rm -f "$L/ct-on"

echo "== 21 2026-12-09 審查修正：核准登記寫死（S1b）、pr-approve pane 限制（S1d）、路徑分類（S3／C2）、改名（C1）、判定先於推送（C5）、CLOSED 殘留標記（C6）、push-remote 讓 pr-land（C7）、訊息淨化（S5）"
prn() { tail -1 <<<"$OUT" | grep -oP '^PR OPEN #\K[0-9]+'; }
mkpr pr/forge docs/forge.md f; open_ pr/forge "forge" "$BODY"; NFG=$(prn); HF=$(g rev-parse pr/forge); cires "$HF" 0 "$OKCI"
EH=$T/evilhome; mkdir -p "$EH/.local/state/oh-my-moda/pr-approved"; printf '%s\nuser-approved 偽造\n' "$HF" > "$EH/.local/state/oh-my-moda/pr-approved/$NFG"
OUT=$(HOME=$EH bash "$R/scripts/pr-land.sh" --check "$NFG" 2>&1)
ok "S1b HOME=<自備目錄含偽造登記> → 仍 WAIT 未核准（登記目錄寫死，不從 \$HOME 推）" last "^PR WAIT #$NFG 未核准（沒有登記"
OUT=$(HERDR_PANE_ID=wD:pT bash "$R/scripts/pr-approve.sh" "$NFG" "x" 2>&1)
ok "S1d 在非 coordinator 的 herdr pane（wD:pT）執行 pr-approve → FAIL" last '^PR FAIL pr-approve.sh 只由 coordinator 執行（herdr pane wD:pT 不是 coordinator wD:p12）'
ok "S1d 拒絕時沒有寫登記" [ ! -e "$AP/$NFG" ]
OUT=$(HERDR_PANE_ID=wD:p12 bash "$R/scripts/pr-approve.sh" "$NFG" "ok" 2>&1)
ok "S1d coordinator pane（wD:p12）→ 放行" last "^PR APPROVED #$NFG $HF$"
prset "$NFG" '.state="CLOSED"'

PC=$(cd "$R" && bash -c '. scripts/lib-roles.sh; printf "%s\0" "$@" | pr_path_class' _ \
  scripts/hooks/git-guard.sh scripts/git-hooks/pre-push .github/workflows/ci.yml scripts/lib-roles.sh scripts/lib-batch.sh scripts/push-remote.sh \
  scripts/pr-land.sh scripts/pr-open.sh scripts/pr-approve.sh scripts/pump.sh .claude/settings.json .claude/settings.local.json \
  scripts/foo.sh docs/x.md tasks/a.md .claude/skills/s/SKILL.md AGENTS.md \
  oh-my-moda/crates/x/src/main.rs oh-my-moda/oh-my-moda/crates/y/src/lib.rs oh-my-moda-skills/crates/z/m.txt crates/q/a.txt \
  Cargo.toml Cargo.lock oh-my-moda/Cargo.toml oh-my-moda-skills/Cargo.lock tools/build.rs scripts/a.rs oh-my-moda/docs/r.md 2>&1)
OUT=$PC
for p in scripts/hooks/git-guard.sh scripts/git-hooks/pre-push .github/workflows/ci.yml scripts/lib-roles.sh scripts/lib-batch.sh scripts/push-remote.sh \
         scripts/pr-land.sh scripts/pr-open.sh scripts/pr-approve.sh scripts/pump.sh .claude/settings.json .claude/settings.local.json oh-my-moda/docs/r.md; do
  ok "S3 pr_path_class：$p → USER（需使用者核准）" grep -qxF "USER	$p" <<<"$PC"; done
for p in scripts/foo.sh docs/x.md tasks/a.md .claude/skills/s/SKILL.md AGENTS.md; do
  ok "S3 pr_path_class：$p → 白名單（沒有輸出）" bash -c '! grep -qF "	$1" <<<"$2"' _ "$p" "$PC"; done
for p in oh-my-moda/crates/x/src/main.rs oh-my-moda/oh-my-moda/crates/y/src/lib.rs oh-my-moda-skills/crates/z/m.txt crates/q/a.txt \
         Cargo.toml Cargo.lock oh-my-moda/Cargo.toml oh-my-moda-skills/Cargo.lock tools/build.rs scripts/a.rs; do
  ok "C2 pr_path_class：$p → CODE" grep -qxF "CODE	$p" <<<"$PC"; done
mkpr pr/nested oh-my-moda/oh-my-moda/crates/q/src/lib.rs 'fn x(){}'
open_ pr/nested "nested" "$BODY"; ok "C2 巢狀 oh-my-moda/oh-my-moda/crates → pr-open 拒絕（程式碼）" last '^PR FAIL pr/nested 動到程式碼（oh-my-moda/oh-my-moda/crates/q/src/lib.rs）'

w=$T/wt-pr_ren; g worktree add -q -b pr/ren "$w" main; git -C "$w" mv oh-my-moda/crates/x/src/main.rs docs/moved.txt; git -C "$w" commit -qm "ren"
ok "C1 前提：git 預設把這次改動視為 rename（只列新路徑）" bash -c '[ "$(git -C "$1" diff --name-only main pr/ren)" = docs/moved.txt ]' _ "$R"
open_ pr/ren "ren" "$BODY"; ok "C1 把程式碼改名移出 crates → pr-open 仍判程式碼（--no-renames 列出舊路徑）" last '^PR FAIL pr/ren 動到程式碼（oh-my-moda/crates/x/src/main.rs）'
g push -q origin pr/ren 2>/dev/null
fakepr 40 '{state:"OPEN",baseRefName:"main",headRefName:"pr/ren",headRefOid:"",isCrossRepository:false,mergeable:"MERGEABLE",mergeCommit:null}'
land --check 40; ok "C1 pr-land --check 改名移出 crates → FAIL 程式碼" last '^PR FAIL #40 PR 動到程式碼（oh-my-moda/crates/x/src/main.rs）'
approve 40 "x"; ok "C1 pr-approve 改名移出 crates → FAIL 程式碼" last '^PR FAIL PR #40 動到程式碼（oh-my-moda/crates/x/src/main.rs）'
prset 40 '.state="CLOSED"'; og update-ref -d refs/heads/pr/ren
w=$T/wt-pr_ren2; g worktree add -q -b pr/ren2 "$w" main; git -C "$w" mv scripts/release.sh docs/release.txt; git -C "$w" commit -qm "ren2"
open_ pr/ren2 "ren2" "$BODY"; NR2=$(prn)
ok "C1 把 scripts/release.sh 改名移到 docs/ → REQUIRES-USER 列出舊路徑" has "REQUIRES-USER scripts/release.sh"
[ -n "$NR2" ] && prset "$NR2" '.state="CLOSED"'

lcommit handoff/C5.md c5; mkpr pr/c5 docs/c5.md c5; open_ pr/c5 "c5" "$BODY"; NC5=$(prn); HC5=$(g rev-parse pr/c5); cires "$HC5" 0 "$OKCI"
lcommit handoff/C5b.md c5b; OM=$(omain)
land "$NC5"; ok "C5 一般模式未核准 → WAIT" last "^PR WAIT #$NC5 未核准（沒有登記"
ok "C5 判定未過：沒有推本機 main（GitHub main 不變）" bash -c '[ "$1" = "$2" ] && [ "$1" != "$3" ]' _ "$(omain)" "$OM" "$(g rev-parse main)"
approve "$NC5" "ok" >/dev/null; land "$NC5"; ok "C5 核准後 → MERGED、交接單 commit 一併推上" bash -c '[[ $(tail -1 <<<"$1") =~ ^PR\ MERGED\ #$2\  ]] && git -C "$3" merge-base --is-ancestor "$4" "$(git --git-dir="$5" rev-parse main)"' _ "$OUT" "$NC5" "$R" "$(g rev-parse main^1)" "$O"

mkpr pr/c6 docs/c6.md c6; open_ pr/c6 "c6" "$BODY"; NC6=$(prn); HC6=$(g rev-parse pr/c6)
mkdir -p "$R/docs/coordination/.pr-land-sync"; printf '\n0\n合併中\nhead %s\n' "$HC6" > "$R/docs/coordination/.pr-land-sync/$NC6"; prset "$NC6" '.state="CLOSED"'
: > "$L/herdr.log"; land "$NC6"
ok "C6 PR CLOSED → FAIL 已關閉（未合併）" last "^PR FAIL #$NC6 PR 已關閉（未合併）$"
ok "C6 殘留同步標記已刪除" [ ! -e "$R/docs/coordination/.pr-land-sync/$NC6" ]
ok "C6 通知 coordinator 一次（已關閉、刪除標記）" bash -c '[ "$(grep -c "PR #$1 已關閉（未合併），已刪除殘留的同步標記" "$2")" = 1 ]' _ "$NC6" "$L/herdr.log"
printf '\n0\n合併中\nhead %s\n' "$HC6" > "$R/docs/coordination/.pr-land-sync/$NC6"; land "$NC6"
ok "C6 再次殘留再刪：不重複通知" bash -c '[ ! -e "$3" ] && [ "$(grep -c "PR #$1 已關閉" "$2")" = 1 ]' _ "$NC6" "$L/herdr.log" "$R/docs/coordination/.pr-land-sync/$NC6"
mkpr pr/c6s docs/c6s.md c6s; open_ pr/c6s "c6s" "$BODY"; NC6S=$(prn)
printf '\n0\n合併中\nhead %s\n' "$(g rev-parse pr/c6s)" > "$R/docs/coordination/.pr-land-sync/$NC6S"; prset "$NC6S" '.state="CLOSED"'
land --scan; ok "C6 --scan：CLOSED 的殘留標記 → PR CLOSED 行、不列 SYNC" bash -c 'grep -q "^PR CLOSED #$1 " <<<"$2" && ! grep -q "^PR SYNC #$1$" <<<"$2"' _ "$NC6S" "$OUT"
ok "C6 --scan：標記已刪、通知一次" bash -c '[ ! -e "$3" ] && [ "$(grep -c "PR #$1 已關閉" "$2")" = 1 ]' _ "$NC6S" "$L/herdr.log" "$R/docs/coordination/.pr-land-sync/$NC6S"
land --scan; ok "C6 --scan 再跑：不再列、不再通知" bash -c '! grep -q "#$1 " <<<"$2" && [ "$(grep -c "PR #$1 已關閉" "$3")" = 1 ]' _ "$NC6S" "$OUT" "$L/herdr.log"

lcommit handoff/C7.md c7; OM=$(omain); : > "$L/herdr.log"
( exec 7>"$R/docs/coordination/.pr-land.lock"; flock 7; exec sleep 60 ) >/dev/null 2>&1 < /dev/null & LKP=$!   # 其他程序持有 pr-land 鎖（sleep 以 exec 接手 fd 7，kill $! 即釋放）
for _ in $(seq 50); do flock -n "$R/docs/coordination/.pr-land.lock" true 2>/dev/null || break; sleep 0.1; done
OUT=$(bash "$R/scripts/push-remote.sh" 2>&1); RC=$?
ok "C7 .pr-land.lock 被持有 → PUSH SKIP（等 pr-land 同步）exit 0" bash -c '[ "$2" = 0 ] && [[ $(tail -1 <<<"$1") == "PUSH SKIP pr-land.sh 執行中"*"等 pr-land 同步"* ]]' _ "$OUT" "$RC"
ok "C7 鎖被持有：沒有推、沒有通知 triage" bash -c '[ "$1" = "$2" ] && ! grep -q "agent prompt" "$3"' _ "$(omain)" "$OM" "$L/herdr.log"
mkpr pr/c7o docs/c7o.md c7o; open_ pr/c7o "c7o" "$BODY"; NC7O=$(prn)
ok "C7 pr-open 遇 PUSH SKIP 照常開 PR" last "^PR OPEN #$NC7O "
kill "$LKP" 2>/dev/null; wait "$LKP" 2>/dev/null
prset "$NC7O" '.state="CLOSED"'
mkpr pr/c7 docs/c7.md c7; open_ pr/c7 "c7" "$BODY"; NC7=$(prn); gh pr merge "$NC7" --merge >/dev/null 2>&1
lcommit handoff/C7b.md c7b; g fetch -q origin; OM=$(omain); : > "$L/herdr.log"
OUT=$(bash "$R/scripts/push-remote.sh" 2>&1); RC=$?
ok "C7 origin/main 不是本機 main 祖先 → PUSH SKIP（等 pr-land 同步）exit 0" bash -c '[ "$2" = 0 ] && [[ $(tail -1 <<<"$1") == "PUSH SKIP origin/main "*"等 pr-land 同步"* ]]' _ "$OUT" "$RC"
ok "C7 分岔：沒有推、沒有通知 triage" bash -c '[ "$1" = "$2" ] && ! grep -q "agent prompt" "$3"' _ "$(omain)" "$OM" "$L/herdr.log"
land "$NC7"; ok "C7 pr-land（持鎖、經 fd 9 呼叫 push-remote）不受鎖限制：同步並 MERGED（已合入）" last "^PR MERGED #$NC7 .*（已合入）$"

STX=$(cd "$R" && bash -c '. scripts/lib-roles.sh; safe_text "$1" 50' _ "$(printf 'a\033[31mb\nc\td')$(printf '中%.0s' $(seq 100))")
OUT=$STX
ok "S5 safe_text 去控制字元（ESC、換行、tab）" bash -c '! LC_ALL=C grep -qP "[\x00-\x1f\x7f]" <<<"$1"' _ "$STX"
ok "S5 safe_text 依 UTF-8 字元截 50 字、結果是合法 UTF-8" bash -c '[ "$(LC_ALL=C.UTF-8 bash -c "printf %s \${#1}" _ "$1")" = 50 ] && iconv -f UTF-8 -t UTF-8 <<<"$1" >/dev/null' _ "$STX"
ok "S5 safe_text 內容正確" [ "$STX" = "a[31mbcd$(printf '中%.0s' $(seq 42))" ]
FM=$(cd "$R" && bash -c '. scripts/lib-roles.sh; COORD=$1; SYNC=$1; ROOT=$1; eval "$(sed -n "/^fail_msg()/p" scripts/pr-land.sh)"; fail_msg 9 0123456789abcdef "$2"' _ "$T" "$(printf 'x\033]0;evil\007y')$(printf '長%.0s' $(seq 600))")
ok "S5 fail_msg 原因去控制字元並截 400 字" bash -c '! LC_ALL=C grep -qP "[\x00-\x1f\x7f]" <<<"$1" && [ "$(grep -o 長 <<<"$1" | wc -l)" -le 400 ] && iconv -f UTF-8 -t UTF-8 <<<"$1" >/dev/null' _ "$FM"

echo "== 20 SAFE：真 repo 與真 HOME 的相關狀態沒有被動到"
ok "真 repo 的 pr/ 分支、登記目錄、同步標記、快取、通知紀錄前後相同" [ "$(safe_snap)" = "$SAFE0" ]

echo
[ "$NF" -eq 0 ] || { echo "失敗摘要："; printf '  - %s\n' "${FAILS[@]}"; }
echo "通過 $NP，失敗 $NF"
if [ "$NF" -eq 0 ]; then echo "E2E PASS $NP"; exit 0; else echo "E2E FAIL $NF/$((NP+NF))"; exit 1; fi
