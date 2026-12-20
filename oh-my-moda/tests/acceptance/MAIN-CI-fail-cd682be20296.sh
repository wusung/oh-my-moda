#!/usr/bin/env bash
# 驗收腳本 MAIN-CI-fail-cd682be20296（REQ：無，Source=defect（CI 設定）；條件取自 docs/requirements/backlog.md 該列「驗收：rc 的 CI run deps job success 即可，不需 qa 黑箱」與 handoff/RC8-accept-qa.md 第 5 項）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>（不執行 ommd；需 gh 已登入、可讀 wusung/oh-my-moda）
# 可用環境變數覆寫：RUN（預設 50572549295）、SHA（預設 00525cb26）、TAG_REF（預設 00525cb26，deny.toml 取自此 commit）
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
REPO=wusung/oh-my-moda; RUN=${RUN:-50572549295}; SHA=${SHA:-00525cb26}; REF=${TAG_REF:-00525cb26}
GITDIR=/home/ubuntu/Workspace/oh-my-moda
command -v gh >/dev/null || { ng 0 "gh 不存在"; exit 1; }

# 1 run 對應 release/v0.8.0 @ 部署 commit，且已完成
meta=$(timeout 60 gh run view "$RUN" --repo "$REPO" --json headSha,headBranch,status,conclusion,workflowName 2>&1)
echo "  run $RUN：$meta"
hs=$(jq -r '.headSha // empty' <<<"$meta" 2>/dev/null); hb=$(jq -r '.headBranch // empty' <<<"$meta" 2>/dev/null); st=$(jq -r '.status // empty' <<<"$meta" 2>/dev/null)
[[ "$hs" == "$SHA"* ]] && [ "$hb" = release/v0.8.0 ] && [ "$st" = completed ] && ok 1 "run $RUN headSha=${hs:0:9} branch=$hb status=$st" || ng 1 "run 不對應：headSha=$hs branch=$hb status=$st"

# 2 deps job conclusion=success（交接單指定指令）
deps=$(timeout 60 gh run view "$RUN" --repo "$REPO" --json jobs --jq '.jobs[] | select(.name|test("deps")) | {name,conclusion}' 2>&1)
echo "  $deps"
grep -q '"conclusion":"success"' <<<"$deps" && ! grep -qv '"conclusion":"success"' <<<"$deps" && ok 2 "deps job：$deps" || ng 2 "deps job 非 success：$deps"

# 3 deps job log：cargo-deny check licenses bans 結果
jid=$(timeout 60 gh run view "$RUN" --repo "$REPO" --json jobs --jq '.jobs[] | select(.name=="deps") | .databaseId' 2>/dev/null)
lb=$(timeout 90 gh run view --repo "$REPO" --job "$jid" --log 2>/dev/null | grep -oE '(bans|licenses) ok(, (bans|licenses) ok)?' | head -1)
[ -n "$lb" ] && ok 3 "deps job $jid log：「$lb」" || ng 3 "deps job $jid log 未見 licenses ok"

# 4 部署 commit 的 deny.toml 含 MIT-0 與 oh-my-moda-mcp 授權宣告
dt=$(git -C "$GITDIR" show "$REF:oh-my-moda/deny.toml" 2>&1)
grep -q '"MIT-0"' <<<"$dt" && grep -A1 'crate = "oh-my-moda-mcp"' <<<"$dt" | grep -q 'expression = "MIT"' && ok 4 "$REF:deny.toml 含 \"MIT-0\" 與 oh-my-moda-mcp clarify expression=\"MIT\"" || ng 4 "$REF:deny.toml 缺 MIT-0 或 oh-my-moda-mcp 授權宣告"

# 5 全部 job 結果（資訊，非 success 不計 FAIL，只列出）
all=$(timeout 60 gh run view "$RUN" --repo "$REPO" --json jobs --jq '[.jobs[] | "\(.name)=\(.conclusion)"] | join(" ")' 2>&1)
echo "INFO 5 run $RUN 全部 job：$all"
exit $fail
