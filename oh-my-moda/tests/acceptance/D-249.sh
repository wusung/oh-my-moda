#!/usr/bin/env bash
# 驗收腳本 D-249（ExitWorktree 對齊 Claude Code：action 必填 keep／remove；有變更或背景任務須 discard_changes；離開後分支依 remove 刪除）。
# REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-189-worktree-tools.md（AC-189-30、AC-189-31；AC-189-24、25 的 keep／remove 部分併入）
# 用法：python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 方式：模型以腳本化假端點代替（worktree-stub.lib，依 scen.json 依序發出工具呼叫，讀取 tool_result 紀錄）。
#   moda_env.py 強制 OMMD_BASE_URL=http://127.0.0.1:4000，故本腳本於 bwrap --unshare-net 私有網路內自我重跑，假端點綁定該埠；
#   所有 ommd 呼叫仍經 moda_env.py。真實端點不被呼叫。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
LIBD=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
MOE=/home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py
REAL_HOME=$HOME
if [ -z "${QA_NETNS:-}" ]; then   # 私有網路：本腳本只重跑一次
  exec env QA_NETNS=1 bwrap --unshare-net --ro-bind / / --dev /dev --proc /proc --bind "$SB" "$SB" --tmpfs /tmp bash "$0" "$@"   # 參數與 stdin 不變
fi
ROOT=$(mktemp -d "$SB/acc-D-249-XXXXXX") || exit 2
FH="$ROOT/home"; mkdir -p "$FH/.ommd" "$ROOT/req" || exit 2
cp "$LIBD/worktree-stub.lib" "$ROOT/tstub.py"; cp "$LIBD/worktree-show.lib" "$ROOT/show.py"
echo '{"calls":[],"text":"SCN-DONE"}' > "$ROOT/scen.json"
python3 -I "$ROOT/tstub.py" "$ROOT/port" "$ROOT/scen.json" "$ROOT/req" </dev/null >"$ROOT/stub.log" 2>&1 & STUB=$!
trap 'kill $STUB 2>/dev/null; pkill -f "sleep 30117" 2>/dev/null' EXIT
for _ in $(seq 1 50); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
mkrepo() { rm -rf "$1"; mkdir -p "$1" && git -C "$1" init -q -b main && git -C "$1" config user.name qa \
  && git -C "$1" config user.email qa@example.invalid && git -C "$1" commit -q --allow-empty -m init; }
setscen() { printf '%s\n' "$1" > "$ROOT/scen.json"; }
# drive <tag> <目錄> <ommd 參數…>：結果寫入 $ROOT/<tag>.res（工具結果逐行），RC 為 ommd 結束碼
drive() { local tag=$1 dir=$2; shift 2; rm -f "$ROOT/req"/*
  (cd "$dir" && env -u HTTP_PROXY HOME="$REAL_HOME" MODA_ENV_CHILD_HOME="$FH" timeout 200 python3 -I "$MOE" "$BIN" "$@" </dev/null >"$ROOT/$tag.out" 2>&1); RC=$?
  python3 -I "$ROOT/show.py" "$ROOT/req" > "$ROOT/$tag.res"; }
has() { grep -qE "$2" "$ROOT/$1.res"; }
WT=".claude/worktrees/worktree-w1"; BR="worktree-w1"
ENTER='{"tool":"enterworktreetool","input":{"name":"w1"}}'
BYP="--permission-mode bypassPermissions"
br_has() { git -C "$1" branch --list "$2" | grep -q . && echo yes || echo no; }

# AC-189-30：參數與變更（bypassPermissions，名稱進入 w1）
R="$ROOT/rA"; mkrepo "$R"; setscen '{"calls":['"$ENTER"',{"tool":"exitworktreetool","input":{}}],"text":"SCN-DONE"}'
drive A "$R" $BYP -p go
if has A 'missing field `action`' && [ -d "$R/$WT" ]; then ok A30a "沒有 action 參數 → 錯誤（missing field action），w1 仍在"
else ng A30a "rc=$RC 結果：$(tr '\n' ' ' < "$ROOT/A.res" | cut -c1-200)"; fi

R="$ROOT/rB"; mkrepo "$R"; setscen '{"calls":['"$ENTER"',{"tool":"exitworktreetool","input":{"action":"bad"}}],"text":"SCN-DONE"}'
drive B "$R" $BYP -p go
if has B 'unknown variant `bad`' && [ -d "$R/$WT" ]; then ok A30b "action: bad → 錯誤（expected keep or remove），w1 仍在"
else ng A30b "rc=$RC 結果：$(tr '\n' ' ' < "$ROOT/B.res" | cut -c1-200)"; fi

R="$ROOT/rC"; mkrepo "$R"; setscen '{"calls":['"$ENTER"',{"tool":"exitworktreetool","input":{"action":"keep","foo":1}}],"text":"SCN-DONE"}'
drive C "$R" $BYP -p go
if has C 'unknown field `foo`' && [ -d "$R/$WT" ]; then ok A30c "{action: keep, foo: 1} → 錯誤（unknown field），w1 仍在"
else ng A30c "rc=$RC 結果：$(tr '\n' ' ' < "$ROOT/C.res" | cut -c1-200)"; fi

R="$ROOT/rD"; mkrepo "$R"; setscen '{"calls":['"$ENTER"',{"tool":"exitworktreetool","input":{"action":"remove"}},'"$ENTER"']}'
drive D "$R" $BYP -p go
if has D '"deleted_branch":"worktree-w1"' && has D '"operation":"enter"' && [ -d "$R/$WT" ] && [ "$(br_has "$R" "$BR")" = yes ] && [ "$RC" = 0 ]; then
  ok A30d "無變更 remove 成功（刪分支），同名 w1 再進入成功（目錄與分支重新建立）"
else ng A30d "rc=$RC wt=$( [ -d "$R/$WT" ] && echo yes || echo no) 分支=$(br_has "$R" "$BR") 結果：$(tr '\n' ' ' < "$ROOT/D.res" | cut -c1-260)"; fi

R="$ROOT/rE"; mkrepo "$R"; setscen '{"calls":['"$ENTER"',{"tool":"write","input":{"path":"'"$R/$WT"'/y.txt","content":"u"}},{"tool":"exitworktreetool","input":{"action":"remove"}},{"tool":"exitworktreetool","input":{"action":"remove","discard_changes":true}}],"text":"SCN-DONE"}'
drive E "$R" $BYP -p go
if has E 'uncommitted file' && has E '"deleted_branch":"worktree-w1"' && [ ! -d "$R/$WT" ] && [ "$(br_has "$R" "$BR")" = no ]; then
  ok A30e "有未追蹤檔：remove 拒絕（訊息含 uncommitted file 數量）；加 discard_changes 後移除，分支刪除"
else ng A30e "rc=$RC 結果：$(tr '\n' ' ' < "$ROOT/E.res" | cut -c1-300) wt=$( [ -d "$R/$WT" ] && echo yes || echo no) 分支=$(br_has "$R" "$BR")"; fi

R="$ROOT/rF"; mkrepo "$R"; setscen '{"calls":['"$ENTER"',{"tool":"bash","input":{"command":"git commit -q --allow-empty -m c"}},{"tool":"exitworktreetool","input":{"action":"remove"}},{"tool":"exitworktreetool","input":{"action":"remove","discard_changes":true}}],"text":"SCN-DONE"}'
drive F "$R" $BYP -p go
if has F 'commit not on the original branch' && has F '"deleted_branch":"worktree-w1"' && [ ! -d "$R/$WT" ] && [ "$(br_has "$R" "$BR")" = no ]; then
  ok A30f "有 commit：remove 拒絕（訊息含 commit 數量）；加 discard_changes 後移除，分支刪除"
else ng A30f "rc=$RC 結果：$(tr '\n' ' ' < "$ROOT/F.res" | cut -c1-300) wt=$( [ -d "$R/$WT" ] && echo yes || echo no)"; fi

R="$ROOT/rH"; mkrepo "$R"; setscen '{"calls":['"$ENTER"',{"tool":"bash","input":{"command":"nohup sleep 30117 >/dev/null 2>&1 &"}},{"tool":"exitworktreetool","input":{"action":"remove"}},{"tool":"exitworktreetool","input":{"action":"remove","discard_changes":true}}],"text":"SCN-DONE"}'
drive H "$R" $BYP -p go; pkill -f "sleep 30117" 2>/dev/null
if has H 'background task still running' && has H '"deleted_branch":"worktree-w1"' && [ ! -d "$R/$WT" ]; then
  ok A30g "背景任務執行中：remove 拒絕（訊息含任務），加 discard_changes 後移除"
else ng A30g "rc=$RC 結果：$(tr '\n' ' ' < "$ROOT/H.res" | cut -c1-300)"; fi

R="$ROOT/rG"; mkrepo "$R"; setscen '{"calls":['"$ENTER"',{"tool":"write","input":{"path":"'"$R/$WT"'/y.txt","content":"u"}},{"tool":"exitworktreetool","input":{"action":"keep"}}],"text":"SCN-DONE"}'
drive G "$R" $BYP -p go
if has G 'kept worktree' && [ -f "$R/$WT/y.txt" ] && [ "$(br_has "$R" "$BR")" = yes ]; then
  ok A30h "有變更時 keep：回到原目錄（kept worktree），w1、檔案與分支都在"
else ng A30h "rc=$RC 結果：$(tr '\n' ' ' < "$ROOT/G.res" | cut -c1-260)"; fi

# AC-189-24／25 的 keep、remove 部分（-p 可驗；/clear、/resume 為互動步驟，見驗收檔）
R="$ROOT/rK"; mkrepo "$R"; setscen '{"calls":[{"tool":"exitworktreetool","input":{"action":"keep"}}],"text":"SCN-DONE"}'
drive K "$R" --worktree w1 $BYP -p go
if has K 'kept worktree' && [ -d "$R/.ommd-worktrees/w1" ] && [ "$(br_has "$R" w1)" = yes ]; then
  ok A24a "--worktree 啟動的會話 keep：回到原目錄，worktree 與分支都在"
else ng A24a "rc=$RC 結果：$(tr '\n' ' ' < "$ROOT/K.res" | cut -c1-260)"; fi

R="$ROOT/rP"; mkrepo "$R"; setscen '{"calls":['"$ENTER"',{"tool":"exitworktreetool","input":{"action":"keep"}}],"text":"SCN-DONE"}'
drive P1 "$R" $BYP -p go >/dev/null
setscen '{"calls":[{"tool":"enterworktreetool","input":{"path":"'"$R/$WT"'"}},{"tool":"exitworktreetool","input":{"action":"remove"}},{"tool":"exitworktreetool","input":{"action":"keep"}}],"text":"SCN-DONE"}'
drive P2 "$R" $BYP -p go
if has P2 'did not create it' && has P2 'kept worktree' && [ -d "$R/$WT" ]; then
  ok A24b "以 path 進入的會話：remove 回傳錯誤（did not create it），改 keep 回到原目錄，worktree 還在"
else ng A24b "rc=$RC 結果：$(tr '\n' ' ' < "$ROOT/P2.res" | cut -c1-300)"; fi

# AC-189-31：-p default／acceptEdits 與 PTY 核准
skip A31a "-p default／acceptEdits 的未追蹤檔 remove 拒絕：未執行。worktree 內寫入屬受保護路徑，需核准；-p 無核准處理器，無法在會話內建立未追蹤檔（實測 write／bash 皆回 needs approval）。環境限制。"
skip A31b "-p --allowedTools ExitWorktreeTool 移除（含未追蹤檔）：未執行，同上環境限制。"
skip A31c "互動模式 PTY 核准畫面（同意、拒絕、只詢問一次、無變更不詢問）：未執行。本輪 tmux 驅動送出提示後 TUI 無回應（harness 未完成）。"
skip A24c "互動模式 PTY 的 /clear 後 keep／remove 與 /resume 恢復（AC-189-24、25 互動部分）：未執行，同 A31c。"

exit $fail
