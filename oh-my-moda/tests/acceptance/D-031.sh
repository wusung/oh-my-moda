#!/usr/bin/env bash
# 驗收腳本 D-031（REQ：/home/ubuntu/Workspace/oh-my-moda/handoff/D-031-swe-20261883.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱方式：不真的啟動 swe-ommd、不開 herdr tab。從三支腳本抽出「偵測 --task 的 case 行」與「herdr pane run 行」，
# 在沙盒專屬子目錄以假 herdr（只記錄參數）＋三種 ommd-moda（轉呼叫部署中的 ommd／help 含 --task 的假檔／help 只有 --task-id 的假檔）執行，檢查組出的指令。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
SCR=/home/ubuntu/Workspace/oh-my-moda/scripts
W=$SB/D-031-qa; rm -rf "$W"; mkdir -p "$W/real" "$W/yes" "$W/no" "$W/herdr"
REALBIN=$(command -v "$BIN") || { ng 0 "找不到部署執行檔 $BIN"; exit 1; }
# 假 herdr：只把參數寫進 $HERDR_LOG，不碰真的 herdr
cat > "$W/herdr/herdr" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >> "$HERDR_LOG"
EOF
# 三種 ommd-moda
printf '#!/usr/bin/env bash\nexec %q "$@"\n' "$REALBIN" > "$W/real/ommd-moda"
cat > "$W/yes/ommd-moda" <<'EOF'
#!/usr/bin/env bash
printf 'Usage: ommd [OPTIONS]\n\nOptions:\n      --session-id <UUID>\n          Use a specific session ID\n      --task <TASK_ID>\n          Bind session to task\n      --name <NAME>\n          Set the session display name\n'
EOF
cat > "$W/no/ommd-moda" <<'EOF'
#!/usr/bin/env bash
printf 'Usage: ommd [OPTIONS]\n\nOptions:\n      --session-id <UUID>\n          Use a specific session ID\n      --name <NAME>\n          Set the session display name\n\nCommands:\n  forward-subagent --task-id <ID>\n'
EOF
chmod +x "$W"/*/ommd-moda "$W/herdr/herdr"

# 抽出某腳本的偵測行與 pane run 行，在 stub 環境執行，印出假 herdr 收到的 pane run 指令
run_case() { # $1=腳本名 $2=stub 目錄名
  local f=$SCR/$1 det runl log=$W/herdr-$1-$2.log
  det=$(grep -n 'ommd-moda --help' "$f" | grep 'D-031' | head -1 | cut -d: -f2-)
  runl=$(grep 'command herdr pane run' "$f" | grep 'ommd-moda --session-id' | head -1)
  [ -n "$det" ] && [ -n "$runl" ] || { echo "EXTRACT-FAIL det=${det:+ok} run=${runl:+ok}"; return; }
  rm -f "$log"
  # pane run 行引用 lib-roles.sh 的 OMMD_LIVE_ENV 與 ommd_perm_flags（d962f3c26，PR #870）；抽同一份定義一起執行
  local live perm
  live=$(grep -m1 '^OMMD_LIVE_ENV=' "$SCR/lib-roles.sh"); perm=$(grep -m1 '^ommd_perm_flags()' "$SCR/lib-roles.sh")
  [ -n "$live" ] && [ -n "$perm" ] || { echo "EXTRACT-FAIL live=${live:+ok} perm=${perm:+ok}"; return; }
  env -i HOME="$HOME" PATH="$W/$2:$W/herdr:/usr/bin:/bin" HERDR_LOG="$log" bash -c '
    set -uo pipefail
    task=D-017 TASK=D-017 cwd=/tmp/d031-wt C=/tmp/d031-wt SID=11111111-2222-3333-4444-555555555555 S=$SID PERM=auto M=auto pane=pQA P=pQA
    eval "$3"; eval "$4"; eval "$1"; eval "$2"' _ "$det" "$runl" "$live" "$perm" 2>&1
  cat "$log" 2>/dev/null
}

# 0 前置：三支腳本語法、部署 ommd 是否支援 --task
for s in start reload ensure; do bash -n "$SCR/swe-ommd-$s.sh" || ng 0 "bash -n swe-ommd-$s.sh"; done
help=$(timeout 20 "$BIN" --help </dev/null 2>&1 | head -400)
if grep -q -- ' --task ' <<<"$help"; then DEPLOY_TASK=1; echo "INFO 部署中 $BIN（$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)）--help 含 --task"
else DEPLOY_TASK=0; echo "INFO 部署中 $BIN（$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)）--help 不含 --task"; fi

# 1 部署中 ommd 不支援 --task 時，start 組出的 ommd-moda 指令不含 --task，且部署 ommd 能接受該組參數（不報 unexpected argument）
out=$(run_case swe-ommd-start.sh real); echo "  start/real: $out"
if [ "$DEPLOY_TASK" = 0 ]; then
  { grep -q 'ommd-moda --session-id' <<<"$out" && grep -q -- '--name "D-017"' <<<"$out" && ! grep -q -- '--task' <<<"$out"; } \
    && ok 1 "部署 ommd 無 --task → start 組出指令保留 --name、不含 --task" || ng 1 "start 組出指令（部署 ommd 無 --task）不符"
else
  grep -q -- '--task "D-017"' <<<"$out" && ok 1 "部署 ommd 已支援 --task → start 照傳（AC-1 前提不成立，改驗一致性）" || ng 1 "部署 ommd 支援 --task 但 start 未傳"
fi
args=$(sed -n 's/.*ommd-moda //p' <<<"$out")
pout=$(eval "timeout 20 \"$BIN\" $args --help" </dev/null 2>&1 | head -200)
if grep -q 'unexpected argument' <<<"$pout" || ! grep -q '^Usage: ommd' <<<"$pout"; then ng 1b "部署 ommd 解析 start 組出參數失敗"; echo "$pout" | head -5
else ok 1b "部署 ommd 接受 start 組出參數（$args --help → Usage，無 unexpected argument）"; fi
cout=$(timeout 20 "$BIN" --name D-017 --task D-017 --help </dev/null 2>&1 | head -20)
if [ "$DEPLOY_TASK" = 0 ]; then
  grep -q "unexpected argument '--task'" <<<"$cout" && ok 1c "對照：部署 ommd 硬傳 --task 確實報 unexpected argument（修正前的失敗模式）" || { ng 1c "對照組未重現 unexpected argument"; echo "$cout" | head -5; }
else skip 1c "部署 ommd 已支援 --task，對照組不適用"; fi

# 2 部署中 ommd 支援 --task 時（v0.9.0 起）照常傳 --task（假 ommd-moda，help 含 '      --task <TASK_ID>'）
out=$(run_case swe-ommd-start.sh yes); echo "  start/yes: $out"
{ grep -q -- '--name "D-017" --task "D-017"' <<<"$out"; } && ok 2 "help 含 --task → start 附加 --task \"D-017\"" || ng 2 "help 含 --task 時 start 未附加 --task"

# 3 reload／ensure 兩支腳本行為與 start 一致（三種情境）
r3=0
for s in reload ensure; do
  o_real=$(run_case swe-ommd-$s.sh real); o_yes=$(run_case swe-ommd-$s.sh yes); o_no=$(run_case swe-ommd-$s.sh no)
  echo "  $s/real: $o_real"; echo "  $s/yes: $o_yes"; echo "  $s/no: $o_no"
  if [ "$DEPLOY_TASK" = 0 ]; then { grep -q -- "--name 'D-017'" <<<"$o_real" && ! grep -q -- '--task' <<<"$o_real"; } || { r3=1; echo "  ✗ $s real"; }
  else grep -q -- "--task 'D-017'" <<<"$o_real" || { r3=1; echo "  ✗ $s real"; }; fi
  grep -q -- "--name 'D-017' --task 'D-017'" <<<"$o_yes" || { r3=1; echo "  ✗ $s yes"; }
  { grep -q -- "--name 'D-017'" <<<"$o_no" && ! grep -q -- '--task' <<<"$o_no"; } || { r3=1; echo "  ✗ $s no(--task-id)"; }
done
o_sno=$(run_case swe-ommd-start.sh no); echo "  start/no: $o_sno"
{ grep -q -- '--name "D-017"' <<<"$o_sno" && ! grep -q -- '--task' <<<"$o_sno"; } || { r3=1; echo "  ✗ start no(--task-id)"; }
[ $r3 = 0 ] && ok 3 "reload／ensure 與 start 一致：部署 ommd、help 含 --task、help 只有 --task-id 三情境皆同（--task-id 不誤判）" || ng 3 "reload／ensure 與 start 行為不一致"

rm -rf "$W"
exit $fail
