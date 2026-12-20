#!/usr/bin/env bash
# 驗收腳本 D-039（defect，無 REQ；驗收條件：/home/ubuntu/Workspace/oh-my-moda/handoff/D-039-swe-ommd.md AC-1～AC-4＋/home/ubuntu/Workspace/oh-my-moda/handoff/D-039-swe-20261903.md lead 指引；
#   驗法依 /home/ubuntu/Workspace/oh-my-moda/handoff/RC1-v0.9.0-accept-qa.md：本機不跑 cargo（cargo-gate），以 CI run＋部署 commit 原始碼為證）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>（本項為測試專用修正，不執行 ommd；BIN 只記錄）
# 依賴：git（讀 /home/ubuntu/Workspace/oh-my-moda 物件，唯讀）、gh（已登入，讀 CI run）、jq。約 10～30 秒。
# 可覆寫：D039_HASH（預設 eddb77829＝v0.9.0-rc.1 部署 commit）、D039_RUN（預設 50612565003＝該 commit 的 CI run）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
REPO=/home/ubuntu/Workspace/oh-my-moda; GHREPO=wusung/oh-my-moda
HASH=${D039_HASH:-eddb77829}; RUN=${D039_RUN:-50612565003}; FIX=abf850bd303f
REALHOME=$HOME
export GH_CONFIG_DIR="${GH_CONFIG_DIR:-$REALHOME/.config/gh}"
# 真實設定檔雜湊（只比雜湊，不印內容）
h() { for f in "$REALHOME/.ommd/settings.json" "$REALHOME/.moda/auth.json"; do [ -e "$f" ] && sha256sum "$f" | cut -d' ' -f1 || echo "absent"; done | paste -sd,; }
H0=$(h)
export HOME="$SB/D-039-home"; mkdir -p "$HOME"
W="$SB/acc-d039"; mkdir -p "$W" || exit 2
P=oh-my-moda/crates/oh-my-moda-agent/src
src() { git -C "$REPO" show "$HASH:$P/$1" 2>/dev/null; }
TODO=$(src tool/todo.rs); TESTS=$(src tool/todo/tests.rs)
echo "  部署 commit=$(git -C "$REPO" rev-parse --short "$HASH" 2>&1)；bin=$BIN；todo.rs $(wc -l <<<"$TODO") 行、todo/tests.rs $(wc -l <<<"$TESTS") 行"
[ -n "$TODO" ] && [ -n "$TESTS" ] || { ng 0 "$HASH 找不到 $P/tool/todo.rs 或 todo/tests.rs"; exit 1; }

# 0 修正 PR #441（$FIX）已含於部署 commit
if git -C "$REPO" merge-base --is-ancestor "$FIX" "$HASH" 2>/dev/null; then ok 0 "修正 commit $FIX（PR #441）是 $HASH 的祖先"
else ng 0 "修正 commit $FIX 不在 $HASH 中"; fi

# 1 AC-1 sessions dir／session id 可由參數注入；正式路徑（未注入）仍讀環境變數
a=$(grep -c -E 'pub struct TodoContext|pub sessions_dir: PathBuf|pub session_id: String|pub fn with_context\(context: TodoContext\)' <<<"$TODO")
b=$(grep -c -E 'env::var\(SESSION_ID_ENV\)|SessionStore::with_default_dir\(\)|const SESSION_ID_ENV: &str = "OMMD_SESSION_ID"' <<<"$TODO")
c=$(git -C "$REPO" grep -n -E 'TodoWrite::new\(\)' "$HASH" -- "$P/agent.rs" 2>/dev/null | wc -l)
if [ "$a" -ge 4 ] && [ "$b" -ge 3 ] && [ "$c" -ge 1 ]; then
  ok 1 "TodoContext{sessions_dir,session_id}＋with_context 注入（$a/4）；context=None 時讀 OMMD_SESSION_ID／SessionStore::with_default_dir()（$b/3）；agent.rs 正式登記 TodoWrite::new() ×$c"
else ng 1 "注入／環境變數路徑不完整（注入 $a/4、env $b/3、agent.rs new() ×$c）"; fi

# 2 AC-2 todo/tests.rs 不再呼叫 env::set_var／remove_var（排除註解行）
calls=$(grep -n -E 'set_var|remove_var' <<<"$TESTS" | grep -v -E '^[0-9]+:[[:space:]]*//')
inj=$(grep -c 'TodoWrite::with_context(TodoContext' <<<"$TESTS")
if [ -z "$calls" ] && [ "$inj" -ge 2 ]; then
  ok 2 "todo/tests.rs 無 set_var／remove_var 呼叫（僅註解提及）；以 TodoWrite::with_context(TodoContext…) 注入 ×$inj（TempDir＋Uuid::new_v4）"
else ng 2 "todo/tests.rs 仍有：${calls:-（無呼叫）}；注入 ×$inj"; echo "$calls" | head; fi

# 3 AC-3 tool::todo::tests 全過（CI run $RUN，head=$HASH，conclusion=success）
J=$(timeout 60 gh run view "$RUN" --repo "$GHREPO" --json conclusion,headSha,status,jobs 2>&1)
CONC=$(jq -r '.conclusion' <<<"$J" 2>/dev/null); SHA=$(jq -r '.headSha' <<<"$J" 2>/dev/null)
BT=$(jq -r '.jobs[]|select(.name=="build-test")|.conclusion' <<<"$J" 2>/dev/null)
L=$(timeout 120 gh run view "$RUN" --repo "$GHREPO" --log 2>&1 | tr -d '\r')
T=$(grep -E 'tool::todo::tests::' <<<"$L" | sed -E 's/.*(PASS|FAIL|SIGSEGV|TIMEOUT)( \[[^]]*\])? *\([^)]*\) oh-my-moda-agent (tool::todo::tests::[A-Za-z0-9_]+).*/\1 \3/' | sort -u)
NP=$(grep -c '^PASS tool::todo::tests::' <<<"$T"); NF=$(grep -c -v '^PASS' <<<"$T")
SUM=$(grep -E 'Summary \[' <<<"$L" | grep -v echo | tail -1 | sed -E 's/.*(Summary.*)/\1/')
echo "$T" > "$W/ci-todo-tests.txt"; echo "  CI：conclusion=$CONC head=${SHA:0:9} build-test=$BT；$SUM"
if [ "$CONC" = success ] && [ "${SHA:0:9}" = "${HASH:0:9}" ] && [ "$BT" = success ] && [ "$NP" -ge 6 ] && [ "$NF" = 0 ]; then
  ok 3 "CI run $RUN（head ${SHA:0:9}）success；build-test 的 nextest 中 tool::todo::tests $NP 項 PASS、0 FAIL：$(sed 's/^PASS tool::todo::tests:://' "$W/ci-todo-tests.txt" | paste -sd' ')"
else ng 3 "CI conclusion=$CONC head=${SHA:0:9} build-test=$BT todo PASS=$NP 非PASS=$NF"; echo "$J" | head -5; fi

# 4 AC-4 cargo check --workspace 通過（CI build-test／lint／windows-build 皆 success）；修正 commit 訊息以 D-039: 開頭
JOBS=$(jq -r '[.jobs[]|select(.name=="build-test" or .name=="lint" or .name=="windows-build")|"\(.name)=\(.conclusion)"]|join(" ")' <<<"$J" 2>/dev/null)
MSG=$(git -C "$REPO" log --format=%s "$FIX^2" -1 2>/dev/null || git -C "$REPO" log --format=%s "$FIX" -1)
[ -n "$MSG" ] || MSG=$(git -C "$REPO" log --format=%s "$FIX" -1)
if ! grep -q -E '=(failure|cancelled|skipped|null)' <<<"$JOBS" && [ "$(wc -w <<<"$JOBS")" = 3 ] && grep -q -E '^D-039:|\[D-039\] D-039:' <<<"$MSG"; then
  ok 4 "CI 編譯／測試 job：$JOBS；修正 commit 訊息「$MSG」"
else ng 4 "jobs=$JOBS；msg=$MSG"; fi

# 5 lead 指引：注入空 id 走錯誤路徑，訊息仍含 OMMD_SESSION_ID（empty_session_id_errors）
e1=$(grep -c 'session_id.trim().is_empty()' <<<"$TODO"); e2=$(grep -c 'err.to_string().contains("OMMD_SESSION_ID")' <<<"$TESTS")
if [ "$e1" -ge 1 ] && [ "$e2" -ge 1 ] && grep -q '^PASS tool::todo::tests::empty_session_id_errors$' "$W/ci-todo-tests.txt"; then
  ok 5 "空 session id → Err「todowrite: {SESSION_ID_ENV} 為空字串」；測試 empty_session_id_errors 斷言含 OMMD_SESSION_ID，CI PASS"
else ng 5 "空 id 檢查 $e1、斷言 $e2、CI=$(grep empty_session "$W/ci-todo-tests.txt")"; fi

# 6 範圍外觀察（不計 fail）：同 crate 其他仍 set_var OMMD_SESSIONS_DIR 的測試
o=$(git -C "$REPO" grep -n -E 'set_var\("OMMD_SESSION' "$HASH" -- oh-my-moda/crates 2>/dev/null | sed "s|^$HASH:oh-my-moda/||" | paste -sd'；')
echo "INFO 範圍外仍 set_var OMMD_SESSION*：${o:-無}"

# 7 真實 ~/.ommd/settings.json、~/.moda/auth.json 雜湊前後一致
H1=$(HOME=$REALHOME h)
if [ "$H0" = "$H1" ]; then ok 7 "真實 settings.json／auth.json sha256 前後一致（${H0:0:12}…）"; else ng 7 "真實設定檔雜湊改變"; fi
exit $fail
