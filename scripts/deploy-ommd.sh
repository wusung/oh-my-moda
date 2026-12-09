#!/usr/bin/env bash
# platform 用：從 main 建置並安裝 CLI（ommd；改名前為 ommd），留下可驗證的部署紀錄。
# 用法：deploy-ommd.sh <TaskID>...      部署 DEPLOY_REF（預設 main；release.sh 傳 release/v<版號>），記錄涵蓋的 Task ID
#       SEMVER_SET=<x.y.z-rc.N>          指定版號（release.sh 依版號線決定：新功能 MINOR、hotfix PATCH）
#       deploy-ommd.sh --rollback      還原上一版（依上一筆部署紀錄的執行檔名，~/.cargo/bin/<bin>.prev）
#       deploy-ommd.sh --status         顯示目前部署的 main hash
#       DEPLOY_LINE=<X.Y.Z>              並行版號線（使用者 2026-12-07：「併行做 0.1.5」）：較舊、穩定中的版號線候選版不佔主執行檔，
#                                        改裝到 ~/.local/state/oh-my-moda/lines/v<X.Y.Z>/bin/（紀錄 lines/v<X.Y.Z>/deployed.json），供回歸與正式版判定；
#                                        不備份 .prev、不換 swe-ommd、不能 --rollback（失敗時主執行檔不受影響）。
# 結果：最後一行為 "DEPLOY PASS <hash>" 或 "DEPLOY FAIL <原因>"（非 0 結束碼）。
set -uo pipefail
ROOT=/home/ubuntu/Workspace/oh-my-moda
# 部署建置不用 agent 共用的 sccache 快取（信任邊界：快取可被任何 agent 的建置寫入；cargo-limit.sh 看到此變數就不設 RUSTC_WRAPPER，2026-12-08 審查 H6）
export OMMD_NO_SCCACHE=1; unset RUSTC_WRAPPER   # 外層（例：巢狀呼叫）帶進來的 sccache wrapper 也不沿用
STATE=$HOME/.local/state/oh-my-moda; mkdir -p "$STATE"
STAMP=$STATE/deployed.json                    # 部署紀錄固定位置（不隨執行檔名變動）
[ -f "$STAMP" ] || { [ -f "$HOME/.cargo/bin/ommd.deployed" ] && cp -p "$HOME/.cargo/bin/ommd.deployed" "$STAMP"; }
BIN=$HOME/.cargo/bin/$(jq -r '.bin // "ommd"' "$STAMP" 2>/dev/null || echo ommd)   # 目前已部署的執行檔（rollback 用）
[ -x "$BIN" ] || BIN=$HOME/.cargo/bin/ommd
LROOT=""
if [ -n "${DEPLOY_LINE:-}" ]; then
  [[ $DEPLOY_LINE =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "DEPLOY FAIL DEPLOY_LINE 格式錯誤：$DEPLOY_LINE"; exit 1; }
  case "${1:-}" in --rollback|--status) echo "DEPLOY FAIL DEPLOY_LINE 不支援 $1（並行槽失敗不影響主執行檔）"; exit 1 ;; esac
  LROOT=$STATE/lines/v$DEPLOY_LINE; mkdir -p "$LROOT"; STAMP=$LROOT/deployed.json
fi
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

[ -z "$LROOT" ] && [ -f "$BIN" ] && { cp -p "$BIN" "$BIN.prev"; [ -f "$STAMP" ] && cp -p "$STAMP" "$STAMP.prev"; }
echo "== cargo install"
RS=oh-my-moda; [ -d "$wt/$RS/crates" ] || RS=oh-my-moda   # 改名期間兩者皆可
crate=$wt/$RS/crates/$RS-cli
name=$(awk '/^\[\[bin\]\]/{b=1} b&&/^name/{gsub(/[" ]/,"",$3);print $3;exit}' "$crate/Cargo.toml"); [ -n "$name" ] || fail "讀不到 $crate/Cargo.toml 的 [[bin]] name"
BIN=$HOME/.cargo/bin/$name; [ -n "$LROOT" ] && BIN=$LROOT/bin/$name
# 版號（2026-12-07 起由 release.sh 決定，見 skill reference/release.md 原 Git Worktree §6）：只有帶 SEMVER_SET（X.Y.Z-rc.N）時才以 OMMD_VERSION 帶入並打 v tag。
#   手動部署（不帶 SEMVER_SET）不打 v tag、不算版號——正式版 vX.Y.Z 只由 release.sh --promote 在 qa 通過後打（審查 P0-4：手動部署曾自動打出正式版格式的 tag）。
semver=${SEMVER_SET:-}
if [ -n "$semver" ]; then
  grep -q 'OMMD_VERSION' "$crate/src/main.rs" 2>/dev/null || fail "SEMVER_SET=$semver 但 $crate/src/main.rs 不支援 OMMD_VERSION"
  echo "== semver v$semver（release.sh 指定）"
else
  echo "== 未指定 SEMVER_SET：不打 v tag（版號由 release.sh 決定）"
fi
OMMD_VERSION=$semver CARGO_TARGET_DIR=$ROOT/target-deploy \
  cargo install --locked --force ${LROOT:+--root "$LROOT"} --path "$crate" 2>&1 | tail -5
[ "${PIPESTATUS[0]}" = 0 ] || fail "cargo install 失敗（${LROOT:+並行槽，主執行檔不受影響}${LROOT:-舊版仍在 $BIN.prev，可 --rollback}）"

echo "== 驗證"
v=$("$BIN" --version 2>&1) || fail "$name --version 失敗：$v"
"$BIN" --help >/dev/null 2>&1 || fail "$name --help 失敗"
# 改名後：移除舊執行檔 ommd 與舊套件註冊（新版已驗證可用才移除）
if [ -z "$LROOT" ] && [ "$name" != ommd ] && cargo install --list | grep -q '^oh-my-moda-cli '; then cargo uninstall oh-my-moda-cli >/dev/null 2>&1 && echo "已移除舊版 ommd（oh-my-moda-cli）"; fi
sha=$(sha256sum "$BIN" | cut -c1-16); now=$(date '+%F %T')
printf '{"hash":"%s","time":"%s","bin":"%s","path":"%s","sha256":"%s","version":"%s","semver":"%s","tasks":"%s"}\n' "$hash" "$now" "$name" "$BIN" "$sha" "$v" "$semver" "$*" > "$STAMP"
echo "$v；sha256 $sha"

printf '\n## %s%s%s\n- Commit: %s\n- Tasks: %s\n- %s\n- sha256: %s\n' "$now" "${semver:+ v$semver}" "${LROOT:+（並行版號線，$BIN）}" "$hash" "$*" "$name $v" "$sha" >> $ROOT/DEPLOYMENTS.md
git -C $ROOT commit -q -m "deploy: $name @ $hash ($*)" -- DEPLOYMENTS.md || echo "（DEPLOYMENTS.md commit 失敗，部署本身已完成）"
# deploy-<時間>-<hash> tag 2026-12-07 起停用：出版部署以 vX.Y.Z-rc.N 標記，每次部署（含手動、--rollback）記在 DEPLOYMENTS.md 與 deployed.json；既有 deploy-* tag 保留不刪
[ -n "$semver" ] && { OMMD_RELEASE_TAG=1 git -C $ROOT tag -a "v$semver" -m "ommd v$semver（$REF @ $hash）" "$hash" >/dev/null 2>&1 && echo "== tag v$semver → $hash" || echo "（v$semver tag 已存在，未覆寫）"; }
# 常駐 swe-ommd 換上新版並還原 session（等該輪完工；背景執行，不影響部署結果）
[ -n "$LROOT" ] || setsid bash "$(dirname "$0")/swe-ommd-reload.sh" >/dev/null 2>&1 < /dev/null &
echo "DEPLOY PASS $hash"
