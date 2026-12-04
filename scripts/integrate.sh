#!/usr/bin/env bash
# 批次整合（2026-12-05 使用者：「多個 dev-N 寫好後，先合到一個 develop WT，build 一個版本，測試成功後合回 upstream，不要分開做」）
# 流程：develop worktree 合入 main 的新文件 commit → cargo build --workspace → cargo test --workspace
#       → 寫整合報告 docs/integration/<hash>.md（commit 到 develop）→ main fast-forward 到 develop → deploy-ommd.sh 部署一次
# 由推進器（pump.sh 規則 1）在背景啟動；也可手動：bash scripts/integrate.sh
# 結果：最後一行 INTEGRATE PASS <hash> | INTEGRATE FAIL <原因> | INTEGRATE SKIP <原因>
# 失敗：不動 main；寫 handoff/INTEGRATE-fail-<develop hash>.md 並通知 lead（由 lead 決定 revert 哪個合入或派 swe 修）。
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
exec 9>"$COORD/.integrate.lock"; flock -n 9 || { echo "INTEGRATE SKIP 已有整合在跑"; exit 0; }
OUT=$COORD/integrate-last.log; : > "$OUT"
say() { echo "== $*"; log integrate "$*"; }

fail() {
  local h f; h=$(git -C "$DEV" rev-parse --short HEAD 2>/dev/null); f=$HANDOFF_DIR/INTEGRATE-fail-$h.md
  { echo "**Task ID:** INTEGRATE-$h"
    echo "**From:** integrate.sh（自動）"
    echo "**To:** lead"
    echo "**Background:** develop @ $h 整合失敗：$1。main 未變動。包含的任務：${ids:-（無）}"
    echo "**Scope:** 由 lead 決定：派 swe 從 develop 開分支修正後合入 develop（推進器會在 develop 有新 commit 後自動重跑整合），或請 swe 在 develop worktree revert 造成失敗的合入。"
    echo "**Evidence（$OUT 最後 40 行）：**"; echo '```'; tail -40 "$OUT"; echo '```'
    echo "**Notes:** 不要載入任何 skill；lead 不自己改程式碼（§8.3）；不用通知 coordinator。"; } > "$f"
  herdr agent prompt "${RESIDENT[lead]}" "請執行 $f（develop 整合失敗：$1）" >/dev/null 2>&1
  log integrate "FAIL $h：$1 → $f"; echo "INTEGRATE FAIL $1"; exit 1
}

[ -d "$DEV" ] || git -C $ROOT worktree add "$DEV" develop >/dev/null 2>&1 || fail "無法建立 develop worktree"
[ "$(git -C "$DEV" branch --show-current)" = develop ] || fail "$DEV 不在 develop 分支"
[ -z "$(git -C "$DEV" status --porcelain -uno)" ] || fail "develop worktree 有未提交改動"

sync_main() { # 把 main 的新 commit（文件、部署紀錄）合進 develop
  git -C $ROOT merge-base --is-ancestor main develop && return 0
  git -C "$DEV" merge --no-edit -q main >>"$OUT" 2>&1 || { git -C "$DEV" merge --abort 2>/dev/null; fail "main 合入 develop 衝突"; }
}
code_ahead() { git -C $ROOT rev-list --count --no-merges main..develop -- "$RS/crates"; }

[ "$(code_ahead)" -gt 0 ] || { echo "INTEGRATE SKIP develop 沒有新的程式碼"; exit 0; }
ids=$(git -C $ROOT log main..develop --no-merges --format='%s%n%b' | grep -oP '\b[A-Z]+-[0-9]+[a-z]?\b' | sort -u \
      | while read -r i; do rg -q "^\|\s*$i\s*\|" "$BACKLOG" && echo "$i"; done | tr '\n' ' '); ids=${ids% }
sync_main
h=$(git -C "$DEV" rev-parse --short HEAD)
say "整合 develop @ $h（任務：${ids:-無}）"

export CARGO_TARGET_DIR=$ROOT/target-integrate
cd "$DEV/$RS" || fail "找不到 $DEV/$RS"
say "cargo build --workspace"
timeout 1800 cargo build --workspace >>"$OUT" 2>&1 || fail "cargo build 失敗"
say "cargo test --workspace"
timeout 2400 cargo test --workspace </dev/null >>"$OUT" 2>&1 || fail "cargo test 失敗"
summary=$(grep -E '^test result:' "$OUT" | awk '{p+=$4; f+=$6; i+=$8} END {printf "passed %d, failed %d, ignored %d", p, f, i}')

rep=docs/integration/$h.md; mkdir -p "$DEV/$RS/docs/integration"
{ echo "# 整合報告 develop @ $h（$(date '+%F %T')）"; echo
  echo "- 任務：${ids:-無}"; echo "- cargo build --workspace：PASS"; echo "- cargo test --workspace：PASS（$summary）"; echo
  echo "## 本次合回 main 的 commit"; echo '```'; git -C $ROOT log --no-merges --format='%h %s' main..develop; echo '```'; } > "$DEV/$RS/$rep"
git -C "$DEV" add "$RS/$rep" && git -C "$DEV" commit -q -m "integration: develop @ $h PASS（$ids）" -- "$RS/$rep" || fail "整合報告 commit 失敗"

# 測試期間 main 可能又有文件 commit：合進來（只允許非程式碼變更，否則要重測），再 fast-forward main
for try in 1 2 3; do
  before=$(git -C "$DEV" rev-parse HEAD); sync_main
  git -C "$DEV" diff --quiet "$before" HEAD -- "$RS/crates" || fail "測試期間 main 出現程式碼變更（main 只能由整合流程更新），需重測"
  git -C $ROOT merge --ff-only -q develop >>"$OUT" 2>&1 && break
  [ $try = 3 ] && fail "main 無法 fast-forward 到 develop（主 working tree 可能有衝突的未提交改動）"
  sleep 5
done
m=$(git -C $ROOT rev-parse --short main); say "main → $m"

say "deploy-ommd.sh ${ids:-INTEGRATE-$m}"
bash $ROOT/scripts/deploy-ommd.sh ${ids:-INTEGRATE-$m} >>"$OUT" 2>&1
last=$(tail -1 "$OUT")
case "$last" in "DEPLOY PASS"*) ;; *) fail "部署失敗：$last（main 已合回；deploy-ommd.sh --rollback 可還原執行檔）" ;; esac

herdr agent prompt "${RESIDENT[lead]}" "整合 PASS：develop @ $h（$summary）已合回 main $m 並部署。任務：${ids:-無}。請把這些任務在 backlog 標 Deployed（§4.2 C.1），報告 $RSDIR/$rep。" >/dev/null 2>&1
log integrate "PASS $h → main $m，部署 $last"
echo "INTEGRATE PASS $m"
