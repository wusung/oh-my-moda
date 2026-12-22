#!/usr/bin/env bash
# 驗收腳本 SA-210 #5b：進度列 token 數（其餘條件見同目錄 SA-210.sh；REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 5b-4 的對照執行檔：SA210_BASE=<v0.10.0-rc.2 執行檔>，預設 ~/.cargo/bin/ommd.prev；版號須為 SA210_BASE_VER（預設 0.10.0-rc.2），否則 5b-4 印 SKIP（未測）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
for c in jq git tmux; do command -v $c >/dev/null || { echo "需要 $c"; exit 2; }; done
BASE=${SA210_BASE:-$HOME/.cargo/bin/ommd.prev}; BASE_VER=${SA210_BASE_VER:-0.10.0-rc.2}   # 換假 HOME 之前決定
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
unset TMUX; export LANG=C.UTF-8 LC_ALL=C.UTF-8 OMMD_MODEL=moda
ROOT="$SB/acc-SA-210-tokens-$$"; mkdir -p "$ROOT"/{scen,log,out} || exit 2
export HOME="$SB/SA-210-tokens-home"; mkdir -p "$HOME"
export OMMD_API_KEY="qa-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"

# 127.0.0.1 stub：base URL 帶情境名（http://127.0.0.1:PORT/<tag>），各情境互不干擾、可同時跑。
# scen/<tag>.json：{"turns":[…],"by":{"關鍵字":[…]},"sub":[…],"classifier":"deny|allow|500"}；turn＝{"tool","input"} 或 {"text","chunks","delay"}
# 回合序號＝最後一則使用者文字訊息之後的 tool_result 訊息數；log/<tag>.jsonl 逐請求記錄工具清單與 tool_result（含 is_error）。
cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, time, http.server
ROOT = sys.argv[1]
def blocks(m):
    c = m.get("content"); return [{"type": "text", "text": c}] if isinstance(c, str) else [b for b in c or [] if isinstance(b, dict)]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj, code=200):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        tag = self.path.split("/")[1]; req = json.loads(raw)
        if "count_tokens" in self.path: return self._json({"input_tokens": 1})
        sc = json.load(open(os.path.join(ROOT, "scen", tag + ".json"))); msgs = req.get("messages") or []
        rec = {"kind": "main", "tools": [t.get("name") for t in req.get("tools") or []], "results": []}
        if b"You are a permission classifier" in raw:
            rec["kind"] = "classifier"; self.log(tag, rec); v = sc.get("classifier", "deny")
            if v == "500": return self._json({"type": "error", "error": {"type": "api_error", "message": "stub 500"}}, 500)
            return self.reply(req, {"text": v})
        users = [m for m in msgs if m.get("role") == "user"]
        for b in blocks(msgs[-1]) if msgs else []:
            if b.get("type") == "tool_result":
                v = b.get("content"); v = v if isinstance(v, str) else "".join(x.get("text", "") for x in v or [] if isinstance(x, dict))
                rec["results"].append({"is_error": b.get("is_error"), "text": v})
        n, text = 0, ""
        for m in reversed(users):
            bs = blocks(m)
            if any(b.get("type") == "tool_result" for b in bs): n += 1; continue
            text = " ".join(b.get("text", "") for b in bs); break
        turns = sc.get("turns") or [{"text": "STUB-DONE"}]
        if users and any("SUBPROBE" in b.get("text", "") for b in blocks(users[0])): rec["kind"] = "sub"; turns = sc.get("sub") or turns
        for k, t in (sc.get("by") or {}).items():
            if k in text: turns = t
        rec["n"] = n; rec["user"] = text[-200:]; rec["hist"] = b"tok-one" in raw; self.log(tag, rec); self.tag = tag; self.reply(req, turns[min(n, len(turns) - 1)])
    def log(self, tag, rec):
        with open(os.path.join(ROOT, "log", tag + ".jsonl"), "a") as f: f.write(json.dumps(rec, ensure_ascii=False) + "\n")
    def reply(self, req, t):
        model = req.get("model", "moda"); mid = "msg_%d" % time.time_ns()
        if "tool" in t: blk = {"type": "tool_use", "id": "toolu_%d" % time.time_ns(), "name": t["tool"], "input": t.get("input", {})}; stop = "tool_use"
        else: blk = {"type": "text", "text": t["text"]}; stop = "end_turn"
        k = t.get("chunks", 1); delay = t.get("delay", 0)
        if not req.get("stream"):
            time.sleep(k * delay)
            return self._json({"id": mid, "type": "message", "role": "assistant", "model": model, "content": [blk], "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        def ev(e, d): self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode()); self.wfile.flush()
        try:
            ev("message_start", {"message": {"id": mid, "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}})
            if "tool" in t:
                time.sleep(delay); ev("content_block_start", {"index": 0, "content_block": dict(blk, input={})})
                ev("content_block_delta", {"index": 0, "delta": {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}})
            else:
                ev("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}}); s = blk["text"]; z = max(1, -(-len(s) // k))
                for i in range(0, len(s), z): ev("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": s[i:i + z]}}); time.sleep(delay)
            if getattr(self, "tag", ""): self.log(self.tag, {"kind": "done"})   # 在送出 usage 之前記錄：此行之前擷取的畫面必定是「回應未完成」
            ev("content_block_stop", {"index": 0})
            ev("message_delta", {"delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 2100}})
            ev("message_stop", {})
        except (BrokenPipeError, ConnectionResetError): pass
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(os.path.join(ROOT, "port.tmp"), "w").write(str(s.server_address[1])); os.rename(os.path.join(ROOT, "port.tmp"), os.path.join(ROOT, "port")); s.serve_forever()
PY
timeout 280 python3 -I "$ROOT/stub.py" "$ROOT" 2>"$ROOT/stub.err" & SP=$!
SOCK="$ROOT/t.sock"; tm() { tmux -u -S "$SOCK" -f /dev/null "$@"; }
trap 'tm kill-server 2>/dev/null; kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 50); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
URL="http://127.0.0.1:$(cat "$ROOT/port")"
# mk <tag> <settings JSON> <scen JSON>：獨立假 HOME 與 git 專案
HSUB=/home   # 假 HOME＝$ROOT/<tag>$HSUB；設為空字串時專案在 HOME 之下（歡迎框顯示 ~/proj）
mk() { mkdir -p "$ROOT/$1$HSUB/.ommd" "$ROOT/$1/proj"; printf '%s\n' "$2" > "$ROOT/$1$HSUB/.ommd/settings.json"; printf '%s\n' "$3" > "$ROOT/scen/$1.json"; : > "$ROOT/log/$1.jsonl"
  (cd "$ROOT/$1/proj" && git init -q -b qa-branch && echo base > README && git add README && git -c user.name=qa -c user.email=qa@sandbox.invalid commit -qm init); }
# run <tag> <ommd 參數…>：非互動執行；stdin 取 $IN（預設空），結果在 out/<tag>.{out,err,rc}
run() { local t=$1; shift; (cd "$ROOT/$t/proj" && printf '%s' "${IN:-}" | HOME="$ROOT/$t$HSUB" OMMD_BASE_URL="$URL/$t" timeout 60 "$BIN" "$@" 2>"$ROOT/out/$t.err" | head -c 1000000 > "$ROOT/out/$t.out"; echo "${PIPESTATUS[1]}" > "$ROOT/out/$t.rc"); }
rc()  { cat "$ROOT/out/$1.rc"; }
req() { jq -r "$2" "$ROOT/log/$1.jsonl" 2>/dev/null; }        # req <tag> <jq>
ncls() { req "$1" 'select(.kind=="classifier")|1' | wc -l; }
tr1() { req "$1" "select(.kind==\"${2:-main}\")|.results[]|\"is_error=\\(.is_error) \\(.text)\"" | tr '\n' ' ' | cut -c1-420; }
# tui <tag> <ommd 參數…>：120x40 tmux 真 TTY 互動；cap <tag>＝目前畫面；key <tag> <文字>＝輸入；wt <tag> <regex> <秒>＝等畫面出現
tui() { local t=$1; shift; tm new-session -d -s "$t" -x 120 -y 40 -c "$ROOT/$t/proj" -e HOME="$ROOT/$t$HSUB" -e OMMD_BASE_URL="$URL/$t" -e OMMD_API_KEY="$OMMD_API_KEY" -e OMMD_MODEL=moda -e LANG=C.UTF-8 -e LC_ALL=C.UTF-8 timeout 120 "$BIN" "$@"; }
cap() { tm capture-pane -p -t "$1" 2>/dev/null; }
hist() { tm capture-pane -p -S - -t "$1" 2>/dev/null; }
key() { tm send-keys -t "$1" -l "$2"; }
ent() { tm send-keys -t "$1" Enter; }
wt()  { local i; for i in $(seq 1 $(( $3 * 5 ))); do hist "$1" | grep -E -- "$2" >/dev/null && return 0; sleep 0.2; done; return 1; }
echo "  ROOT=$ROOT；stub=$URL；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -1)"

SLOW='{"text":"SLOW-BEGIN aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj SLOW-END","chunks":10,"delay":0.9}'
HSUB=""
# 5b 進度列 token 數（REQ-207 FR-207-05；v0.10.0 backport 以行程內計數器取得）。受測執行檔與對照執行檔的對話同時跑。
# 對話 conv <tag> <執行檔>：tok-one（read 工具，output_tokens=2100 → 慢速回應）→ tok-two（慢速）→ /exit → --resume 同一 session → tok-three（慢速）。
# 慢速回應期間每 0.4 秒擷取一次畫面，只採計 stub 尚未送出該回應 usage 時的畫面；取樣值依序記在 out/<tag>.<回合>。
TOKSCEN=$(jq -nc --argjson slow "$SLOW" '{by:{"tok-one":[{tool:"read",input:{path:"README"}},$slow],"tok-two":[$slow],"tok-three":[$slow]},turns:[{text:"OTHER-REPLY"}]}')
nk() { req "$1" "select(.kind==\"$2\")|1" | wc -l; }
wn() { local i; for i in $(seq 1 $(( $4 * 5 ))); do [ "$(nk "$1" "$2")" -ge "$3" ] && return 0; sleep 0.2; done; return 1; }   # wn <tag> <main|done> <累計數> <秒>
sample() { local t=$1 w=$2 q=$3 o="$ROOT/out/$1.$4" c i; : > "$o"; wn "$t" main "$q" 30 || return 1    # sample <tag> <tmux 名> <第幾個請求> <回合>
  for i in $(seq 1 60); do c=$(cap "$w"); [ "$(nk "$t" done)" -ge "$q" ] && break
    grep -oE '↓ [0-9.]+k tokens' <<<"$c" | tail -1 >> "$o"; printf '%s\n' "$c" > "$o.screen"; sleep 0.4; done
  wn "$t" done "$q" 30; sleep 2; }
conv() { local t=$1 b=$2 i; local BIN=$b
  mk "$t" '{}' "$TOKSCEN"; tui "$t"; wt "$t" '❯' 30; sleep 2
  key "$t" tok-one; ent "$t"; sample "$t" "$t" 2 one || return 1
  key "$t" tok-two; ent "$t"; sample "$t" "$t" 3 two || return 1
  key "$t" /exit; ent "$t"; for i in $(seq 1 50); do tm has-session -t "=$t" 2>/dev/null || break; sleep 0.2; done; tm kill-session -t "=$t" 2>/dev/null
  SID=$(cd "$ROOT/$t/.moda/sessions" 2>/dev/null && ls -t ./*.json | head -1 | sed 's|^\./||;s|\.json$||'); [ -n "$SID" ] || return 1; echo "$SID" > "$ROOT/out/$t.sid"
  tm new-session -d -s "$t-r" -x 120 -y 40 -c "$ROOT/$t/proj" -e HOME="$ROOT/$t" -e OMMD_BASE_URL="$URL/$t" -e OMMD_API_KEY="$OMMD_API_KEY" -e OMMD_MODEL=moda -e LANG=C.UTF-8 -e LC_ALL=C.UTF-8 timeout 120 "$BIN" --resume "$SID"
  wt "$t-r" '❯' 30; sleep 2; key "$t-r" tok-three; ent "$t-r"; sample "$t" "$t-r" 4 three || return 1
  key "$t-r" /exit; ent "$t-r"; sleep 1; }
# fields <HOME>：transcript（sessions/*.messages.jsonl）每種紀錄的欄位路徑（含巢狀），一行一種
fields() { python3 -I - "$1" <<'PY'
import glob, json, sys
r = {}
def walk(v, p, s):
    if isinstance(v, dict):
        for k, x in v.items(): s.add(p + k); walk(x, p + k + ".", s)
    elif isinstance(v, list):
        for x in v: walk(x, p[:-1] + "[].", s)
for f in sorted(glob.glob(sys.argv[1] + "/.moda/sessions/*.messages.jsonl")):
    for l in open(f):
        if l.strip(): d = json.loads(l); walk(d, "", r.setdefault(str(d.get("type")), set()))
for t in sorted(r): print(t + ": " + " ".join(sorted(r[t])))
PY
}
sec5b() { local bv="" p="" v n o
  [ -x "$BASE" ] && bv=$(timeout 30 "$BASE" --version </dev/null 2>&1 | head -1)
  if [ "${bv##* }" = "$BASE_VER" ]; then (conv tkbase "$BASE") & p=$!; fi
  conv tk "$BIN"; echo "  [5b] 對話流程 rc=$?；請求 $(nk tk main) 個（預期 4）"; [ -z "$p" ] || wait "$p"
  for v in one two three; do o="$ROOT/out/tk.$v"; [ -s "$o" ] && echo "  [5b $v] 回應未完成時的取樣（次數 值）：$(uniq -c "$o" | sed 's/^ *//' | paste -sd,)" || echo "  [5b $v] 沒有取到 token 數；畫面進度列「$(grep -m1 Thinking "$o.screen" 2>/dev/null)」"; done
  # 5b-1：usage 在第二次請求前就已取得，但進度列每秒才重算一次，所以容許開頭約 1 秒（3 次取樣）仍是 0.0k，其後須全為 2.1k
  o="$ROOT/out/tk.one"; n=$(sed '1,3{/^↓ 0\.0k tokens$/d}' "$o" 2>/dev/null | sort -u)
  [ "$n" = "↓ 2.1k tokens" ] && ok 5b-1 "工具呼叫回應（2100）後的慢速請求期間顯示 $n" || ng 5b-1 "慢速請求期間 token 數為「$(paste -sd, <<<"$n")」（預期 ↓ 2.1k tokens）"
  n=$(sort -u "$ROOT/out/tk.two" 2>/dev/null)
  [ "$n" = "↓ 0.0k tokens" ] && ok 5b-2 "下一回合第一次回應完成前全程顯示 $n" || ng 5b-2 "下一回合 token 數為「$(paste -sd, <<<"$n")」（預期全程 ↓ 0.0k tokens）"
  n=$(sort -u "$ROOT/out/tk.three" 2>/dev/null); v=$(req tk 'select(.kind=="main")|"\(.hist) \(.user)"' | sed -n 4p)
  [ "$n" = "↓ 0.0k tokens" ] && grep -q '^true .*tok-three' <<<"$v" && ok 5b-3 "--resume 後（請求含先前對話）全程顯示 $n" || ng 5b-3 "--resume 後 token 數為「$(paste -sd, <<<"$n")」（預期全程 ↓ 0.0k tokens）；請求含先前對話=${v%% *}"
  if [ -z "$p" ]; then skip 5b-4 "未測：沒有 $BASE_VER 執行檔（$BASE：${bv:-不存在}）"; return; fi
  fields "$ROOT/tk" > "$ROOT/out/f.new"; fields "$ROOT/tkbase" > "$ROOT/out/f.base"; echo "  [5b-4] 對照 $bv：請求 $(nk tkbase main) 個；欄位："; sed 's/^/  | /' "$ROOT/out/f.base"
  if ! grep -q '^assistant: ' "$ROOT/out/f.base" || [ "$(nk tkbase main)" != 4 ]; then ng 5b-4 "對照組沒有完整 transcript，無法比對"
  elif cmp -s "$ROOT/out/f.base" "$ROOT/out/f.new"; then ok 5b-4 "transcript $(wc -l < "$ROOT/out/f.new") 種紀錄的欄位名稱與 $BASE_VER 相同"
  else ng 5b-4 "欄位不同：$(diff "$ROOT/out/f.base" "$ROOT/out/f.new" | grep '^[<>]' | paste -sd' ' | cut -c1-600)"; fi; }
sec5b   # FAIL 由 ng 設定 fail
exit $fail
