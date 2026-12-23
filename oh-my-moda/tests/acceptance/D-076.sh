#!/usr/bin/env bash
# 驗收腳本 D-076（defect，無 REQ；驗收條件：backlog D-076 列＋/home/ubuntu/Workspace/oh-my-moda/handoff/RC1-v0.9.0-accept-qa.md 特別說明：
#   出版載具（只改測試）＝ git show --stat 5aecc7f85 只動測試檔，且 CI run 50612565003 為 success；不需跑 ommd）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>（本項不執行 ommd；BIN 只記錄）
# 依賴：git（唯讀讀 /home/ubuntu/Workspace/oh-my-moda 物件）、gh（已登入，讀 CI run／PR #513 diff）、jq。約 10～30 秒。
# 可覆寫：D076_HASH（預設 eddb77829＝v0.9.0-rc.1 部署 commit）、D076_RUN（預設 50612565003）、D076_COMMIT（預設 5aecc7f85）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
for v in $(env | sed -n -E 's/^((OMMD|MODA|ANTHROPIC|CLAUDE_CODE)_[A-Za-z0-9_]*)=.*/\1/p'); do unset "$v"; done
REPO=/home/ubuntu/Workspace/oh-my-moda; GHREPO=wusung/oh-my-moda
HASH=${D076_HASH:-eddb77829}; RUN=${D076_RUN:-50612565003}; C=${D076_COMMIT:-5aecc7f85}; D064BP=70759a22c
REALHOME=$HOME
export GH_CONFIG_DIR="${GH_CONFIG_DIR:-$REALHOME/.config/gh}"
h() { for f in "$REALHOME/.ommd/settings.json" "$REALHOME/.moda/auth.json"; do [ -e "$f" ] && sha256sum "$f" | cut -d' ' -f1 || echo "absent"; done | paste -sd,; }
H0=$(h)
export HOME="$SB/D-076-home"; mkdir -p "$HOME"
echo "  部署 commit=$(git -C "$REPO" rev-parse --short "$HASH" 2>&1)；載具 commit=$(git -C "$REPO" rev-parse --short "$C" 2>&1)；bin=$BIN"

# 0 載具 commit 已含於部署 commit
if git -C "$REPO" merge-base --is-ancestor "$C" "$HASH" 2>/dev/null; then ok 0 "$C 是部署 commit $HASH 的祖先"
else ng 0 "$C 不在 $HASH 中"; fi

# 1 只改測試檔（git show --stat：每個檔都在 crates/*/tests/ 下）
FILES=$(git -C "$REPO" show --format= --name-only "$C" 2>&1)
N=$(grep -c . <<<"$FILES"); NT=$(grep -c -E '^oh-my-moda/crates/[^/]+/tests/[^/]+\.rs$' <<<"$FILES")
STAT=$(git -C "$REPO" show --format= --shortstat "$C" 2>&1 | sed 's/^ *//')
if [ "$N" -ge 1 ] && [ "$N" -eq "$NT" ]; then ok 1 "$C 共 $N 檔全為 crates/*/tests/*.rs（$STAT）"
else ng 1 "$C 有非測試檔（$NT/$N）"; grep -v -E '^oh-my-moda/crates/[^/]+/tests/' <<<"$FILES"; fi
echo "$FILES" | sed 's/^/    /'

# 2 內容＝PR #513 測試 diff（5 支）＋70759a22c（d060 兩支），逐字（比 +/- 行）
pm() { grep -E '^[-+]' | grep -v -E '^(\+\+\+|---) ' | sort; }
D513=$(timeout 60 gh pr diff 513 --repo "$GHREPO" 2>/dev/null | awk '/^diff --git/{keep=($0 ~ /\/tests\//)} keep' | pm)
DBP=$(git -C "$REPO" show --format= "$D064BP" 2>/dev/null | pm)
EXP=$(printf '%s\n%s\n' "$D513" "$DBP" | grep . | sort)
GOT=$(git -C "$REPO" show --format= "$C" 2>/dev/null | pm)
if [ -n "$D513" ] && [ -n "$DBP" ] && [ "$EXP" = "$GOT" ]; then ok 2 "$C 的 +/- 行與 PR #513 測試檔 diff＋$D064BP 逐字相同（$(grep -c . <<<"$GOT") 行）"
else ng 2 "$C 內容與 #513＋$D064BP 不同（#513 $(grep -c . <<<"$D513") 行、$D064BP $(grep -c . <<<"$DBP") 行、實際 $(grep -c . <<<"$GOT") 行）"; diff <(echo "$EXP") <(echo "$GOT") | head -20; fi

# 3 CI run $RUN：head=$HASH、conclusion=success、各 job success
J=$(timeout 60 gh run view "$RUN" --repo "$GHREPO" --json conclusion,headSha,headBranch,status,jobs 2>&1)
CONC=$(jq -r '.conclusion' <<<"$J" 2>/dev/null); SHA=$(jq -r '.headSha' <<<"$J" 2>/dev/null); BR=$(jq -r '.headBranch' <<<"$J" 2>/dev/null)
JOBS=$(jq -r '[.jobs[]|"\(.name)=\(.conclusion)"]|join(" ")' <<<"$J" 2>/dev/null)
FULL=$(git -C "$REPO" rev-parse "$HASH" 2>/dev/null)
if [ "$CONC" = success ] && [ "$SHA" = "$FULL" ] && ! grep -q -E '=(failure|cancelled|timed_out)' <<<"$JOBS"; then
  ok 3 "CI run $RUN（$BR @ ${SHA:0:9}）conclusion=success；$JOBS"
else ng 3 "CI run $RUN conclusion=$CONC head=$SHA（預期 $FULL）；$JOBS"; echo "$J" | head -5; fi

H1=$(h); [ "$H0" = "$H1" ] && echo "  真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後相同" || { echo "  真實設定檔 sha256 變動"; fail=1; }
exit $fail
