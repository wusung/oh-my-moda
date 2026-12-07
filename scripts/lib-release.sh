#!/usr/bin/env bash
# 出版共用函式（release.sh／release-plan.sh／release-status.sh／regress-acceptance.sh／pump.sh／dashboard-data.sh）。先 source lib-roles.sh。
# 2026-12-07 多版號線（handoff/MULTI-LINE-RELEASE-design-lead-pm.md）＋審查修正：計畫欄位、版號比較、任務狀態、部署紀錄驗證只有一份。
RSTATE=$HOME/.local/state/oh-my-moda
MAIN_STAMP=$RSTATE/deployed.json
LINES=$RSTATE/lines
RFLAGS=$RSTATE/release            # 出版旗標（hold、rebase、hotfix 帳本）放在 repo 外，agent 的檔案工具碰不到 docs/coordination 以外的這裡
mkdir -p "$RFLAGS" "$LINES"
PLAN=${PLAN:-$ROOT/docs/releases/next.md}
TASK_RE='\b[A-Z]+-[0-9]+[a-z]?\b'
SEMVER_RE='^[0-9]+\.[0-9]+\.[0-9]+$'

plan_re()    { printf '^\\s*(?:[-*]\\s*)?\\*\\*%s(?:：\\*\\*|:\\*\\*|\\*\\*\\s*[：:])' "$1"; }
plan_all()   { grep -oP "$(plan_re "$1")\s*\K.*" "${2:-$PLAN}" 2>/dev/null; }
plan_field() { plan_all "$@" | head -1; }
vgt() { # $1 > $2（X.Y.Z）
  local IFS=. i; local -a a=($1) b=($2)
  for i in 0 1 2; do ((10#${a[i]:-0} > 10#${b[i]:-0})) && return 0; ((10#${a[i]:-0} < 10#${b[i]:-0})) && return 1; done; return 1; }
task_status() { grep -m1 -P "^\|\s*$1\s*\|" "$BACKLOG" | grep -oP '\|\s*\K(Done|Redo|Deployed|Pending|In Progress|Pending-Impact)(?=\s*\|)' | head -1; }
is_hotfix() { grep -qxF "$1" "$RFLAGS/hotfix-lines" 2>/dev/null; }   # hotfix 版號帳本（release.sh 建 hotfix 線時寫入；不靠可被刪的分支）
latest_mainline_final() { git -C $ROOT tag -l 'v*' | grep -oP '^v\K\d+\.\d+\.\d+$' | sort -V | while read -r f; do is_hotfix "$f" || echo "$f"; done | tail -1; }
# 部署紀錄驗證（審查：lines/*/deployed.json 可被寫入，不可信）：semver 是 rc 格式、v<semver> tag 存在、hash 指向同一 commit。
# 成立時印「<semver> <hash> <執行檔>」；執行檔由版號推導（主執行檔＝~/.cargo/bin/<bin>；並行槽＝$LINES/v<X.Y.Z>/bin/<bin>），bin 只允許 [a-z0-9-]。
stamp_ok() {
  local dj=$1 sv h bin c1 c2 exe
  sv=$(jq -r '.semver // ""' "$dj" 2>/dev/null); h=$(jq -r '.hash // ""' "$dj" 2>/dev/null); bin=$(jq -r '.bin // "ommd"' "$dj" 2>/dev/null)
  [[ $sv =~ ^[0-9]+\.[0-9]+\.[0-9]+-rc\.[0-9]+$ && $h =~ ^[0-9a-f]{7,40}$ && $bin =~ ^[a-z0-9-]+$ ]] || return 1
  c1=$(git -C $ROOT rev-parse -q --verify "refs/tags/v$sv^{commit}" 2>/dev/null) && c2=$(git -C $ROOT rev-parse -q --verify "$h^{commit}" 2>/dev/null) && [ "$c1" = "$c2" ] || return 1
  if [ "$dj" = "$MAIN_STAMP" ]; then exe=$HOME/.cargo/bin/$bin; else
    [ "$(realpath -m "$dj")" = "$(realpath -m "$LINES/v${sv%-rc.*}/deployed.json")" ] || return 1; exe=$LINES/v${sv%-rc.*}/bin/$bin; fi
  echo "$sv $h $exe"; }
