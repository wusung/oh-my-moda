#!/usr/bin/env bash
# 非批次 PR 流程（pr-open.sh／pr-land.sh／push-remote.sh --branch pr/／lib-roles.sh pr_land_actions）的沙盒測試。
#   假 repo（被測腳本複製後改指向它）＋本機 bare repo 當 origin＋有狀態的假 gh（PR 存在 $L/gh/pr-<n>.json；OPEN PR 的 head 取 origin 分支現值；
#   pr merge 在 bare repo 建真的 merge commit、檢查 --match-head-commit）＋假 ci-result.sh（回應由 $L/ci.rc／ci.out 決定）＋假 gitleaks／herdr。
# 覆蓋：開 PR、重推更新（edit 不重開）、pr-open 拒絕（slug、moda 工作階段、動 crates）；CI PENDING → WAIT；CI NEWFAIL → FAIL 不合併、通知 coordinator 一次；
#       判定後 PR 被推新 commit（head 不符）→ 不合併；CI 判定的 commit 不是 head → WAIT；fork PR、batch-* PR、非 pr/ PR → 拒絕；動 crates 的 PR → 拒絕；
#       mergeable UNKNOWN → WAIT、CONFLICTING → FAIL；主 tree 有重疊未提交檔 → 合併前 WAIT；NOREGRESS → merge commit 合併、刪遠端分支、
#       本機 main 領先 origin（規則 11 自動提交的交接單）時以同步 commit 帶到合併結果且保留他人暫存檔；已合併重跑冪等；
#       GitHub 已合併但主 tree 擋住同步 → WAIT＋SYNC 標記，清理後重跑完成；--check 唯讀；--scan 與 pr_land_actions（推進器規則 10d）。
# 用法：bash scripts/tests/pr-flow-test.sh     相依：bash、git（≥2.38，merge-tree --write-tree）、jq、coreutils、flock、GNU grep -P
# 最後一行：E2E PASS <n> | E2E FAIL <失敗數>/<總數>；exit 0／1；前置中止 exit 2
set -u
SRC=$(cd "$(dirname "$0")/../.." && pwd)
T=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/ommd-pr-flow-test.XXXXXX") || exit 2
REALHOME=$HOME
trap 'export HOME=$REALHOME; rm -rf "$T"' EXIT
export HOME=$T/home GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=$T/home/.gitconfig
mkdir -p "$HOME"; printf '[user]\n\tname = t\n\temail = t@example.invalid\n[init]\n\tdefaultBranch = main\n' > "$GIT_CONFIG_GLOBAL"
unset ANTHROPIC_BASE_URL OMMD_BASE_URL OMMD_PR_PUSH
for t in git jq flock timeout; do command -v "$t" >/dev/null || { echo "ABORT 缺少 $t"; exit 2; }; done
R=$T/repo; O=$T/origin.git; FB=$T/bin; L=$T/log; mkdir -p "$R/scripts" "$FB" "$L/gh"
REAL=/home/ubuntu/Workspace/oh-my-moda
for s in pr-open.sh pr-land.sh push-remote.sh lib-roles.sh lib-batch.sh; do sed "s#$REAL#$R#g" "$SRC/scripts/$s" > "$R/scripts/$s"; done
grep -q "$REAL" "$R"/scripts/*.sh && { echo "ABORT 複製的腳本仍指向真 repo"; exit 2; }
cat > "$R/scripts/ci-result.sh" <<EOF
#!/usr/bin/env bash
# 假 ci-result.sh：記錄參數；先取 PR 目前 head（判定的 commit），再執行 ci.advance（模擬判定後被推新 commit）
echo "\$*" >> "$L/ci.args"
sha=\$(cat "$L/ci.sha" 2>/dev/null) || sha=\$(gh pr view "\$2" --json headRefOid -q .headRefOid)
[ -f "$L/ci.advance" ] && { bash "$L/ci.advance"; rm -f "$L/ci.advance"; }
echo "RUN 99 commit=\$sha"; cat "$L/ci.out" 2>/dev/null; exit "\$(cat "$L/ci.rc" 2>/dev/null || echo 0)"
EOF
git init -q --bare "$O"
g() { git -C "$R" "$@"; }
og() { git --git-dir="$O" "$@"; }
mkdir -p "$R/docs/coordination" "$R/handoff" "$R/oh-my-moda/crates/x/src" "$R/tools"
printf 'docs/coordination/\n' > "$R/.gitignore"; echo 'fn main(){}' > "$R/oh-my-moda/crates/x/src/main.rs"; echo base > "$R/tools/a.sh"
g init -q; g add -A; g commit -qm base; g remote add origin "$O"; g push -q origin main 2>/dev/null; g fetch -q origin
# 假 gh：PR 狀態檔 $L/gh/pr-<n>.json
cat > "$FB/gh" <<EOF
#!/usr/bin/env bash
L="$L"; O="$O"; S="$L/gh"
echo "gh \$*" >> "\$L/gh.log"
cur() { local f=\$S/pr-\$1.json j h; [ -f "\$f" ] || return 1; j=\$(cat "\$f")
  if [ "\$(jq -r .state <<<"\$j")" = OPEN ] && [ "\$(jq -r .isCrossRepository <<<"\$j")" = false ] \\
     && h=\$(git --git-dir="\$O" rev-parse -q --verify "refs/heads/\$(jq -r .headRefName <<<"\$j")"); then j=\$(jq -c --arg h "\$h" '.headRefOid=\$h' <<<"\$j"); fi
  echo "\$j"; }
opt() { local k=\$1; shift; while [ \$# -gt 0 ]; do [ "\$1" = "\$k" ] && { echo "\$2"; return 0; }; shift; done; return 1; }
upd() { jq -c "\$2" "\$S/pr-\$1.json" > "\$S/t" && mv "\$S/t" "\$S/pr-\$1.json"; }
case "\$1 \$2" in
  "auth status") exit 0 ;;
  "repo view") echo me/repo ;;
  "pr view") j=\$(cur "\$3") || { echo "no pull requests found" >&2; exit 1; }
    if e=\$(opt -q "\$@"); then jq -r "\$e" <<<"\$j"; else echo "\$j"; fi ;;
  "pr list") h=\$(opt --head "\$@"); for f in "\$S"/pr-*.json; do [ -f "\$f" ] && cur "\$(jq -r .number "\$f")"; done \\
    | jq -sc --arg h "\$h" '[.[]|select(.state=="OPEN")|select(\$h=="" or .headRefName==\$h)]' ;;
  "pr create") n=\$(( \$(ls "\$S" | grep -oP '^pr-\\K[0-9]+' | sort -n | tail -1) + 1 )); br=\$(opt --head "\$@"); cp "\$(opt --body-file "\$@")" "\$L/body-\$n"
    jq -nc --argjson n "\$n" --arg br "\$br" --arg t "\$(opt --title "\$@")" --arg b "\$(opt --base "\$@")" \\
      '{number:\$n,state:"OPEN",baseRefName:\$b,headRefName:\$br,headRefOid:"",isCrossRepository:false,mergeable:"MERGEABLE",mergeCommit:null,title:\$t,url:"https://github.com/me/repo/pull/\(\$n)"}' > "\$S/pr-\$n.json"
    echo "https://github.com/me/repo/pull/\$n" ;;
  "pr edit") cp "\$(opt --body-file "\$@")" "\$L/body-\$3"; upd "\$3" ".title=\"\$(opt --title "\$@")\"" ;;
  "pr merge") j=\$(cur "\$3") || exit 1; [ "\$(jq -r .state <<<"\$j")" = OPEN ] || { echo "not open" >&2; exit 1; }
    h=\$(jq -r .headRefOid <<<"\$j"); br=\$(jq -r .headRefName <<<"\$j")
    if mh=\$(opt --match-head-commit "\$@") && [ "\$mh" != "\$h" ]; then echo "Head branch was modified. Review and try the merge again." >&2; exit 1; fi
    t=\$(git --git-dir="\$O" merge-tree --write-tree main "\$h" | head -1) || exit 1
    m=\$(git --git-dir="\$O" commit-tree "\$t" -p main -p "\$h" -m "Merge pull request #\$3 from me/\$br") || exit 1
    git --git-dir="\$O" update-ref refs/heads/main "\$m"; upd "\$3" ".state=\"MERGED\"|.headRefOid=\"\$h\"|.mergeCommit={oid:\"\$m\"}" ;;
  "api -X") p=\$4; case "\$p" in repos/me/repo/git/refs/heads/pr/*) git --git-dir="\$O" update-ref -d "refs/\${p#repos/me/repo/git/refs/}" ;; *) exit 1 ;; esac ;;
  *) exit 1 ;;
esac
EOF
printf '#!/usr/bin/env bash\nexit 0\n' > "$FB/gitleaks"
printf '#!/usr/bin/env bash\necho "herdr $*" >> "%s/herdr.log"\n' "$L" > "$FB/herdr"
chmod +x "$FB"/*; export PATH=$FB:$PATH
git -C "$R" merge-tree --write-tree HEAD HEAD >/dev/null 2>&1 || { echo "ABORT git 不支援 merge-tree --write-tree（需 ≥2.38）"; exit 2; }

NP=0; NF=0; FAILS=(); OUT=""
ok() { local n=$1; shift; if "$@"; then NP=$((NP+1)); echo "  PASS $n"; else NF=$((NF+1)); FAILS+=("$n"); echo "  FAIL $n"; tail -5 <<<"$OUT" | sed 's/^/      | /'; fi; }
last() { [[ $(tail -1 <<<"$OUT") =~ $1 ]]; }
has() { grep -qF -- "$1" <<<"$OUT"; }
open_() { OUT=$(bash "$R/scripts/pr-open.sh" "$@" 2>&1); }
land() { OUT=$(bash "$R/scripts/pr-land.sh" "$@" 2>&1); }
ci() { echo "$1" > "$L/ci.rc"; echo "$2" > "$L/ci.out"; }
rhead() { og rev-parse -q --verify "refs/heads/$1"; }
omain() { og rev-parse main; }
merges() { grep -c '^gh pr merge' "$L/gh.log" 2>/dev/null || true; }
mkpr() { # <分支> <檔> <內容>：拋棄式 worktree 建 pr/ 分支並 commit
  local w=$T/wt-${1//\//_}; [ -d "$w" ] || g worktree add -q -b "$1" "$w" main
  mkdir -p "$(dirname "$w/$2")"; echo "$3" > "$w/$2"; git -C "$w" add -A; git -C "$w" commit -qm "$1: $2"; }
fakepr() { # <n> <jq 物件>：直接寫假 GitHub PR（fork、batch-* 等 pr-open 不會開的情況）
  jq -nc --argjson n "$1" "$2"' + {number:$n,url:"https://github.com/me/repo/pull/\($n)"}' > "$L/gh/pr-$1.json"; }
BODY=$T/body.md; echo "改 tools/a.sh" > "$BODY"

echo "== 1 pr-open：開 PR"
mkpr pr/fix-a tools/a.sh v1
open_ pr/fix-a "fix a" "$BODY"; ok "PR OPEN #1 <url> <head>" last "^PR OPEN #1 https://github.com/me/repo/pull/1 $(g rev-parse pr/fix-a)$"
ok "遠端 pr/fix-a＝本機" [ "$(rhead pr/fix-a)" = "$(g rev-parse pr/fix-a)" ]
ok "gh pr create --base main --head pr/fix-a" grep -q '^gh pr create --base main --head pr/fix-a ' "$L/gh.log"
ok "說明結尾附 Generated with Claude Code" bash -c "tail -1 '$L/body-1' | grep -qF '🤖 Generated with [Claude Code](https://claude.com/claude-code)'"

echo "== 2 重推更新：沿用同一 PR（edit，不重開）"
mkpr pr/fix-a tools/a.sh v2; : > "$L/gh.log"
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

H1=$(g rev-parse pr/fix-a); M0=$(omain)
echo "== 4 CI PENDING → WAIT、不合併"
ci 2 "CI PENDING 無 run（commit ${H1:0:12}）"; : > "$L/ci.args"
land 1; ok "PR WAIT #1 CI PENDING" last '^PR WAIT #1 CI PENDING'
ok "origin main 不變" [ "$(omain)" = "$M0" ]
ok "ci-result 參數：--pr 1 --timeout 0 --baseline <merge-base> --require scripts-e2e,lint" grep -qx -- "--pr 1 --timeout 0 --baseline $(g merge-base main "$H1") --require scripts-e2e,lint" "$L/ci.args"
ok "沒有呼叫 gh pr merge" [ "$(merges)" = 0 ]

echo "== 5 CI NEWFAIL → FAIL、不合併、通知 coordinator 一次"
ci 1 "CI NEWFAIL 1 scripts::x run=99 base=98"; : > "$L/herdr.log"
land 1; ok "PR FAIL #1 CI NEWFAIL" last '^PR FAIL #1 CI NEWFAIL 1 scripts::x'
ok "origin main 不變" [ "$(omain)" = "$M0" ]
ok "沒有呼叫 gh pr merge" [ "$(merges)" = 0 ]
ok "通知 coordinator（wD:p12，【回覆 coordinator】）" grep -q '^herdr agent prompt wD:p12 【回覆 coordinator】pr-land.sh：PR #1' "$L/herdr.log"
land 1; ok "重跑同一 head 不重複通知" [ "$(grep -c 'wD:p12' "$L/herdr.log")" = 1 ]
ci 1 "CI FAIL 99 job=lint"; land 1; ok "CI FAIL（job）→ FAIL" last '^PR FAIL #1 CI FAIL 99 job=lint'
ci 3 "CI ERROR gh 未登入"; land 1; ok "CI ERROR → FAIL" last '^PR FAIL #1 CI ERROR'

echo "== 6 判定後 PR 被推新 commit（head 不符）→ 不合併"
ci 0 "CI NOREGRESS run=99 base=98 known=3"
w=$T/wt-pr_fix-a; printf 'cd %q && echo v3 > tools/a.sh && git commit -qam v3 && OMMD_PR_PUSH=1 bash %q --branch pr/fix-a --quiet >/dev/null\n' "$w" "$R/scripts/push-remote.sh" > "$L/ci.advance"
land 1; ok "PR WAIT #1 head 變動" last '^PR WAIT #1 PR head 在判定後變動'
ok "gh pr merge 帶 --merge --match-head-commit <判定時 head>" grep -q "^gh pr merge 1 --merge --match-head-commit $H1$" "$L/gh.log"
ok "origin main 不變" [ "$(omain)" = "$M0" ]
echo "$H1" > "$L/ci.sha"; land 1; ok "CI 判定的 commit 不是目前 head → WAIT" last '^PR WAIT #1 CI 判定的 commit'
rm -f "$L/ci.sha"; ok "仍未合併" [ "$(omain)" = "$M0" ]

echo "== 7 拒絕：fork、batch-*、非 pr/、動 crates、mergeable"
fakepr 7 '{state:"OPEN",baseRefName:"main",headRefName:"pr/forky",headRefOid:"'"$H1"'",isCrossRepository:true,mergeable:"MERGEABLE",mergeCommit:null}'
land 7; ok "fork PR → FAIL" last '^PR FAIL #7 PR 來自 fork'
fakepr 8 '{state:"OPEN",baseRefName:"main",headRefName:"batch-20261208-1200",headRefOid:"'"$H1"'",isCrossRepository:false,mergeable:"MERGEABLE",mergeCommit:null}'
land 8; ok "batch-* PR → FAIL（走 batch-done／pr-merge）" last '^PR FAIL #8 批次 PR（batch-20261208-1200）走 batch-done.sh'
fakepr 9 '{state:"OPEN",baseRefName:"main",headRefName:"feature-x",headRefOid:"'"$H1"'",isCrossRepository:false,mergeable:"MERGEABLE",mergeCommit:null}'
land 9; ok "非 pr/ PR → FAIL" last '^PR FAIL #9 head 分支 feature-x 不是 pr/<slug>'
g push -q origin pr/code 2>/dev/null   # 直接推（模擬繞過 pr-open）
fakepr 10 '{state:"OPEN",baseRefName:"main",headRefName:"pr/code",headRefOid:"",isCrossRepository:false,mergeable:"MERGEABLE",mergeCommit:null}'
land 10; ok "動 crates 的 PR → FAIL" last '^PR FAIL #10 PR 動到程式碼'
ok "以上都沒有呼叫 gh pr merge 7／8／9／10" bash -c "! grep -qE '^gh pr merge (7|8|9|10) ' '$L/gh.log'"
og update-ref -d refs/heads/pr/code; jq -c '.state="CLOSED"' "$L/gh/pr-10.json" > "$L/t" && mv "$L/t" "$L/gh/pr-10.json"
jq -c '.mergeable="UNKNOWN"' "$L/gh/pr-1.json" > "$L/t" && mv "$L/t" "$L/gh/pr-1.json"
land 1; ok "mergeable UNKNOWN → WAIT" last '^PR WAIT #1 GitHub 尚未算出能否合併'
jq -c '.mergeable="CONFLICTING"' "$L/gh/pr-1.json" > "$L/t" && mv "$L/t" "$L/gh/pr-1.json"
land 1; ok "mergeable CONFLICTING → FAIL" last '^PR FAIL #1 與 main 衝突'
jq -c '.mergeable="MERGEABLE"' "$L/gh/pr-1.json" > "$L/t" && mv "$L/t" "$L/gh/pr-1.json"
ok "仍未合併" [ "$(omain)" = "$M0" ]

echo "== 8 主 tree 有和 PR 重疊的未提交改動 → 合併前 WAIT"
echo dirty > "$R/tools/a.sh"
land 1; ok "PR WAIT #1 重疊" last '^PR WAIT #1 主 working tree 有和 PR 重疊的未提交改動（tools/a.sh）'
ok "沒有合併" [ "$(omain)" = "$M0" ]
g checkout -q -- tools/a.sh

echo "== 9 --check 唯讀、--scan、pr_land_actions（推進器規則 10d）"
H3=$(g rev-parse pr/fix-a); n0=$(merges)
land --check 1; ok "--check → PR READY #1 <head>" last "^PR READY #1 $H3$"
ok "--check 沒有合併" bash -c "[ '$(merges)' = '$n0' ] && [ '$(omain)' = '$M0' ]"
: > "$L/herdr.log"; land --scan
ok "--scan：#1 READY、fork／batch／非 pr/ 不列" bash -c 'grep -qx "PR READY #1 $2" <<<"$1" && ! grep -qE "#(7|8|9) " <<<"$1"' _ "$OUT" "$H3"
ok "--scan 最後一行 PRLAND SCAN 1" last '^PRLAND SCAN 1$'
ok "--scan 沒有合併" [ "$(omain)" = "$M0" ]
ACT=$(cd "$R" && bash -c '. scripts/lib-roles.sh; push() { printf "PUSH %s %s %s %s\n" "$1" "$2" "$3" "$4"; }; pr_land_actions wD:pZ' <<<"$OUT"$'\nPR WAIT #5 CI PENDING x\nPR FAIL #6 y\nPR SYNC #4\nPR READY #x bad' 2>&1)
OUT=$ACT
ok "READY → 推 platform 執行 pr-land.sh 1（key 含 head）" bash -c 'grep -q "^PUSH platform-prland-1-${2:0:12} 900 wD:pZ .*scripts/pr-land.sh 1 " <<<"$1"' _ "$ACT" "$H3"
ok "SYNC → 推 platform 重跑 pr-land.sh 4" bash -c 'grep -q "^PUSH platform-prsync-4 1800 wD:pZ .*scripts/pr-land.sh 4 " <<<"$1"' _ "$ACT"
ok "WAIT／FAIL／格式不符 → 不推" [ "$(grep -c '^PUSH' <<<"$ACT")" = 2 ]

echo "== 10 NOREGRESS → 合併；本機 main 領先 origin（規則 11 自動提交交接單）＋他人暫存檔"
echo "# x" > "$R/handoff/X-lead.md"; g add handoff/X-lead.md; g commit -qm "handoff: 自動提交 1 張交接單（pump 規則 11）" -- handoff/X-lead.md
L0=$(g rev-parse main); echo staged > "$R/handoff/Y-pm.md"; g add handoff/Y-pm.md
land 1; M1=$(omain)
ok "PR MERGED #1 <merge commit>" last "^PR MERGED #1 $M1$"
ok "gh pr merge --merge --match-head-commit <head>" grep -q "^gh pr merge 1 --merge --match-head-commit $H3$" "$L/gh.log"
ok "GitHub main 的 merge commit 有兩個親代且含 PR head" bash -c "[ \$(git --git-dir='$O' rev-list --parents -n1 '$M1' | wc -w) = 3 ] && git --git-dir='$O' merge-base --is-ancestor '$H3' '$M1'"
ok "本機 main 含 merge commit 與原本機 main（沒有改寫歷史）" bash -c "git -C '$R' merge-base --is-ancestor '$M1' main && git -C '$R' merge-base --is-ancestor '$L0' main"
ok "本機 main 第一親代＝merge commit" [ "$(g rev-parse main^1)" = "$M1" ]
ok "主 tree 檔案已更新（tools/a.sh＝v3、交接單仍在）" bash -c "[ \"\$(cat '$R/tools/a.sh')\" = v3 ] && [ -f '$R/handoff/X-lead.md' ]"
ok "他人暫存檔保留在 index" bash -c "git -C '$R' diff --cached --name-only | grep -qx handoff/Y-pm.md"
ok "主 tree 仍在 main、沒有未完成合併" bash -c "[ \"\$(git -C '$R' symbolic-ref HEAD)\" = refs/heads/main ] && [ ! -f '$R/.git/MERGE_HEAD' ]"
ok "遠端 pr/fix-a 已刪除" bash -c "! git --git-dir='$O' rev-parse -q --verify refs/heads/pr/fix-a"
ok "origin/main 是本機 main 的祖先（之後 push-remote 可 ff 推）" bash -c "git -C '$R' merge-base --is-ancestor origin/main main"
ok "沒有同步標記殘留" [ ! -e "$R/docs/coordination/.pr-land-sync/1" ]
g reset -q -- handoff/Y-pm.md; rm -f "$R/handoff/Y-pm.md"

echo "== 11 已合併重跑：冪等"
Lm=$(g rev-parse main); n0=$(merges)
land 1; ok "PR MERGED #1 <merge commit>（已合入）" last "^PR MERGED #1 $M1（已合入）$"
ok "沒有再呼叫 gh pr merge、本機 main 不變" bash -c "[ '$(merges)' = '$n0' ] && [ \"\$(git -C '$R' rev-parse main)\" = '$Lm' ]"
land --check 1; ok "--check 已合併 → PR MERGED" last "^PR MERGED #1 $M1$"

echo "== 12 本機 main 已是 merge commit 的祖先 → 直接 ff"
mkpr pr/fix-b tools/b.sh b1; open_ pr/fix-b "fix b" "$BODY"; ok "PR OPEN #11" last '^PR OPEN #11 '
g push -q origin main 2>/dev/null   # 讓 origin main＝本機 main
land 11; M2=$(omain); ok "PR MERGED #11" last "^PR MERGED #11 $M2$"
ok "本機 main＝merge commit（ff）" [ "$(g rev-parse main)" = "$M2" ]

echo "== 13 GitHub 已合併（使用者按 Merge）但主 tree 擋住同步 → WAIT＋SYNC 標記，清理後完成"
mkpr pr/fix-c tools/c.sh c1; open_ pr/fix-c "fix c" "$BODY"; ok "PR OPEN #12" last '^PR OPEN #12 '
echo "# z" > "$R/handoff/Z.md"; g add handoff/Z.md; g commit -qm "handoff: 自動提交" -- handoff/Z.md   # 本機 main 領先
gh pr merge 12 --merge >/dev/null 2>&1; M3=$(omain)
echo local > "$R/tools/c.sh"   # 未追蹤檔擋住 ff
land 12; ok "PR WAIT #12 已合入 GitHub、主 tree 擋住同步" last '^PR WAIT #12 已合入 GitHub（.*主 working tree 未提交改動擋住本機 main 同步'
ok "SYNC 標記存在" [ -f "$R/docs/coordination/.pr-land-sync/12" ]
land --scan; ok "--scan 列出 PR SYNC #12" has "PR SYNC #12"
ok "本機 main 未被 reset（仍含 Z 交接單）" bash -c "git -C '$R' log --format=%s main | grep -q '^handoff: 自動提交$'"
rm -f "$R/tools/c.sh"
land 12; ok "清理後重跑 → PR MERGED #12（已合入）" last "^PR MERGED #12 $M3（已合入）$"
ok "本機 main 含 merge commit、SYNC 標記清除" bash -c "git -C '$R' merge-base --is-ancestor '$M3' main && [ ! -e '$R/docs/coordination/.pr-land-sync/12' ]"
land --scan; ok "--scan 不再列 SYNC" bash -c '! grep -q "PR SYNC" <<<"$1"' _ "$OUT"

echo "== 14 用法與狀態"
land abc; ok "非數字 → FAIL 用法" last '^PR FAIL #\? 用法'
land 99; ok "不存在的 PR → FAIL" last '^PR FAIL #99 gh pr view 失敗'
fakepr 13 '{state:"CLOSED",baseRefName:"main",headRefName:"pr/closed",headRefOid:"'"$H1"'",isCrossRepository:false,mergeable:"MERGEABLE",mergeCommit:null}'
land 13; ok "CLOSED → FAIL" last '^PR FAIL #13 PR 已關閉'

echo
[ "$NF" -eq 0 ] || { echo "失敗摘要："; printf '  - %s\n' "${FAILS[@]}"; }
echo "通過 $NP，失敗 $NF"
if [ "$NF" -eq 0 ]; then echo "E2E PASS $NP"; exit 0; else echo "E2E FAIL $NF/$((NP+NF))"; exit 1; fi
