#!/usr/bin/env bash
# push-remote.sh --branch 的沙盒測試：假 repo（被測腳本複製後改指向它）＋本機 bare repo 當 origin＋假 gh／gitleaks／herdr。
# 覆蓋：遠端沒有分支 → 推；遠端是祖先 → 直接推（不刪）；遠端不是祖先（批次重建）→ 先刪再推（不 force）；非 batch-* → 拒絕；
#       --quiet 失敗不通知 triage、非 quiet 失敗通知；刪除失敗 → FAIL 且遠端不變。
#       pr/<slug>（2026-12-08）：OMMD_PR_PUSH=1 才推；拒絕 pr/、pr/A、pr/../x、pr/a/b、pr/a..b、main；重建 → 先刪再推。
# 用法：bash scripts/tests/push-remote-branch-test.sh     相依：bash、git、jq、coreutils、flock
# 最後一行：E2E PASS <n> | E2E FAIL <失敗數>/<總數>；exit 0／1；前置中止 exit 2
set -u
SRC=$(cd "$(dirname "$0")/../.." && pwd)
T=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/ommd-push-branch-test.XXXXXX") || exit 2
REALHOME=$HOME
trap 'export HOME=$REALHOME; rm -rf "$T"' EXIT
export HOME=$T/home GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=$T/home/.gitconfig
mkdir -p "$HOME"; printf '[user]\n\tname = t\n\temail = t@example.invalid\n[init]\n\tdefaultBranch = main\n' > "$GIT_CONFIG_GLOBAL"
R=$T/repo; O=$T/origin.git; FB=$T/bin; L=$T/log; mkdir -p "$R/scripts" "$FB" "$L"
REAL=/home/ubuntu/Workspace/oh-my-moda
for s in push-remote.sh lib-roles.sh; do sed "s#$REAL#$R#g" "$SRC/scripts/$s" > "$R/scripts/$s"; done
grep -q "$REAL" "$R/scripts/push-remote.sh" "$R/scripts/lib-roles.sh" && { echo "ABORT 複製的腳本仍指向真 repo"; exit 2; }
git init -q --bare "$O"
g() { git -C "$R" "$@"; }
g init -q; mkdir -p "$R/docs/coordination" "$R/handoff" "$R/oh-my-moda/crates"; echo x > "$R/a.txt"; g add -A; g commit -qm base; g remote add origin "$O"
cat > "$FB/gh" <<EOF
#!/usr/bin/env bash
echo "gh \$*" >> "$L/gh.log"
case "\$1 \$2" in
  "repo view") echo me/repo ;;
  "api -X") [ -f "$L/gh-delete-fail" ] && exit 1
    p=\$4; case "\$p" in repos/me/repo/git/refs/heads/batch-*|repos/me/repo/git/refs/heads/pr/*) git --git-dir="$O" update-ref -d "refs/\${p#repos/me/repo/git/refs/}" ;; *) exit 1 ;; esac ;;
  *) exit 1 ;;
esac
EOF
printf '#!/usr/bin/env bash\nexit 0\n' > "$FB/gitleaks"
printf '#!/usr/bin/env bash\necho "herdr $*" >> "%s/herdr.log"\n' "$L" > "$FB/herdr"
chmod +x "$FB"/*; export PATH=$FB:$PATH

NP=0; NF=0; FAILS=(); OUT=""
pr() { OUT=$(bash "$R/scripts/push-remote.sh" "$@" 2>&1); }
ok() { local n=$1; shift; if "$@"; then NP=$((NP+1)); echo "  PASS $n"; else NF=$((NF+1)); FAILS+=("$n"); echo "  FAIL $n"; tail -5 <<<"$OUT" | sed 's/^/      | /'; fi; }
last() { [[ $(tail -1 <<<"$OUT") =~ $1 ]]; }
rhead() { git --git-dir="$O" rev-parse -q --verify "refs/heads/$1"; }
B=batch-20261208-1200

echo "== 1 遠端沒有分支 → 推"
g branch -q "$B"; g checkout -q "$B"; echo 1 > "$R/b.txt"; g add b.txt; g commit -qm b1; g checkout -q main
pr --branch "$B" --quiet; ok "PUSH OK" last "^PUSH OK 分支 $B$"
ok "遠端＝本機" [ "$(rhead "$B")" = "$(g rev-parse "$B")" ]

echo "== 2 遠端是祖先 → 直接推、不刪"
: > "$L/gh.log"; g checkout -q "$B"; echo 2 > "$R/b.txt"; g commit -qam b2; g checkout -q main
pr --branch "$B" --quiet; ok "PUSH OK" last "^PUSH OK 分支 $B$"
ok "遠端前進到本機" [ "$(rhead "$B")" = "$(g rev-parse "$B")" ]
ok "沒有呼叫 DELETE" bash -c "! grep -q DELETE '$L/gh.log'"

echo "== 3 遠端不是祖先（重建）→ 先刪再推，不 force"
old=$(rhead "$B"); g branch -q -f "$B" main; g checkout -q "$B"; echo 3 > "$R/c.txt"; g add c.txt; g commit -qm rebuilt; g checkout -q main
pr --branch "$B" --quiet; ok "PUSH OK" last "^PUSH OK 分支 $B$"
ok "呼叫 DELETE refs/heads/$B" grep -q "api -X DELETE repos/me/repo/git/refs/heads/$B" "$L/gh.log"
ok "遠端＝重建後的本機" [ "$(rhead "$B")" = "$(g rev-parse "$B")" ]
ok "舊 head 不是新 head 的祖先（確實是重建）" bash -c "! git -C '$R' merge-base --is-ancestor '$old' '$B'"
ok "沒有使用 force" bash -c "! grep -n -- '--force\|+refs' '$R/scripts/push-remote.sh' | grep -v '^[0-9]*:#' | grep -q push"

echo "== 4 非 batch-* 分支 → 拒絕、不推不刪"
: > "$L/gh.log"; : > "$L/herdr.log"; g branch -q feature-x
pr --branch feature-x --quiet; ok "PUSH FAIL" last '^PUSH FAIL --branch 只接受 batch-'
ok "遠端沒有 feature-x" bash -c "! git --git-dir='$O' rev-parse -q --verify refs/heads/feature-x"
ok "沒有呼叫 gh" bash -c "! grep -q . '$L/gh.log'"
ok "--quiet：不通知 triage" bash -c "! grep -q . '$L/herdr.log'"
pr --branch main; ok "main 也拒絕" last '^PUSH FAIL --branch 只接受 batch-'
ok "非 quiet：通知 triage（批次分支文字）" grep -q "push 批次分支 main 到 GitHub 失敗" "$L/herdr.log"

echo "== 5 刪除失敗 → FAIL、遠端不變"
g branch -q -f "$B" main; g checkout -q "$B"; echo 5 > "$R/d.txt"; g add d.txt; g commit -qm rebuilt2; g checkout -q main
before=$(rhead "$B"); touch "$L/gh-delete-fail"
pr --branch "$B" --quiet; ok "PUSH FAIL 刪除失敗" last "^PUSH FAIL 刪除遠端舊批次分支 $B"
ok "遠端不變" [ "$(rhead "$B")" = "$before" ]
rm -f "$L/gh-delete-fail"

echo "== 6 pr/<slug>（非批次 PR，pr-open.sh 以 OMMD_PR_PUSH=1 呼叫）"
P=pr/fix-a.1_b; g branch -q "$P" main; g checkout -q "$P"; echo 6 > "$R/e.txt"; g add e.txt; g commit -qm pr1; g checkout -q main
: > "$L/gh.log"; : > "$L/herdr.log"
pr --branch "$P" --quiet; ok "沒有 OMMD_PR_PUSH → 拒絕" last "^PUSH FAIL PR 分支 $P 只能由 pr-open.sh 推"
ok "拒絕時遠端沒有 $P" bash -c "! git --git-dir='$O' rev-parse -q --verify 'refs/heads/$P'"
export OMMD_PR_PUSH=1
pr --branch "$P" --quiet; ok "OMMD_PR_PUSH=1 → PUSH OK" last "^PUSH OK 分支 $P$"
ok "遠端＝本機" [ "$(rhead "$P")" = "$(g rev-parse "$P")" ]
for bad in pr/ pr/A pr/../x pr/a/b pr/a..b pr/-x main; do
  g branch -q "$bad" main 2>/dev/null
  pr --branch "$bad" --quiet; ok "拒絕 $bad" bash -c '[[ $(tail -1 <<<"$1") =~ ^PUSH\ FAIL\ (--branch\ 只接受|PR\ 分支) ]]' _ "$OUT"
done
ok "拒絕的名稱都沒推上遠端" bash -c "[ \"\$(git --git-dir='$O' for-each-ref --format='%(refname)' refs/heads/pr/ | grep -vxc 'refs/heads/$P')\" = 0 ]"
ok "拒絕時沒有呼叫 gh" bash -c "! grep -q . '$L/gh.log'"
old=$(rhead "$P"); g branch -q -f "$P" main; g checkout -q "$P"; echo 7 > "$R/f.txt"; g add f.txt; g commit -qm pr-rebuilt; g checkout -q main
pr --branch "$P" --quiet; ok "pr/ 重建 → PUSH OK" last "^PUSH OK 分支 $P$"
ok "pr/ 重建：呼叫 DELETE refs/heads/$P" grep -q "api -X DELETE repos/me/repo/git/refs/heads/$P" "$L/gh.log"
ok "pr/ 重建：遠端＝本機" [ "$(rhead "$P")" = "$(g rev-parse "$P")" ]
ok "pr/ 重建：舊 head 不是新 head 祖先" bash -c "! git -C '$R' merge-base --is-ancestor '$old' '$P'"
pr --branch "$B" --quiet; ok "OMMD_PR_PUSH 不影響 batch-*" last "^PUSH OK 分支 $B$"
unset OMMD_PR_PUSH

echo
[ "$NF" -eq 0 ] || { echo "失敗摘要："; printf '  - %s\n' "${FAILS[@]}"; }
echo "通過 $NP，失敗 $NF"
if [ "$NF" -eq 0 ]; then echo "E2E PASS $NP"; exit 0; else echo "E2E FAIL $NF/$((NP+NF))"; exit 1; fi
