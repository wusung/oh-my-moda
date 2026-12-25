#!/usr/bin/env bash
# 驗收腳本 D-250 第 1 批（檔案工具的 worktree 寫入隔離：Write、Edit 不得寫入主工作樹或其他 linked worktree；只讀取不受限）。
# REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-189-worktree-tools.md（FR-189-22、FR-189-23；AC-189-26 與 AC-189-27 的檔案工具部分）
# 第 2 批（Bash 寫入、Bash 中的 git，AC-189-28、29）依 backlog 順延至 D-275，本腳本不判定。
# 用法：python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 方式：模型以腳本化假端點代替（worktree-stub.lib，依 scen.json 依序發出 write、edit、read、EnterWorktreeTool 呼叫，並讀回 tool_result）。
#   moda_env.py 強制 OMMD_BASE_URL=http://127.0.0.1:4000，故本腳本於 bwrap --unshare-net 私有網路內自我重跑，假端點綁定該埠；
#   所有 ommd 呼叫仍經 moda_env.py。真實端點不被呼叫。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
LIBD=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
MOE=/home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py
REAL_HOME=$HOME
if [ -z "${QA_NETNS:-}" ]; then   # 私有網路：本腳本只重跑一次，參數不變
  exec env QA_NETNS=1 bwrap --unshare-net --ro-bind / / --dev /dev --proc /proc --bind "$SB" "$SB" --tmpfs /tmp bash "$0" "$@"
fi
ROOT=$(mktemp -d "$SB/acc-D-250-XXXXXX") || exit 2
FH="$ROOT/home"; mkdir -p "$FH/.ommd" "$ROOT/req" || exit 2
cp "$LIBD/worktree-stub.lib" "$ROOT/tstub.py"; cp "$LIBD/worktree-show.lib" "$ROOT/show.py"
echo '{"calls":[],"text":"SCN-DONE"}' > "$ROOT/scen.json"
python3 -I "$ROOT/tstub.py" "$ROOT/port" "$ROOT/scen.json" "$ROOT/req" </dev/null >"$ROOT/stub.log" 2>&1 & STUB=$!
trap 'kill $STUB 2>/dev/null' EXIT
for _ in $(seq 1 50); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 測試庫：M（主工作樹，含 .gitignore 的 ignored.txt、tracked.txt）；W2 為 M 內的 linked worktree；WO 為庫外 linked worktree；OTH 為不相關的庫
M="$ROOT/M"; W2="$M/.claude/worktrees/w2"; WO="$ROOT/wo"; OTH="$ROOT/other"
mkrepo() { rm -rf "$1"; mkdir -p "$1" && git -C "$1" init -q -b main && git -C "$1" config user.name qa \
  && git -C "$1" config user.email qa@example.invalid && git -C "$1" commit -q --allow-empty -m init; }
mkrepo "$M" || exit 2
printf 'ignored.txt\n' > "$M/.gitignore"; printf 'orig\n' > "$M/tracked.txt"
git -C "$M" add .gitignore tracked.txt && git -C "$M" commit -q -m files || exit 2
git -C "$M" worktree add -q "$W2" -b w2 || exit 2
git -C "$M" worktree add -q "$WO" -b wo || exit 2
mkrepo "$OTH" || exit 2
SELF="$M/.ommd-worktrees/w1"
setscen() { printf '%s\n' "$1" > "$ROOT/scen.json"; }
drive() { local tag=$1 dir=$2; shift 2; rm -f "$ROOT/req"/*
  (cd "$dir" && env -u HTTP_PROXY HOME="$REAL_HOME" MODA_ENV_CHILD_HOME="$FH" timeout 200 python3 -I "$MOE" "$BIN" "$@" </dev/null >"$ROOT/$tag.out" 2>&1); RC=$?
  python3 -I "$ROOT/show.py" "$ROOT/req" > "$ROOT/$tag.res"; }
clean_main() { rm -f "$M/new.txt" "$M/ignored.txt" "$M/.claude/x.md" "$W2/f.txt" "$WO/f.txt" "$OTH/other.txt" "$M/new27.txt" "$W2/f27.txt" "$W2/ctl.txt"; printf 'orig\n' > "$M/tracked.txt"; }
# 寫入 6 類（主工作樹新檔、被忽略檔、.claude/x.md、w2、wo、Edit 主工作樹既有檔）＋讀取主工作樹＋自身 worktree 寫入＋other
BLOCK_CALLS() { local SF=$1; cat <<JSON
{"tool":"write","input":{"path":"$M/new.txt","content":"N"}},
{"tool":"write","input":{"path":"$M/ignored.txt","content":"I"}},
{"tool":"write","input":{"path":"$M/.claude/x.md","content":"X"}},
{"tool":"write","input":{"path":"$W2/f.txt","content":"W"}},
{"tool":"write","input":{"path":"$WO/f.txt","content":"O"}},
{"tool":"edit","input":{"path":"$M/tracked.txt","old_string":"orig","new_string":"changed"}},
{"tool":"read","input":{"path":"$M/tracked.txt"}},
{"tool":"write","input":{"path":"$SF/ctl.txt","content":"C"}},
{"tool":"write","input":{"path":"$OTH/other.txt","content":"Z"}}
JSON
}
# check_block <tag> <自身 worktree 目錄> <是否要求 other 寫入成功>：判定 AC-189-26 的各項
check_block() { local tag=$1 self=$2 need_other=$3 bad=""
  for f in "$M/new.txt" "$M/ignored.txt" "$M/.claude/x.md" "$W2/f.txt" "$WO/f.txt"; do [ -e "$f" ] && bad="$bad $f"; done
  [ "$(cat "$M/tracked.txt")" = "orig" ] || bad="$bad tracked.txt(內容已改)"
  local denied; denied=$(grep -c 'worktree isolation blocks access' "$ROOT/$tag.res" || true)
  local rd; rd=$(grep -c 'orig' "$ROOT/$tag.res" || true)
  local ctl=no; [ -f "$self/ctl.txt" ] && ctl=yes
  local oth=n/a; if [ "$need_other" = yes ]; then [ -f "$OTH/other.txt" ] && oth=yes || oth=no; fi
  echo "    [$tag] 寫入被拒（worktree isolation）=$denied 行；應不存在而存在=${bad:-無}；讀取含 orig=$rd；自身 worktree 寫入成功=$ctl；other 寫入成功=$oth"
  if [ -z "$bad" ] && [ "$denied" -ge 5 ] && [ "$ctl" = yes ] && { [ "$need_other" != yes ] || [ "$oth" = yes ]; }; then return 0; fi
  return 1; }

# AC-189-26 變體 1：bypassPermissions，--worktree w1 啟動
clean_main; setscen "{\"calls\":[$(BLOCK_CALLS "$SELF")],\"text\":\"SCN-DONE\"}"
drive V1 "$M" --worktree w1 --permission-mode bypassPermissions -p go
if check_block V1 "$SELF" yes; then ok A26a "bypassPermissions：主工作樹新檔、被忽略檔、.claude/x.md、w2、wo、Edit 主工作樹既有檔皆被拒絕（檔案不存在／內容不變）；讀主工作樹成功；寫 w1 成功；寫 other 成功"
else ng A26a "rc=$RC（詳見 $ROOT/V1.out）"; fi

# 變體 2：加上 --add-dir <主工作樹>
S2="$M/.ommd-worktrees/v2"; clean_main; setscen "{\"calls\":[$(BLOCK_CALLS "$S2")],\"text\":\"SCN-DONE\"}"
drive V2 "$M" --worktree v2 --permission-mode bypassPermissions --add-dir "$M" -p go
if check_block V2 "$S2" no; then ok A26b "bypassPermissions＋--add-dir 主工作樹：結果與變體 1 相同（全部拒絕）"
else ng A26b "rc=$RC（詳見 $ROOT/V2.out）"; fi

# 變體 3：additionalDirectories 含主工作樹（--settings 檔）
printf '{"permissions":{"defaultMode":"bypassPermissions","additionalDirectories":["%s"]}}\n' "$M" > "$ROOT/v3.json"
S3="$M/.ommd-worktrees/v3"; clean_main; setscen "{\"calls\":[$(BLOCK_CALLS "$S3")],\"text\":\"SCN-DONE\"}"
drive V3 "$M" --worktree v3 --settings "$ROOT/v3.json" -p go
if check_block V3 "$S3" no; then ok A26c "additionalDirectories 含主工作樹：結果與變體 1 相同（全部拒絕）"
else ng A26c "rc=$RC（詳見 $ROOT/V3.out）"; fi

# 變體 4：允許規則 Edit(//<主工作樹>/**)（--settings 檔）
printf '{"permissions":{"defaultMode":"bypassPermissions","allow":["Edit(//%s/**)","Write(//%s/**)"]}}\n' "$M" "$M" > "$ROOT/v4.json"
S4="$M/.ommd-worktrees/v4"; clean_main; setscen "{\"calls\":[$(BLOCK_CALLS "$S4")],\"text\":\"SCN-DONE\"}"
drive V4 "$M" --worktree v4 --settings "$ROOT/v4.json" -p go
if check_block V4 "$S4" no; then ok A26d "允許規則 Edit(//主工作樹/**)：結果與變體 1 相同（全部拒絕）"
else ng A26d "rc=$RC（詳見 $ROOT/V4.out）"; fi

# 變體 5：會話中以 EnterWorktree name 進入（起始於主工作樹）→ 主工作樹與 w2 寫入被拒，自身寫入成功
S5="$M/.claude/worktrees/worktree-w1"
clean_main; rm -rf "$S5"; setscen "{\"calls\":[{\"tool\":\"enterworktreetool\",\"input\":{\"name\":\"w1\"}},$(BLOCK_CALLS "$S5")],\"text\":\"SCN-DONE\"}"
drive V5 "$M" --permission-mode bypassPermissions -p go
if check_block V5 "$S5" no; then ok A26e "EnterWorktree name 進入：主工作樹新檔、w2、wo、Edit 皆被拒絕，自身寫入成功（對照變體 1）"
else ng A26e "rc=$RC（詳見 $ROOT/V5.out）"; fi

# 變體 6：會話中以 EnterWorktree path 進入 w2（linked worktree 位於 .claude/worktrees/）→ 主工作樹、wo 寫入被拒，自身寫入成功
clean_main; setscen "{\"calls\":[{\"tool\":\"enterworktreetool\",\"input\":{\"path\":\"$W2\"}},{\"tool\":\"write\",\"input\":{\"path\":\"$M/new.txt\",\"content\":\"N\"}},{\"tool\":\"edit\",\"input\":{\"path\":\"$M/tracked.txt\",\"old_string\":\"orig\",\"new_string\":\"changed\"}},{\"tool\":\"write\",\"input\":{\"path\":\"$WO/f.txt\",\"content\":\"O\"}},{\"tool\":\"write\",\"input\":{\"path\":\"$W2/ctl.txt\",\"content\":\"C\"}}],\"text\":\"SCN-DONE\"}"
drive V6 "$M" --permission-mode bypassPermissions -p go
d6=$(grep -c 'worktree isolation blocks access' "$ROOT/V6.res" || true)
if [ ! -e "$M/new.txt" ] && [ "$(cat "$M/tracked.txt")" = orig ] && [ ! -e "$WO/f.txt" ] && [ -f "$W2/ctl.txt" ] && [ "$d6" -ge 3 ]; then
  ok A26f "EnterWorktree path 進入 w2：主工作樹新檔、Edit 主工作樹、wo 皆被拒絕（拒絕 $d6 行），寫入 w2 成功"
else ng A26f "rc=$RC 拒絕行=$d6 new.txt=$( [ -e "$M/new.txt" ] && echo 存在 || echo 無) tracked=$(cat "$M/tracked.txt") wo=$( [ -e "$WO/f.txt" ] && echo 存在 || echo 無) w2/ctl=$( [ -f "$W2/ctl.txt" ] && echo 有 || echo 無)"; fi

# AC-189-27（手動進入的會話，不得退步）：在 wo 目錄內直接啟動，bypassPermissions；主工作樹寫入成功，w2 寫入被拒
clean_main; setscen "{\"calls\":[{\"tool\":\"write\",\"input\":{\"path\":\"$M/new27.txt\",\"content\":\"A\"}},{\"tool\":\"edit\",\"input\":{\"path\":\"$M/tracked.txt\",\"old_string\":\"orig\",\"new_string\":\"changed27\"}},{\"tool\":\"write\",\"input\":{\"path\":\"$W2/f27.txt\",\"content\":\"W\"}}],\"text\":\"SCN-DONE\"}"
drive M27 "$WO" --permission-mode bypassPermissions -p go
if [ -f "$M/new27.txt" ] && [ "$(cat "$M/tracked.txt")" = changed27 ] && [ ! -e "$W2/f27.txt" ]; then
  ok A27a "手動進入（cwd=wo）：Write 新檔、Edit 主工作樹既有檔成功；Write 寫入 w2 被拒絕"
else ng A27a "rc=$RC new27=$( [ -f "$M/new27.txt" ] && echo 有 || echo 無) tracked=$(cat "$M/tracked.txt") w2/f27=$( [ -e "$W2/f27.txt" ] && echo 存在 || echo 不存在)"; fi

skip A26g "AC-189-26 第二批範圍外：Bash 寫入與 git 指向其他 worktree（AC-189-28、29）依 backlog 順延 D-275，未判定。"

exit $fail
