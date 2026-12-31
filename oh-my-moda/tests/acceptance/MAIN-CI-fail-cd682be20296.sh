#!/usr/bin/env bash
# 驗收腳本 MAIN-CI-fail-cd682be20296（Source=defect，CI 設定）：受測版本對應 commit 的 CI run，deps job 須 success。
# 由執行檔版本找 tag 與 commit，再查該 commit 的 ci run；找不到就標明原因並 FAIL，不退回其他 run。
# 用法：bash <本檔> <沙盒路徑> <執行檔>（需 gh 已登入、可讀 wusung/oh-my-moda）
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
REPO=wusung/oh-my-moda; GITDIR=${GITDIR:-/home/ubuntu/Workspace/oh-my-moda}
command -v gh >/dev/null || { ng 0 "gh 不存在"; exit 1; }

# 1 執行檔版本 → tag → commit → ci run
ver=$(HOME="$SB" timeout 30 "$BIN" --version </dev/null 2>/dev/null | grep -oE '[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?' | head -1)
[ -n "$ver" ] || { ng 1 "取不到執行檔版本：$BIN --version"; exit 1; }
tag=v$ver
# main 部署不打版號 tag（55881222f），版本形如 0.0.0-main.g<sha>：commit 直接取自版本字串；其他版本照舊由 tag 找
resolve() { local v=$1 s=
  if [[ $v =~ -main\.g([0-9a-f]{7,40})$ ]]; then s=$(git -C "$GITDIR" rev-parse -q --verify "${BASH_REMATCH[1]}^{commit}" 2>/dev/null)
  else s=$(git -C "$GITDIR" rev-parse -q --verify "refs/tags/v$v^{commit}" 2>/dev/null) || s=
    [ -n "$s" ] || s=$(timeout 60 gh api "repos/$REPO/commits/v$v" --jq .sha 2>/dev/null | grep -E '^[0-9a-f]{40}$'); fi
  printf '%s' "$s"; }
sha=$(resolve "$ver")
[ -n "$sha" ] || { ng 1 "版本 $ver 對不到 commit（main 版本取 g<sha>，其他版本取 tag $tag），無法對應 CI run"; exit 1; }
[ -z "$(resolve 0.0.0-main.g0000000000)" ] && ok 1c "對照：不存在的 sha 版本解析不出 commit" || ng 1c "對照失效：不存在的 sha 版本解析出 commit"
runs=$(timeout 60 gh run list --repo "$REPO" --commit "$sha" --limit 50 --json databaseId,headSha,headBranch,status,conclusion,workflowName,createdAt 2>&1) || { ng 1 "查詢 $tag（${sha:0:9}）的 run 失敗：$runs"; exit 1; }
run=$(jq -c --arg s "$sha" '[.[]|select(.workflowName=="ci" and .headSha==$s)]|sort_by(.createdAt)|last // empty' <<<"$runs" 2>/dev/null)
[ -n "$run" ] || { ng 1 "$tag（${sha:0:9}）沒有 ci workflow 的 run；該 commit 的 run：$(jq -c '[.[]|"\(.workflowName)=\(.conclusion)"]' <<<"$runs")"; exit 1; }
id=$(jq -r .databaseId <<<"$run"); st=$(jq -r .status <<<"$run")
[ "$st" = completed ] && ok 1 "$ver → $tag → ${sha:0:9} → run $id（$(jq -r .headBranch <<<"$run")，$st，整體 $(jq -r .conclusion <<<"$run")）" || { ng 1 "$tag（${sha:0:9}）的 run $id 尚未完成：$st"; exit 1; }

# 2 deps job
jobs=$(timeout 60 gh run view "$id" --repo "$REPO" --json jobs 2>&1)
dep=$(jq -r '.jobs[]|select(.name=="deps")|"\(.databaseId) \(.conclusion)"' <<<"$jobs" 2>/dev/null)
[ "${dep#* }" = success ] && ok 2 "run $id 的 deps job=success" || ng 2 "run $id 的 deps job 不是 success：${dep:-沒有 deps job}"

# 3 cargo-deny 的 licenses、bans 結果；Cargo 檔沒有變動時 CI 會略過稽核、job 仍為 success
step=$(jq -r '.jobs[]|select(.name=="deps")|.steps[]|select(.name|test("cargo deny check licenses bans"))|.conclusion' <<<"$jobs" 2>/dev/null)
if [ "$step" = skipped ]; then
  echo "SKIP 3 run $id 的 deps job 略過了 cargo deny（Cargo.toml／Cargo.lock 沒有變動），這個 run 沒有 licenses、bans 的檢查結果"
else
  lb=$(timeout 90 gh run view --repo "$REPO" --job "${dep%% *}" --log 2>/dev/null | grep -oE '(bans|licenses) ok(, (bans|licenses) ok)?' | head -1)
  [ -n "$lb" ] && ok 3 "deps job ${dep%% *} log：「$lb」" || ng 3 "deps job ${dep%% *} log 沒有 licenses ok（cargo deny 步驟=${step:-找不到}）"
fi

# 4 該 commit 的 deny.toml
dt=$(git -C "$GITDIR" show "$sha:oh-my-moda/deny.toml" 2>&1)
grep -q '"MIT-0"' <<<"$dt" && grep -A1 'crate = "oh-my-moda-mcp"' <<<"$dt" | grep -q 'expression = "MIT"' && ok 4 "${sha:0:9} 的 deny.toml 有 \"MIT-0\" 與 oh-my-moda-mcp 的 expression=\"MIT\"" || ng 4 "${sha:0:9} 的 deny.toml 缺 MIT-0 或 oh-my-moda-mcp 授權宣告"

echo "INFO 5 run $id 全部 job：$(jq -r '[.jobs[]|"\(.name)=\(.conclusion)"]|join(" ")' <<<"$jobs")"
exit $fail
