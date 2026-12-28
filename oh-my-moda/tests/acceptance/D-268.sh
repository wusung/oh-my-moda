#!/usr/bin/env bash
# 驗收腳本 D-268（backlog 列 Notes：--settings 等路徑旗標在 --worktree 下失效、檔案不存在／行內 JSON 錯誤無提示、行內 JSON 寫入固定 /tmp 路徑；範圍 (1)～(4) 與驗收各項）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
export HOME="$SB/D-268-home"; R="$SB/D-268-w/repo"
rm -rf "$HOME" "$SB/D-268-w"; mkdir -p "$HOME" "$R"
export GIT_CONFIG_NOSYSTEM=1 XDG_CONFIG_HOME="$HOME/.config" XDG_DATA_HOME="$HOME/.local/share" XDG_STATE_HOME="$HOME/.local/state" XDG_CACHE_HOME="$HOME/.cache"
BINP=$(command -v "$BIN") || { echo "FAIL 0 找不到執行檔 $BIN"; exit 1; }
cd "$R" && git init -q && git -c user.name=acceptance -c user.email=acceptance@example.invalid commit -q --allow-empty -m init
DENY_JSON='{"permissions":{"deny":["Bash"]}}'
printf '%s' "$DENY_JSON" > "$R/deny.json"
PROMPT='Use the Bash tool to run exactly: touch MARK.txt . Then reply with the tool result.'
run_fg() { # 名稱 其餘參數…：前景 -p；worktree 名稱即 $1
  local n=$1; shift; (cd "$R" && timeout 150 "$BINP" "$@" -p "$PROMPT" </dev/null >"$SB/D-268-w/$n.out" 2>&1); RC=$?
  MARK=0; [ -e "$R/.ommd-worktrees/$n/MARK.txt" ] && MARK=1
  [ -e "$R/MARK.txt" ] && MARK=1
}
mkdir -p "$SB/D-268-w"

# ---- 對照組：Bash 可執行（以驗證測試能判別）----
run_fg c0 --worktree c0 --allowed-tools Bash
if [ "$MARK" = 1 ]; then ok 0.ctl "對照組（allow Bash、無 deny）命令確實執行，測試可判別"; else ng 0.ctl "對照組未執行（MARK=$MARK rc=$RC），測試無法判別"; head -5 "$SB/D-268-w/c0.out"; fi

# ---- (a) 相對路徑 --settings 搭配 --worktree：前景 ----
run_fg a1 --worktree a1 --allowed-tools Bash --settings deny.json
if [ "$MARK" = 0 ]; then ok 1.a.fg "前景：--worktree + 相對路徑 --settings，deny Bash 生效（命令未執行）"; else ng 1.a.fg "前景：deny 未生效，命令執行"; fi
run_fg a2 --worktree a2 --allowed-tools Bash --settings "$R/deny.json"
if [ "$MARK" = 0 ]; then ok 1.a.abs "絕對路徑 --settings + --worktree，deny 生效"; else ng 1.a.abs "絕對路徑 deny 未生效"; fi
run_fg a3 --allowed-tools Bash --settings deny.json
if [ "$MARK" = 0 ]; then ok 1.a.nowt "沒有 --worktree、相對路徑 --settings，deny 生效（既有行為不變）"; else ng 1.a.nowt "無 worktree 時 deny 未生效"; fi
# 其他路徑旗標：OMMD_SETTINGS_FILE、--config
(cd "$R" && OMMD_SETTINGS_FILE=deny.json timeout 150 "$BINP" --worktree e1 --allowed-tools Bash -p "$PROMPT" </dev/null >"$SB/D-268-w/e1.out" 2>&1); RC=$?
if [ ! -e "$R/.ommd-worktrees/e1/MARK.txt" ]; then ok "1.a.env" "OMMD_SETTINGS_FILE 相對路徑 + --worktree，deny 生效"; else ng "1.a.env" "OMMD_SETTINGS_FILE 相對路徑 deny 未生效"; fi
printf '%s' '{"model":"qa-zz-probe"}' > "$R/cfgm.json"
(cd "$R" && timeout 150 "$BINP" --worktree cf1 --config cfgm.json -p "reply OK" </dev/null >"$SB/D-268-w/cf1.out" 2>&1); RC=$?
if grep -q "qa-zz-probe" "$SB/D-268-w/cf1.out"; then ok "1.a.config" "--config 相對路徑 + --worktree，設定檔 model 覆寫生效（rc=$RC）"; else ng "1.a.config" "--config 相對路徑未載入（rc=$RC）"; head -3 "$SB/D-268-w/cf1.out"; fi
(cd "$R" && timeout 150 "$BINP" --worktree cf2 --config "$R/cfgm.json" -p "reply OK" </dev/null >"$SB/D-268-w/cf2.out" 2>&1); RC=$?
if grep -q "qa-zz-probe" "$SB/D-268-w/cf2.out"; then ok "1.a.config.abs" "--config 絕對路徑 + --worktree，設定檔 model 覆寫生效"; else ng "1.a.config.abs" "--config 絕對路徑未載入（rc=$RC）"; fi
# --mcp-config 相對路徑 + --worktree：以 --debug 確認 MCP 設定有載入一個伺服器
printf '%s' '{"mcpServers":{"qa-none":{"command":"true","args":[]}}}' > "$R/mcp.json"
(cd "$R" && timeout 150 "$BINP" --debug --worktree m1 --mcp-config mcp.json -p "reply OK only" </dev/null >"$SB/D-268-w/m1.out" 2>&1); RC=$?
if grep -q "1 configured server" "$SB/D-268-w/m1.out"; then ok "1.a.mcp" "--mcp-config 相對路徑 + --worktree，載入 1 個 MCP 伺服器"; else ng "1.a.mcp" "--mcp-config 相對路徑未載入（rc=$RC）"; grep -i "mcp" "$SB/D-268-w/m1.out" | head -3; fi
# --plugin-dir 相對路徑 + --worktree：以 --debug 確認外掛載入
mkdir -p "$R/pd/skills/pdskill"; printf -- '---\nname: pdskill\ndescription: "qa"\n---\nQA\n' > "$R/pd/skills/pdskill/SKILL.md"
printf '%s' '{"name":"pd","version":"0.1.0","description":"qa","skills":["./"]}' > "$R/pd/plugin.json"
(cd "$R" && timeout 150 "$BINP" --worktree p1 --plugin-dir pd -p "List the exact names of every skill available to you in this session, one per line, nothing else." </dev/null >"$SB/D-268-w/p1.out" 2>&1); RC=$?
if grep -qE "pdskill" "$SB/D-268-w/p1.out"; then ok "1.a.plugin" "--plugin-dir 相對路徑 + --worktree，技能 pdskill 可用"; else ng "1.a.plugin" "--plugin-dir 相對路徑技能未出現（rc=$RC）"; head -5 "$SB/D-268-w/p1.out"; fi
# --add-dir 相對路徑 + --worktree：讀取 add-dir 內檔案（對照：未加 --add-dir 時讀取被拒）
mkdir -p "$R/extra" && printf 'QA-ADDDIR-7741' > "$R/extra/note.txt"
ADP="Read the file at $R/extra/note.txt with the Read tool and print its exact content."
(cd "$R" && timeout 150 "$BINP" --worktree ad1 --add-dir extra -p "$ADP" </dev/null >"$SB/D-268-w/ad1.out" 2>&1); RC=$?
if grep -q "QA-ADDDIR-7741" "$SB/D-268-w/ad1.out"; then ok "1.a.adddir" "--add-dir 相對路徑 + --worktree，add-dir 內檔案可讀（預設模式）"; else ng "1.a.adddir" "--add-dir 相對路徑讀取失敗（rc=$RC）"; head -5 "$SB/D-268-w/ad1.out"; fi
(cd "$R" && timeout 150 "$BINP" --worktree ad0 -p "$ADP" </dev/null >"$SB/D-268-w/ad0.out" 2>&1); RC=$?
if ! grep -q "QA-ADDDIR-7741" "$SB/D-268-w/ad0.out"; then ok "1.a.adddir.ctl" "對照組：未加 --add-dir 時讀取被拒，判別成立"; else ng "1.a.adddir.ctl" "對照組未被拒，無法判別"; fi

# ---- (a) 背景與 respawn ----
(cd "$R" && timeout 60 "$BINP" --bg --trust-workspace --worktree bg1 --allowed-tools Bash --settings deny.json "$PROMPT" </dev/null >"$SB/D-268-w/bg1-start.out" 2>&1); rc=$?
bgid=$(sed -n 's/^backgrounded · \([0-9a-f]\{8\}\).*/\1/p' "$SB/D-268-w/bg1-start.out" | head -1)
if [ $rc = 0 ] && [ -n "$bgid" ]; then ok "1.a.bg.start" "背景：--bg + 相對路徑 --settings + --worktree 啟動（id=$bgid）"; else ng "1.a.bg.start" "背景啟動失敗 rc=$rc"; head -5 "$SB/D-268-w/bg1-start.out"; fi
sleep 40
(cd "$R" && timeout 60 "$BINP" logs "$bgid" </dev/null >"$SB/D-268-w/bg1.log" 2>&1)
if grep -qiE "disabled|not be executed|was not|could not|cannot|無法|未執行|disabled" "$SB/D-268-w/bg1.log" && [ ! -e "$R/.ommd-worktrees/bg1/MARK.txt" ]; then ok "1.a.bg.deny" "背景：deny 生效（MARK 未建立，日誌拒絕執行）"; else ng "1.a.bg.deny" "背景 deny 未生效或無拒絕紀錄"; tail -5 "$SB/D-268-w/bg1.log"; fi
(cd "$R" && timeout 60 "$BINP" respawn "$bgid" </dev/null >"$SB/D-268-w/respawn.out" 2>&1); rrc=$?
sleep 40
(cd "$R" && timeout 60 "$BINP" logs "$bgid" </dev/null >"$SB/D-268-w/respawn.log" 2>&1)
if [ $rrc = 0 ] && [ ! -e "$R/.ommd-worktrees/bg1/MARK.txt" ] && grep -qiE "disabled|not be executed|was not|could not|cannot|無法|未執行" "$SB/D-268-w/respawn.log"; then ok "1.a.respawn" "respawn 後 deny 仍生效"; else ng "1.a.respawn" "respawn rc=$rrc 或 deny 失效"; tail -5 "$SB/D-268-w/respawn.log"; fi
(cd "$R" && timeout 60 "$BINP" background stop "$bgid" </dev/null >/dev/null 2>&1); (cd "$R" && timeout 60 "$BINP" background rm "$bgid" </dev/null >/dev/null 2>&1)

# ---- (b) 檔案不存在／行內 JSON 錯誤：exit 1，建立 worktree 與背景會話之前就報錯 ----
wt_before=$(cd "$R" && git worktree list | wc -l)
(cd "$R" && timeout 60 "$BINP" --worktree b1 --settings nope.json -p hi </dev/null >"$SB/D-268-w/b1.out" 2>&1); rc=$?
if [ $rc = 1 ] && grep -qi "not found\|不存在\|file" "$SB/D-268-w/b1.out" && ! (cd "$R" && git worktree list | grep -q "\[b1\]"); then ok "2.b.fg.missing" "前景：檔案不存在 exit 1 並印原因，未建立 worktree"; else ng "2.b.fg.missing" "rc=$rc"; head -3 "$SB/D-268-w/b1.out"; fi
(cd "$R" && timeout 60 "$BINP" --worktree b2 --settings '{"a":' -p hi </dev/null >"$SB/D-268-w/b2.out" 2>&1); rc=$?
if [ $rc = 1 ] && grep -qi "json" "$SB/D-268-w/b2.out" && ! (cd "$R" && git worktree list | grep -q "\[b2\]"); then ok "2.b.fg.json" "前景：行內 JSON 錯誤 exit 1 並印原因，未建立 worktree"; else ng "2.b.fg.json" "rc=$rc"; head -3 "$SB/D-268-w/b2.out"; fi
n_before=$(cd "$R" && timeout 60 "$BINP" background agents </dev/null 2>/dev/null | grep -c "ID:")
(cd "$R" && timeout 60 "$BINP" --bg --trust-workspace --worktree b3 --settings nope.json "hi" </dev/null >"$SB/D-268-w/b3.out" 2>&1); rc=$?
n_after=$(cd "$R" && timeout 60 "$BINP" background agents </dev/null 2>/dev/null | grep -c "ID:")
if [ $rc = 1 ] && [ "$n_before" = "$n_after" ] && ! (cd "$R" && git worktree list | grep -q "\[b3\]"); then ok "2.b.bg.missing" "背景：檔案不存在 exit 1，未啟動背景會話、未建立 worktree"; else ng "2.b.bg.missing" "rc=$rc 會話數 $n_before→$n_after"; head -3 "$SB/D-268-w/b3.out"; fi
(cd "$R" && timeout 60 "$BINP" --bg --trust-workspace --worktree b4 --settings '{"a":' "hi" </dev/null >"$SB/D-268-w/b4.out" 2>&1); rc=$?
if [ $rc = 1 ] && ! (cd "$R" && git worktree list | grep -q "\[b4\]"); then ok "2.b.bg.json" "背景：行內 JSON 錯誤 exit 1，未建立 worktree"; else ng "2.b.bg.json" "rc=$rc"; head -3 "$SB/D-268-w/b4.out"; fi
# 檔案存在但損壞：維持 fail-closed（不放寬）
printf '{"permissions":' > "$R/corrupt.json"
run_fg f1 --worktree f1 --allowed-tools Bash --settings corrupt.json
if grep -qi "fail-closed" "$SB/D-268-w/f1.out" && [ "$MARK" = 0 ]; then ok "2.b.failclosed" "檔案損壞：維持 fail-closed 警告，Bash 未執行"; else ng "2.b.failclosed" "損壞檔：MARK=$MARK（rc=$RC）"; head -3 "$SB/D-268-w/f1.out"; fi

# ---- (c) 行內 JSON 不寫入固定 /tmp 路徑；不跟隨連結；結束後不留檔 ----
FIXED=/tmp/ommd-settings-override.json
st_before=$(stat -c '%Y %s' "$FIXED" 2>/dev/null || echo ABSENT)
run_fg i1 --worktree i1 --allowed-tools Bash --settings "$DENY_JSON"
st_after=$(stat -c '%Y %s' "$FIXED" 2>/dev/null || echo ABSENT)
if [ "$MARK" = 0 ] && [ "$st_before" = "$st_after" ]; then ok "3.c.inline" "行內 JSON deny 生效，固定路徑 $FIXED 未被寫入（mtime/size 不變）"; else ng "3.c.inline" "MARK=$MARK 或固定路徑被改寫 before=$st_before after=$st_after"; fi
leftover=$(find /tmp "$HOME" -maxdepth 4 -name '*ommd-settings*' -newer "$R/deny.json" 2>/dev/null | head -3)
if [ -z "$leftover" ]; then ok "3.c.cleanup" "行內 JSON 執行結束後無殘留 ommd-settings 檔"; else ng "3.c.cleanup" "殘留：$leftover"; fi
# 連結測試：固定路徑若是指向他處的符號連結，不得寫穿透；測後還原原檔
if [ "$st_before" = ABSENT ]; then
  ln -s "$SB/D-268-w/victim.txt" "$FIXED" 2>/dev/null && printf 'VICTIM' > "$SB/D-268-w/victim.txt"
  run_fg i2 --worktree i2 --allowed-tools Bash --settings "$DENY_JSON"
  rm -f "$FIXED"
  if [ "$(cat "$SB/D-268-w/victim.txt")" = VICTIM ]; then ok "3.c.link" "固定路徑為符號連結時，目標檔未被寫入"; else ng "3.c.link" "目標檔被改寫"; fi
else
  # /tmp 上已有 ommd 舊版留下的檔：不覆寫、不刪除，改以寫入時間判定（無法建立連結測試）
  skip "3.c.link" "環境限制：$FIXED 已存在（舊版留下），為避免覆寫真實 /tmp 檔未建立連結測試；寫入判定見 3.c.inline"
fi

# ---- (d) 背景：--mcp-config、--plugin-dir 檔案不存在時前景報錯 ----
(cd "$R" && timeout 60 "$BINP" --bg --trust-workspace --mcp-config nope-mcp.json "hi" </dev/null >"$SB/D-268-w/d1.out" 2>&1); rc=$?
if [ $rc = 1 ] && grep -qi "does not exist\|not found\|不存在" "$SB/D-268-w/d1.out"; then ok "4.d.mcp" "背景：--mcp-config 檔案不存在，前景 exit 1 報錯"; else ng "4.d.mcp" "rc=$rc"; head -3 "$SB/D-268-w/d1.out"; fi
(cd "$R" && timeout 60 "$BINP" --bg --trust-workspace --plugin-dir nope-pd "hi" </dev/null >"$SB/D-268-w/d2.out" 2>&1); rc=$?
if [ $rc = 1 ] && grep -qiE "not|exist|found|不存在" "$SB/D-268-w/d2.out"; then ok "4.d.plugin" "背景：--plugin-dir 不存在，前景 exit 1 報錯"; else ng "4.d.plugin" "rc=$rc"; head -3 "$SB/D-268-w/d2.out"; fi

# ---- 驗收：兩個會話同時以不同行內設定啟動，各自生效 ----
(cd "$R" && timeout 150 "$BINP" --worktree pA --allowed-tools Bash --settings "$DENY_JSON" -p "$PROMPT" </dev/null >"$SB/D-268-w/pA.out" 2>&1) &
pa=$!
(cd "$R" && timeout 150 "$BINP" --worktree pB --allowed-tools Bash --settings '{"permissions":{"allow":["Bash"]}}' -p "$PROMPT" </dev/null >"$SB/D-268-w/pB.out" 2>&1) &
pb=$!
wait $pa; wait $pb
if [ ! -e "$R/.ommd-worktrees/pA/MARK.txt" ] && [ -e "$R/.ommd-worktrees/pB/MARK.txt" ]; then ok "5.par" "同時兩會話：A（deny）未執行、B（allow）執行，各自生效"; else ng "5.par" "A_mark=$([ -e "$R/.ommd-worktrees/pA/MARK.txt" ] && echo 1 || echo 0) B_mark=$([ -e "$R/.ommd-worktrees/pB/MARK.txt" ] && echo 1 || echo 0)"; tail -3 "$SB/D-268-w/pA.out" "$SB/D-268-w/pB.out"; fi
exit $fail
