#!/usr/bin/env bash
# 部署 PASS 後把 main 與 v* tag 推上 GitHub（使用者 2026-12-06：「現在 push remote 的時間點」→ 同意「部署 PASS 後由腳本 push」）。
# 由 release.sh（出版 PASS）與 regress-acceptance.sh（打正式版 tag）呼叫；也可手動補推：bash /home/ubuntu/Workspace/oh-my-moda/scripts/push-remote.sh
# 規則：
#   - --branch batch-<id>：批次分支（開 PR 用，pr-merge.sh 呼叫，2026-12-07）。
#   - 只推 main 與 v*（候選版 vX.Y.Z-rc.N 與 qa 通過的正式版 vX.Y.Z，2026-12-07）tag；release／batch／任務分支留在本機（tag 會帶上 release commit）。不 --force；被拒（remote 有本機沒有的 commit）就停手通知 lead，不 fetch／不 rebase。
#   - push 前以 gitleaks 掃 origin/main..main 的新 commit；有疑似憑證就不推，log 並請 lead 以【上報使用者】轉 coordinator（不改寫歷史）。
#   - agent 仍不得 push（git-guard）；只有本腳本會 push。
# 最後一行：PUSH OK <範圍> | PUSH SKIP <原因> | PUSH FAIL <原因>
set -uo pipefail
export OMMD_PUSH_OK=1   # .git/hooks/pre-push 只放行本腳本（2026-12-07 安全審查）
. "$(dirname "$0")/lib-roles.sh"
exec 9>"$COORD/.push-remote.lock"; flock -w 300 9 || { echo "PUSH SKIP 另一個 push 進行中"; exit 0; }
cd "$ROOT" || exit 1
LEAD=${RESIDENT[triage]}   # push 失敗屬營運異常，交 triage（使用者 2026-12-06）
fail() { log push "FAIL $1"; command herdr agent prompt "$LEAD" "推進器（事實核對）：push main 到 GitHub 失敗：$1。不要 fetch／pull／force，請查明後回報；涉及憑證或改寫歷史請以【上報使用者】送 coordinator。$NS" >/dev/null 2>&1; echo "PUSH FAIL $1"; exit 1; }
# --branch batch-<id>：批次分支推上 GitHub 開 PR（使用者 2026-12-07：「這一段進 main 改用發 gh PR 送 merge」；只由 pr-merge.sh 呼叫）
if [ "${1:-}" = --branch ]; then
  br=${2:-}; [[ $br =~ ^batch-[0-9]{8}-[0-9]{4}$ ]] || fail "--branch 只接受 batch-<YYYYMMDD-HHMM>：${br:-（空）}"
  git rev-parse -q --verify "refs/heads/$br" >/dev/null || fail "沒有分支 $br"
  command -v gitleaks >/dev/null || fail "沒有安裝 gitleaks，不推"
  rep=$COORD/.push-gitleaks.json
  gitleaks git --log-opts="$br --not --remotes=origin" --redact --no-banner --exit-code 1 -f json -r "$rep" . >/dev/null 2>&1 \
    || fail "gitleaks 在 $br 發現疑似憑證：$(jq -r '[.[]|"\(.RuleID) \(.File)@\(.Commit[0:7])"]|unique|join("; ")' "$rep" 2>/dev/null | cut -c1-300)"
  out=$(timeout 180 git push origin "refs/heads/$br:refs/heads/$br" 2>&1) || fail "git push $br：$(tail -3 <<<"$out" | tr '\n' ' ' | cut -c1-300)"
  log push "OK 分支 $br $(git rev-parse --short "$br")"; echo "PUSH OK 分支 $br"; exit 0
fi
remote=$(git rev-parse -q --verify refs/remotes/origin/main) || fail "本機沒有 origin/main 參照"
local_main=$(git rev-parse main)
if [ "$remote" = "$local_main" ]; then   # main 沒變：只補推 tag（如 SEMVER 基準 v0.1.0）
  out=$(timeout 120 git push origin 'refs/tags/v*:refs/tags/v*' 2>&1) || fail "git push tag：$(tail -3 <<<"$out" | tr '\n' ' ' | cut -c1-300)"
  echo "PUSH SKIP main 與 origin/main 相同（${local_main:0:7}），已補推 tag"; exit 0
fi
git merge-base --is-ancestor "$remote" "$local_main" || fail "origin/main ${remote:0:7} 不是本機 main 的祖先（remote 有本機沒有的 commit）"
n=$(git rev-list --count "$remote..$local_main")
if command -v gitleaks >/dev/null; then
  rep=$COORD/.push-gitleaks.json
  if ! gitleaks git --log-opts="$local_main --tags --not $remote --remotes=origin" --redact --no-banner --exit-code 1 -f json -r "$rep" . >/dev/null 2>&1; then
    hits=$(jq -r '[.[]|"\(.RuleID) \(.File)@\(.Commit[0:7])"]|unique|join("; ")' "$rep" 2>/dev/null | cut -c1-400)
    fail "gitleaks 在 ${remote:0:7}..${local_main:0:7}（$n 個 commit）發現疑似憑證：${hits:-見 $rep}"
  fi
else
  fail "沒有安裝 gitleaks（~/.local/bin/gitleaks），不推"
fi
out=$(timeout 180 git push origin "$local_main:refs/heads/main" 'refs/tags/v*:refs/tags/v*' 2>&1) || fail "git push：$(tail -3 <<<"$out" | tr '\n' ' ' | cut -c1-300)"
log push "OK ${remote:0:7}..${local_main:0:7}（$n 個 commit）＋v* tag"
echo "PUSH OK ${remote:0:7}..${local_main:0:7}（$n 個 commit）"
