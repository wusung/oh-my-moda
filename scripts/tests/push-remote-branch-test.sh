#!/usr/bin/env bash
# push-remote.sh --branch 的沙盒測試：假 repo（被測腳本複製後改指向它）＋本機 bare repo 當 origin＋假 gh／gitleaks／herdr。
# 覆蓋：遠端沒有分支 → 推；遠端是祖先 → 直接推（不刪）；遠端不是祖先（批次重建）→ 先刪再推（不 force）；非 batch-*／release/v<X.Y.Z>／hotfix/v<X.Y.Z> → 拒絕（含 release/foo、release/v1.2、前導零 v01.2.3／v1.02.3、main）；沒有 OMMD_RELEASE_PUSH 的出版分支 → 拒絕；gitleaks 發現 → exit 4（含只補推 tag 路徑）；gitleaks 執行錯誤（exit 1、報告空）→ exit 1、訊息「執行錯誤（非憑證）」；release／hotfix 推送與重設／重建後先刪再推；
#       --quiet 失敗不通知 triage、非 quiet 失敗通知；刪除失敗 → FAIL 且遠端不變。
#       一般模式推 main 撞 PR 合併（2026-12-23）：fetch first／cannot lock ref → PUSH SKIP 不通知、持續 > 10 分鐘通知一次、同步後 PUSH OK 清狀態；tag 被拒、gitleaks、push_policy DENY 照舊通知。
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
R=$T/repo; O=$T/origin.git; FB=$T/bin; L=$T/log; mkdir -p "$R/scripts/py" "$FB" "$L"
REAL=/home/ubuntu/Workspace/oh-my-moda
for s in push-remote.sh lib-roles.sh lib-batch.sh py/pr_lib.py py/review_state.py py/gitleaks_scan.py py/push_policy.py py/pr_policy.py py/push_race.py; do sed "s#$REAL#$R#g" "$SRC/scripts/$s" > "$R/scripts/$s"; done
grep -q "$REAL" "$R/scripts/push-remote.sh" "$R/scripts/lib-roles.sh" "$R/scripts/lib-batch.sh" "$R/scripts/py/pr_lib.py" && { echo "ABORT 複製的腳本仍指向真 repo"; exit 2; }
git init -q --bare "$O"
g() { git -C "$R" "$@"; }
g init -q; mkdir -p "$R/docs/coordination" "$R/handoff" "$R/oh-my-moda/crates"; echo x > "$R/a.txt"; g add -A; g commit -qm base; g remote add origin "$O"
cat > "$FB/gh" <<EOF
#!/usr/bin/env bash
echo "gh \$*" >> "$L/gh.log"
case "\$1 \$2" in
  "repo view") echo me/repo ;;
  "api -X") [ -f "$L/gh-delete-fail" ] && exit 1
    p=\$4; case "\$p" in repos/me/repo/git/refs/heads/batch-*|repos/me/repo/git/refs/heads/pr/*|repos/me/repo/git/refs/heads/release/v*|repos/me/repo/git/refs/heads/hotfix/v*) git --git-dir="$O" update-ref -d "refs/\${p#repos/me/repo/git/refs/}" ;; *) exit 1 ;; esac ;;
  *) exit 1 ;;
esac
EOF
# 假 gitleaks：$L/gitleaks-fail＝發現疑似憑證（報告 1 筆、exit 1）；$L/gitleaks-err＝工具錯誤（磁碟滿：stderr FTL、報告 0 byte、exit 1）
cat > "$FB/gitleaks" <<EOF
#!/usr/bin/env bash
rep=; while [ \$# -gt 0 ]; do [ "\$1" = -r ] && rep=\$2; shift; done
[ -e "$L/gitleaks-err" ] && { : > "\$rep"; echo "FTL failed to write report error=\"write \$rep: no space left on device\"" >&2; exit 1; }
[ -e "$L/gitleaks-fail" ] && { echo '[{"RuleID":"generic-api-key","File":"r4.txt","Commit":"abcdef0123456789"}]' > "\$rep"; exit 1; }
echo '[]' > "\$rep"; exit 0
EOF
printf '#!/usr/bin/env bash\necho "herdr $*" >> "%s/herdr.log"\n' "$L" > "$FB/herdr"
# 假 git：$L/push-out 存在時 `git push` 印出該檔、exit 1（模擬 GitHub 的 cannot lock ref）；其餘交給真 git
printf '#!/usr/bin/env bash\n[ "$1" = push ] && [ -f %q ] && { cat %q; exit 1; }\nexec %q "$@"\n' "$L/push-out" "$L/push-out" "$(command -v git)" > "$FB/git"
chmod +x "$FB"/*; export PATH=$FB:$PATH

NP=0; NF=0; FAILS=(); OUT=""
pr()  { OUT=$(bash "$R/scripts/push-remote.sh" "$@" 2>&1); RC=$?; }
rpr() { OUT=$(OMMD_RELEASE_PUSH=1 bash "$R/scripts/push-remote.sh" "$@" 2>&1); RC=$?; }   # release.sh 推出版分支時設 OMMD_RELEASE_PUSH=1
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
pr --branch "$P" --quiet; ok "沒有 OMMD_PR_PUSH → 拒絕" last "^PUSH FAIL PR 分支 $P 只能由 pr-open.sh／task_pr.py 推"
# task／fix 分支（task_pr.py；分類 scripts/py/pr_lib.py push-kind）同 pr/*：沒有 OMMD_PR_PUSH 拒絕；backport 不是 PR 分支 → 格式不合拒絕
for tb in SA-1-swe-2 RELEASE-v0.2.0-x SA-1-backport-v0.2.0; do g branch -q "$tb" main; pr --branch "$tb" --quiet; ok "沒有 OMMD_PR_PUSH → 拒絕 $tb" last '^PUSH FAIL (PR 分支|--branch 只接受)'; done
OMMD_PR_PUSH=1 pr --branch SA-1-backport-v0.2.0 --quiet; ok "OMMD_PR_PUSH=1 也拒絕 backport" last '^PUSH FAIL --branch 只接受'
OMMD_PR_PUSH=1 pr --branch RELEASE-v0.2.0-x --quiet; ok "OMMD_PR_PUSH=1 → fix 分支 PUSH OK" last '^PUSH OK 分支 RELEASE-v0.2.0-x$'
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

echo "== 7 release/v<X.Y.Z>（release.sh 出 rc 跑 CI）：推；前進 → 直接推；失敗重設回切點後 → 先刪再推，不 force"
RB=release/v1.2.0; : > "$L/gh.log"; : > "$L/herdr.log"
g branch -q "$RB" main; g checkout -q "$RB"; echo r1 > "$R/r.txt"; g add r.txt; g commit -qm rc1; g checkout -q main
pr --branch "$RB" --quiet; ok "沒有 OMMD_RELEASE_PUSH（非 release.sh）→ 拒絕" last "^PUSH FAIL 出版分支 $RB 只能由 release.sh 推"
ok "拒絕：遠端沒有 $RB、沒有呼叫 gh" bash -c '! git --git-dir="$1" rev-parse -q --verify "refs/heads/$2" >/dev/null && ! grep -q . "$3"' _ "$O" "$RB" "$L/gh.log"
rpr --branch "$RB" --quiet; ok "PUSH OK release" last "^PUSH OK 分支 $RB$"
ok "遠端 release＝本機" [ "$(rhead "$RB")" = "$(g rev-parse "$RB")" ]
g checkout -q "$RB"; echo r2 > "$R/r.txt"; g commit -qam pick; g checkout -q main
rpr --branch "$RB" --quiet; ok "前進：PUSH OK、沒有 DELETE" bash -c '[[ $(tail -1 <<<"$1") == "PUSH OK 分支 $2" ]] && ! grep -q DELETE "$3"' _ "$OUT" "$RB" "$L/gh.log"
failed=$(rhead "$RB"); g branch -q -f "$RB" main; g checkout -q "$RB"; echo r3 > "$R/r2.txt"; g add r2.txt; g commit -qm retry; g checkout -q main   # fail() 重設回切點後重試
rpr --branch "$RB" --quiet; ok "重設後：PUSH OK" last "^PUSH OK 分支 $RB$"
ok "重設後：呼叫 DELETE refs/heads/$RB" grep -q "api -X DELETE repos/me/repo/git/refs/heads/$RB" "$L/gh.log"
ok "重設後：遠端＝本機、舊 head 不是祖先" bash -c '[ "$1" = "$2" ] && ! git -C "$3" merge-base --is-ancestor "$4" "$5"' _ "$(rhead "$RB")" "$(g rev-parse "$RB")" "$R" "$failed" "$RB"

echo "== 8 hotfix/v<X.Y.Z>：推"
HB=hotfix/v1.1.1; g branch -q "$HB" main; g checkout -q "$HB"; echo h > "$R/h.txt"; g add h.txt; g commit -qm hf; g checkout -q main
rpr --branch "$HB" --quiet; ok "PUSH OK hotfix" last "^PUSH OK 分支 $HB$"
ok "遠端 hotfix＝本機" [ "$(rhead "$HB")" = "$(g rev-parse "$HB")" ]
: > "$L/herdr.log"; g branch -q -f "$HB" main; g checkout -q "$HB"; echo h2 > "$R/h2.txt"; g add h2.txt; g commit -qm hf2; g checkout -q main
before=$(rhead "$HB"); touch "$L/gh-delete-fail"
rpr --branch "$HB" --quiet; ok "hotfix 重建、刪除失敗 → PUSH FAIL（出版分支文字）、遠端不變" bash -c '[[ $(tail -1 <<<"$1") == "PUSH FAIL 刪除遠端舊出版分支 $2"* ]] && [ "$3" = "$4" ]' _ "$OUT" "$HB" "$(rhead "$HB")" "$before"
ok "--quiet：不通知 triage" bash -c "! grep -q . '$L/herdr.log'"
rm -f "$L/gh-delete-fail"

echo "== 9 不合格的出版分支名 → 拒絕、不推不刪"
: > "$L/gh.log"
for bad in release/foo release/v1.2 release/v01.2.3 release/v1.02.3 hotfix/v1.2.03 release/v1.2.3.4 release/v1.2.3-rc.1 hotfix/1.2.3 hotfix/v1.2 release/v1.2.3/x xrelease/v1.2.3 feature/v1.2.3 v1.2.3; do
  g branch -q "$bad" main 2>/dev/null
  rpr --branch "$bad" --quiet; ok "拒絕 $bad" last '^PUSH FAIL --branch 只接受 batch-<YYYYMMDD-HHMM>、pr/<slug>、<TaskID>-…、出版線修正分支、release/v<X.Y.Z>、hotfix/v<X.Y.Z>：'
  ok "遠端沒有 $bad" bash -c "! git --git-dir='$O' rev-parse -q --verify 'refs/heads/$bad' >/dev/null"
done
ok "拒絕時沒有呼叫 gh" bash -c "! grep -q . '$L/gh.log'"

echo "== 10 gitleaks 發現 → exit 4（release.sh 據此 fail()）；只補推 tag 的路徑也先 gitleaks"
: > "$L/herdr.log"; touch "$L/gitleaks-fail"
g checkout -q "$RB"; echo r4 > "$R/r4.txt"; g add r4.txt; g commit -qm leak; g checkout -q main; before=$(rhead "$RB")
rpr --branch "$RB" --quiet; ok "--branch gitleaks → PUSH FAIL、exit 4、遠端不變" bash -c '[[ $(tail -1 <<<"$1") == "PUSH FAIL gitleaks 在 $2 發現疑似憑證"* ]] && [ "$3" = 4 ] && [ "$4" = "$5" ]' _ "$OUT" "$RB" "$RC" "$(rhead "$RB")" "$before"
ok "--quiet 仍通知 triage（gitleaks 例外）" grep -q "push 出版分支 $RB 到 GitHub 失敗" "$L/herdr.log"
rm -f "$L/gitleaks-fail"; OMMD_PUSH_OK=1 git -C "$R" push -q origin main 2>/dev/null; g tag -a v9.9.9-rc.1 -m t "$RB"   # main＝origin/main：一般模式只補推 tag
touch "$L/gitleaks-fail"
pr; ok "只補推 tag：gitleaks → PUSH FAIL、exit 4、tag 沒推" bash -c '[[ $(tail -1 <<<"$1") == "PUSH FAIL gitleaks 在 tag 指向"* ]] && [ "$2" = 4 ] && ! git --git-dir="$3" rev-parse -q --verify refs/tags/v9.9.9-rc.1 >/dev/null' _ "$OUT" "$RC" "$O"
rm -f "$L/gitleaks-fail"
pr; ok "只補推 tag：gitleaks 通過 → 推 tag" bash -c '[[ $(tail -1 <<<"$1") == "PUSH SKIP main 與 origin/main 相同"* ]] && git --git-dir="$2" rev-parse -q --verify refs/tags/v9.9.9-rc.1 >/dev/null' _ "$OUT" "$O"

echo "== 11 gitleaks 執行錯誤（exit 1、報告 0 byte，2026-12-20 磁碟滿）→ 仍拒推、exit 1、訊息不稱憑證、stderr 存檔"
: > "$L/herdr.log"; touch "$L/gitleaks-err"; before=$(rhead "$RB")
rpr --branch "$RB" --quiet; ok "--branch 工具錯誤 → PUSH FAIL 執行錯誤（非憑證）、exit 1、遠端不變" bash -c '[[ $(tail -1 <<<"$1") == "PUSH FAIL gitleaks 執行錯誤（非憑證）：FTL failed to write report"*"no space left on device"* ]] && [ "$2" = 1 ] && [ "$3" = "$4" ]' _ "$OUT" "$RC" "$(rhead "$RB")" "$before"
ok "--quiet 工具錯誤不通知 triage" bash -c '! grep -q . "$1"' _ "$L/herdr.log"
ok "stderr 存在 \$COORD/.push-gitleaks.err" grep -q "no space left on device" "$R/docs/coordination/.push-gitleaks.err"
pr; ok "一般模式工具錯誤 → exit 1、不稱憑證" bash -c '[[ $(tail -1 <<<"$1") == "PUSH FAIL gitleaks 執行錯誤（非憑證）："* ]] && [ "$2" = 1 ]' _ "$OUT" "$RC"
ok "通知 triage 的文字是執行錯誤、不含「疑似憑證」" bash -c 'grep -q "gitleaks 執行錯誤（非憑證）" "$1" && ! grep -q 疑似憑證 "$1"' _ "$L/herdr.log"
rm -f "$L/gitleaks-err"; touch "$L/gitleaks-fail"; rpr --branch "$RB" --quiet; ok "錯誤排除後的發現不受舊錯誤影響 → exit 4" bash -c '[[ $(tail -1 <<<"$1") == "PUSH FAIL gitleaks 在"*"發現疑似憑證"* ]] && [ "$2" = 4 ]' _ "$OUT" "$RC"
rm -f "$L/gitleaks-fail"

echo "== 12 一般模式推 main 撞 PR 合併（PUSH-RACE-quiet 2026-12-23）：fetch first／cannot lock ref → SKIP 不通知；持續 > 10 分鐘 → 通知一次；其他失敗不變"
PL=$R/docs/coordination/patrol.log; RS=$R/docs/coordination/.push-race.json; OC=$T/other; : > "$L/herdr.log"
git clone -q "$O" "$OC"; echo m1 > "$OC/m.txt"; git -C "$OC" add m.txt; git -C "$OC" commit -qm pr-merge; OMMD_PUSH_OK=1 git -C "$OC" push -q origin main   # GitHub 上 PR 合併
gh_main=$(rhead main); echo l1 > "$R/l.txt"; g add l.txt; g commit -qm local1   # 本機 origin/main 仍是舊的：推送前的祖先檢查通過
pr; ok "fetch first → PUSH SKIP、exit 0" bash -c '[[ $(tail -1 <<<"$1") == "PUSH SKIP 推 main 與 PR 合併撞時間（fetch first"* ]] && [ "$2" = 0 ]' _ "$OUT" "$RC"
ok "fetch first：不通知 triage、遠端 main 不變、記狀態" bash -c '! grep -q . "$1" && [ "$2" = "$3" ] && [ -s "$4" ]' _ "$L/herdr.log" "$(rhead main)" "$gh_main" "$RS"
ok "log 保留 ! [rejected] 行" bash -c 'tail -1 "$1" | grep -q "\[push\] SKIP 與 PR 合併撞時間.*! \[rejected\] .* -> main (fetch first)"' _ "$PL"
printf ' ! [remote rejected]     %s -> main (cannot lock ref '"'"'refs/heads/main'"'"': is at 6f33dcb but expected 9d7860c)\nerror: failed to push some refs\n' "$(g rev-parse main)" > "$L/push-out"
pr; ok "cannot lock ref → PUSH SKIP、exit 0、不通知" bash -c '[[ $(tail -1 <<<"$1") == "PUSH SKIP 推 main 與 PR 合併撞時間（cannot lock ref"* ]] && [ "$2" = 0 ] && ! grep -q . "$3"' _ "$OUT" "$RC" "$L/herdr.log"
python3 -I -c 'import json,sys,time; json.dump({"since": time.time()-700, "notified": False}, open(sys.argv[1], "w"))' "$RS"   # 第一次失敗在 11 分鐘前
pr; ok "持續 > 10 分鐘 → PUSH FAIL、exit 1、通知 triage 一次" bash -c '[[ $(tail -1 <<<"$1") == "PUSH FAIL git push：推 main 與 PR 合併撞時間已持續 11 分鐘"*"cannot lock ref"* ]] && [ "$2" = 1 ] && [ "$(grep -c "push main 到 GitHub 失敗" "$3")" = 1 ]' _ "$OUT" "$RC" "$L/herdr.log"
pr; ok "已通知後仍撞 → PUSH SKIP、不再通知" bash -c '[[ $(tail -1 <<<"$1") == "PUSH SKIP"*"已通知 triage"* ]] && [ "$2" = 0 ] && [ "$(wc -l < "$3")" = 1 ]' _ "$OUT" "$RC" "$L/herdr.log"
rm -f "$L/push-out"; g fetch -q origin; g merge -q --no-edit origin/main   # pr_merge／main_sync 同步
pr; ok "同步後 → PUSH OK、清除狀態、遠端＝本機" bash -c '[[ $(tail -1 <<<"$1") == "PUSH OK "* ]] && [ ! -e "$2" ] && [ "$3" = "$4" ]' _ "$OUT" "$RS" "$(rhead main)" "$(g rev-parse main)"
: > "$L/herdr.log"; git -C "$OC" pull -q origin main; git -C "$OC" tag v7.0.0; OMMD_PUSH_OK=1 git -C "$OC" push -q origin v7.0.0
echo t1 > "$R/t.txt"; g add t.txt; g commit -qm local-tag; g tag v7.0.0   # 同名 tag 指向不同 commit
pr; ok "tag 被拒 → PUSH FAIL、exit 1、通知、保留 ! [rejected] 行、不記狀態" bash -c '[[ $(tail -1 <<<"$1") == "PUSH FAIL git push："*"! [rejected] v7.0.0 -> v7.0.0 (already exists)"* ]] && [ "$2" = 1 ] && grep -q "push main 到 GitHub 失敗" "$3" && [ ! -e "$4" ]' _ "$OUT" "$RC" "$L/herdr.log" "$RS"
g tag -d v7.0.0 >/dev/null; g fetch -q origin
: > "$L/herdr.log"; touch "$L/gitleaks-fail"; echo k > "$R/k.txt"; g add k.txt; g commit -qm leak-main
pr; ok "一般模式 gitleaks 發現 → PUSH FAIL、exit 4、通知" bash -c '[[ $(tail -1 <<<"$1") == "PUSH FAIL gitleaks 在"*"發現疑似憑證"* ]] && [ "$2" = 4 ] && grep -q . "$3"' _ "$OUT" "$RC" "$L/herdr.log"
rm -f "$L/gitleaks-fail"; : > "$L/herdr.log"; echo '{"since": 1, "notified": false}' > "$RS"   # 撞 PR 合併中也不影響 push_policy
mkdir -p "$R/.github"; echo w > "$R/.github/w.yml"; g add .github/w.yml; g commit -qm sensitive; before=$(rhead main)
pr; ok "push_policy DENY → PUSH FAIL、exit 1、通知、不推" bash -c '[[ $(tail -1 <<<"$1") == "PUSH FAIL PUSHPOLICY DENY"* ]] && [ "$2" = 1 ] && grep -q . "$3" && [ "$4" = "$5" ]' _ "$OUT" "$RC" "$L/herdr.log" "$(rhead main)" "$before"

echo
[ "$NF" -eq 0 ] || { echo "失敗摘要："; printf '  - %s\n' "${FAILS[@]}"; }
echo "通過 $NP，失敗 $NF"
if [ "$NF" -eq 0 ]; then echo "E2E PASS $NP"; exit 0; else echo "E2E FAIL $NF/$((NP+NF))"; exit 1; fi
