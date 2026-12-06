#!/usr/bin/env bash
# platform 用：從 main 建置並安裝 CLI（ommd；改名前為 ommd），留下可驗證的部署紀錄。
# 用法：deploy-ommd.sh <TaskID>...      部署 DEPLOY_REF（預設 main；release.sh 傳 release/v<版號>），記錄涵蓋的 Task ID
#       SEMVER_SET=<x.y.z>               指定版號（release.sh 依 PM 計畫或自動 PATCH 決定；2026-12-07 起出版前先定版號）
#       deploy-ommd.sh --rollback      還原上一版（依上一筆部署紀錄的執行檔名，~/.cargo/bin/<bin>.prev）
#       deploy-ommd.sh --status         顯示目前部署的 main hash
# 結果：最後一行為 "DEPLOY PASS <hash>" 或 "DEPLOY FAIL <原因>"（非 0 結束碼）。
set -uo pipefail
ROOT=/home/ubuntu/Workspace/oh-my-moda
STATE=$HOME/.local/state/oh-my-moda; mkdir -p "$STATE"
STAMP=$STATE/deployed.json                    # 部署紀錄固定位置（不隨執行檔名變動）
[ -f "$STAMP" ] || { [ -f "$HOME/.cargo/bin/ommd.deployed" ] && cp -p "$HOME/.cargo/bin/ommd.deployed" "$STAMP"; }
BIN=$HOME/.cargo/bin/$(jq -r '.bin // "ommd"' "$STAMP" 2>/dev/null || echo ommd)   # 目前已部署的執行檔（rollback 用）
[ -x "$BIN" ] || BIN=$HOME/.cargo/bin/ommd
fail() { echo "DEPLOY FAIL $*"; exit 1; }

case "${1:-}" in
  --status)   [ -f "$STAMP" ] && cat "$STAMP" || echo "尚無部署紀錄"; exit 0 ;;
  --rollback) pb=$(jq -r '.bin // "ommd"' "$STAMP.prev" 2>/dev/null || echo ommd); P=$HOME/.cargo/bin/$pb
              [ -f "$P.prev" ] || fail "沒有 $P.prev 可還原"
              cp -p "$P.prev" "$P" && cp -p "$STAMP.prev" "$STAMP"
              "$P" --version >/dev/null 2>&1 || fail "還原後 $pb --version 失敗"
              echo "DEPLOY PASS rollback $(cat "$STAMP" 2>/dev/null)"; exit 0 ;;
  ""|-*)      fail "用法：deploy-ommd.sh <TaskID>... | --rollback | --status" ;;
esac

REF=${DEPLOY_REF:-main}
# 2026-12-07 安全審查：release.sh 傳的是已測過的完整 commit hash（不傳分支名，避免測試後被改動）；版號只接受 X.Y.Z 或 X.Y.Z-rc.N
[[ $REF == main || $REF =~ ^[0-9a-f]{40}$ ]] || { echo "DEPLOY FAIL DEPLOY_REF 只接受 main 或完整 commit hash：$REF"; exit 1; }
[ -z "${SEMVER_SET:-}" ] || [[ $SEMVER_SET =~ ^[0-9]+\.[0-9]+\.[0-9]+(-rc\.[0-9]+)?$ ]] || { echo "DEPLOY FAIL SEMVER_SET 格式錯誤：$SEMVER_SET"; exit 1; }
hash=$(git -C $ROOT rev-parse --short "$REF") || fail "讀不到 $REF"
wt=$ROOT-wt/.deploy-$hash
echo "== 部署 $REF $hash（Task: $*）"
git -C $ROOT worktree add --detach "$wt" "$hash" >/dev/null 2>&1 || [ -d "$wt" ] || fail "無法建立建置用 worktree $wt"
trap 'git -C $ROOT worktree remove --force "$wt" >/dev/null 2>&1' EXIT

[ -f "$BIN" ] && { cp -p "$BIN" "$BIN.prev"; [ -f "$STAMP" ] && cp -p "$STAMP" "$STAMP.prev"; }
echo "== cargo install"
RS=oh-my-moda; [ -d "$wt/$RS/crates" ] || RS=oh-my-moda   # 改名期間兩者皆可
crate=$wt/$RS/crates/$RS-cli
name=$(awk '/^\[\[bin\]\]/{b=1} b&&/^name/{gsub(/[" ]/,"",$3);print $3;exit}' "$crate/Cargo.toml"); [ -n "$name" ] || fail "讀不到 $crate/Cargo.toml 的 [[bin]] name"
BIN=$HOME/.cargo/bin/$name
# SEMVER（使用者 2026-12-06：「加上 semantic version 控管版本」）：以 main 上最近的 v* tag 為基準計算本版號，建置時以 OMMD_VERSION 帶入
#   升級（使用者 2026-12-06 預期「0.1.?」）：0.x 期間每次部署升 PATCH（0.1.0 → 0.1.1 → …）；commit 標題含 BREAKING → 升 MINOR（0.2.0）；
#         ≥1.0 時功能類任務升 MINOR、BREAKING 升 MAJOR；SEMVER_BUMP=major|minor|patch 可手動指定
#   程式尚未支援 OMMD_VERSION（main.rs 沒有 ommd_version）時不算版號、不打 v tag，避免 tag 與 --version 不一致
semver=""
if grep -q 'OMMD_VERSION' "$crate/src/main.rs" 2>/dev/null; then
  # 2026-12-07 起 v* tag 打在 release 分支上（不在 main 的祖先裡），基準改取所有 v* tag 中版號最大者
  base=$(git -C $ROOT tag -l 'v*' | grep -xP 'v\d+\.\d+\.\d+' | sort -V | tail -1); base=${base:-v0.1.0}   # 只看正式版（不含 -rc.N）
  IFS=. read -r MA MI PA <<<"${base#v}"
  lvl=${SEMVER_BUMP:-}
  if [ -z "$lvl" ]; then
    range=$base..$hash; git -C $ROOT rev-parse -q --verify "$base" >/dev/null || range=$hash
    if git -C $ROOT log -1 --format=%s --grep BREAKING "$range" -- "$RS/crates" | grep -q .; then lvl=breaking
    elif [ "$MA" != 0 ] && printf '%s\n' "$@" | grep -qvE '^(D|INTEGRATE|T|DOC)-'; then lvl=minor
    else lvl=patch; fi
  fi
  case "$lvl" in
    major) MA=$((MA+1)); MI=0; PA=0 ;;
    breaking) if [ "$MA" = 0 ]; then MI=$((MI+1)); PA=0; else MA=$((MA+1)); MI=0; PA=0; fi ;;
    minor) MI=$((MI+1)); PA=0 ;;
    *) PA=$((PA+1)) ;;
  esac
  semver=$MA.$MI.$PA; [ -n "${SEMVER_SET:-}" ] && { semver=$SEMVER_SET; lvl="指定"; }
  echo "== semver $base → v$semver（$lvl）"
fi
OMMD_VERSION=$semver CARGO_TARGET_DIR=$ROOT/target-deploy \
  cargo install --locked --force --path "$crate" 2>&1 | tail -5
[ "${PIPESTATUS[0]}" = 0 ] || fail "cargo install 失敗（舊版仍在 $BIN.prev，可 --rollback）"

echo "== 驗證"
v=$("$BIN" --version 2>&1) || fail "$name --version 失敗：$v"
"$BIN" --help >/dev/null 2>&1 || fail "$name --help 失敗"
# 改名後：移除舊執行檔 ommd 與舊套件註冊（新版已驗證可用才移除）
if [ "$name" != ommd ] && cargo install --list | grep -q '^oh-my-moda-cli '; then cargo uninstall oh-my-moda-cli >/dev/null 2>&1 && echo "已移除舊版 ommd（oh-my-moda-cli）"; fi
sha=$(sha256sum "$BIN" | cut -c1-16); now=$(date '+%F %T')
printf '{"hash":"%s","time":"%s","bin":"%s","sha256":"%s","version":"%s","semver":"%s","tasks":"%s"}\n' "$hash" "$now" "$name" "$sha" "$v" "$semver" "$*" > "$STAMP"
echo "$v；sha256 $sha"

printf '\n## %s%s\n- Commit: %s\n- Tasks: %s\n- %s\n- sha256: %s\n' "$now" "${semver:+ v$semver}" "$hash" "$*" "$name $v" "$sha" >> $ROOT/DEPLOYMENTS.md
git -C $ROOT commit -q -m "deploy: $name @ $hash ($*)" -- DEPLOYMENTS.md || echo "（DEPLOYMENTS.md commit 失敗，部署本身已完成）"
git -C $ROOT tag -f "deploy-$(date +%Y%m%d-%H%M)-$hash" "$hash" >/dev/null
[ -n "$semver" ] && { git -C $ROOT tag -a "v$semver" -m "ommd v$semver（$REF @ $hash）" "$hash" >/dev/null 2>&1 && echo "== tag v$semver → $hash" || echo "（v$semver tag 已存在，未覆寫）"; }
# 常駐 swe-ommd 換上新版並還原 session（等該輪完工；背景執行，不影響部署結果）
setsid bash "$(dirname "$0")/swe-ommd-reload.sh" >/dev/null 2>&1 < /dev/null &
echo "DEPLOY PASS $hash"
