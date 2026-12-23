#!/usr/bin/env bash
# 驗收腳本 D-064（未設定模型時不寫死 `moda`）。用法：bash <本檔> <沙盒路徑> [執行檔名，預設 ommd]
# 依據：docs/requirements/backlog.md D-064 列＋/home/ubuntu/Workspace/oh-my-moda/handoff/RC13-accept-qa.md 項目 1（a～e）。
# 127.0.0.1 stub 記錄每個請求（method、path、model）；/v1/models 依情境回兩個 id／500；另以「關閉的埠」模擬抓不到。
# 金鑰隨機；HOME＝沙盒假 HOME；不設任何模型（unset OMMD_*／MODA_*／ANTHROPIC_*／CLAUDE_CODE_*，settings 無 model）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
REAL_HOME=$HOME
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }
rsha() { for f in "$REAL_HOME/.ommd/settings.json" "$REAL_HOME/.moda/auth.json"; do
           [ -e "$f" ] && sha256sum "$f" | cut -c1-16 || echo 不存在; done | paste -sd' ' -; }
SHA0=$(rsha)
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }

ROOT="$SB/acc-d064"; mkdir -p "$ROOT" || exit 2
ROOT=$(mktemp -d "$ROOT/run-XXXXXX") || exit 2
mkdir -p "$ROOT/home/.ommd" "$ROOT/proj" "$ROOT/out" "$ROOT/req" "$ROOT/tools" || exit 2
export HOME="$ROOT/home"; cd "$ROOT/proj" || exit 2
echo '{}' > "$HOME/.ommd/settings.json"
export OMMD_API_KEY="d064-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
SCEN="$ROOT/scen.json"; OUT="$ROOT/out"
M1="qa-d064-alpha-7b"; M2="qa-d064-beta-70b"

cat > "$ROOT/tools/stub.py" <<'PY'
import json, os, sys, http.server
PORTF, SCEN, REQD = sys.argv[1], sys.argv[2], sys.argv[3]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def rec(self, body):
        n = len([x for x in os.listdir(REQD) if x.endswith(".json")]) + 1
        try: b = json.loads(body or b"{}")
        except Exception: b = {}
        with open(os.path.join(REQD, "%03d.json" % n), "w") as f:
            json.dump({"n": n, "method": self.command, "path": self.path, "model": b.get("model")}, f)
        return b
    def _json(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self.rec(b""); sc = json.load(open(SCEN))
        if self.path.split("?")[0].rstrip("/").endswith("/models"):
            if sc.get("models") == "500":
                return self._json(500, {"type": "error", "error": {"type": "api_error", "message": "stub internal error D064"}})
            return self._json(200, {"data": [{"id": i, "type": "model", "display_name": i} for i in sc["models"]], "has_more": False})
        self._json(404, {"error": "not found"})
    def do_POST(self):
        req = self.rec(self.rfile.read(int(self.headers.get("content-length") or 0)))
        model = req.get("model") or ""
        if model not in json.load(open(SCEN)).get("models", []):
            return self._json(400, {"type": "error", "error": {"type": "invalid_request_error", "message": "Invalid model name passed in model=%s" % model}})
        txt = "D064-STUB-OK"
        if not req.get("stream"):
            return self._json(200, {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [{"type": "text", "text": txt}],
                                    "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": txt}}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

# PTY 驅動（同 SA-203.sh）：STEPS JSON（send／wait／sleep／mark），160x40，回 CPR；輸出去 ANSI
cat > "$ROOT/tools/pty.py" <<'PY'
import fcntl, json, os, pty, re, select, struct, subprocess, sys, termios, time
tmo, argv = sys.argv[1], sys.argv[2:]
m, s = pty.openpty()
fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
env = dict(os.environ, TERM="xterm-256color", COLUMNS="160", LINES="40")
p = subprocess.Popen(["timeout", tmo] + argv, stdin=s, stdout=s, stderr=s, close_fds=True, env=env, start_new_session=True)
os.close(s); fcntl.fcntl(m, fcntl.F_SETFL, os.O_NONBLOCK)
out = bytearray(); CAP = 1 << 20
def pump(dt):
    end = time.time() + dt
    while time.time() < end and len(out) < CAP:
        r, _, _ = select.select([m], [], [], 0.1)
        if r:
            try: d = os.read(m, 65536)
            except OSError: return False
            if not d: return False
            out.extend(d)
            if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
        if p.poll() is not None: return False
    return True
def clean(b): return re.sub(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b\][^\x07]*\x07|\x1b[()][A-Z0-9]|\x1b[=>78]", "", b.decode("utf-8", "replace"))
for st in json.loads(os.environ["STEPS"]):
    if "send" in st: os.write(m, st["send"].encode()); out.extend(("\n<<SEND %r>>\n" % st["send"]).encode())
    elif "sleep" in st: pump(st["sleep"])
    elif "mark" in st: out.extend(("\n<<MARK %s>>\n" % st["mark"]).encode())
    elif "wait" in st:
        start = len(out); end = time.time() + st.get("t", 10); hit = False
        while time.time() < end:
            if not pump(0.3): break
            if re.search(st["wait"], clean(bytes(out[start:]))): hit = True; break
        out.extend(("\n<<WAIT %r %s>>\n" % (st["wait"], "HIT" if hit else "MISS")).encode())
pump(1)
try: os.killpg(p.pid, 15); p.wait(timeout=5)
except Exception:
    try: os.killpg(p.pid, 9)
    except Exception: pass
sys.stdout.write(clean(bytes(out[:CAP]))); print("\n<<RC %s>>" % p.returncode)
PY

printf '{"models":["%s","%s"]}\n' "$M1" "$M2" > "$SCEN"
timeout 900 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$SCEN" "$ROOT/req" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
STUB="http://127.0.0.1:$(cat "$ROOT/port")"; export OMMD_BASE_URL="$STUB"
CLOSED=$(python3 -I -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1]); s.close()')
echo "  stub=$STUB；關閉埠=$CLOSED；假 HOME=$HOME；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"
echo "  真實 HOME sha256 前：$SHA0"

# summarize：REQS＝本次請求「METHOD path model」；NPOST＝POST 數；PMODELS＝POST 的 model 值
summarize() {
  REQS=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r '"\(.method) \(.path) model=\(.model // "-")"' "$f"; done | paste -sd';' -)
  NPOST=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.method=="POST") | .path' "$f"; done | wc -l)
  NGET=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.method=="GET") | .path' "$f"; done | wc -l)
  PMODELS=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.method=="POST") | .model // "-"' "$f"; done | sort -u | paste -sd, -)
}
save() { mkdir -p "$OUT/$1.req"; cp "$ROOT/req"/* "$OUT/$1.req/" 2>/dev/null; }
# run <tag> <models 情境 JSON 值> <env 前綴> <ommd 參數…>
run() { local tag=$1 models=$2 envs=$3; shift 3
  printf '{"models":%s}\n' "$models" > "$SCEN"; rm -f "$ROOT/req"/*
  # shellcheck disable=SC2086
  env $envs timeout 60 "$BIN" "$@" </dev/null 2>&1 | head -200 > "$OUT/$tag.out"; RC=${PIPESTATUS[0]}
  summarize; save "$tag"
  echo "    [$tag] rc=$RC 請求：${REQS:-無}"; sed 's/^/      | /' "$OUT/$tag.out" | head -12
}
TWO="[\"$M1\",\"$M2\"]"

echo "== a 不設模型，/v1/models 回兩個 id：-p \"hi\""
run a "$TWO" "" -p "hi"
O=$(cat "$OUT/a.out")
[ "$RC" != 0 ] && ok a1 "非零結束（rc=$RC）" || ng a1 "rc=$RC（期望非零）"
grep -qF "$M1" <<<"$O" && grep -qF "$M2" <<<"$O" && ok a2 "訊息列出可用模型 $M1、$M2" || ng a2 "訊息未列出兩個 id"
grep -q 'OMMD_MODEL' <<<"$O" && grep -qiE 'settings[^\n]*model' <<<"$O" && ok a3 "提示設定 OMMD_MODEL 與 settings model：「$(grep -m1 'OMMD_MODEL' <<<"$O")」" || ng a3 "缺 OMMD_MODEL／settings model 提示"
[ "$NPOST" = 0 ] && ok a4 "stub 未收到任何 POST（無 model=moda 請求；GET /v1/models $NGET 次）" || ng a4 "stub 收到 POST $NPOST 次（model=$PMODELS）"
! grep -qE '\b400\b|Invalid model name' <<<"$O" && ok a5 "輸出無 400／Invalid model name" || ng a5 "輸出含 400／Invalid model name"
grep -qi 'not guaranteed\|availability' <<<"$O" && info a6 "訊息註明清單來自端點、不保證可用（PM 補充範圍）" || info a6 "訊息未註明「不保證可用」"

echo "== b 不設模型，/v1/models 抓不到"
run b1 '"500"' "" -p "hi"
O=$(cat "$OUT/b1.out")
{ [ "$RC" != 0 ] && [ "$NPOST" = 0 ] && grep -qiE 'could not be fetched|no model configured' <<<"$O" && grep -q 'OMMD_MODEL' <<<"$O"; } \
  && ok b1 "/v1/models 回 500 → rc=$RC、無 POST、訊息「$(grep -m1 "no model configured" <<<"$O" | cut -c1-200)」" || ng b1 "rc=$RC POST=$NPOST 輸出「$(head -2 <<<"$O" | tr '\n' ' ' | cut -c1-200)」"
export OMMD_BASE_URL="http://127.0.0.1:$CLOSED"
run b2 "$TWO" "" -p "hi"
O=$(cat "$OUT/b2.out")
{ [ "$RC" != 0 ] && grep -qiE 'could not be fetched|no model configured' <<<"$O" && grep -q 'OMMD_MODEL' <<<"$O"; } \
  && ok b2 "端點關閉 → rc=$RC、訊息「$(grep -m1 "no model configured" <<<"$O" | cut -c1-200)」" || ng b2 "rc=$RC 輸出「$(head -2 <<<"$O" | tr '\n' ' ' | cut -c1-200)」"
export OMMD_BASE_URL="$STUB"

echo "== c 互動模式（PTY）不設模型"
printf '{"models":%s}\n' "$TWO" > "$SCEN"; rm -f "$ROOT/req"/*
STEPS='[{"wait":"[>❯] ","t":25},{"sleep":2},{"mark":"SEND"},{"send":"hi D064"},{"sleep":0.5},{"send":"\r"},{"sleep":8},{"mark":"END"},{"send":"/model '"$M1"'"},{"sleep":0.5},{"send":"\r"},{"sleep":3},{"mark":"SEND2"},{"send":"hi again D064"},{"sleep":0.5},{"send":"\r"},{"wait":"D064-STUB-OK","t":20},{"sleep":2},{"mark":"END2"},{"send":"/exit"},{"sleep":0.5},{"send":"\r"},{"sleep":3}]'
STEPS="$STEPS" timeout 120 python3 -I "$ROOT/tools/pty.py" 90 "$BIN" </dev/null 2>&1 | head -c 1000000 > "$OUT/c.screen"
save c
# 第一次送出（SEND～END）期間的請求：以 stub 紀錄的編號切分——/model 之前不得有 POST
NPOST1=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.method=="POST") | .model // "-"' "$f"; done | head -1)
summarize
AFTER=$(sed -n '/<<MARK SEND>>/,/<<MARK END>>/p' "$OUT/c.screen")
AFTER2=$(sed -n '/<<MARK SEND2>>/,/<<MARK END2>>/p' "$OUT/c.screen")
echo "    [c] 請求：${REQS:-無}"; grep -E 'Model|no model|OMMD_MODEL|  qa-d064' "$OUT/c.screen" | sort -u | head -10 | sed 's/^/      | /'
# 未設模型時若送出 POST，其 model 必為空或非 $M1；/model 之後的 POST 才是 $M1
BAD=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.method=="POST" and .model!="'"$M1"'") | .model // "-"' "$f"; done | paste -sd, -)
[ -z "$BAD" ] && ok c1 "未設模型送出 prompt：stub 未收到任何模型請求（全程 POST 只有 /model 後的 model=${PMODELS:-無}；GET /v1/models $NGET 次）" || ng c1 "未設模型時 stub 收到 POST（model=$BAD）"
{ grep -qi 'no model configured' <<<"$AFTER" && grep -q 'OMMD_MODEL' <<<"$AFTER"; } && ok c2 "畫面提示未設定模型＋設定方式（$(grep -c "$M1\|$M2" <<<"$AFTER") 行列出可用 id）" || ng c2 "送出後畫面無未設定模型提示"
! grep -qE '\b400\b|Invalid model name' "$OUT/c.screen" && ok c3 "畫面無 400／Invalid model name" || ng c3 "畫面含 400／Invalid model name"
{ grep -q D064-STUB-OK <<<"$AFTER2" && [ "$PMODELS" = "$M1" ]; } && ok c5 "文件所述 \`/model <id>\` 後可正常對話：POST model=$PMODELS、畫面 D064-STUB-OK" || ng c5 "/model $M1 後未正常對話（POST model=${PMODELS:-無}）"
info c4 "歡迎畫面 Model 列：「$(grep -m1 -oE 'Model:?[^│|]{0,60}' "$OUT/c.screen" | tr -s ' ')」；session 未結束：$(grep -q '<<MARK END>>' "$OUT/c.screen" && echo 是)"

echo "== d OMMD_MODEL=<清單中的 id>"
run d "$TWO" "OMMD_MODEL=$M2" -p "hi"
{ [ "$RC" = 0 ] && [ "$NPOST" -ge 1 ] && [ "$PMODELS" = "$M2" ] && grep -q D064-STUB-OK "$OUT/d.out"; } \
  && ok d "rc=0、POST model=$PMODELS、輸出 D064-STUB-OK" || ng d "rc=$RC POST=$NPOST model=$PMODELS"
printf '{"model":"%s"}\n' "$M1" > "$HOME/.ommd/settings.json"
run d2 "$TWO" "" -p "hi"
info d2 "settings {\"model\":\"$M1\"}（無 env）→ rc=$RC POST model=${PMODELS:-無}"
echo '{}' > "$HOME/.ommd/settings.json"
run d3 "$TWO" "" --model "$M1" -p "hi"
info d3 "--model $M1（無 env／settings）→ rc=$RC POST model=${PMODELS:-無}"

echo "== e 文件（rc.13 tag 與 main 的 docs/usage.md）"
REPO=/home/ubuntu/Workspace/oh-my-moda
for r in v0.8.0-rc.13 main; do for p in oh-my-moda/docs/usage.md docs/usage.md; do
  git -C "$REPO" cat-file -e "$r:$p" 2>/dev/null || { info e "$r:$p 不存在"; continue; }
  T=$(git -C "$REPO" show "$r:$p")
  info e "$r:$p：$(wc -l <<<"$T") 行；D-056 段 $(grep -c '^###.*D-056' <<<"$T")；D-064 段 $(grep -c '^###.*D-064' <<<"$T")；「都沒設時用 moda」類 $(grep -cE '都沒設[^。]*(用|使用|預設)[^。]*`?moda`?' <<<"$T")"
done; done
T=$(git -C "$REPO" show main:docs/usage.md)
S56=$(awk '/^### .*D-056/{f=1} f&&/^（對應 D-056）/{print; exit} f' <<<"$T")
S64=$(awk '/^### .*D-064/{f=1} f&&/^（對應 D-064）/{print; exit} f' <<<"$T")
echo "    [e] D-056 段第 4 點：「$(grep -m1 '^4\.' <<<"$S56")」"
if [ -n "$S56" ] && ! grep -qE '都沒設[^。]*(用|使用|預設)[^。]*moda' <<<"$S56" && grep -q '不自動挑選' <<<"$S56"; then
  ok e1 "main:docs/usage.md D-056 段不再寫「都沒設時用 moda」，改為「都沒設時不自動挑選模型（見 D-064）」"
else ng e1 "D-056 段仍寫 moda 預設或缺段"; fi
miss=""
grep -q '非 0 結束' <<<"$S64" || miss="$miss -p非0"
grep -q '/v1/models' <<<"$S64" || miss="$miss 列清單"
grep -q '不保證' <<<"$S64" || miss="$miss 不保證可用"
grep -q '查詢失敗或逾時' <<<"$S64" || miss="$miss 清單失敗"
grep -q 'Model: (not set)' <<<"$S64" && grep -q 'Model: (not set)' "$OUT/c.screen" || miss="$miss 歡迎畫面(not set)"
grep -q '不會發請求' <<<"$S64" || miss="$miss 互動不送請求"
grep -q '/model <id>' <<<"$S64" || miss="$miss /model恢復"
[ -z "$miss" ] && ok e2 "main:docs/usage.md D-064 段與實測 a／b／c／c5 一致（-p 非 0、列 /v1/models＋不保證可用、清單失敗說明、互動 Model: (not set)＋不送請求＋/model 恢復）" || ng e2 "D-064 段與實測不符或缺：$miss"
git -C "$REPO" show v0.8.0-rc.13:docs/usage.md | grep -q 'D-064' && info e3 "rc.13 tag 內含 D-064 文件段" || info e3 "rc.13 tag（ecabb7cb9）內 usage.md 無 D-056／D-064 段：文件只在 main（收尾報告 commit 加入，未 backport 至 release/v0.8.0）"
H=$(timeout 60 "$BIN" --help </dev/null 2>&1 | head -400)
info e-help "--help：「$(grep -iE 'OMMD_MODEL' <<<"$H" | head -2 | tr -s ' ' | paste -sd'|' | cut -c1-200)」；寫死 moda 預設命中 $(grep -ciE 'default[^.]*moda\b' <<<"$H")"

SHA1=$(rsha)
echo "  真實 HOME sha256 後：$SHA1"
[ "$SHA0" = "$SHA1" ] && ok H "真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（$SHA1）" || ng H "真實 HOME 設定 sha256 改變：前 $SHA0 後 $SHA1"
echo "  輸出：$OUT"
exit $fail
