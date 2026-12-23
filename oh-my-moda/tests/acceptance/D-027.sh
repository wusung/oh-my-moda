#!/usr/bin/env bash
# 驗收腳本 D-027（無 REQ，defect；驗收條件：/home/ubuntu/Workspace/oh-my-moda/handoff/D-027-swe-20261680.md「驗收標準」＋任務描述，
# 補 /home/ubuntu/Workspace/oh-my-moda/handoff/D-027-merge-platform.md 的 module_lint 條件）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# D-027：session 復用時驗證 session.task 與 cwd 推導的 task，不符則拒絕跨任務復用（fail-closed）。
# 須經 moda_env.py 執行（5a、5f 會呼叫模型）。session 一律寫在沙盒內 OMMD_SESSIONS_DIR，不碰 ~/.moda。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v "$BIN" >/dev/null || { echo "找不到 $BIN"; exit 2; }
W=$(mktemp -d "$SB/.d027-XXXXXX"); trap 'rm -rf "$W"' EXIT
uuid() { cat /proc/sys/kernel/random/uuid; }
# run <cwd> <sessions_dir> <args…>：回傳 rc 於 $rc、合併輸出於 $out
run() { local d=$1 s=$2; shift 2; out=$(cd "$d" && OMMD_SESSIONS_DIR="$s" timeout 90 "$BIN" "$@" </dev/null 2>&1); rc=$?; }
mkrec() { # mkrec <dir> <id> <cwd> <task-json> <name-json>
  local now; now=$(date +%s)
  printf '{\n  "id": "%s",\n  "created_unix": %s,\n  "last_used_unix": %s,\n  "runs": 1,\n  "pr": null,\n  "name": %s,\n  "cwd": "%s",\n  "task": %s\n}' \
    "$2" "$now" "$now" "$5" "$3" "$4" > "$1/$2.json"; : > "$1/$2.messages.jsonl"; }
REFUSE='refusing cross-task session reuse (fail-closed)'

echo "=== D-027 session/task 對應 fail-closed（bin=$(command -v "$BIN") 沙盒=$SB）==="

# 1 cargo check --workspace --tests 通過
skip 1 "cargo check --workspace --tests：沙盒不做本地編譯；證據見 docs/acceptance/D-027.md（PR #307 head 332e71ba CI build-test SUCCESS）"
# 2 cargo test --workspace --no-fail-fast 全通過
skip 2 "cargo test --workspace --no-fail-fast：同上，證據見 docs/acceptance/D-027.md"

# 3 commit 已建立且訊息含 D-027（PR #307 合併 e50c9f83d 的分支側 commit）
if git -C "$SB" cat-file -e e50c9f83d^2 2>/dev/null; then
  subj=$(git -C "$SB" log --format='%h %s' e50c9f83d^1..e50c9f83d^2)
  n_all=$(grep -c . <<<"$subj"); n_id=$(grep -c 'D-027' <<<"$subj")
  [ "$n_all" -ge 1 ] && [ "$n_id" -ge 1 ] && ok 3 "PR #307 分支 commit $n_all 個，含 D-027 者 $n_id 個" || { ng 3 "分支 commit 未含 D-027"; echo "$subj"; }
else
  skip 3 "沙盒 git 無 e50c9f83d（非完整 clone），見 docs/acceptance/D-027.md"
fi

# 4 task_pr.py 開立 task PR，handoff/D-027-merge-platform.md 已寫入
mp=$(ls "$SB"/handoff/D-027-merge-platform.md "$SB"/handoff/archive/D-027-merge-platform.md 2>/dev/null | head -1)
if [ -n "$mp" ]; then
  grep -q '^\*\*PR:\*\* #307' "$mp" && grep -q 'task_pr.py' "$mp" && grep -q '已合入' "$mp" \
    && ok 4 "$(basename "$(dirname "$mp")")/D-027-merge-platform.md 含 PR #307、task_pr.py 開立、已合入" \
    || { ng 4 "PR 紀錄內容不符"; head -12 "$mp"; }
else
  skip 4 "沙盒 handoff 無 D-027-merge-platform.md（可能已歸檔移除），見 docs/acceptance/D-027.md"
fi

# 5 session 復用時驗證 task 與 cwd，不符則拒絕跨任務復用（fail-closed）
A=$W/a; mkdir -p "$A/sessions" "$A/SA-078-swe-ommd" "$A/SA-205-swe-ommd" "$A/plain"
# 5a 新 session 由 cwd 推導 task 寫入記錄
U=$(uuid); run "$A/SA-205-swe-ommd" "$A/sessions" -p --max-turns 1 --session-id "$U" "只回覆 OK"
t=$(jq -r '.task' "$A/sessions/$U.json" 2>/dev/null)
[ "$rc" = 0 ] && [ "$t" = "SA-205-swe-ommd" ] && ok 5a "SA-205-swe-ommd 目錄建立 session，記錄 task=$t" \
  || { ng 5a "rc=$rc task=$t"; echo "$out" | head -10; }
# 5b 跨任務 --session-id：在 SA-078 目錄復用 SA-205 的 session → exit 2 拒絕
run "$A/SA-078-swe-ommd" "$A/sessions" -p --session-id "$U" "只回覆 OK"
[ "$rc" = 2 ] && grep -qF "$REFUSE" <<<"$out" && ! grep -q '(loaded)' <<<"$out" && ok 5b "--session-id 跨任務 rc=2：$(grep -F "$REFUSE" <<<"$out" | head -1)" \
  || { ng 5b "rc=$rc"; echo "$out" | head -10; }
# 5c 跨任務 --resume <uuid> → exit 2 拒絕
run "$A/SA-078-swe-ommd" "$A/sessions" -p --resume "$U" "只回覆 OK"
[ "$rc" = 2 ] && grep -qF "$REFUSE" <<<"$out" && ok 5c "--resume <uuid> 跨任務 rc=2 拒絕" || { ng 5c "rc=$rc"; echo "$out" | head -10; }
# 5d 跨任務 --resume <name>：同名 session 的 task 不相容 → 過濾掉，不載入
N=d027-$RANDOM; V=$(uuid); mkrec "$A/sessions" "$V" "$A/SA-205-swe-ommd" '"SA-205-swe-ommd"' "\"$N\""
run "$A/SA-078-swe-ommd" "$A/sessions" -p --resume "$N" "只回覆 OK"
[ "$rc" = 2 ] && ! grep -q '(loaded)' <<<"$out" && grep -q 'existing session name' <<<"$out" && ok 5d "--resume <name> 跨任務 rc=2 未載入" \
  || { ng 5d "rc=$rc"; echo "$out" | head -10; }
# 5e 缺陷原樣：session 檔 task=SA-078-swe-ommd、cwd=SA-205-swe-ommd，在 SA-205 目錄 --continue → 不得復用
E=$W/e; mkdir -p "$E/sessions" "$E/SA-205-swe-ommd"; X=$(uuid)
mkrec "$E/sessions" "$X" "$E/SA-205-swe-ommd" '"SA-078-swe-ommd"' null
run "$E/SA-205-swe-ommd" "$E/sessions" -p --continue "只回覆 OK"
[ "$rc" != 0 ] && ! grep -q "$X" <<<"$out" && grep -q 'no recent session to continue' <<<"$out" && ok 5e "--continue 不挑 task 不符的 session（rc=$rc：$(head -1 <<<"$out")）" \
  || { ng 5e "rc=$rc"; echo "$out" | head -10; }
# 5f 對照組：同任務 --session-id 復用 → 正常載入
run "$A/SA-205-swe-ommd" "$A/sessions" -p --max-turns 1 --session-id "$U" "只回覆 OK"
[ "$rc" = 0 ] && grep -q "Session: $U (loaded)" <<<"$out" && ok 5f "同任務 --session-id 正常 (loaded) rc=0" || { ng 5f "rc=$rc"; echo "$out" | head -10; }
# 5g session 有 task、cwd 非工作樹 → 拒絕（Some, None）
run "$A/plain" "$A/sessions" -p --session-id "$U" "只回覆 OK"
[ "$rc" = 2 ] && grep -qF "$REFUSE" <<<"$out" && ok 5g "非工作樹目錄復用有 task 的 session rc=2 拒絕" || { ng 5g "rc=$rc"; echo "$out" | head -10; }

# 6 module_lint：MODULE-LINT OK（PR 紀錄驗收條件；app.rs::async_main 未超基準）。檢查受測執行檔 --version 對應 tag 的原始碼，不是沙盒 HEAD（main）
VER=$(timeout 20 "$BIN" --version </dev/null 2>/dev/null | grep -oE '[0-9]+\.[0-9]+\.[0-9]+(-rc\.[0-9]+)?' | head -1)
# 0.1.0 是未出版建置的預設版號（repo 裡剛好有同名的舊 tag），不能當成受測版本
if [ "$VER" != 0.1.0 ] && DEP=$(git -C "$SB" rev-parse -q --verify "refs/tags/v$VER^{commit}" 2>/dev/null); then DEP=${DEP:0:9}; DEPN="$DEP（v$VER）"
else DEP=$(git -C "$SB" rev-parse --short=9 HEAD 2>/dev/null); DEPN="$DEP（沙盒 HEAD；執行檔版本 ${VER:-不明} 沒有對應的 tag）"; fi
mkdir -p "$W/src"
if git -C "$SB" archive "$DEP" oh-my-moda/crates scripts 2>/dev/null | tar -x -C "$W/src" 2>/dev/null && [ -f "$W/src/scripts/py/module_lint.py" ]; then
  lo=$(cd "$W/src" && timeout 120 python3 -I scripts/py/module_lint.py --repo "$W/src" 2>&1); lrc=$?
  [ "$lrc" = 0 ] && grep -q 'MODULE-LINT OK' <<<"$lo" && ok 6 "$DEPN：$(grep 'MODULE-LINT OK' <<<"$lo" | tail -1)" || { ng 6 "$DEPN：module_lint rc=$lrc"; echo "$lo" | tail -10; }
else
  ng 6 "無法從沙盒 git 取得受測版 $DEPN 的原始碼"
fi

echo "=== 結束（fail=$fail）==="
exit $fail
