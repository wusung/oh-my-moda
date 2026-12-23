#!/usr/bin/env bash
# 驗收腳本 D-043（defect，無獨立 REQ；依據：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md D-043 列 PM 修法裁決
#   ＋/home/ubuntu/Workspace/oh-my-moda/handoff/D-043-swe-20261913.md lead 指引；相關 REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-082-insights-command.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 隔離：HOME＝沙盒假 HOME；會話庫 $HOME/.moda/sessions、報告目錄 $HOME/.claude/usage-data 皆在沙盒內。
# insights 不需模型；仍啟動 127.0.0.1 stub（隨機假金鑰）並把 base URL 指向它，記錄請求以驗證不連線。約 20 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
unset CLAUDE_CONFIG_DIR OMD_SESSIONS_DIR

ROOT="$SB/acc-d043-$(date +%s%N)"; mkdir -p "$ROOT" || exit 2
export HOME="$SB/D-043-home-$(date +%s%N)"; mkdir -p "$HOME/.moda/sessions" "$HOME/.claude" "$HOME/.ommd" || exit 2
echo '{}' > "$HOME/.ommd/settings.json"
SESS="$HOME/.moda/sessions"; UD="$HOME/.claude/usage-data"; REPORT="$UD/report.html"; CACHE="$UD/analyzed-sessions.json"
export OMMD_API_KEY="d043-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"

# stub：任何請求都記錄到 req.log
cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _rec(self):
        open(LOG, "a").write("%s %s\n" % (self.command, self.path))
        b = json.dumps({"data": [{"id": "moda", "type": "model"}], "has_more": False}).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    do_GET = _rec
    do_POST = _rec
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
: > "$ROOT/req.log"
timeout 300 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/req.log" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")" ANTHROPIC_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "## bin=$(command -v "$BIN") 版本=$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1) HOME=$HOME stub=$OMMD_BASE_URL"

# 產生 230 個一般會話（每個 2 條、>50 token）＋1 個佔位會話（不得計入 total）
now=$(date +%s)
long_txt=$(printf 'please explain how this function works and write the code for the parser module %.0s' 1 2 3)
mk() { # mk <id> <ts>
  printf '{"id":"%s","created_unix":%d,"last_used_unix":%d,"runs":1,"pr":null,"name":null,"cwd":"%s","task":null}\n' "$1" "$2" "$2" "$SB" > "$SESS/$1.json"
  { printf '{"type":"user","text":"%s %s"}\n' "$1" "$long_txt"; printf '{"type":"assistant","text":"answer %s"}\n' "$long_txt"; } > "$SESS/$1.messages.jsonl"
}
for i in $(seq 1 230); do mk "$(cat /proc/sys/kernel/random/uuid)" $((now - 3600 - i * 60)); done
mk 00000000-0000-0000-0000-000000000001 $((now - 10))
echo "## 會話：$(ls -1 "$SESS"/*.json | grep -vc '\.messages\.') 個 .json（230 一般＋1 佔位）"

run() { timeout 60 "$BIN" insights </dev/null 2>&1 | head -200; }
hdr_out() { grep -Eo '[0-9]+ sessions \([0-9]+ total\)' <<<"$1" | head -1; }
hdr_html() { grep -Eo '[0-9]+ sessions \([0-9]+ total\)' "$REPORT" 2>/dev/null | head -1; }
EXP="200 sessions (230 total)"

# 1 第一次執行：230 個會話 → 標頭 200 sessions (230 total)（佔位會話不計入 total）
o1=$(run); h1o=$(hdr_out "$o1"); h1h=$(hdr_html)
echo "--- run1: $(echo "$o1" | tr '\n' ' ' | cut -c1-200)"
[ "$h1o" = "$EXP" ] && [ "$h1h" = "$EXP" ] && ok 1 "run1 stdout「$h1o」、report.html「$h1h」" || ng 1 "run1 stdout「$h1o」、html「$h1h」，預期「$EXP」"

# 2 第二次執行（會話未變）：報告仍涵蓋全部會話，標頭 total 不變（原缺陷：30 sessions (30 total) / 0 sessions）
sleep 1.1
o2=$(run); h2o=$(hdr_out "$o2"); h2h=$(hdr_html)
echo "--- run2: $(echo "$o2" | tr '\n' ' ' | cut -c1-200)"
[ "$h2o" = "$EXP" ] && [ "$h2h" = "$EXP" ] && ok 2 "run2 stdout「$h2o」、report.html「$h2h」（與 run1 相同）" || ng 2 "run2 stdout「$h2o」、html「$h2h」，預期「$EXP」"

# 3 快取格式＝每會話分析結果（以會話 ID 為鍵、含分析結果＋會話檔指紋），不是 ID 清單
fmt=$(jq -c '{version, n:(.sessions|length), with_analysis:([.sessions[]|select(.analysis.theme!=null)]|length), with_stamp:([.sessions[]|select(.stamp.size!=null and .stamp.mtime_secs!=null)]|length), placeholder:(.sessions|has("00000000-0000-0000-0000-000000000001"))}' "$CACHE" 2>&1)
echo "--- cache: $fmt"
jq -e '.version==2 and (.sessions|type)=="object" and (.sessions|length)>=200 and ([.sessions[]|select(.analysis.theme!=null and .stamp.size!=null)]|length)>=200 and (.sessions|has("00000000-0000-0000-0000-000000000001")|not)' "$CACHE" >/dev/null 2>&1 \
  && ok 3 "analyzed-sessions.json：$fmt" || ng 3 "快取格式不符：$fmt"

# 4 已快取且未變動的會話不重算：竄改快取中最新會話的 theme 為標記，會話檔不動 → 報告沿用快取（出現標記）
S=$(jq -r '.sessions|keys[]' "$CACHE" | while read -r id; do printf '%s %s\n' "$(jq -r .last_used_unix "$SESS/$id.json")" "$id"; done | sort -rn | head -1 | cut -d' ' -f2)
jq --arg id "$S" '.sessions[$id].analysis.theme="QA043CACHED"' "$CACHE" > "$ROOT/c.json" && cp "$ROOT/c.json" "$CACHE"
sleep 1.1
o4=$(run); h4=$(hdr_html); row4=$(grep -o '<tr><td>QA043CACHED</td><td>[0-9]*</td></tr>' "$REPORT" | head -1)
[ -n "$row4" ] && [ "$h4" = "$EXP" ] && ok 4 "會話 $S 檔未變，報告主題表出現快取標記「$row4」（未重算）、標頭「$h4」" || ng 4 "標記列='$row4' 標頭='$h4'（輸出：$(echo "$o4" | tr '\n' ' ' | cut -c1-160)）"

# 5 會話檔變動（大小／mtime）→ 只重算該會話：標記消失，標頭不變
printf '{"type":"user","text":"follow up %s"}\n' "$long_txt" >> "$SESS/$S.messages.jsonl"
sleep 1.1
o5=$(run); h5=$(hdr_html); row5=$(grep -c 'QA043CACHED' "$REPORT")
st5=$(jq -c --arg id "$S" '.sessions[$id].analysis.theme' "$CACHE")
[ "$row5" -eq 0 ] && [ "$h5" = "$EXP" ] && [ "$st5" != '"QA043CACHED"' ] && ok 5 "會話 $S 檔變動後重算：報告無標記、快取 theme=$st5、標頭「$h5」" || ng 5 "標記仍在=$row5 快取 theme=$st5 標頭='$h5'"

# 6 舊格式（純 ID 清單）快取：可讀不報錯、視為無快取全部重算、標頭正確、以新格式覆寫
ls -1 "$SESS"/*.json | grep -v '\.messages\.' | xargs -n1 basename | sed 's/\.json$//' | jq -R . | jq -s . > "$CACHE"
legacy_n=$(jq 'length' "$CACHE")
sleep 1.1
o6=$(run); h6o=$(hdr_out "$o6"); h6=$(hdr_html); v6=$(jq -c '{version, n:(.sessions|length)}' "$CACHE" 2>&1)
err6=$(grep -Ei 'error|錯誤|失敗|panic|invalid' <<<"$o6" | head -2)
[ "$h6o" = "$EXP" ] && [ "$h6" = "$EXP" ] && [ -z "$err6" ] && jq -e '.version==2 and (.sessions|length)>=200' "$CACHE" >/dev/null 2>&1 \
  && ok 6 "舊 ID 清單（$legacy_n 個 ID）→ 無錯誤、標頭「$h6o」、覆寫為 $v6" || ng 6 "舊格式：stdout「$h6o」html「$h6」cache=$v6 錯誤='$err6'"

# 7 total＝全部非佔位會話：新增 1 個會話（最新）→ 200 sessions (231 total)；再執行一次仍是 231
mk "$(cat /proc/sys/kernel/random/uuid)" $((now - 5))
sleep 1.1
o7a=$(run); h7a=$(hdr_out "$o7a"); sleep 1.1; o7b=$(run); h7b=$(hdr_out "$o7b"); h7h=$(hdr_html)
[ "$h7a" = "200 sessions (231 total)" ] && [ "$h7b" = "200 sessions (231 total)" ] && [ "$h7h" = "200 sessions (231 total)" ] \
  && ok 7 "新增 1 會話後連續兩次「$h7a」「$h7b」" || ng 7 "新增後「$h7a」「$h7b」html「$h7h」，預期 200 sessions (231 total)"

# 8 不改 AC-082-01～05 既有行為：每次產生帶時間戳副本、report.html＝最新副本、不連線模型端點（stub 0 請求）
copies=$(ls -1 "$UD"/report-*.html 2>/dev/null | wc -l); newest=$(ls -1t "$UD"/report-*.html 2>/dev/null | head -1)
reqs=$(wc -l < "$ROOT/req.log")
[ "$copies" -ge 2 ] && cmp -s "$REPORT" "$newest" && [ "$reqs" -eq 0 ] \
  && ok 8 "時間戳副本 $copies 份、report.html＝最新副本、stub 請求數=$reqs" || ng 8 "副本=$copies 最新相同=$(cmp -s "$REPORT" "$newest" && echo y || echo n) stub 請求=$reqs：$(head -3 "$ROOT/req.log" | tr '\n' ' ')"

exit $fail
