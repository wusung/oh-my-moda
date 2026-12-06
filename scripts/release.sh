#!/usr/bin/env bash
# 出版（取代 integrate.sh；使用者 2026-12-07：「規畫出版前先定好版號，把要出版的 commit 拉進這個版號。確認合併測試後，就 release 此版本。
#   然後 qa 通過後…」→ 採 main 主幹＋release 分支，develop 退役；版本標記用 semver pre-release：候選版 vX.Y.Z-rc.N，qa 整版通過才打 vX.Y.Z）。
# 流程：版號（PM 計畫 docs/releases/next.md，沒有就自動 PATCH）→ 從 main 切 release/v<版號>（worktree $ROOT-wt/release-v<版號>）
#       → revert 計畫排除的任務 → cargo build＋test --workspace --no-fail-fast → 部署此 release commit（deploy-ommd.sh，tag v<版號>）
#       → 報告 docs/releases/v<版號>-rc.N.md（main）→ 背景 push-remote.sh。qa 回歸整版通過後由 regress-acceptance.sh 在同一 commit 打 v<版號>（對外版本）。
# 版號：PM 計畫 → 用計畫的 X.Y.Z；否則有「已出 rc 但尚未正式」的版號就沿用（rc 加一），沒有就最新正式版升 PATCH。
# 計畫檔 docs/releases/next.md（PM 寫，可省略）：
#   **版號：** 0.2.0          （省略＝沿用未正式的 rc 版號，或最新正式版升 PATCH）
#   **排除：** SA-011 SA-062   （省略＝main 上所有已合入的任務都出版）
#   正式版（qa 通過）打上後計畫檔才算用完：regress-acceptance.sh 把它移到 docs/releases/v<版號>-plan.md。
# 觸發：batch-done.sh（批次合入 main 後）、推進器規則 1（main 有未出版的程式碼且沒有批次進行中）；也可手動執行。
#   --dry-check：只判斷要不要出版（印 RELEASE SKIP … 或 RELEASE WOULD-RUN），不動任何東西。
# 最後一行：RELEASE PASS v<版號>-rc.N <hash> | RELEASE FAIL <原因> | RELEASE SKIP <原因>
#   FAIL（revert 衝突／build／test）：寫 handoff/RELEASE-fail-v<版號>-triage.md（卡出版，推進器規則 3d 優先）；同一個 main 程式碼狀態不重跑。
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
exec 9>"$COORD/.release.lock"; flock -n 9 || { echo "RELEASE SKIP 已有出版在跑"; exit 0; }
OUT=$COORD/release-last.log
say() { echo "== $*"; log release "$*"; }
CODE=("$RS/crates" "$RS/Cargo.toml" "$RS/Cargo.lock")
PLAN=$ROOT/docs/releases/next.md

finals=$(git -C $ROOT tag -l 'v*' | grep -xP 'v\d+\.\d+\.\d+' | sort -V)
lastfinal=$(tail -1 <<<"$finals"); lastfinal=${lastfinal:-v0.1.0}
last=$(git -C $ROOT for-each-ref --sort=-creatordate --count=1 --format='%(refname:short)' 'refs/tags/v*'); last=${last:-$lastfinal}   # 上一次出版（rc 或正式）
M=$(git -C $ROOT rev-parse --short main)
# 只比程式碼：main 的程式碼與上一次出版相同就不出版（main 每 5 分鐘有文件 commit）
git -C $ROOT diff --quiet "$last" main -- "${CODE[@]}" && { echo "RELEASE SKIP main 的程式碼與 $last 相同"; exit 0; }
CT=$( { git -C $ROOT rev-parse "main:$RS/crates" "main:$RS/Cargo.lock"; cat "$ROOT/docs/releases/next.md" 2>/dev/null; } | sha1sum | cut -c1-40)   # 程式碼＋計畫指紋：同一狀態失敗過就不重跑（PM 改計畫或 main 程式碼變了才重試）
grep -qxF "$CT" "$COORD/.release-failed" 2>/dev/null && { echo "RELEASE SKIP main 程式碼狀態 ${CT:0:7} 先前出版失敗，等修正"; exit 0; }
[ "${1:-}" = --dry-check ] && { echo "RELEASE WOULD-RUN main $M"; exit 0; }   # 推進器用：只判斷要不要出版
: > "$OUT"

ver=$(grep -oP '^\*\*版號：\*\*\s*v?\K[0-9]+\.[0-9]+\.[0-9]+' "$PLAN" 2>/dev/null | head -1)
excl=$(grep -oP '^\*\*排除：\*\*\s*\K.*' "$PLAN" 2>/dev/null | grep -oP '\b[A-Z]+-[0-9]+[a-z]?\b' | sort -u | tr '\n' ' ')
pend=$(git -C $ROOT tag -l 'v*-rc.*' | sed -E 's/^v//; s/-rc\.[0-9]+$//' | sort -uV | while read -r x; do git -C $ROOT rev-parse -q --verify "refs/tags/v$x" >/dev/null || echo "$x"; done | tail -1)
if [ -n "$ver" ]; then src="PM 計畫 $PLAN"
elif [ -n "$pend" ]; then ver=$pend; src="沿用尚未正式的 v$pend"
else IFS=. read -r MA MI PA <<<"${lastfinal#v}"; ver=$MA.$MI.$((PA+1)); src="自動 PATCH（$lastfinal → v$ver）"; fi
git -C $ROOT rev-parse -q --verify "refs/tags/v$ver" >/dev/null && { echo "RELEASE FAIL v$ver 已是正式版（計畫檔版號過期，請 PM 更新 $PLAN）"; exit 1; }
[ "$(printf '%s\n%s\n' "${lastfinal#v}" "$ver" | sort -V | tail -1)" = "$ver" ] || { echo "RELEASE FAIL v$ver 不大於最新正式版 $lastfinal"; exit 1; }
n=$(git -C $ROOT tag -l "v$ver-rc.*" | sed -E 's/.*-rc\.//' | sort -n | tail -1); rc=$ver-rc.$(( ${n:-0} + 1 ))
B=release/v$ver; WT=$ROOT-wt/release-v$ver
say "出版 v$rc：main $M，版號來源 $src，排除：${excl:-無}"

# 任務清單：上一版之後 main 上程式碼 commit 標題的 Task ID（--full-history：避免歷史簡化略過被 revert 的合併），限 backlog 有的
ids=$(git -C $ROOT log --full-history "$lastfinal..main" --no-merges --format='%s' -- "${CODE[@]}" | grep -oP '\b[A-Z]+-[0-9]+[a-z]?\b' | sort -u \
      | while read -r i; do rg -q "^\|\s*$i\s*\|" "$BACKLOG" && printf '%s ' "$i"; done)
for x in $excl; do ids=$(tr ' ' '\n' <<<"$ids" | grep -vxF -- "$x" | tr '\n' ' '); done; ids=${ids% }

fail() { # reason
  echo "$CT" >> "$COORD/.release-failed"
  local f=$HANDOFF_DIR/RELEASE-fail-v$rc-triage.md
  { echo "**Task ID:** RELEASE-v$rc（卡出版）"
    echo "**From:** release.sh（自動）"
    echo "**To:** triage（出版阻斷優先，TRIAGE-procedure.md 步驟 0）"
    echo "**Background:** 出版 v$rc（main $M，release 分支 $B）失敗：$1。部署未變動（仍為 $(jq -r '.semver // .hash' "$HOME/.local/state/oh-my-moda/deployed.json" 2>/dev/null)）。本版任務：${ids:-（無）}；排除：${excl:-無}。"
    echo "**Scope:** 派 swe 從 main 開分支修正，經 platform 批次合入 main 後推進器自動重新出版；或請 PM 在 $PLAN 的「**排除：**」列出肇事任務，先出其餘部分。release 分支由 release.sh 管理，不要在上面改。"
    echo "**Evidence（$OUT 最後 40 行）：**"; echo '```'; tail -40 "$OUT"; echo '```'
    echo "**Notes:** 不要載入任何 skill；triage 不自己改程式碼。"; echo; echo "## Reply"; } > "$f"
  command herdr agent prompt "${RESIDENT[triage]}" "請執行 $f（出版 v$rc 失敗：$1；卡出版，優先處理）" >/dev/null 2>&1
  log release "FAIL v$rc：$1 → $f"; echo "RELEASE FAIL $1"; exit 1
}

# release 分支：每次從 main 重切（分支與 worktree 由本腳本專管）
git -C $ROOT worktree remove --force "$WT" >/dev/null 2>&1; git -C $ROOT branch -D "$B" >/dev/null 2>&1
git -C $ROOT worktree add -b "$B" "$WT" main >>"$OUT" 2>&1 || fail "無法建立 $B worktree"
for x in $excl; do   # 任務合入 main 的方式是批次分支裡的「Merge branch '<TaskID>-…'」，revert 那些 merge（新到舊）
  cs=$(git -C "$WT" log --merges --format=%H --grep "^Merge branch '$x-" "$lastfinal..HEAD")
  [ -n "$cs" ] || { say "排除 $x：$lastfinal 之後沒有它的合併，略過"; continue; }
  for c in $cs; do git -C "$WT" revert --no-edit -m 1 "$c" >>"$OUT" 2>&1 || { git -C "$WT" revert --abort >/dev/null 2>&1; fail "排除 $x 時 revert ${c:0:7} 衝突（後來的任務依賴它）"; }; done
  say "排除 $x（revert $(wc -w <<<"$cs") 個合併）"
done
R=$(git -C "$WT" rev-parse --short HEAD)

say "cargo build --workspace（$B @ $R）"
export CARGO_TARGET_DIR=$ROOT/target-release
( cd "$WT/$RS" && timeout 1800 cargo build --workspace ) </dev/null >>"$OUT" 2>&1 || fail "cargo build 失敗"
say "cargo test --workspace --no-fail-fast"
( cd "$WT/$RS" && timeout 2400 cargo test --workspace --no-fail-fast ) </dev/null >>"$OUT" 2>&1 \
  || fail "cargo test 失敗（$(grep -oP '^test \K\S+(?= \.\.\. FAILED$)' "$OUT" | sort -u | head -8 | tr '\n' ' ')）"
summary=$(grep -oP '^test result: \w+\. \K\d+ passed; \d+ failed; \d+ ignored' "$OUT" | awk '{p+=$1; f+=$3; i+=$5} END {printf "passed=%d,failed=%d,ignored=%d", p, f, i}')

say "deploy-ommd.sh（$B @ $R → v$rc）"
DEPLOY_REF=$(git -C "$WT" rev-parse HEAD) SEMVER_SET=$rc bash $ROOT/scripts/deploy-ommd.sh ${ids:-RELEASE-v$rc} >>"$OUT" 2>&1
dl=$(tail -1 "$OUT")
if [[ "$dl" != "DEPLOY PASS"* ]]; then
  bash $ROOT/scripts/deploy-ommd.sh --rollback >>"$OUT" 2>&1
  fail "部署失敗：$dl（已自動 --rollback：$(tail -1 "$OUT")）"
fi
git -C $ROOT worktree remove --force "$WT" >/dev/null 2>&1   # 分支保留（tag v$rc 指向它）

rep=docs/releases/v$rc.md; mkdir -p "$ROOT/docs/releases"
{ echo "# 出版 v$rc（候選版，$(date '+%F %T')）"; echo
  echo "- release 分支：$B @ $R（從 main $M 切出）；版號來源：$src"
  echo "- 任務：${ids:-無}"; echo "- 排除：${excl:-無}"
  echo "- cargo build／test --workspace --no-fail-fast：PASS（$summary）"
  echo "- 部署：$dl；tag v$rc。qa 回歸整版通過後在同一 commit 打 v$ver（正式版，對外）"; echo
  echo "## 本版程式碼 commit（$lastfinal..$B）"; echo '```'; git -C $ROOT log --no-merges --format='%h %s' "$lastfinal..$B" -- "${CODE[@]}"; echo '```'; } > "$ROOT/$rep"
git -C $ROOT add -- "$rep" && git -C $ROOT commit -q -m "release: v$rc（$B @ $R）PASS（${ids:-無任務}）" -- "$rep" || say "（出版報告 commit 失敗，部署已完成）"

setsid bash $ROOT/scripts/push-remote.sh >"$COORD/push-last.log" 2>&1 < /dev/null &
command herdr agent prompt "${RESIDENT[lead]}" "出版 PASS：v$rc（$B @ $R）已部署為候選版。任務：${ids:-無}。請把這些任務在 backlog 標 Deployed（§4.2 C.1），報告 $ROOT/$rep。qa 回歸整版通過後自動打正式版 v$ver。$NS" >/dev/null 2>&1
log release "PASS v$rc $R，$dl"
echo "RELEASE PASS v$rc $R"
