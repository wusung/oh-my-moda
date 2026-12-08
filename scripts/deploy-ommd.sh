#!/usr/bin/env bash
# platform 用：從 main 建置並安裝 CLI（ommd；改名前為 ommd），留下可驗證的部署紀錄。
# 用法：deploy-ommd.sh <TaskID>...      部署 DEPLOY_REF（預設 main；release.sh 傳 release/v<版號>），記錄涵蓋的 Task ID
#       SEMVER_SET=<x.y.z-rc.N>          指定版號（release.sh 依版號線決定：新功能 MINOR、hotfix PATCH）
#       deploy-ommd.sh --rollback      還原上一版（依上一筆部署紀錄的執行檔名，~/.cargo/bin/<bin>.prev）
#       deploy-ommd.sh --status         顯示目前部署的 main hash
#       DEPLOY_LINE=<X.Y.Z>              並行版號線（使用者 2026-12-07：「併行做 0.1.5」）：較舊、穩定中的版號線候選版不佔主執行檔，
#                                        改裝到 ~/.local/state/oh-my-moda/lines/v<X.Y.Z>/bin/（紀錄 lines/v<X.Y.Z>/deployed.json），供回歸與正式版判定；
#                                        不備份 .prev、不換 swe-ommd、不能 --rollback（失敗時主執行檔不受影響）。
# 執行檔來源（使用者 2026-12-08：「部署改用 CI 執行檔」，降低本機編譯負載）：
#   (a) 該 commit 的 GitHub Actions release-bin artifact（ommd-release：release 等級 ommd＋BUILDINFO＋SHA256SUMS；只有推 release/v*、hotfix/v* 時建）
#       來源驗證全過才採用：run 屬本 repo（repository 與 head_repository 皆為 wusung/oh-my-moda）、event=push、head_sha＝DEPLOY_REF 解析出的
#       40 位 commit、workflow path＝.github/workflows/ci.yml、release-bin job conclusion=success；artifact 未過期且恰好一個；
#       內容只有 ommd／BUILDINFO／SHA256SUMS 三個一般檔；sha256 與 SHA256SUMS 相符；BUILDINFO 的 commit／run／version 相符；
#       ELF 64 位元 x86-64；`ommd --version` 完全等於「<package> <SEMVER_SET 或 crate 版本>」。
#       release-bin 還在跑就等（DEPLOY_CI_WAIT 秒，預設 600；每 DEPLOY_CI_POLL 秒查，預設 30）。gh 只做唯讀查詢與 run download。
#   (b) 任一項不成立 → 本機 cargo install（原流程）；DEPLOY_CI=0＝只用本機。
# 結果：最後一行為 "DEPLOY PASS <hash>（來源：CI run <id>｜本機 cargo install（<原因>）；sha256 <前 16 碼>）" 或 "DEPLOY FAIL <原因>"（非 0 結束碼）。
set -uo pipefail
ROOT=/home/ubuntu/Workspace/oh-my-moda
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
CIDIR=""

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
trap 'rm -rf "$CIDIR"; git -C $ROOT worktree remove --force "$wt" >/dev/null 2>&1' EXIT
full=$(git -C $ROOT rev-parse --verify "$REF^{commit}") && [ "$(git -C "$wt" rev-parse HEAD 2>/dev/null)" = "$full" ] || fail "建置用 worktree $wt 不在 $REF（$hash）"

RS=oh-my-moda; [ -d "$wt/$RS/crates" ] || RS=oh-my-moda   # 改名期間兩者皆可
crate=$wt/$RS/crates/$RS-cli
name=$(awk '/^\[\[bin\]\]/{b=1} b&&/^name/{gsub(/[" ]/,"",$3);print $3;exit}' "$crate/Cargo.toml"); [ -n "$name" ] || fail "讀不到 $crate/Cargo.toml 的 [[bin]] name"
NEWBIN=$HOME/.cargo/bin/$name; [ -n "$LROOT" ] && NEWBIN=$LROOT/bin/$name
# 版號（2026-12-07 起由 release.sh 決定，見 skill reference/release.md 原 Git Worktree §6）：只有帶 SEMVER_SET（X.Y.Z-rc.N）時才以 OMMD_VERSION 帶入並打 v tag。
#   手動部署（不帶 SEMVER_SET）不打 v tag、不算版號——正式版 vX.Y.Z 只由 release.sh --promote 在 qa 通過後打（審查 P0-4：手動部署曾自動打出正式版格式的 tag）。
semver=${SEMVER_SET:-}
if [ -n "$semver" ]; then
  grep -q 'OMMD_VERSION' "$crate/src/main.rs" 2>/dev/null || fail "SEMVER_SET=$semver 但 $crate/src/main.rs 不支援 OMMD_VERSION"
  echo "== semver v$semver（release.sh 指定）"
else
  echo "== 未指定 SEMVER_SET：不打 v tag（版號由 release.sh 決定）"
fi
# 預期的 --version（clap：<package name> <版本>；版本＝SEMVER_SET，否則 crate 版本）
read -r pkg pver < <(awk -F'"' '/^\[/{p=($0=="[package]")} p&&/^name *=/{n=$2} p&&/^version *=/{v=$2} END{print n" "v}' "$crate/Cargo.toml")
want="$pkg ${semver:-$pver}"

# ── 執行檔來源 (a)：CI artifact（驗證規則見檔頭）──
CI_REPO_FULL=wusung/oh-my-moda; CI_WF=.github/workflows/ci.yml; CI_JOB=release-bin; CI_ART=ommd-release
DEPLOY_CI_WAIT=${DEPLOY_CI_WAIT:-600}; DEPLOY_CI_POLL=${DEPLOY_CI_POLL:-30}
cigh() { timeout 300 gh "$@" 2>/dev/null </dev/null; }
sum_of() { awk -v f="$2" '$2==f && $1 ~ /^[0-9a-f]{64}$/ {print $1}' "$1"; }
# ci_fetch：成功 → CIDIR／CIRUN／CISHA（已驗證的 $CIDIR/ommd）；失敗 → 1，CIWHY＝原因（只含本腳本的文字與數字 id，不含 GitHub 自由文字）
ci_fetch() {
  local t0 rl c nall id st jb note pend art n h v
  CIRUN=""; CISHA=""
  [ "${DEPLOY_CI:-1}" != 0 ] || { CIWHY="DEPLOY_CI=0"; return 1; }
  [[ $DEPLOY_CI_WAIT =~ ^[0-9]+$ && $DEPLOY_CI_POLL =~ ^[1-9][0-9]*$ ]] || { CIWHY="DEPLOY_CI_WAIT／DEPLOY_CI_POLL 格式錯誤"; return 1; }
  [ "$name" = ommd ] || { CIWHY="執行檔名 $name 不是 CI artifact 的 ommd"; return 1; }
  [ -n "$pkg" ] && [ -n "${semver:-$pver}" ] || { CIWHY="讀不到預期版本（$crate/Cargo.toml）"; return 1; }
  command -v gh >/dev/null || { CIWHY="沒有 gh"; return 1; }
  t0=$(date +%s)
  while :; do
    rl=$(cigh api "repos/$CI_REPO_FULL/actions/workflows/ci.yml/runs?head_sha=$full&event=push&per_page=30") || { CIWHY="gh api 查 run 失敗"; return 1; }
    nall=$(jq '[.workflow_runs[]?] | length' <<<"$rl" 2>/dev/null) || { CIWHY="run 清單無法解析"; return 1; }
    c=$(jq -r --arg s "$full" --arg r "$CI_REPO_FULL" --arg p "$CI_WF" '[.workflow_runs[]? | select(.head_sha==$s and .event=="push" and .path==$p
          and .head_repository.full_name==$r and .repository.full_name==$r)] | sort_by(.created_at) | reverse | .[] | "\(.id) \(.status)"' <<<"$rl")
    [ -n "$c" ] || { CIWHY="commit ${full:0:12} 沒有符合來源條件的 run（本 repo、push、ci.yml；API 回 ${nall:-0} 個）"; return 1; }
    note=""; pend=0
    while read -r id st; do
      [[ $id =~ ^[0-9]+$ ]] || continue
      jb=$(cigh api "repos/$CI_REPO_FULL/actions/runs/$id/jobs?per_page=100") || { note+="$id=jobs 查詢失敗 "; pend=1; continue; }
      jb=$(jq -r --arg j "$CI_JOB" --arg s "$full" --argjson id "$id" '[.jobs[]? | select(.name==$j)]
            | if length==0 then "none" else .[0] | if .head_sha!=$s or .run_id!=$id then "mismatch" elif .status!="completed" then "pending"
              else (.conclusion // "null") end end' <<<"$jb" 2>/dev/null | tr -cd 'a-z_')
      case $jb in
        success) CIRUN=$id; break ;;
        pending) note+="$id=$CI_JOB 未完成 "; pend=1 ;;
        none) if [ "$st" = completed ]; then note+="$id=沒有 $CI_JOB job "; else note+="$id=run 未完成 "; pend=1; fi ;;
        *) note+="$id=$CI_JOB ${jb:-?} " ;;
      esac
    done <<<"$c"
    [ -n "$CIRUN" ] && break
    if [ "$pend" = 1 ] && [ $(( $(date +%s) - t0 + DEPLOY_CI_POLL )) -le "$DEPLOY_CI_WAIT" ]; then
      echo "== 等 CI $CI_JOB（${note% }）"; sleep "$DEPLOY_CI_POLL"; continue; fi
    CIWHY="沒有 $CI_JOB 成功的 run（${note% }$([ "$pend" = 1 ] && echo "；已等 $(( $(date +%s) - t0 ))s")）"; return 1
  done
  art=$(cigh api "repos/$CI_REPO_FULL/actions/runs/$CIRUN/artifacts?per_page=100") || { CIWHY="gh api 查 run $CIRUN 的 artifact 失敗"; return 1; }
  n=$(jq --arg a "$CI_ART" --arg s "$full" --argjson id "$CIRUN" '[.artifacts[]? | select(.name==$a and .expired==false
        and .workflow_run.id==$id and .workflow_run.head_sha==$s)] | length' <<<"$art" 2>/dev/null)
  [ "$n" = 1 ] || { CIWHY="run $CIRUN 沒有可用的 $CI_ART artifact（符合 ${n:-?} 個；過期或未上傳）"; return 1; }
  CIDIR=$(mktemp -d "$STATE/.ci-bin.XXXXXX") || { CIWHY="mktemp 失敗"; return 1; }
  cigh run download "$CIRUN" -R "$CI_REPO_FULL" -n "$CI_ART" -D "$CIDIR" >/dev/null || { CIWHY="gh run download run $CIRUN 失敗"; return 1; }
  [ "$(cd "$CIDIR" && find . -mindepth 1 -printf '%y %P\n' | LC_ALL=C sort | paste -sd,)" = "f BUILDINFO,f SHA256SUMS,f ommd" ] \
    || { CIWHY="run $CIRUN artifact 內容不符（只能有 ommd、BUILDINFO、SHA256SUMS 三個一般檔）"; return 1; }
  CISHA=$(sha256sum "$CIDIR/ommd" | cut -d' ' -f1)
  [ "$(sum_of "$CIDIR/SHA256SUMS" ommd)" = "$CISHA" ] || { CIWHY="run $CIRUN ommd sha256 與 SHA256SUMS 不符"; return 1; }
  [ "$(sum_of "$CIDIR/SHA256SUMS" BUILDINFO)" = "$(sha256sum "$CIDIR/BUILDINFO" | cut -d' ' -f1)" ] || { CIWHY="run $CIRUN BUILDINFO sha256 與 SHA256SUMS 不符"; return 1; }
  grep -qxF "commit=$full" "$CIDIR/BUILDINFO" && grep -qxF "run=$CIRUN" "$CIDIR/BUILDINFO" && grep -qxF "version=${semver:-$pver}" "$CIDIR/BUILDINFO" \
    || { CIWHY="run $CIRUN BUILDINFO 的 commit／run／version 不符（預期 ${full:0:12}／$CIRUN／${semver:-$pver}）"; return 1; }
  h=$(od -An -v -tx1 -N20 "$CIDIR/ommd" | tr -d ' \n')
  [ "${h:0:12}" = 7f454c460201 ] && [ "${h:36:4}" = 3e00 ] || { CIWHY="run $CIRUN ommd 不是 ELF 64 位元 x86-64"; return 1; }
  chmod 0755 "$CIDIR/ommd"
  v=$(cd "$CIDIR" && timeout 30 ./ommd --version 2>&1 </dev/null) || { CIWHY="run $CIRUN ommd --version 執行失敗"; return 1; }
  [ "$v" = "$want" ] || { CIWHY="run $CIRUN ommd --version 不符（預期「$want」，實得「$(head -1 <<<"$v" | tr -cd 'A-Za-z0-9._ -' | cut -c1-80)」）"; return 1; }
}
CIWHY=""
if ci_fetch; then SRCNOTE="CI run $CIRUN"; echo "== 執行檔來源：$SRCNOTE（artifact $CI_ART，sha256 ${CISHA:0:16}，驗證通過）"
else rm -rf "$CIDIR"; CIDIR=""; SRCNOTE="本機 cargo install（$CIWHY）"; echo "== 執行檔來源：$SRCNOTE"; fi

[ -z "$LROOT" ] && [ -f "$BIN" ] && { cp -p "$BIN" "$BIN.prev"; [ -f "$STAMP" ] && cp -p "$STAMP" "$STAMP.prev"; }
BIN=$NEWBIN
if [ -n "$CIDIR" ]; then
  echo "== 安裝 CI 執行檔 → $BIN"
  # 測試掛點（tests/deploy-ci-test.sh）：DEPLOY_CI_TEST_SWAP=<檔> 在驗證後、安裝前覆蓋已驗證的檔，模擬中途被換；預設未設定、無作用（只複製、不執行）
  [ -n "${DEPLOY_CI_TEST_SWAP:-}" ] && cp "$DEPLOY_CI_TEST_SWAP" "$CIDIR/ommd"
  # 原子替換：同目錄暫存檔 → 0755 → 再驗 sha256 → mv
  mkdir -p "${BIN%/*}" && tmpb=$(mktemp "${BIN%/*}/.$name.new.XXXXXX") && cp "$CIDIR/ommd" "$tmpb" && chmod 0755 "$tmpb" \
    && [ "$(sha256sum "$tmpb" | cut -d' ' -f1)" = "$CISHA" ] && mv -f "$tmpb" "$BIN" \
    || { rm -f "${tmpb:-}"; fail "安裝 CI 執行檔失敗（${LROOT:+並行槽，主執行檔不受影響}${LROOT:-舊版仍在 $BIN.prev，可 --rollback}）"; }
else
  echo "== cargo install"
  OMMD_VERSION=$semver CARGO_TARGET_DIR=$ROOT/target-deploy \
    cargo install --locked --force ${LROOT:+--root "$LROOT"} --path "$crate" 2>&1 | tail -5
  [ "${PIPESTATUS[0]}" = 0 ] || fail "cargo install 失敗（${LROOT:+並行槽，主執行檔不受影響}${LROOT:-舊版仍在 $BIN.prev，可 --rollback}）"
fi

echo "== 驗證"
v=$("$BIN" --version 2>&1) || fail "$name --version 失敗：$v"
[ -z "$CIDIR" ] || [ "$v" = "$want" ] || fail "$name --version 不符（預期「$want」）"
"$BIN" --help >/dev/null 2>&1 || fail "$name --help 失敗"
# 改名後：移除舊執行檔 ommd 與舊套件註冊（新版已驗證可用才移除）
if [ -z "$LROOT" ] && [ "$name" != ommd ] && cargo install --list | grep -q '^oh-my-moda-cli '; then cargo uninstall oh-my-moda-cli >/dev/null 2>&1 && echo "已移除舊版 ommd（oh-my-moda-cli）"; fi
sha=$(sha256sum "$BIN" | cut -c1-16); now=$(date '+%F %T')
srcj=local; [ -n "$CIDIR" ] && srcj="ci-run-$CIRUN"
printf '{"hash":"%s","time":"%s","bin":"%s","path":"%s","sha256":"%s","version":"%s","semver":"%s","tasks":"%s","source":"%s"}\n' "$hash" "$now" "$name" "$BIN" "$sha" "$v" "$semver" "$*" "$srcj" > "$STAMP"
echo "$v；sha256 $sha；來源 $SRCNOTE"

printf '\n## %s%s%s\n- Commit: %s\n- Tasks: %s\n- %s\n- sha256: %s\n- 來源: %s\n' "$now" "${semver:+ v$semver}" "${LROOT:+（並行版號線，$BIN）}" "$hash" "$*" "$name $v" "$sha" "$SRCNOTE" >> $ROOT/DEPLOYMENTS.md
git -C $ROOT commit -q -m "deploy: $name @ $hash ($*)" -- DEPLOYMENTS.md || echo "（DEPLOYMENTS.md commit 失敗，部署本身已完成）"
# deploy-<時間>-<hash> tag 2026-12-07 起停用：出版部署以 vX.Y.Z-rc.N 標記，每次部署（含手動、--rollback）記在 DEPLOYMENTS.md 與 deployed.json；既有 deploy-* tag 保留不刪
[ -n "$semver" ] && { OMMD_RELEASE_TAG=1 git -C $ROOT tag -a "v$semver" -m "ommd v$semver（$REF @ $hash）" "$hash" >/dev/null 2>&1 && echo "== tag v$semver → $hash" || echo "（v$semver tag 已存在，未覆寫）"; }
# 常駐 swe-ommd 換上新版並還原 session（等該輪完工；背景執行，不影響部署結果）
[ -n "$LROOT" ] || setsid bash "$(dirname "$0")/swe-ommd-reload.sh" >/dev/null 2>&1 < /dev/null &
echo "DEPLOY PASS $hash（來源：$SRCNOTE；sha256 $sha）"
