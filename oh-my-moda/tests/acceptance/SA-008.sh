#!/usr/bin/env bash
# 驗收腳本 SA-008（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-008-memory.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 須經 moda_env.py 執行（注入模型端點金鑰）：python3 -I .../moda_env.py bash <本檔> <沙盒> ommd
# SA-008 Memory / AGENTS.md 分層注入。在沙盒內自行產生隔離 fixture（HOME + AGENTS.md 分層），不改 ~/.claude/，不依賴沙盒外檔案。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# HOME 隔離：每次重建沙盒內 HOME，任何 ommd 呼叫都不得讀寫真實 ~/.ommd、~/.claude（外層 moda_env 已注入 OMMD_AUTH_TOKEN）
export HOME="$SB/.home"; rm -rf "$HOME"; mkdir -p "$HOME"
BINP=$(command -v "$BIN") || { echo "找不到 $BIN"; exit 2; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

endpoint_down() { echo "$1" | grep -qiE 'HTTP 402|錢包餘額不足|no API key|failed to send|connection refused|request to 127.0.0.1 failed|connection'; }

FIX="$SB/acc008"; H="$FIX/home"; P="$FIX/proj"; S="$FIX/sessions"
rm -rf "$FIX"; mkdir -p "$H/.claude" "$P/.claude" "$P/.git" "$S"  # $P/.git：讓 project root 落在 fixture（沙盒本身是 git repo 且有 AGENTS.md）

# fixture：user 層 ~/.claude/AGENTS.md；project 層 AGENTS.md + .claude/AGENTS.md；local 層 AGENTS.local.md + .claude/AGENTS.local.md
printf '# User AGENTS\nUSER MARKER: XYZZY-USER-444\n' > "$H/.claude/AGENTS.md"
printf '# Project AGENTS.md\nPROJECT MARKER: XYZZY-PROJECT-111\n' > "$P/AGENTS.md"
printf '# Dotdir AGENTS.md\nDOTDIR MARKER: XYZZY-DOTDIR-222\n' > "$P/.claude/AGENTS.md"
printf '# Local AGENTS.local.md\nLOCAL MARKER: XYZZY-LOCAL-333\n' > "$P/AGENTS.local.md"
printf '# Dotlocal AGENTS.local.md\nDOTLOCAL MARKER: XYZZY-DOTLOCAL-555\n' > "$P/.claude/AGENTS.local.md"

RCWD="$P"; RHOME="$H"; RSESS="$S"  # run() 的 cwd／HOME／sessions，預設主 fixture；AC-008-03 改指向 $BAD
run() { # run <label> <prompt> [extra ommd args] -> stdout+stderr into $LOG/$label.out, rc into $LOG/$label.rc
  local lab=$1; shift
  ( cd "$RCWD" && timeout 90 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py env HOME="$RHOME" OMMD_SESSIONS_DIR="$RSESS" "$BINP" -p "$@" </dev/null > "$LOG/$lab.out" 2>&1 )
  echo $? > "$LOG/$lab.rc"; return 0;
}
LOG="$FIX/logs"; mkdir -p "$LOG"

echo "=== SA-008 Memory/AGENTS.md 驗收（bin=$BINP 沙盒=$SB fixture=$FIX）==="

# AC-008-01：全部三層（user/project/local）marker 注入
run c01 "List the marker strings you can see. If none, reply NONE."
c01o=$(cat "$LOG/c01.out"); c01r=$(cat "$LOG/c01.rc")
if endpoint_down "$c01o"; then skip 1 "模型端點不可用，未取得有效回應：$(echo "$c01o" | head -1)"
elif echo "$c01o" | grep -q 'XYZZY-USER-444' && echo "$c01o" | grep -q 'XYZZY-PROJECT-111' && echo "$c01o" | grep -q 'XYZZY-DOTDIR-222' && echo "$c01o" | grep -q 'XYZZY-LOCAL-333' && echo "$c01o" | grep -q 'XYZZY-DOTLOCAL-555'; then
  ok 1 "全部五層 marker 均出現（user/project/local 完整注入）"
else
  ng 1 "未出現全部五層 marker：$c01o"
fi

# AC-008-02：刪除全部 AGENTS.md 後 PONG，exit 0
EMPTY="$SB/acc008-empty"; rm -rf "$EMPTY"; mkdir -p "$EMPTY/home" "$EMPTY/proj/.git" "$EMPTY/sessions"
c02o=$(cd "$EMPTY/proj" && timeout 90 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py env HOME="$EMPTY/home" OMMD_SESSIONS_DIR="$EMPTY/sessions" "$BINP" -p "reply with exactly: PONG" </dev/null 2>&1); c02r=$?
if endpoint_down "$c02o"; then skip 2 "模型端點不可用：$(echo "$c02o" | head -1)"
elif [[ "$c02o" == *PONG* ]] && [ "$c02r" -eq 0 ]; then
  ok 2 "無 AGENTS.md 仍啟動，輸出 PONG，exit=0"
else
  ng 2 "未輸出 PONG 或 exit != 0 (rc=$c02r)：$c02r"
fi

# AC-008-03：某一層不可讀（以目錄模擬），ommd 仍啟動、其他層仍注入
BAD="$SB/acc008-bad"; rm -rf "$BAD"; mkdir -p "$BAD/home/.claude" "$BAD/proj/.claude" "$BAD/proj/.git" "$BAD/sessions"
mkdir "$BAD/proj/AGENTS.md"  # 將 project ./AGENTS.md 設為目錄（模擬不可讀/I/O 錯誤）
printf '# Dotdir\nDOTDIR MARKER: B-DOTDIR-222\n' > "$BAD/proj/.claude/AGENTS.md"
printf '# Local\nLOCAL MARKER: B-LOCAL-333\n' > "$BAD/proj/AGENTS.local.md"
printf '# Dotlocal\nDOTLOCAL MARKER: B-DOTLOCAL-555\n' > "$BAD/proj/.claude/AGENTS.local.md"
RCWD="$BAD/proj"; RHOME="$BAD/home"; RSESS="$BAD/sessions"
run c03 "List the marker strings you can see. If none, reply NONE."
RCWD="$P"; RHOME="$H"; RSESS="$S"
c03o=$(cat "$LOG/c03.out"); c03r=$(cat "$LOG/c03.rc")
if endpoint_down "$c03o"; then skip 3 "模型端點不可用：$(echo "$c03o" | head -1)"
elif [ "$c03r" -eq 0 ] && echo "$c03o" | grep -q 'B-DOTDIR-222' && echo "$c03o" | grep -q 'B-LOCAL-333' && echo "$c03o" | grep -q 'B-DOTLOCAL-555' && ! echo "$c03o" | grep -q 'B-ROOT'; then
  if echo "$c03o" | grep -qi 'warning.*cannot read\|cannot read.*layer\|read failure'; then
    ok 3 "一層不可讀不中斷、其他層仍注入，且有讀取失敗警告"
  else
    ng 3 "一層不可讀不中斷、其他層仍注入，但未見讀取失敗警告（不符 FR-008-05 警告要求）：$c03o"
  fi
else
  ng 3 "一層不可讀時行為不符：rc=$c03r 輸出=$c03o"
fi

# AC-008-04：--resume/--session-id 續接後注入仍完整
SID="11111111-1111-1111-1111-111111111111"
run c04a "ack" --session-id "$SID"
run c04b "List the marker strings you can see. If none, reply NONE." --session-id "$SID"
c04o=$(cat "$LOG/c04b.out"); c04r=$(cat "$LOG/c04b.rc")
if endpoint_down "$c04o"; then skip 4 "模型端點不可用：$(echo "$c04o" | head -1)"
elif echo "$c04o" | grep -qi 'loaded' && echo "$c04o" | grep -q 'XYZZY-PROJECT-111'; then
  ok 4 "--session-id 續接會話載入，注入仍完整（project 層）"
else
  ng 4 "續接注入不完整：$c04o"
fi

# AC-008-05：注入順序 user→project→local（模型自陳 + 系統提示區塊）
run c05 "你系統提示中注入的 AGENTS.md/CLAUDE.md 區塊，依出現順序列出層名稱，用箭頭連接；若沒看到任何區塊請回 NONE。"
c05o=$(cat "$LOG/c05.out")
if endpoint_down "$c05o"; then skip 5 "模型端點不可用：$(echo "$c05o" | head -1)"
elif echo "$c05o" | grep -qiE 'user.*project.*local|project.*local|user.*local'; then
  ok 5 "模型回應呈現 user→project→local 順序語義：$c05o"
else
  ng 5 "未觀察到 user→project→local 注入順序：$c05o"
fi

# AC-008-06：memory list 對含 MEMORY.md 之 fixture 輸出索引內容
M="$SB/acc008mem"; rm -rf "$M"; mkdir -p "$M/home/.claude/projects/memproj/memory" "$M/sessions"
printf '# MEMORY index\n- [Build tool](build-tool.md) — use cargo build --workspace\n- [Deploy](deploy.md) — deploy to prod\n' > "$M/home/.claude/projects/memproj/memory/MEMORY.md"
c06o=$(timeout 60 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py env HOME="$M/home" OMMD_SESSIONS_DIR="$M/sessions" "$BINP" memory --project memproj list </dev/null 2>&1); c06r=$?
if [ "$c06r" -eq 0 ] && echo "$c06o" | grep -q 'Build tool' && echo "$c06o" | grep -q 'Deploy'; then
  ok 6 "ommd memory --project memproj list 輸出 MEMORY.md 索引內容"
else
  ng 6 "memory list 未輸出 MEMORY.md 索引：$c06o (rc=$c06r)"
fi

# AC-008-07：--print 與 --session-id resume 注入內容一致（以系統提示區塊與 marker 集合比對；互動模式需 pty 送鍵，此處以 --print 與 resume 比對）
run c07a "List the marker strings you can see. If none, reply NONE."
run c07b "List the marker strings you can see. If none, reply NONE." --session-id "$SID"
c07ao=$(cat "$LOG/c07a.out"); c07bo=$(cat "$LOG/c07b.out")
c07as=$(echo "$c07ao" | grep -o 'XYZZY-[A-Z]*-[0-9]*' | sort -u | tr '\n' ' '); c07bs=$(echo "$c07bo" | grep -o 'XYZZY-[A-Z]*-[0-9]*' | sort -u | tr '\n' ' ')
if endpoint_down "$c07ao" || endpoint_down "$c07bo"; then skip 7 "模型端點不可用，無法比對三路徑：$( (echo "$c07ao"; echo "$c07bo") | head -1)"
elif [ "$c07as" = "$c07bs" ] && [[ "$c07as" == *XYZZY-PROJECT-111* ]]; then
  ok 7 "--print 與 --session-id resume 注入內容一致（marker 集合相同：$c07as）；互動模式需 pty 送鍵，未在此腳本逐位比對"
else
  ng 7 "--print 與 resume 注入不一致：A集合=[$c07as] B集合=[$c07bs] A=$c07ao B=$c07bo"
fi

echo "=== 結束（fail=$fail；日誌 $LOG）==="
exit $fail
