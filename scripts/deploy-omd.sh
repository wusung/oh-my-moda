#!/usr/bin/env bash
# platform 用：從 main 建置並安裝 omd，留下可驗證的部署紀錄。
# 用法：deploy-omd.sh <TaskID>...      部署目前 main（記錄涵蓋的 Task ID）
#       deploy-omd.sh --rollback       還原上一版 omd（~/.cargo/bin/omd.prev）
#       deploy-omd.sh --status         顯示目前部署的 main hash
# 結果：最後一行為 "DEPLOY PASS <hash>" 或 "DEPLOY FAIL <原因>"（非 0 結束碼）。
set -uo pipefail
ROOT=/home/ubuntu/Workspace/oh-my-moda
BIN=$HOME/.cargo/bin/omd
STAMP=$BIN.deployed
fail() { echo "DEPLOY FAIL $*"; exit 1; }

case "${1:-}" in
  --status)   [ -f "$STAMP" ] && cat "$STAMP" || echo "尚無部署紀錄"; exit 0 ;;
  --rollback) [ -f "$BIN.prev" ] || fail "沒有 $BIN.prev 可還原"
              cp -p "$BIN.prev" "$BIN" && [ -f "$STAMP.prev" ] && cp -p "$STAMP.prev" "$STAMP"
              "$BIN" --version >/dev/null 2>&1 || fail "還原後 omd --version 失敗"
              echo "DEPLOY PASS rollback $(cat "$STAMP" 2>/dev/null)"; exit 0 ;;
  ""|-*)      fail "用法：deploy-omd.sh <TaskID>... | --rollback | --status" ;;
esac

hash=$(git -C $ROOT rev-parse --short main) || fail "讀不到 main"
wt=$ROOT-wt/.deploy-$hash
echo "== 部署 main $hash（Task: $*）"
git -C $ROOT worktree add --detach "$wt" main >/dev/null 2>&1 || [ -d "$wt" ] || fail "無法建立建置用 worktree $wt"
trap 'git -C $ROOT worktree remove --force "$wt" >/dev/null 2>&1' EXIT

[ -f "$BIN" ] && { cp -p "$BIN" "$BIN.prev"; [ -f "$STAMP" ] && cp -p "$STAMP" "$STAMP.prev"; }
echo "== cargo install"
RS=oh-my-moda; [ -d "$wt/$RS/crates" ] || RS=oh-my-omda   # 改名期間兩者皆可
CARGO_TARGET_DIR=$ROOT/target-deploy \
  cargo install --locked --force --path "$wt/$RS/crates/$RS-cli" 2>&1 | tail -5
[ "${PIPESTATUS[0]}" = 0 ] || fail "cargo install 失敗（舊版仍在 $BIN.prev，可 --rollback）"

echo "== 驗證"
v=$("$BIN" --version 2>&1) || fail "omd --version 失敗：$v"
"$BIN" --help >/dev/null 2>&1 || fail "omd --help 失敗"
sha=$(sha256sum "$BIN" | cut -c1-16); now=$(date '+%F %T')
printf '{"hash":"%s","time":"%s","sha256":"%s","version":"%s","tasks":"%s"}\n' "$hash" "$now" "$sha" "$v" "$*" > "$STAMP"
echo "$v；sha256 $sha"

printf '\n## %s\n- Commit: %s\n- Tasks: %s\n- omd version: %s\n- sha256: %s\n' "$now" "$hash" "$*" "$v" "$sha" >> $ROOT/DEPLOYMENTS.md
git -C $ROOT commit -q -m "deploy: omd @ $hash ($*)" -- DEPLOYMENTS.md || echo "（DEPLOYMENTS.md commit 失敗，部署本身已完成）"
git -C $ROOT tag -f "deploy-$(date +%Y%m%d-%H%M)-$hash" "$hash" >/dev/null
echo "DEPLOY PASS $hash"
