#!/usr/bin/env bash
# 非批次 PR 流程（pr-open.sh／pr-approve.sh（已停用）／pr-land.sh／push-remote.sh --branch pr/／lib-roles.sh pr_path_class・pr_land_actions・pr_land_pump）沙盒測試。
#   假 repo（被測腳本複製後改指向它）＋本機 bare repo 當 origin＋有狀態的假 gh（PR 存在 $L/gh/pr-<n>.json；OPEN PR 的 head 取 origin 分支現值；
#   pr merge 在 bare repo 建真的 merge commit、檢查 --match-head-commit；可模擬 squash、合併當下被推新 commit、合併後 index.lock、gh 斷線）
#   ＋假 ci-result.sh（驗參數：--baseline 必須＝merge-base origin/main <head>；結果依 commit 個別設定，沒設定＝PENDING）＋假 gitleaks（stdin 含 LEAKME＝命中）／herdr。
# 覆蓋：開 PR／重推更新／pr-open 拒絕（slug、moda、crates、說明檔範圍外／過大、gitleaks 命中／沒有 gitleaks）；核准（未登記、head 變動失效、登記後 READY、REQUIRES-USER）；
#       CI（PENDING、ERROR、NEWFAIL＋快取＋通知一次、job skipped／不存在、run commit≠head）；head 在 CI 判定或合併當下變動；fork／batch-*／非 pr/／base≠main／
#       CLOSED／不存在；mergeable；含空白路徑的重疊；本機 main 與 PR 衝突（合併前擋下）；合併（先推本機 main、merge commit、ff、刪遠端分支、保留他人暫存檔、清通知）；
#       冪等；SYNC-FAIL（squash、index.lock、主 tree 擋住、寫標記失敗、衝突）；分岔自動同步 commit（S11b、S27）；合併前 index.lock → WAIT（S06）；pr-open 先推 main（S26）；同步期間 main 再前進 → 重算（S28）；--scan（FAIL 通知、暫時性錯誤連續 3 輪才通知、SYNC 列表）；
#       第 23 段 task PR（task_pr.py 開立 → review PASS → gh pr merge → 本機 main 同步與收尾單；衝突推 swe tab／lead；敏感路徑 user-merge；暫緩合併（PR 紀錄「**暫緩合併：**」）；大量刪除無理由 merge-guard FAIL）；
#       推進器規則 10d 接線（節流、只推已核准、SYNC-FAIL 3 次上報）；e2e S11（合併後寫標記前被 kill → --scan 仍列 SYNC、MERGED 兜底）；SAFE：真 repo 與真 HOME 的相關狀態前後相同。
# 用法：bash scripts/tests/pr-flow-test.sh     相依：bash、git（≥2.38）、jq、coreutils、flock、GNU grep -P
# 最後一行：E2E PASS <n> | E2E FAIL <失敗數>/<總數>；exit 0／1；前置中止 exit 2
set -u
SRC=$(cd "$(dirname "$0")/../.." && pwd)
REAL=/home/ubuntu/Workspace/oh-my-moda; REALHOME=$HOME
safe_snap() { { git -C "$REAL" for-each-ref --format='%(refname) %(objectname)' refs/heads/pr/ 2>/dev/null
  ls -lA "$REALHOME/.local/state/oh-my-moda/pr-approved" /home/ubuntu/.local/state/oh-my-moda/pr-approved 2>/dev/null
  ls -lA "$REAL/docs/coordination/.pr-land-sync" "$REAL/docs/coordination/.pr-land-cache" 2>/dev/null
  ls "$REAL/docs/coordination" 2>/dev/null | grep -E '^\.pr-land-(notified|err)'; } | md5sum; }
SAFE0=$(safe_snap)
T=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/ommd-pr-flow-test.XXXXXX") || exit 2
OUTSIDE=$(mktemp /dev/shm/ommd-pr-flow-body.XXXXXX 2>/dev/null || mktemp /var/tmp/ommd-pr-flow-body.XXXXXX) || exit 2
trap 'export HOME=$REALHOME; rm -rf "$T" "$OUTSIDE"' EXIT
export HOME=$T/home GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=$T/home/.gitconfig
unset HERDR_PANE_ID ANTHROPIC_BASE_URL OMMD_BASE_URL PRLAND_REVIEW PR_GH_LOGIN PRLAND_REPO   # 推進器背景程序的環境（PRLAND_REVIEW 只放行沒有 herdr pane 的程序）
mkdir -p "$HOME"; printf '[user]\n\tname = t\n\temail = t@example.invalid\n[init]\n\tdefaultBranch = main\n' > "$GIT_CONFIG_GLOBAL"
unset ANTHROPIC_BASE_URL OMMD_BASE_URL OMMD_PR_PUSH
for t in git jq flock timeout setsid pkill; do command -v "$t" >/dev/null || { echo "ABORT 缺少 $t"; exit 2; }; done
R=$T/repo; O=$T/origin.git; FB=$T/bin; L=$T/log; W=$R-wt; mkdir -p "$R/scripts" "$FB" "$L/gh" "$L/ci" "$W"
APD=/home/ubuntu/.local/state/oh-my-moda/pr-approved; AP=$T/approved   # 核准登記目錄寫死絕對路徑（不從 $HOME 推）：沙盒改指向 $AP
for s in pr-open.sh pr-approve.sh pr-land.sh push-remote.sh lib-roles.sh lib-batch.sh pr-merge.sh review-start.sh; do sed "s#$REAL#$R#g; s#$APD#$AP#g" "$SRC/scripts/$s" > "$R/scripts/$s"; done
mkdir -p "$R/scripts/py"; cp "$SRC"/scripts/py/*.py "$R/scripts/py/"   # pr-merge／review-start／lib-roles 的 Python 實作（ROOT 由 --root 傳入）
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
echo base > "$R/scripts/foo.sh"; echo base > "$R/scripts/conf.sh"; echo base > "$R/scripts/release.sh"; echo base > "$R/scripts/cargo-limit.sh"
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
bf() { local f; f=\$(opt --body-file "\$@"); [ "\$f" = - ] && f=/dev/stdin; cat "\$f"; }   # --body-file -：內容從 stdin（pr_merge.py）
case "\$1 \$2" in
  "auth status") exit 0 ;;
  "run view") cat "\$L/run-\$3" 2>/dev/null || echo failure ;;   # 假 run 結論（pr-land 快取失效檢查）
  "repo view") echo me/repo ;;
  "pr view") [ -f "\$L/gh-hint" ] && printf 'hint: if you need to wait for this pull request ... use this instead of polling:\n    gh event listen --resource https://github.com/me/repo/pull/%s\n' "\$3" >&2   # gh ≥2.105 的 stderr 提示
    j=\$(cur "\$3") || { echo "no pull requests found for branch \"\$3\"" >&2; exit 1; }
    u="\$L/unk-\$3"; if [ -s "\$u" ] && [ "\$(cat "\$u")" -gt 0 ]; then echo \$((\$(cat "\$u")-1)) > "\$u"; j=\$(jq -c '.mergeable="UNKNOWN"' <<<"\$j"); fi   # 前 N 次回 UNKNOWN（GitHub 重算中）
    if e=\$(opt -q "\$@"); then jq -r "\$e" <<<"\$j"; else echo "\$j"; fi ;;
  "pr list") h=\$(opt --head "\$@"); s=\$(opt --state "\$@" | tr a-z A-Z); for f in "\$S"/pr-*.json; do [ -f "\$f" ] && cur "\$(jq -r .number "\$f")"; done \\
    | jq -sc --arg h "\$h" --arg s "\${s:-OPEN}" '[.[]|select(\$s=="ALL" or .state==\$s)|select(\$h=="" or .headRefName==\$h)]' ;;
  "pr create") n=\$(cat "\$S/next" 2>/dev/null || echo 1); echo \$((n+1)) > "\$S/next"; br=\$(opt --head "\$@"); bf "\$@" > "\$L/body-\$n"
    jq -nc --argjson n "\$n" --arg br "\$br" --arg t "\$(opt --title "\$@")" --arg b "\$(opt --base "\$@")" \\
      --rawfile body "\$L/body-\$n" '{number:\$n,state:"OPEN",baseRefName:\$b,headRefName:\$br,headRefOid:"",isCrossRepository:false,author:{login:"me"},labels:[],reviewDecision:"",statusCheckRollup:[],mergeable:"MERGEABLE",mergeCommit:null,title:\$t,body:\$body,url:"https://github.com/me/repo/pull/\(\$n)"}' > "\$S/pr-\$n.json"
    echo "https://github.com/me/repo/pull/\$n" ;;
  "pr edit") if a=\$(opt --add-label "\$@"); then upd "\$3" ".labels=((.labels // [])+[{name:\"\$a\"}])"
    elif a=\$(opt --remove-label "\$@"); then upd "\$3" ".labels=[(.labels // [])[]|select(.name!=\"\$a\")]"
    else bf "\$@" > "\$L/body-\$3"; upd "\$3" ".title=\"\$(opt --title "\$@")\""; jq -c --rawfile b "\$L/body-\$3" '.body=\$b' "\$S/pr-\$3.json" > "\$S/t" && mv "\$S/t" "\$S/pr-\$3.json"; fi ;;
  "pr comment") bf "\$@" > "\$L/comment-\$3-\$(date +%s%N)" ;;
  "label create") exit 0 ;;
  "api user") echo me ;;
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
    [ -f "\$L/kill-after-merge" ] && { rm -f "\$L/kill-after-merge"; pkill -9 -f "scripts/pr-land.sh \$3\$"; }
    : ;;
  "api -X") p=\$4; case "\$p" in repos/me/repo/git/refs/heads/pr/*|repos/me/repo/git/refs/heads/batch-*|repos/me/repo/git/refs/heads/[A-Z]*-[0-9]*) git --git-dir="\$O" update-ref -d "refs/\${p#repos/me/repo/git/refs/}" ;; *) exit 1 ;; esac ;;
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
# 假 herdr：記錄呼叫；review-start 需要 tab create／agent get 的 JSON；pane list 在 $L/panes-on 存在時列出 review pane（模擬 review tab 在跑）
cat > "$FB/herdr" <<EOF
#!/usr/bin/env bash
echo "herdr \$*" >> "$L/herdr.log"
case "\$1 \$2" in
  "tab create") echo '{"result":{"root_pane":{"pane_id":"wD:pR9"}}}' ;;
  "agent get") echo '{"result":{"agent":{"agent_status":"idle"}}}' ;;
  "tab list") if [ -f "$L/tabs.json" ]; then cat "$L/tabs.json"; else echo '{"result":{"tabs":[]}}'; fi ;;
  "pane list") if [ -f "$L/panes.json" ]; then cat "$L/panes.json"; elif [ -f "$L/panes-on" ]; then echo '{"result":{"panes":[{"pane_id":"wD:pR9","tab_id":"t9"}]}}'; else echo '{"result":{"panes":[]}}'; fi ;;
esac
exit 0
EOF
chmod +x "$FB"/*; export PATH=$FB:$PATH
git -C "$R" merge-tree --write-tree HEAD HEAD >/dev/null 2>&1 || { echo "ABORT git 不支援 merge-tree --write-tree（需 ≥2.38）"; exit 2; }

NP=0; NF=0; FAILS=(); OUT=""; RC=0
ok() { local n=$1; shift; if "$@"; then NP=$((NP+1)); echo "  PASS $n"; else NF=$((NF+1)); FAILS+=("$n"); echo "  FAIL $n"; tail -5 <<<"$OUT" | sed 's/^/      | /'; fi; }
last() { [[ $(tail -1 <<<"$OUT") =~ $1 ]]; }
has() { grep -qF -- "$1" <<<"$OUT"; }
open_() { OUT=$(bash "$R/scripts/pr-open.sh" "$@" 2>&1); RC=$?; }
approve() { # <PR 編號>：真實流程的核准＝review tab 對目前 head 判定 PASS（開工紀錄＋review 單 Reply 區）→ pr_merge 判定成立時保存（persist）。
  # 只有 persist 真的讀到 PASS 才算核准（避免假陽性）；pr-approve.sh 與 GitHub Approve 已停用／移除（2026-12-09）
  local h br v; h=$(gh pr view "$1" -q .headRefOid 2>/dev/null); br=$(gh pr view "$1" -q .headRefName 2>/dev/null)
  echo "$1 $h - $(date +%s) $br" > "$R/docs/coordination/.review-started"; touch -d '-5 sec' "$R/docs/coordination/.review-started"
  printf '# PR-%s-review\n\n## Reply\n**Head：** %s\n**Review：** PASS\n' "$1" "$h" > "$R/handoff/PR-$1-review.md"
  v=$(python3 -I "$R/scripts/py/pr_lib.py" --root "$R" persist "$1" "$h")
  if [ "$v" = PASS ]; then OUT="PR APPROVED #$1 $h"; RC=0; else OUT="APPROVE FAIL #$1（persist=${v:-空}）"; RC=1; fi; }
export PRLAND_UNKNOWN_SLEEP=0
land() { if [ "${1:-}" = --scan ]; then OUT=$(bash "$R/scripts/pr-land.sh" "$@" 2>&1); else OUT=$(PRLAND_REVIEW=1 bash "$R/scripts/pr-land.sh" "$@" 2>&1); fi; RC=$?; }   # 非 --scan＝pr-merge.sh 呼叫的方式（推進器背景）
land0() { OUT=$(bash "$R/scripts/pr-land.sh" "$@" 2>&1); RC=$?; }   # 不帶 PRLAND_REVIEW（規則 10d／platform 的呼叫方式）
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
ok "提示下一步：review tab（pr-approve 已停用）" has "推進器規則 10b-pr 自動開 review tab 審查 PR #1"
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
land --check 1; ok "未登記 → PR WAIT #1 未核准" last '^PR WAIT #1 未核准（review tab 尚未判定 PASS'
touch "$L/gh-hint"; land --check 1; rm -f "$L/gh-hint"; ok "gh 在 stderr 印 event listen 提示 → 照常解析（仍 WAIT 未核准）" last '^PR WAIT #1 未核准（review tab 尚未判定 PASS'
OUT=$(HERDR_PANE_ID=wD:p12 bash "$R/scripts/pr-approve.sh" 1 "ok" 2>&1); RC=$?
ok "pr-approve.sh 已停用（coordinator pane 也一樣）→ PR FAIL、exit 1、不寫登記" bash -c '[[ $(tail -1 <<<"$1") == "PR FAIL pr-approve.sh 已停用，改由 review tab"* ]] && [ "$2" = 1 ] && [ ! -e "$3" ]' _ "$OUT" "$RC" "$AP/1"
mkdir -p "$AP"; printf '%s\nuser-approved 舊登記\n' "$H1" > "$AP/1"   # 停用前留下的舊登記（head 相符、含 user-approved）
land --check 1; land0 --check 1
ok "M4 舊登記檔（head 相符）一律忽略 → 仍 WAIT 未核准" last '^PR WAIT #1 未核准（review tab 尚未判定 PASS'
ok "R10 --check 不寫舊登記的 log 與標記檔" bash -c '! grep -q "忽略舊核准登記" "$1" 2>/dev/null && ! ls "$2"/.pr-land-legacy-approval-* >/dev/null 2>&1' _ "$R/docs/coordination/patrol.log" "$R/docs/coordination"
land 1; land 1
ok "M4 一般模式仍 WAIT 未核准" last '^PR WAIT #1 未核准（review tab 尚未判定 PASS'
ok "M4 忽略舊登記只記一行 log（同內容不重複）" [ "$(grep -c 'pr-land #1 忽略舊核准登記' "$R/docs/coordination/patrol.log")" = 1 ]
ok "M4 舊登記檔不刪（使用者資料）" [ -f "$AP/1" ]
approve 1 "審查 OK"; ok "review tab 判定 PASS 並保存 → PR APPROVED #1 <head>" last "^PR APPROVED #1 $H1$"
land0 --check 1; ok "不帶 PRLAND_REVIEW（規則 10d／platform）→ review PASS 也不核准（訊息寫 review PASS，不寫未核准）" last '^PR WAIT #1 review PASS（核准與合併只在 platform 執行 pr-merge.sh 時判定'
OUT=$(HERDR_PANE_ID=wD:pT PRLAND_REVIEW=1 bash "$R/scripts/pr-land.sh" --check 1 2>&1); ok "PRLAND_REVIEW＋在 herdr pane 內（agent）→ 不核准" last '^PR WAIT #1 PRLAND_REVIEW 只放行 platform 與推進器背景程序'
OUT=$(ANTHROPIC_BASE_URL=http://127.0.0.1:4000 PRLAND_REVIEW=1 bash "$R/scripts/pr-land.sh" --check 1 2>&1); ok "PRLAND_REVIEW＋moda 工作階段 → 不核准" last '^PR WAIT #1 PRLAND_REVIEW 只放行 platform 與推進器背景程序'
ok "登記不寫到 \$HOME 底下" [ ! -e "$HOME/.local/state/oh-my-moda/pr-approved/1" ]
land --check 1; ok "登記後 → PR READY #1 <head>" last "^PR READY #1 $H1$"
mkpr pr/fix-a scripts/foo.sh v3; open_ pr/fix-a "fix a v3" "$BODY"; H2=$(g rev-parse pr/fix-a)
land --check 1; ok "新 head 沒有 CI 結果 → WAIT CI PENDING" last '^PR WAIT #1 CI PENDING'
cires "$H2" 0 "$OKCI"
land --check 1; ok "head 變動 → 舊 head 的 review PASS 不適用 → WAIT 未核准" last "^PR WAIT #1 未核准（review tab 尚未判定 PASS"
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
echo success > "$L/run-99"; n1=$(cicalls 2); land 2; rm -f "$L/run-99"
ok "快取的失敗 run 已重跑成功 → 快取失效、重新查 CI（2026-12-14 #107）" bash -c '[ "$2" -gt "$1" ] && [[ $(tail -1 <<<"$3") != *未重跑* ]]' _ "$n1" "$(cicalls 2)" "$OUT"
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
land --check 3; ok "同一 head 未重跑 → 走快取" last '未重跑 CI 查詢'
echo success > "$L/run-503"; echo '{"jobs":[{"name":"scripts-e2e","status":"completed","conclusion":"success"},{"name":"lint","status":"completed","conclusion":"success"}]}' > "$L/jobs-503.json"
land --check 3; ok "被取消的 run 重跑成功 → 快取失效、READY（#833）" last "^PR READY #3 $HJ3"
rm -f "$L/run-503"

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
echo 2 > "$L/unk-1"; land --check 1; rm -f "$L/unk-1"; ok "前 2 次 UNKNOWN、重查後 MERGEABLE → READY" last "^PR READY #1 "
prset 1 '.mergeable="UNKNOWN"'; land --check 1; ok "mergeable UNKNOWN → WAIT" last '^PR WAIT #1 GitHub 尚未算出能否合併'
prset 1 '.mergeable="CONFLICTING"'; land --check 1; ok "mergeable CONFLICTING → FAIL" last '^PR FAIL #1 與 main 衝突'
prset 1 '.mergeable="MERGEABLE"'

echo "== 9 REQUIRES-USER（資源類／策略面路徑；2026-12-12 起與 pr_policy 分級同一份）"
mkpr pr/rel scripts/cargo-limit.sh r1; open_ pr/rel "rel" "$BODY"; ok "pr-open 提示 REQUIRES-USER" has "REQUIRES-USER scripts/cargo-limit.sh"
HR=$(g rev-parse pr/rel); cires "$HR" 0 "$OKCI"
land --check 4; ok "REQUIRES-USER、未判定 → WAIT 未核准 … REQUIRES-USER" last '^PR WAIT #4 未核准（.*REQUIRES-USER scripts/cargo-limit.sh'
approve 4 >/dev/null; land --check 4; ok "review PASS 也不合併 REQUIRES-USER → WAIT user-merge（等使用者在 GitHub 按 Merge）" last '^PR WAIT #4 user-merge：review 通過，但改到敏感路徑（scripts/cargo-limit.sh），等使用者在 GitHub 按 Merge$'
mkpr pr/root CLAUDE.md r; open_ pr/root "root" "$BODY"; HT=$(g rev-parse pr/root); cires "$HT" 0 "$OKCI"
land --check 5; ok "根目錄規則文件 CLAUDE.md → REQUIRES-USER" last '^PR WAIT #5 未核准（.*REQUIRES-USER CLAUDE.md'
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
PR WAIT #5 未核准（review tab 尚未判定 PASS）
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
ok "第二輪：讀結果 → review PASS 的 #12 也不推 platform（10d 只處理 SYNC；review PASS 由推進器以 pr-merge.sh 合併）" bash -c '! grep -q "prland-1[23]" <<<"$1"' _ "$P2"
ok "PR_POLL 內第二輪不重跑 --scan（gh pr list 只一次）" [ "$(grep -c '^gh pr list --state open' "$L/gh.log")" = 1 ]
OUT=$(cat "$CDX/prland-scan"); ok "--scan 不帶 PRLAND_REVIEW：#12（review PASS）、#13 都不核准" bash -c 'grep -q "^PR WAIT #12 review PASS" <<<"$1" && grep -q "^PR WAIT #13 未核准" <<<"$1"' _ "$OUT"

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
land --scan; ok "PR 仍 OPEN 的殘留標記不列 SYNC（只列判定行）" bash -c '! grep -q "^PR SYNC #15" <<<"$1" && grep -q "^PR WAIT #15 \(未核准\|review PASS\)" <<<"$1"' _ "$OUT"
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
ok "S1b HOME=<自備目錄含偽造登記> → 仍 WAIT 未核准（登記目錄寫死，不從 \$HOME 推）" last "^PR WAIT #$NFG 未核准（review tab 尚未判定 PASS"
OUT=$(HERDR_PANE_ID=wD:pT bash "$R/scripts/pr-approve.sh" "$NFG" "x" 2>&1)
ok "S1d pr-approve 已停用（任何 pane）→ FAIL" last '^PR FAIL pr-approve.sh 已停用'
ok "S1d 沒有寫登記" [ ! -e "$AP/$NFG" ]
prset "$NFG" '.state="CLOSED"'

PC=$(cd "$R" && bash -c '. scripts/lib-roles.sh; printf "%s\0" "$@" | pr_path_class' _ \
  scripts/hooks/git-guard.sh scripts/git-hooks/pre-push .github/workflows/ci.yml scripts/lib-roles.sh scripts/lib-batch.sh scripts/push-remote.sh \
  scripts/pr-land.sh scripts/pr-open.sh scripts/pr-approve.sh scripts/pump.sh .claude/settings.json .claude/settings.local.json \
  scripts/foo.sh docs/x.md tasks/a.md .claude/skills/s/SKILL.md AGENTS.md \
  oh-my-moda/crates/x/src/main.rs oh-my-moda/oh-my-moda/crates/y/src/lib.rs oh-my-moda-skills/crates/z/m.txt crates/q/a.txt \
  Cargo.toml Cargo.lock oh-my-moda/Cargo.toml oh-my-moda-skills/Cargo.lock tools/build.rs scripts/a.rs oh-my-moda/docs/r.md 2>&1)
OUT=$PC
for p in .claude/settings.json .claude/settings.local.json AGENTS.md; do   # 2026-12-16：pr/* 的 hooks／git-hooks／.github 改流程自動合併（見下一段白名單）
  ok "S3 pr_path_class：$p → USER（需使用者核准）" grep -qxF "USER	$p" <<<"$PC"; done
for p in scripts/foo.sh docs/x.md tasks/a.md .claude/skills/s/SKILL.md scripts/lib-roles.sh scripts/lib-batch.sh scripts/push-remote.sh \
         scripts/pr-land.sh scripts/pr-open.sh scripts/pr-approve.sh scripts/pump.sh oh-my-moda/docs/r.md \
         scripts/hooks/git-guard.sh scripts/git-hooks/pre-push .github/workflows/ci.yml; do   # 2026-12-12：流程腳本改 auto；2026-12-16：pr/* 防護／CI 也改 auto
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
prset 40 '.state="CLOSED"'; og update-ref -d refs/heads/pr/ren
w=$T/wt-pr_ren2; g worktree add -q -b pr/ren2 "$w" main; git -C "$w" mv scripts/cargo-limit.sh docs/cargo-limit.txt; git -C "$w" commit -qm "ren2"
open_ pr/ren2 "ren2" "$BODY"; NR2=$(prn)
ok "C1 把 scripts/cargo-limit.sh 改名移到 docs/ → REQUIRES-USER 列出舊路徑" has "REQUIRES-USER scripts/cargo-limit.sh"
[ -n "$NR2" ] && prset "$NR2" '.state="CLOSED"'

lcommit handoff/C5.md c5; mkpr pr/c5 docs/c5.md c5; open_ pr/c5 "c5" "$BODY"; NC5=$(prn); HC5=$(g rev-parse pr/c5); cires "$HC5" 0 "$OKCI"
lcommit handoff/C5b.md c5b; OM=$(omain)
land "$NC5"; ok "C5 一般模式未核准 → WAIT" last "^PR WAIT #$NC5 未核准（review tab 尚未判定 PASS"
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

echo "== C8 push-remote 推 main 前擋敏感路徑（push_policy.py，使用者 2026-12-09）"
lcommit handoff/C8.md c8; mkdir -p "$R/.claude/skills/x"; echo x > "$R/.claude/skills/x/SKILL.md"; echo x > "$R/scripts/pump.sh"
g add -- .claude/skills/x/SKILL.md scripts/pump.sh; g commit -qm "直接改 skill 與 pump" -- .claude/skills/x/SKILL.md scripts/pump.sh
OM=$(omain); : > "$L/herdr.log"
OUT=$(bash "$R/scripts/push-remote.sh" 2>&1); RC=$?
ok "C8 本機 main 含敏感路徑 → PUSH FAIL「敏感路徑須走 PR，由使用者合併」列出檔案、exit 1" bash -c '[ "$2" = 1 ] && l=$(tail -1 <<<"$1") && [[ $l == "PUSH FAIL PUSHPOLICY DENY 敏感路徑須走 PR，由使用者合併：2 個（"* ]] && [[ $l == *.claude/skills/x/SKILL.md* ]] && [[ $l == *scripts/pump.sh* ]] && [[ $l != *handoff/C8.md* ]]' _ "$OUT" "$RC"
ok "C8 拒推：origin main 未變、通知 triage" bash -c '[ "$1" = "$2" ] && grep -q "agent prompt" "$3"' _ "$(omain)" "$OM" "$L/herdr.log"
g reset -q --hard HEAD~1
OUT=$(bash "$R/scripts/push-remote.sh" 2>&1); RC=$?
ok "C8 只有交接單 → PUSH OK、origin main 前進" bash -c '[ "$2" = 0 ] && [[ $(tail -1 <<<"$1") == "PUSH OK "* ]] && [ "$(git -C "$3" rev-parse main)" = "$4" ]' _ "$OUT" "$RC" "$O" "$(g rev-parse main)"

STX=$(cd "$R" && bash -c '. scripts/lib-roles.sh; safe_text "$1" 50' _ "$(printf 'a\033[31mb\nc\td')$(printf '中%.0s' $(seq 100))")
OUT=$STX
ok "S5 safe_text 去控制字元（ESC、換行、tab）" bash -c '! LC_ALL=C grep -qP "[\x00-\x1f\x7f]" <<<"$1"' _ "$STX"
ok "S5 safe_text 依 UTF-8 字元截 50 字、結果是合法 UTF-8" bash -c '[ "$(LC_ALL=C.UTF-8 bash -c "printf %s \${#1}" _ "$1")" = 50 ] && iconv -f UTF-8 -t UTF-8 <<<"$1" >/dev/null' _ "$STX"
ok "S5 safe_text 內容正確" [ "$STX" = "a[31mbcd$(printf '中%.0s' $(seq 42))" ]
FM=$(cd "$R" && bash -c '. scripts/lib-roles.sh; COORD=$1; SYNC=$1; ROOT=$1; eval "$(sed -n "/^fail_msg()/p" scripts/pr-land.sh)"; fail_msg 9 0123456789abcdef "$2"' _ "$T" "$(printf 'x\033]0;evil\007y')$(printf '長%.0s' $(seq 600))")
ok "S5 fail_msg 原因去控制字元並截 400 字" bash -c '! LC_ALL=C grep -qP "[\x00-\x1f\x7f]" <<<"$1" && [ "$(grep -o 長 <<<"$1" | wc -l)" -le 400 ] && iconv -f UTF-8 -t UTF-8 <<<"$1" >/dev/null' _ "$FM"

echo "== 22 pr-merge.sh：pr/* PR（review tab 判定 → 腳本合併）與敏感路徑分級（pr_policy.py；user-merge 只審不合）"
pm() { OUT=$(bash "$R/scripts/pr-merge.sh" "$@" 2>&1); RC=$?; }
REC=$R/docs/coordination/.review-started
verdict() { # <n> <head> PASS|FAIL [其他 Reply 行]：寫開工紀錄（較舊）＋review 單（較新）＝成立的判定
  printf '%s %s wD:pR9 %s x\n' "$1" "$2" "$(date +%s)" > "$REC"; touch -d '-20 sec' "$REC"
  printf '# PR\n\n## Reply（review 判定寫在此行之後）\n**Head：** %s\n**Review：** %s\n%s\n' "$2" "$3" "${4:-}" > "$R/handoff/PR-$1-review.md"; }
ci_ok() { cires "$1" 0 "$OKCI"; }   # <PR head>：pr-land.sh 的 CI 判定（假 ci-result.sh＋預設 jobs 皆 success）
ncom() { find "$L" -maxdepth 1 -name "comment-$1-*" | wc -l; }
labels() { jq -r '[.labels[]?.name]|join(",")' "$L/gh/pr-$1.json"; }

# A：auto＋PASS → MERGED
mkpr pr/auto-a docs/auto-a.md a1; open_ pr/auto-a "auto a" "$BODY"; NA=$(prn); HA=$(g rev-parse pr/auto-a)
pm --check pr/auto-a; ok "A 無判定 → PR WAIT #n <url> <head>（--check）" last "^PR WAIT #$NA https://github.com/me/repo/pull/$NA $HA$"
pm pr/auto-a; ok "A 無判定的一般模式也只 WAIT：不推、不開、不合併" bash -c '[[ $(tail -1 <<<"$1") == "PR WAIT #'"$NA"' "* ]] && [ "$2" = 0 ] && [ "$(grep -c "^gh pr create --base main --head pr/auto-a" "$3")" = 1 ]' _ "$OUT" "$(merges "$NA")" "$L/gh.log"
verdict "$NA" "$HA" PASS
pm --check pr/auto-a; ok "A PASS 但 CI 尚無結果 → 接 pr-land.sh --check：PR WAIT … pr-land：PR WAIT（CI PENDING）" last "^PR WAIT #$NA \S+ $HA pr-land：PR WAIT #$NA CI PENDING"
ci_ok "$HA"
ok "R4 pr-merge 判定成立時保存 .pump/review-verdict-<n>-<head12>" [ "$(cat "$R/docs/coordination/.pump/review-verdict-$NA-${HA:0:12}" 2>/dev/null)" = "PASS $HA" ]
printf '999 %s wD:pR9 %s pr/other\n' "$(printf 'c%.0s' $(seq 40))" "$(date +%s)" > "$REC"   # R4：下一個 PR 的 review 開工（開工紀錄被覆寫）
land0 --check "$NA"; ok "A 規則 10d 的 pr-land（不帶 PRLAND_REVIEW）不把 review PASS 當核准 → WAIT review PASS（不推 platform）" last "^PR WAIT #$NA review PASS（核准與合併只在 platform"
OUT=$(PRLAND_REVIEW=1 bash "$R/scripts/pr-land.sh" --check "$NA" 2>&1); ok "A PRLAND_REVIEW=1＋review PASS → pr-land READY" last "^PR READY #$NA $HA$"
pm --check pr/auto-a; ok "A PASS＋auto＋CI 通過：--check → PR APPROVED、不合併" bash -c '[ "$(tail -1 <<<"$1")" = "PR APPROVED #'"$NA"'" ] && [ "$2" = 0 ]' _ "$OUT" "$(merges "$NA")"
pm --status pr/auto-a; ok "A --status → PR APPROVED（唯讀）" last "^PR APPROVED #$NA$"
pm pr/auto-a; MA=$(tail -1 <<<"$OUT" | grep -oP '^PR MERGED #[0-9]+ \K[0-9a-f]{40}$')
ok "A 一般模式 → PR MERGED <merge commit>" last "^PR MERGED #$NA [0-9a-f]{40}$"
ok "A 以 merge commit 合併（--match-head-commit＝判定的 head；第二親代＝head；GitHub main＝merge commit）" bash -c 'grep -q "^gh pr merge '"$NA"' --merge --match-head-commit '"$HA"'$" "$1" && [ "$(git --git-dir="$2" rev-list --parents -n1 "$3" | cut -d" " -f3)" = "'"$HA"'" ] && [ "$(git --git-dir="$2" rev-parse main)" = "$3" ]' _ "$L/gh.log" "$O" "$MA"
ok "A 遠端 pr/auto-a 已刪除；PASS 結構化留言一次" bash -c '[ -z "$1" ] && [ "$2" = 1 ] && grep -q "Review agent：PASS" "$3"/comment-'"$NA"'-*' _ "$(rhead pr/auto-a)" "$(ncom "$NA")" "$L"
pm pr/auto-a; ok "A 已合併重跑：冪等 PR MERGED、不再留言／合併" bash -c '[ "$(tail -1 <<<"$1")" = "PR MERGED #'"$NA $MA"'" ] && [ "$2" = 1 ] && [ "$3" = 1 ]' _ "$OUT" "$(ncom "$NA")" "$(merges "$NA")"

# B：user-merge（敏感路徑）＋PASS → WAIT、不合併、只留言一次
mkpr pr/um-b AGENTS.md b1; open_ pr/um-b "um b" "$BODY"; NB=$(prn); HB=$(g rev-parse pr/um-b); verdict "$NB" "$HB" PASS; ci_ok "$HB"
pm --check pr/um-b; ok "B 動 AGENTS.md：--check → PR WAIT … user-merge（敏感路徑：AGENTS.md）" last "^PR WAIT #$NB https://github.com/me/repo/pull/$NB $HB user-merge（敏感路徑：AGENTS.md）$"
pm pr/um-b; ok "B 一般模式同樣 WAIT user-merge、不呼叫 gh pr merge" bash -c '[[ $(tail -1 <<<"$1") == *" user-merge（敏感路徑：AGENTS.md）" ]] && [ "$2" = 0 ]' _ "$OUT" "$(merges "$NB")"
pm --check pr/um-b
ok "B user-merge 留言同一 head 只一次，說明只能 Create a merge commit" bash -c '[ "$1" = 1 ] && grep -q "Create a merge commit" "$2"/comment-'"$NB"'-* && grep -q "AGENTS.md" "$2"/comment-'"$NB"'-*' _ "$(ncom "$NB")" "$L"
pm --status pr/um-b; ok "B --status 唯讀：WAIT user-merge、不留言" bash -c '[[ $(tail -1 <<<"$1") == *"user-merge"* ]] && [ "$2" = 1 ]' _ "$OUT" "$(ncom "$NB")"
OUT=$(PRLAND_REVIEW=1 bash "$R/scripts/pr-land.sh" "$NB" 2>&1)
ok "B 直接以 PRLAND_REVIEW=1 執行 pr-land.sh 也繞不過敏感路徑（AGENTS.md 在 pr-land 白名單內）→ WAIT user-merge、不合併" bash -c '[[ $(tail -1 <<<"$1") == "PR WAIT #'"$NB"' user-merge："*"AGENTS.md"* ]] && [ "$2" = 0 ]' _ "$OUT" "$(merges "$NB")"

# C：review FAIL → label＋留言＋coordinator 單；新 head 重審
mkpr pr/fail-c docs/c.md c1; open_ pr/fail-c "fail c" "$BODY"; NCC=$(prn); HC=$(g rev-parse pr/fail-c)
verdict "$NCC" "$HC" FAIL "- docs/c.md｜實作缺陷｜理由甲"
CF=$R/handoff/PR-$NCC-review-fail-coordinator.md
pm --check pr/fail-c; ok "C FAIL → PR REJECTED #n review agent FAIL <coordinator 單>" last "^PR REJECTED #$NCC review agent FAIL $CF$"
ok "C coordinator 單：To coordinator、head、> 引用的理由；label review-fail；留言一次" bash -c 'grep -q "^\*\*To:\*\* coordinator（wD:p12）" "$1" && grep -q "（head '"$HC"'）" "$1" && grep -q "^> .*理由甲" "$1" && [ "$2" = review-fail ] && [ "$3" = 1 ]' _ "$CF" "$(labels "$NCC")" "$(ncom "$NCC")"
pm --check pr/fail-c; pm pr/fail-c
ok "C 重跑冪等：單只一段、留言仍一次、不合併" bash -c '[ "$(grep -c "^## 退回" "$1")" = 1 ] && [ "$2" = 1 ] && [ "$3" = 0 ] && [[ $(tail -1 <<<"$4") == "PR REJECTED #'"$NCC"' "* ]]' _ "$CF" "$(ncom "$NCC")" "$(merges "$NCC")" "$OUT"
mkpr pr/fail-c docs/c.md c2; open_ pr/fail-c "fail c" "$BODY"; HC2=$(g rev-parse pr/fail-c)
pm --check pr/fail-c; ok "C coordinator 重推新 head：本腳本加的 label 不算使用者退回 → WAIT 等新的 review" last "^PR WAIT #$NCC \S+ $HC2$"
verdict "$NCC" "$HC2" FAIL "- docs/c.md｜實作缺陷｜理由乙"; pm --check pr/fail-c
ok "C 新 head 再 FAIL → 追加一段（Reply 區仍在最後）" bash -c '[ "$(grep -c "^## 退回" "$1")" = 2 ] && grep -q "理由乙" "$1" && [ "$(tail -1 "$1")" = "## Reply" ]' _ "$CF"
verdict "$NCC" "$HC2" PASS; ci_ok "$HC2"; pm pr/fail-c
ok "C 新 head PASS → 移除本腳本加的 label 後合併" bash -c '[[ $(tail -1 <<<"$1") == "PR MERGED #'"$NCC"' "* ]] && grep -q "^gh pr edit '"$NCC"' --remove-label review-fail$" "$2"' _ "$OUT" "$L/gh.log"

# D：使用者加 label review-fail → 交 coordinator；E：作者不是本 repo 帳號 → FAIL；F：沒有 PR → NONE（不推不開）；G：分支名
mkpr pr/lbl-d docs/d.md d; open_ pr/lbl-d "d" "$BODY"; ND=$(prn); prset "$ND" '.labels=[{"name":"review-fail"}]'
pm --check pr/lbl-d; ok "D 使用者 label review-fail → PR REJECTED label review-fail（交 coordinator）" last "^PR REJECTED #$ND label review-fail $R/handoff/PR-$ND-review-fail-coordinator.md$"
mkpr pr/auth-e docs/e.md e; open_ pr/auth-e "e" "$BODY"; NE=$(prn); prset "$NE" '.author={"login":"someone"}'
pm --check pr/auth-e; ok "E 作者不是 gh 登入帳號 → PR FAIL（持續性）" last "^PR FAIL PR #$NE（pr/auth-e）的作者 someone 不是本 repo 帳號 me：.*（持續性"
mkpr pr/none-f docs/f.md f
pm pr/none-f; ok "F pr/* 沒有 PR：一般模式也 PR NONE，不推分支、不開 PR" bash -c '[ "$(tail -1 <<<"$1")" = "PR NONE" ] && [ -z "$2" ] && ! grep -q "^gh pr create .*--head pr/none-f" "$3"' _ "$OUT" "$(rhead pr/none-f)" "$L/gh.log"
pm --check pr/Bad; ok "G 分支名不合 → PR FAIL" last "^PR FAIL 分支名須為 batch-<YYYYMMDD-HHMM>、pr/<slug>、<TaskID>-… 或出版線修正分支"

# H：批次 PR（同一分級）
mkbatch() { # <batch> <TaskID> <檔> → 批次分支（標準任務合併）推到 origin
  local w=$T/wt-$1; g worktree add -q -b "$2-swe-1" "$T/wt-$2" main; mkdir -p "$(dirname "$T/wt-$2/$3")"; echo "$2" > "$T/wt-$2/$3"
  git -C "$T/wt-$2" add -A; git -C "$T/wt-$2" commit -qm "$2: x"; g worktree add -q -b "$1" "$w" main
  git -C "$w" merge -q --no-ff "$2-swe-1" -m "Merge branch '$2-swe-1' into $1"; g push -q origin "$1"; }
mkbatch batch-20261209-1200 SA-901 docs/t901.md; HB1=$(g rev-parse batch-20261209-1200)
fakepr 91 '{state:"OPEN",baseRefName:"main",headRefName:"batch-20261209-1200",headRefOid:"",isCrossRepository:false,author:{login:"me"},labels:[],reviewDecision:"",mergeCommit:null}'
verdict 91 "$HB1" PASS
pm --check batch-20261209-1200; ok "H 批次 auto＋PASS：--check → PR APPROVED #91（批次不看 CI rollup）" last "^PR APPROVED #91$"
pm batch-20261209-1200; ok "H 批次 auto＋PASS：一般模式 → PR MERGED（merge commit 含批次 head）" bash -c '[[ $(tail -1 <<<"$1") =~ ^PR\ MERGED\ #91\ ([0-9a-f]{40})$ ]] && git --git-dir="$2" merge-base --is-ancestor "$3" "${BASH_REMATCH[1]}"' _ "$OUT" "$O" "$HB1"
HXS=scripts/hooks/x.sh; mkbatch batch-20261209-1300 SA-902 "$HXS"; HB2=$(g rev-parse batch-20261209-1300)
fakepr 92 '{state:"OPEN",baseRefName:"main",headRefName:"batch-20261209-1300",headRefOid:"",isCrossRepository:false,author:{login:"me"},labels:[],reviewDecision:"",mergeCommit:null}'
verdict 92 "$HB2" PASS
pm --check batch-20261209-1300; ok "H 批次碰 scripts/hooks/ → --check 不回 APPROVED，回 WAIT user-merge" last "^PR WAIT #92 \S+ $HB2 user-merge（敏感路徑：$HXS）$"
pm batch-20261209-1300; ok "H 批次 user-merge：一般模式不合併、留言一次" bash -c '[[ $(tail -1 <<<"$1") == *"user-merge（敏感路徑：$4）" ]] && [ "$2" = 0 ] && [ "$3" = 1 ]' _ "$OUT" "$(merges 92)" "$(ncom 92)" "$HXS"
mkbatch batch-20261209-1500 SA-904 docs/t904.md; HB4=$(g rev-parse batch-20261209-1500)
fakepr 94 '{state:"OPEN",baseRefName:"main",headRefName:"batch-20261209-1500",headRefOid:"",isCrossRepository:false,author:{login:"me"},labels:[],reviewDecision:"APPROVED",mergeCommit:null}'
pm --check batch-20261209-1500; ok "R3 批次 reviewDecision＝APPROVED 但沒有 review 判定 → 不算通過（WAIT）" last "^PR WAIT #94 \S+ $HB4$"
prset 94 '.state="CLOSED"'
mkbatch batch-20261209-1600 SA-905 docs/t905.md; HB5=$(g rev-parse batch-20261209-1600)
fakepr 95 '{state:"OPEN",baseRefName:"main",headRefName:"batch-20261209-1600",headRefOid:"",isCrossRepository:true,author:{login:"me"},labels:[],reviewDecision:"",mergeCommit:null}'
fakepr 96 '{state:"OPEN",baseRefName:"main",headRefName:"batch-20261209-1600",headRefOid:"",isCrossRepository:false,author:{login:"evil"},labels:[],reviewDecision:"",mergeCommit:null}'
verdict 95 "$HB5" PASS
: > "$L/gh.log"; pm --check batch-20261209-1600; ok "R8 批次同名分支的 fork PR／他人 PR 不挑（PR NONE）" last "^PR NONE$"
ok "R8 不關閉、不合併、不留言 fork／他人 PR" bash -c '! grep -qE "^gh pr (close|merge|comment|edit) (95|96)" "$1"' _ "$L/gh.log"
for f in "$L"/gh/pr-*.json; do [ "$(jq -r .headRefName "$f")" = batch-20261209-1600 ] && prset "$(jq -r .number "$f")" '.state="CLOSED"'; done
mkbatch batch-20261209-1400 SA-903 docs/t903.md; HB3=$(g rev-parse batch-20261209-1400)
pm --status batch-20261209-1400; ok "H 批次沒有 PR：--status → PR NONE" last "^PR NONE$"
fakepr 93 '{state:"OPEN",baseRefName:"main",headRefName:"batch-20261209-1400",headRefOid:"",isCrossRepository:false,author:{login:"me"},labels:[],reviewDecision:"",mergeCommit:null}'
verdict 93 "$HB3" FAIL "- SA-903｜實作缺陷｜批次理由
- ZZ-1｜實作缺陷｜不在本批，忽略"
pm --check batch-20261209-1400; ok "H 批次 FAIL 逐任務：PR REJECTED（review 單）、寫 SA-903 verify-fail、label" bash -c '[ "$(tail -1 <<<"$1")" = "PR REJECTED #93 review agent FAIL（退回：SA-903） '"$R"'/handoff/PR-93-review.md" ] && grep -q "^\*\*分類：\*\* 實作缺陷" "$2" && [ "$3" = review-fail ] && [ ! -e "$4" ]' _ "$OUT" "$R/handoff/SA-903-verify-fail.md" "$(labels 93)" "$R/handoff/ZZ-1-verify-fail.md"

# I：review-start.sh 支援 pr/*
mkpr pr/rv-i scripts/rv.sh rv; open_ pr/rv-i "rv" "$BODY"; NI=$(prn); HI=$(g rev-parse pr/rv-i); rm -f "$REC" "$L/panes-on"
OUT=$(bash "$R/scripts/review-start.sh" pr/rv-i "$NI" "$HI" 2>&1)
ok "I review-start pr/* → REVIEW STARTED（開工紀錄第 5 欄＝分支）" bash -c '[ "$(tail -1 <<<"$1")" = "REVIEW STARTED wD:pR9 PR #'"$NI"'" ] && [ "$(cut -d" " -f1,2,3,5 "$2")" = "'"$NI $HI"' wD:pR9 pr/rv-i" ]' _ "$OUT" "$REC"
RDI=$R/docs/coordination/.review/PR-$NI
ok "I 審查資料：PR.diff（PR 完整 diff）、files.txt 有 commit 清單、review 單格式同批次（任務欄 —）" bash -c 'grep -q "scripts/rv.sh" "$1/PR.diff" && grep -q "pr/rv-i: scripts/rv.sh" "$1/files.txt" && grep -q "coordinator 的基礎設施 PR #'"$NI"'" "$2" && grep -q "^| —（pr/\* 沒有任務） | — | $1/PR.diff |" "$2" && [ "$(tail -1 "$2")" = "## Reply（review 判定寫在此行之後）" ]' _ "$RDI" "$R/handoff/PR-$NI-review.md"
ok "I herdr：以審查目錄為 cwd 開 review tab、無 Bash、dontAsk＋review-settings.json、派工" bash -c 'grep -q "^herdr tab create --workspace wD --label review --cwd $1 --no-focus" "$2" && grep -q "disallowedTools .Bash," "$2" && grep -qF "permission-mode dontAsk --settings '"'"'$1/review-settings.json'"'"'" "$2" && grep -q "\"defaultMode\": \"dontAsk\"" "$1/review-settings.json" && grep -q "^herdr agent prompt wD:pR9 請執行 .*PR-'"$NI"'-review.md" "$2"' _ "$RDI" "$L/herdr.log"
OUT=$(bash "$R/scripts/review-start.sh" pr/um-b "$NB" "$HB" 2>&1)
ok "R4 review-start：head 已有保存的判定 → REVIEW SKIP（不重審）" last "^REVIEW SKIP PR #$NB head ${HB:0:7} 已有判定"
rm -f "$R"/docs/coordination/.pump/review-verdict-*   # 以下驗 review-start 本身：清掉前面各段保存的判定
touch "$L/panes-on"; OUT=$(REVIEW_CAP=1 bash "$R/scripts/review-start.sh" pr/um-b "$NB" "$HB" 2>&1)
ok "I 分頁已達上限（REVIEW_CAP=1，進行中 1）→ REVIEW SKIP（多分頁、依排隊數開，PROC-review-parallel3）" last "^REVIEW SKIP 審查分頁已達上限 1"
rm -f "$L/panes-on" "$REC"; OUT=$(bash "$R/scripts/review-start.sh" pr/um-b "$NB" "$HB" 2>&1)
ok "I checks.md 列出資源類／策略面路徑（PASS 後改由使用者合併）" bash -c 'grep -q "資源類／策略面路徑" "$1" && grep -q "AGENTS.md（規則文件）" "$1"' _ "$R/docs/coordination/.review/PR-$NB/checks.md"
rm -f "$REC"; OUT=$(bash "$R/scripts/review-start.sh" 20261209-1400 93 "$HB3" 2>&1)
ok "I 批次 review-start 照舊：逐任務 diff 與合併單欄" bash -c '[ "$(tail -1 <<<"$1")" = "REVIEW STARTED wD:pR9 PR #93" ] && [ -f "$2/SA-903.diff" ] && grep -q "^### SA-903" "$2/files.txt" && grep -q "^| SA-903 | .*SA-903-merge-platform.md | $2/SA-903.diff | 1／0 |" "$3"' _ "$OUT" "$R/docs/coordination/.review/PR-93" "$R/handoff/PR-93-review.md"

# J：推進器規則 10b-pr（pr_pump.py worker／scan）與 pump.sh 接線
for f in "$L"/gh/pr-*.json; do n=${f##*/pr-}; n=${n%.json}; [ "$(jq -r .state "$f")" = OPEN ] && prset "$n" '.state="CLOSED"'; done
rm -f "$REC" "$L/panes-on" "$R"/docs/coordination/.pump/prq-scan* "$R"/docs/coordination/.pump/review-try-*
mkpr pr/q1 docs/q1.md q1; open_ pr/q1 q1 "$BODY"; N1=$(prn); H1Q=$(g rev-parse pr/q1)
mkpr pr/q2 docs/q2.md q2; open_ pr/q2 q2 "$BODY"; N2=$(prn)
mkpr pr/q3 docs/q3.md q3; open_ pr/q3 q3 "$BODY"; N3=$(prn); prset "$N3" '.author={"login":"someone"}'
worker() { OUT=$(cd "$R" && python3 -I "$R/scripts/py/pr_pump.py" --root "$R" worker --batch-pending "$1" 2>&1; echo "rc=$?"; cat "$R/docs/coordination/.pump/prq-scan" 2>&1); }
tabs() { grep -c '^herdr tab create' "$L/herdr.log" 2>/dev/null || true; }
T0=$(tabs); worker 1; sleep 1
ok "J 批次 PR 待審（--batch-pending 1）→ 不開 review tab；結果只含本帳號的 pr/*" bash -c '[ "$3" = "$1" ] && cut -f2 "$2" | grep -qx pr/q1 && cut -f2 "$2" | grep -qx pr/q2 && ! cut -f2 "$2" | grep -qx pr/q3' _ "$T0" "$R/docs/coordination/.pump/prq-scan" "$(tabs)"
worker 0; for _ in $(seq 1 40); do [ "$(tabs)" -ge $(( T0 + 2 )) ] && break; sleep 0.5; done; sleep 1
# 2026-12-24 PROC-review-parallel3：上限 3、依排隊數開（取代舊「只開一個」）：兩筆排隊、無分頁在跑 → 開 min(3, 2)=2 個，每張 PR 各一次，開工紀錄兩筆（pr/q1、pr/q2）
ok "J 沒有批次待審、排隊 pr/q1＋pr/q2、無分頁在跑 → 開 2 個 review tab（上限 3、依排隊數開）；每張 PR 一次；開工紀錄含 pr/q1、pr/q2" bash -c '[ "$3" = $(( $1 + 2 )) ] && [ "$(cut -d" " -f5 "$2" | sort | paste -sd, -)" = "pr/q1,pr/q2" ] && [ "$(grep -c "/PR-'"$N1"' --no-focus" "$4")" = 1 ] && [ "$(grep -c "/PR-'"$N2"' --no-focus" "$4")" = 1 ]' _ "$T0" "$REC" "$(tabs)" "$L/herdr.log"
# 分頁在跑（pr/q1 的 tab 仍在，pane 存活）：REVIEW_CAP=1 → 不開第二個；預設上限 3 → 只為排隊中的 pr/q2 開，pr/q1 不重開（同 PR 同 head 不重複）
printf '%s\n' "$N1 $H1Q wD:pR9 $(date +%s) pr/q1" > "$REC"; touch "$L/panes-on"; rm -f "$R"/docs/coordination/.pump/review-try-*
T1=$(tabs); C1=$(grep -c "/PR-$N1 --no-focus" "$L/herdr.log")
export REVIEW_CAP=1; worker 0; sleep 1; unset REVIEW_CAP
ok "J 分頁在跑（REVIEW_CAP=1，進行中 1）→ 不開第二個 review tab（上限）" [ "$(tabs)" = "$T1" ]
worker 0; for _ in $(seq 1 40); do [ "$(tabs)" -gt "$T1" ] && break; sleep 0.5; done; sleep 1
ok "J 分頁在跑（預設上限 3）→ 只為排隊中的 pr/q2 開一個；pr/q1 的 tab 不重開" bash -c '[ "$3" = $(( $1 + 1 )) ] && [ "$(grep -c "/PR-'"$N1"' --no-focus" "$2")" = "$4" ] && [ "$(cut -d" " -f5 "$5" | sort | paste -sd, -)" = "pr/q1,pr/q2" ]' _ "$T1" "$L/herdr.log" "$(tabs)" "$C1" "$REC"
rm -f "$L/panes-on"; verdict "$N1" "$H1Q" PASS; ci_ok "$H1Q"; worker 0
ok "J q1 PASS＋auto＋CI → worker 只記 PR APPROVED、不合併（2026-12-12 改由 platform 合併）" bash -c 'grep -qP "^'"$N1"'\tpr/q1\t[0-9a-f]{40}\tPR APPROVED #'"$N1"'\t$" "$1" && [ "$2" = 0 ]' _ "$R/docs/coordination/.pump/prq-scan" "$(merges "$N1")"
touch "$R/docs/coordination/.pump/prq-scan.started"
OUT=$(cd "$R" && PR_POLL=99999 python3 -I "$R/scripts/py/pr_pump.py" --root "$R" scan --batch-state "" 2>&1)
ok "J scan 對 PR APPROVED 推 platform 執行 pr-merge.sh pr/q1（一輪一則 key pr-merge-batch-<sha12>、600 秒）" bash -c 'grep -qP "^pr-merge-batch-[0-9a-f]{12}\t600\twD:pZ\t.*PR #'"$N1"'（head '"${H1Q:0:12}"'）：.*scripts/pr-merge\.sh pr/q1 " <<<"$1"' _ "$OUT"
echo '{"result":{"tabs":[{"tab_id":"tP","label":"platform"},{"tab_id":"tL","label":"lead"}]}}' > "$L/tabs.json"
echo '{"result":{"panes":[{"pane_id":"wD:pZ","tab_id":"tP"},{"pane_id":"wD:pT","tab_id":"tL"}]}}' > "$L/panes.json"
OUT=$(HERDR_PANE_ID=wD:pT HERDR_TAB_ID=tL ANTHROPIC_BASE_URL=http://127.0.0.1:4000 bash "$R/scripts/pr-merge.sh" pr/q1 2>&1)
ok "J lead pane（moda）執行 pr-merge.sh pr/q1 → 不合併" bash -c '[[ $(tail -1 <<<"$1") == *"合併只由 platform 或推進器背景執行"* ]] && [ "$2" = 0 ]' _ "$OUT" "$(merges "$N1")"
OUT=$(HERDR_PANE_ID=wD:pZ HERDR_TAB_ID=tP ANTHROPIC_BASE_URL=http://127.0.0.1:4000 bash "$R/scripts/pr-merge.sh" pr/q1 2>&1)
ok "J platform pane（moda）執行 pr-merge.sh pr/q1 → pr-land 合併（PR MERGED）" bash -c '[[ $(tail -1 <<<"$1") =~ ^PR\ MERGED\ \#'"$N1"'\ [0-9a-f]{40}$ ]] && [ "$2" = 1 ]' _ "$OUT" "$(merges "$N1")"
rm -f "$L/tabs.json" "$L/panes.json"
for _ in $(seq 1 40); do pgrep -f "$R/scripts/py/review_start.py" >/dev/null || break; sleep 0.5; done   # 背景 review-start 收尾後才清暫存
# J2：真實部署——推進器在 herdr pane 內（coordinator-watch.sh，環境帶 HERDR_PANE_ID／HERDR_TAB_ID／HERDR_ENV）執行規則 10b-pr 的 scan
prset "$N2" '.state="CLOSED"'   # 只留 q4，避免背景 review-start 改寫開工紀錄
mkpr pr/q4 docs/q4.md q4; open_ pr/q4 q4 "$BODY"; N4=$(prn); H4Q=$(g rev-parse pr/q4); verdict "$N4" "$H4Q" PASS; ci_ok "$H4Q"
rm -f "$R"/docs/coordination/.pump/prq-scan* "$R"/docs/coordination/.pump/prmerge-try-*
OUT=$(cd "$R" && HERDR_PANE_ID=wD:p12 HERDR_TAB_ID=wD:t1 HERDR_ENV=1 python3 -I "$R/scripts/py/pr_pump.py" --root "$R" scan --batch-state "" 2>&1)
for _ in $(seq 1 120); do grep -qP "^$N4\t" "$R/docs/coordination/.pump/prq-scan" 2>/dev/null && ! pgrep -f "pr_pump.py --root $R worker" >/dev/null && break; sleep 0.5; done
ok "J2 推進器帶 HERDR_PANE_ID 執行 scan → worker 去掉 pane 變數 → --check 仍判 PR APPROVED（PRLAND_REVIEW 放行）、worker 不合併" bash -c 'grep -qP "^'"$N4"'\tpr/q4\t[0-9a-f]{40}\tPR APPROVED #'"$N4"'\t$" "$1" && [ "$2" = 0 ]' _ "$R/docs/coordination/.pump/prq-scan" "$(merges "$N4")"
prset "$N4" '.state="CLOSED"'
ok "J pump.sh 接線（PROC-review-parallel3 改名 review-tab→review-tabs 逐分頁）：規則 10b-pr 以 scan 輸出推送、10c 以 review-tabs --panes-stdin 判斷" bash -c 'grep -qF "done < <(python3 -I \"\$ROOT/scripts/py/pr_pump.py\" --root \"\$ROOT\" scan --batch-state \"\${prs:-}\")" "$1" && grep -qF "pr_pump.py\" --root \"\$ROOT\" review-tabs --batch-file \"\${bf:-}\" --panes-stdin)" "$1" && ! grep -qF "review-tab --batch-file" "$1"' _ "$SRC/scripts/pump.sh"

echo "== 23 task PR（PR-PER-TASK：swe 以 task_pr.py 開 PR → merge-guard → review → gh pr merge → 本機 main 同步；衝突退回 swe；敏感路徑 user-merge；大量刪除無理由 FAIL）"
for f in "$L"/gh/pr-*.json; do n=${f##*/pr-}; n=${n%.json}; [ "$(jq -r .state "$f")" = OPEN ] && prset "$n" '.state="CLOSED"'; done
rm -f "$REC" "$L/panes-on" "$L/ci.sha" "$L/ct-on" "$R"/docs/coordination/.pump/prq-scan*
tpr() { local id=$1 w=$2; shift 2; OUT=$(cd "$w" && OMMD_TEST_ROOT=$R python3 -I "$R/scripts/py/task_pr.py" open "$id" "$@" 2>&1); RC=$?; }   # <ID> <worktree> [--title …] [--body-file -] < 說明（task_pr.py 不收 --root：測試以 OMMD_TEST_ROOT 注入；--body-file 只收 stdin 或 worktree 內檔案）
tprn() { tail -1 <<<"$OUT" | grep -oP '^TASKPR OPEN #\K[0-9]+'; }
mktask() { # <分支> <檔> <內容|->：從 main 開任務 worktree（$W/<分支>）並 commit（- ＝刪除該檔）
  local w=$W/$1; [ -d "$w" ] || g worktree add -q -b "$1" "$w" main
  if [ "$3" = - ]; then git -C "$w" rm -q -- "$2"; else mkdir -p "$(dirname "$w/$2")"; printf '%s\n' "$3" > "$w/$2"; git -C "$w" add -A; fi
  git -C "$w" commit -qm "${1%%-swe*}: $2"; }
# K1：開立 → review PASS → 合併 → main 同步
mktask SA-951-swe-21 oh-my-moda/crates/x/src/k1.rs 'pub fn k1() {}'; printf '**Task ID:** SA-951\n驗收：k1\n' > "$W/k1-body.md"
tpr SA-951 "$W/SA-951-swe-21" --title "k1 功能" --body-file - < "$W/k1-body.md"; NK1=$(tprn); HK1=$(g rev-parse SA-951-swe-21)
ok "K1 task_pr.py open → TASKPR OPEN、標題 [SA-951]、base main、遠端分支＝head、PR 紀錄（分支欄＋說明原文）" bash -c '[[ $(tail -1 <<<"$1") =~ ^TASKPR\ OPEN\ #[0-9]+\ https://github.com/me/repo/pull/[0-9]+\ '"$HK1"'$ ]] && [ "$(jq -r .title "$2")" = "[SA-951] k1 功能" ] && [ "$(jq -r .baseRefName "$2")" = main ] && [ "$3" = "'"$HK1"'" ] && grep -q "^\*\*分支：\*\* SA-951-swe-21$" "$4" && grep -q "^驗收：k1$" "$4"' _ "$OUT" "$L/gh/pr-$NK1.json" "$(rhead SA-951-swe-21)" "$R/handoff/SA-951-merge-platform.md"
pm --check SA-951-swe-21; ok "K1 無判定 → PR WAIT #n <url> <head>（等 review tab）" last "^PR WAIT #$NK1 https://github.com/me/repo/pull/$NK1 $HK1$"
rm -f "$REC"; OUT=$(bash "$R/scripts/review-start.sh" SA-951-swe-21 "$NK1" "$HK1" 2>&1)
ok "K1 review-start.sh 接受任務分支：開工紀錄第 5 欄＝分支、review 單列 SA-951 與 PR 紀錄" bash -c '[ "$(tail -1 <<<"$1")" = "REVIEW STARTED wD:pR9 PR #'"$NK1"'" ] && [ "$(cut -d" " -f5 "$3")" = SA-951-swe-21 ] && grep -q "^| SA-951 | .*SA-951-merge-platform.md | " "$2"' _ "$OUT" "$R/handoff/PR-$NK1-review.md" "$REC"
verdict "$NK1" "$HK1" PASS
pm --check SA-951-swe-21; ok "K1 PASS 但 CI 尚無結果 → WAIT（CI 未完成）" last "^PR WAIT #$NK1 \S+ $HK1 CI 未完成"
ci_ok "$HK1"
pm --check SA-951-swe-21; ok "K1 PASS＋auto＋CI → --check PR APPROVED、不合併" bash -c '[ "$(tail -1 <<<"$1")" = "PR APPROVED #'"$NK1"'" ] && [ "$2" = 0 ]' _ "$OUT" "$(merges "$NK1")"
OUT=$(HERDR_PANE_ID=wD:pX bash "$R/scripts/pr-merge.sh" SA-951-swe-21 2>&1)
ok "K1 在 platform 以外的 herdr pane 內執行一般模式 → 不合併" bash -c '[[ $(tail -1 <<<"$1") == *"合併只由 platform 或推進器背景執行"* ]] && [ "$2" = 0 ]' _ "$OUT" "$(merges "$NK1")"
pm SA-951-swe-21; MK1=$(tail -1 <<<"$OUT" | grep -oP '^PR MERGED #[0-9]+ \K[0-9a-f]{40}$')
ok "K1 一般模式 → gh pr merge --merge --match-head-commit <head> --subject → PR MERGED（GitHub main＝merge commit）" bash -c '[ -n "$3" ] && grep -qF "gh pr merge '"$NK1"' --merge --match-head-commit '"$HK1"' --subject Merge pull request #'"$NK1"' from me/SA-951-swe-21" "$1" && [ "$(git --git-dir="$2" rev-parse main)" = "$3" ]' _ "$L/gh.log" "$O" "$MK1"
ok "K1 本機 main 已同步含 merge commit；遠端任務分支已刪；收尾單推 platform＋task-landed 標記" bash -c 'git -C "$1" merge-base --is-ancestor "$2" main && [ -z "$3" ] && grep -q "^\*\*To:\*\* platform（wD:pZ）" "$1/handoff/PR-'"$NK1"'-done-platform.md" && [ -f "$1/docs/coordination/.pump/task-landed-'"$NK1"'" ]' _ "$R" "$MK1" "$(rhead SA-951-swe-21)"
pm SA-951-swe-21; ok "K1 重跑冪等：PR MERGED 同一 merge commit、不再合併" bash -c '[ "$(tail -1 <<<"$1")" = "PR MERGED #'"$NK1 $MK1"'" ] && [ "$2" = 1 ]' _ "$OUT" "$(merges "$NK1")"
# K3：敏感路徑 → user-merge（只審不合）
mktask SA-953-swe-23 oh-my-moda/crates/x/src/k3.rs 'pub fn k3() {}'; mktask SA-953-swe-23 .github/workflows/k3.yml 'on: push'
tpr SA-953 "$W/SA-953-swe-23" --title "k3" --body-file - < "$W/k1-body.md"; NK3=$(tprn); HK3=$(g rev-parse SA-953-swe-23); verdict "$NK3" "$HK3" PASS; ci_ok "$HK3"
pm --check SA-953-swe-23; ok "K3 動 .github/：--check → PR WAIT … user-merge（敏感路徑：.github/workflows/k3.yml）" last "^PR WAIT #$NK3 \S+ $HK3 user-merge（敏感路徑：.github/workflows/k3.yml）$"
pm SA-953-swe-23; ok "K3 一般模式同樣 WAIT user-merge、不呼叫 gh pr merge、留言一次" bash -c '[[ $(tail -1 <<<"$1") == *" user-merge（敏感路徑：.github/workflows/k3.yml）" ]] && [ "$2" = 0 ] && [ "$3" = 1 ]' _ "$OUT" "$(merges "$NK3")" "$(ncom "$NK3")"
# K5：PR 紀錄有「**暫緩合併：**」（2026-12-23 PR-HOLD）→ review／CI 照常，通過也 WAIT 暫緩合併、不合併；移除該行後照常合併
mktask SA-955-swe-25 oh-my-moda/crates/x/src/k5.rs 'pub fn k5() {}'
tpr SA-955 "$W/SA-955-swe-25" --title "k5" --body-file - < "$W/k1-body.md"; NK5=$(tprn); HK5=$(g rev-parse SA-955-swe-25); REC5=$R/handoff/SA-955-merge-platform.md
printf '\n**暫緩合併：** 等 v0.10.0 backport 備妥（PM 裁決）\n' >> "$REC5"
pm --check SA-955-swe-25; ok "K5 暫緩合併＋無判定 → 純 PR WAIT（照常排 review）" last "^PR WAIT #$NK5 \S+ $HK5$"
verdict "$NK5" "$HK5" PASS; ci_ok "$HK5"
pm --check SA-955-swe-25; ok "K5 暫緩合併＋PASS＋CI → --check PR WAIT … 暫緩合併（理由），不回 APPROVED" last "^PR WAIT #$NK5 \S+ $HK5 暫緩合併（等 v0.10.0 backport 備妥（PM 裁決）；"
pm SA-955-swe-25; ok "K5 一般模式同樣 WAIT 暫緩合併、不呼叫 gh pr merge" bash -c '[[ $(tail -1 <<<"$1") == *" 暫緩合併（"* ]] && [ "$2" = 0 ]' _ "$OUT" "$(merges "$NK5")"
grep -v '^\*\*暫緩合併：\*\*' "$REC5" > "$REC5.tmp" && mv "$REC5.tmp" "$REC5"
pm SA-955-swe-25; ok "K5 移除「**暫緩合併：**」行 → 下一輪照常合併（PR MERGED）" bash -c '[[ $(tail -1 <<<"$1") == "PR MERGED #'"$NK5"' "* ]] && [ "$2" = 1 ]' _ "$OUT" "$(merges "$NK5")"
# K4：crates 淨刪除 >150 行、PR 說明沒有「**大量刪除：**」→ merge-guard FAIL；補理由後通過
seq -f '// %g' 1 200 > "$R/oh-my-moda/crates/x/src/big.rs"; g add -A; g commit -qm "base: big.rs"; g push -q origin main
mktask SA-954-swe-24 oh-my-moda/crates/x/src/big.rs -
tpr SA-954 "$W/SA-954-swe-24" --title "k4" --body-file - < "$W/k1-body.md"; NK4=$(tprn); HK4=$(g rev-parse SA-954-swe-24); VF4=$R/handoff/SA-954-verify-fail.md
pm --check SA-954-swe-24
ok "K4 大量刪除沒有理由 → PR REJECTED merge-guard FAIL、寫 verify-fail（實作缺陷）、label merge-fail、不合併" bash -c '[ "$(tail -1 <<<"$1")" = "PR REJECTED #'"$NK4"' merge-guard FAIL（退回：SA-954） '"$VF4"'" ] && grep -q "淨刪除 200 行" "$2" && grep -q "^\*\*分類：\*\* 實作缺陷" "$2" && [ "$3" = merge-fail ] && [ "$4" = 0 ]' _ "$OUT" "$VF4" "$(labels "$NK4")" "$(merges "$NK4")"
pm --check SA-954-swe-24; ok "K4 同一 head 重跑：verify-fail 不重複、留言一次" bash -c '[ "$(grep -c "merge-guard FAIL（head" "$1")" = 1 ] && [ "$2" = 1 ]' _ "$VF4" "$(ncom "$NK4")"
printf '**Task ID:** SA-954\n**大量刪除：** 移除廢棄的 big 模組\n' > "$W/k4-body.md"
tpr SA-954 "$W/SA-954-swe-24" --body-file - < "$W/k4-body.md"
ok "K4 補理由重推：同一張 PR 更新說明（標題沿用 PR 紀錄）" bash -c '[[ $(tail -1 <<<"$1") == "TASKPR OPEN #'"$NK4"' "* ]] && [ "$(jq -r .title "$2")" = "[SA-954] k4" ] && grep -q "大量刪除" "$3"' _ "$OUT" "$L/gh/pr-$NK4.json" "$L/body-$NK4"
pm --check SA-954-swe-24; ok "K4 PR 說明有「**大量刪除：** <理由>」→ merge-guard 通過，進 review（WAIT）" last "^PR WAIT #$NK4 \S+ $HK4$"
# K2：mergeable＝CONFLICTING → WAIT conflict、推該任務的 swe tab（沒有 → lead）；不代解、不合併
mktask SA-952-swe-22 oh-my-moda/crates/x/src/main.rs 'fn main(){ k2(); }'
tpr SA-952 "$W/SA-952-swe-22" --title "k2" --body-file - < "$W/k1-body.md"; NK2=$(tprn); HK2=$(g rev-parse SA-952-swe-22)
echo 'fn main(){ other(); }' > "$R/oh-my-moda/crates/x/src/main.rs"; g commit -qam "SA-999: main 先改同一行"; g push -q origin main
prset "$NK2" '.mergeable="CONFLICTING"'; verdict "$NK2" "$HK2" PASS; ci_ok "$HK2"
pm --check SA-952-swe-22; ok "K2 CONFLICTING → PR WAIT … conflict（review PASS 也不合併）" last "^PR WAIT #$NK2 \S+ $HK2 conflict（與 main 衝突"
pm SA-952-swe-22; ok "K2 一般模式也只 WAIT conflict：不合併、不寫 verify-fail、分支不被改動" bash -c '[[ $(tail -1 <<<"$1") == *" conflict（"* ]] && [ "$2" = 0 ] && [ ! -e "$3" ] && [ "$(git -C "$4" rev-parse SA-952-swe-22)" = "'"$HK2"'" ]' _ "$OUT" "$(merges "$NK2")" "$R/handoff/SA-952-verify-fail.md" "$R"
printf '%s\tSA-952-swe-22\t%s\t%s\t\n' "$NK2" "$HK2" "$(tail -1 <<<"$OUT")" > "$R/docs/coordination/.pump/prq-scan"; touch "$R/docs/coordination/.pump/prq-scan.started"
printf '**Task ID:** SA-952\n' > "$R/handoff/SA-952-swe-22.md"   # swe tab 以最新派工單指向的分支認定（B2）
echo '{"result":{"tabs":[{"tab_id":"t22","label":"swe-22"},{"tab_id":"t5","label":"swe-5"}]}}' > "$L/tabs.json"
echo '{"result":{"panes":[{"pane_id":"wD:pS22","tab_id":"t22"},{"pane_id":"wD:pS5","tab_id":"t5"}]}}' > "$L/panes.json"
OUT=$(cd "$R" && PR_POLL=99999 python3 -I "$R/scripts/py/pr_pump.py" --root "$R" scan --batch-state "" 2>&1)
ok "K2 scan：衝突推該任務的 swe tab（swe-22 的 pane）在自己的 worktree 併 main、重推；不推 lead" bash -c 'grep -qP "^swe-taskconflict-'"$NK2"'-[0-9a-f]{12}\t1800\twD:pS22\t.*git -C \S*SA-952-swe-22 merge main.*task_pr.py open SA-952" <<<"$1" && ! grep -q "wD:pT" <<<"$1"' _ "$OUT"
rm -f "$L/tabs.json" "$L/panes.json"
OUT=$(cd "$R" && PR_POLL=99999 python3 -I "$R/scripts/py/pr_pump.py" --root "$R" scan --batch-state "" 2>&1)
ok "K2 scan：該任務沒有 swe tab → 寫衝突退回單（規則 10 swe-fix 開 swe），不推 lead" bash -c '! grep -q "wD:pT" <<<"$1" && grep -q "^\*\*退回原因：\*\* 衝突" "$2" && grep -q "^\*\*分類：\*\* 實作缺陷" "$2"' _ "$OUT" "$R/handoff/SA-952-verify-fail.md"

echo "== 24 main CI 壞了（2026-12-16）：PR 的 CI 失敗與 main 相同 → WAIT（不快取、不通知）；main 修好 → FAIL，通知附「併 main 重推」提示"
mkpr pr/main-red scripts/mr.sh m1; open_ pr/main-red "mr" "$BODY"; NM=$(grep -oP '^PR OPEN #\K[0-9]+' <<<"$OUT"); HM=$(g rev-parse pr/main-red); approve "$NM" "ok" >/dev/null
cires "$HM" 1 "CI FAIL 99 job=lint"; MS=$R/docs/coordination/.pump/main-ci-state; mkdir -p "${MS%/*}"
printf '{"status":"fail","sha":"%s","run":"900","jobs":["lint"],"tests":[],"aborts":[],"build":false}' "$(printf 'a%.0s' {1..40})" > "$MS"
: > "$L/herdr.log"; land "$NM"
ok "與 main 相同 → PR WAIT（exit 2）" bash -c '[[ $(tail -1 <<<"$1") == "PR WAIT #$3 CI 失敗與 main 相同（main aaaaaaaaaaaa 壞了，run 900；"* ]] && [ "$2" = 2 ]' _ "$OUT" "$RC" "$NM"
ok "WAIT 不通知 coordinator、不寫 CI 失敗快取" bash -c '[ "$(grep -c "agent prompt wD:p12" "$1")" = 0 ] && ! ls "$2/.pr-land-cache/$3-"* >/dev/null 2>&1' _ "$L/herdr.log" "$R/docs/coordination" "$NM"
printf '{"status":"fail","sha":"%s","run":"900","jobs":["scripts-e2e"],"tests":[],"aborts":[],"build":false}' "$(printf 'a%.0s' {1..40})" > "$MS"
land --check "$NM"; ok "main 失敗的是別的 job → 照舊 PR FAIL" last "^PR FAIL #$NM CI FAIL 99 job=lint$"
rm -rf "$R/docs/coordination/.pr-land-cache"; printf '{"status":"pass","sha":"%s","run":"901"}' "$(printf 'b%.0s' {1..40})" > "$MS"
land "$NM"; ok "main 修好 → PR FAIL，通知 coordinator 附「併最新 main 重推」提示" bash -c '[[ $(tail -1 <<<"$1") == "PR FAIL #$3 CI FAIL 99 job=lint" ]] && grep -q "main 已修好" "$2"' _ "$OUT" "$L/herdr.log" "$NM"

echo "== 25 CI ERROR 無基準（2026-12-23 PR #616／#602）：merge-base 太舊 → PR FAIL（快取、通知一次），不是 PR ERROR 暫時性錯誤"
mkpr pr/no-base scripts/nb.sh n1; open_ pr/no-base "nb" "$BODY"; NB=$(grep -oP '^PR OPEN #\K[0-9]+' <<<"$OUT"); HB=$(g rev-parse pr/no-base); approve "$NB" "ok" >/dev/null
cires "$HB" 3 "CI ERROR 無基準：main 往回 10 頁的 push run 中沒有 abc 祖先且有 build／test 結果的 run（merge-base 太舊，不是暫時性錯誤）：請在 PR 分支合入最新 main 後重推"
rm -rf "$R/docs/coordination/.pr-land-cache"; : > "$L/herdr.log"; land --scan
ok "--scan：無基準 → PR FAIL（不是 PR ERROR）" bash -c 'grep -q "^PR FAIL #$2 CI ERROR 無基準：" <<<"$1" && ! grep -q "^PR ERROR #$2 " <<<"$1"' _ "$OUT" "$NB"
ok "通知 coordinator 一次、附合入最新 main 的指示" bash -c '[ "$(grep -c "PR #$2（head" "$1")" = 1 ] && grep -q "請在 PR 分支合入最新 main" "$1"' _ "$L/herdr.log" "$NB"
n0=$(cicalls "$NB"); land --scan
ok "下一輪：走快取（不再呼叫 ci-result）、不重複通知" bash -c '[ "$1" = "$2" ] && [ "$(grep -c "PR #$4（head" "$3")" = 1 ]' _ "$n0" "$(cicalls "$NB")" "$L/herdr.log" "$NB"
ok "沒有寫暫時性錯誤計數" [ ! -e "$R/docs/coordination/.pr-land-err-$NB" ]

echo "== 20 SAFE：真 repo 與真 HOME 的相關狀態沒有被動到"
ok "真 repo 的 pr/ 分支、登記目錄、同步標記、快取、通知紀錄前後相同" [ "$(safe_snap)" = "$SAFE0" ]

echo
[ "$NF" -eq 0 ] || { echo "失敗摘要："; printf '  - %s\n' "${FAILS[@]}"; }
echo "通過 $NP，失敗 $NF"
if [ "$NF" -eq 0 ]; then echo "E2E PASS $NP"; exit 0; else echo "E2E FAIL $NF/$((NP+NF))"; exit 1; fi
