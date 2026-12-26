#!/usr/bin/env bash
# 驗收腳本 D-065（defect，無 REQ；依據 /home/ubuntu/Workspace/oh-my-moda/handoff/D-065-swe-20262092.md Acceptance Criteria＋/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md D-065 列）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
for c in jq git tmux; do command -v $c >/dev/null || { echo "需要 $c"; exit 2; }; done
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
unset TMUX; export LANG=C.UTF-8 LC_ALL=C.UTF-8 OMMD_MODEL=moda
ROOT="$SB/acc-D-065-$$"; mkdir -p "$ROOT"/{scen,log,out} || exit 2
export HOME="$SB/D-065-home"; mkdir -p "$HOME"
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
        rec["n"] = n; rec["user"] = text[-200:]; self.log(tag, rec); self.reply(req, turns[min(n, len(turns) - 1)])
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

LIST='{"turns":[{"text":"STUB-DONE"}]}'
HARD='{"turns":[{"tool":"ExitPlanMode","input":{"plan":"# Plan\n1. x"}},{"tool":"EnterPlanMode","input":{}},{"text":"STUB-DONE"}]}'
PLAN='{"turns":[{"tool":"ExitPlanMode","input":{"plan":"# Plan\n1. x"}},{"tool":"write","input":{"path":"PROBE.txt","content":"x\n"}},{"text":"PLAN-TEXT-D065"}]}'
SUB='{"turns":[{"tool":"Agent","input":{"description":"probe","prompt":"SUBPROBE list tools"}},{"text":"STUB-DONE"}],"sub":[{"tool":"ExitPlanMode","input":{"plan":"x"}},{"text":"SUB-DONE"}]}'
for m in default plan acceptEdits bypassPermissions dontAsk auto; do mk "l-$m" '{}' "$LIST"; done
mk sdk '{}' "$LIST"; mk hard '{}' "$HARD"; mk plan '{}' "$PLAN"; mk sub '{}' "$SUB"
mk tuil '{"permissions":{"defaultMode":"plan"}}' '{"turns":[{"tool":"ExitPlanMode","input":{"plan":"# Plan MARK-D065\n1. x"}},{"text":"STUB-DONE"}]}'
# 一次最多 4 個同時跑
( run l-default -p hi & run l-plan --permission-mode plan -p hi & run l-acceptEdits --permission-mode acceptEdits -p hi & run l-bypassPermissions --permission-mode bypassPermissions -p hi & wait )
( run l-dontAsk --permission-mode dontAsk -p hi & run l-auto --permission-mode auto -p hi &
  IN='{"type":"user","message":{"role":"user","content":"hi"}}
' run sdk -p --input-format stream-json --output-format stream-json & run hard --permission-mode bypassPermissions -p hi & wait )
( run plan --permission-mode plan -p "make a plan" & run sub --permission-mode bypassPermissions -p hi & wait )

# 1 -p／SDK stream-json 的工具清單不含 EnterPlanMode／ExitPlanMode
bad=""; for t in l-default l-plan l-acceptEdits l-bypassPermissions l-dontAsk l-auto; do
  n=$(req "$t" '.tools|length' | head -1); p=$(req "$t" '.tools[]|select(test("plan_?mode";"i"))' | sort -u | paste -sd,)
  echo "  [$t] rc=$(rc "$t") 工具數=${n:-無請求} PlanMode 工具=[${p}]"; [ "${n:-0}" -gt 0 ] && [ -z "$p" ] || bad+="$t "; done
[ -z "$bad" ] && ok 1a "-p 六種權限模式的工具清單都不含兩工具" || ng 1a "不符：$bad"
n=$(req sdk '.tools|length' | head -1); p=$(req sdk '.tools[]|select(test("plan_?mode";"i"))' | sort -u | paste -sd,)
if grep -q "unexpected argument '--input-format'" "$ROOT/out/sdk.err"; then echo "SKIP 1b 沒有 --input-format（屬 SA-031，PM 2026-12-22 裁定不計入本項）"
else [ "${n:-0}" -gt 0 ] && [ -z "$p" ] && ok 1b "SDK stream-json 輸入的工具清單不含兩工具" || ng 1b "SDK stream-json 輸入：rc=$(rc sdk) 工具數=${n:-無請求} PlanMode=[$p]；$(head -1 "$ROOT/out/sdk.err" | cut -c1-160)"; fi
# 2 硬呼叫 → is_error:true，訊息對齊 CC
for x in ExitPlanMode EnterPlanMode; do n=$([ $x = ExitPlanMode ] && echo 1 || echo 2)
  R=$(req hard "select(.kind==\"main\" and .n==$n)|.results[0]|\"\\(.is_error)|\\(.text)\"" | head -1); echo "  [hard $x] $R"
  [ "$R" = "true|No such tool available: $x. $x is disabled for this session, in subagents as well as here." ] && ok "2-$x" "is_error=true、訊息與 CC 相同" || ng "2-$x" "實際「$R」；預期 is_error=true 且「No such tool available: $x. $x is disabled for this session, in subagents as well as here.」"; done
# 3 --permission-mode plan 的 -p 維持 plan、不自動退出
W=$(req plan 'select(.n==2)|.results[0].text' | head -1 | cut -c1-200); echo "  [plan] rc=$(rc plan) stdout=$(head -c 100 "$ROOT/out/plan.out") write→$W"
if [ "$(rc plan)" = 0 ] && grep -q PLAN-TEXT-D065 "$ROOT/out/plan.out" && grep -qi 'plan mode' <<<"$W" && [ ! -e "$ROOT/plan/proj/PROBE.txt" ]; then ok 3 "呼叫 ExitPlanMode 後寫入仍被 plan mode 擋下、檔案不存在、rc=0、stdout 為計畫文字"; else ng 3 "plan 未維持或未正常結束"; fi
# 4 subagent（-p）也不提供
n=$(req sub 'select(.kind=="sub")|.tools|length' | head -1); p=$(req sub 'select(.kind=="sub")|.tools[]|select(test("plan_?mode";"i"))' | sort -u | paste -sd,); echo "  [sub] subagent 工具數=${n:-無請求} PlanMode 工具=[$p]；硬呼叫：$(tr1 sub sub)；主迴圈：$(tr1 sub)"
SR=$(req sub 'select(.kind=="sub" and .n==1)|.results[0]|"\(.is_error)|\(.text)"' | head -1); echo "  [sub hard ExitPlanMode] $SR"
[ "${n:-0}" -gt 0 ] && [ -z "$p" ] && [ "$SR" = "true|No such tool available: ExitPlanMode. ExitPlanMode is disabled for this session, in subagents as well as here." ] && ok 4 "subagent 工具清單不含兩工具；硬呼叫 is_error=true、訊息與主代理相同" || ng 4 "subagent 工具數=${n:-無請求} PlanMode=[$p]；硬呼叫「$SR」"
# 5 互動模式不變：清單含兩工具，ExitPlanMode 顯示審批選單
tui tuil; wt tuil '❯' 20; sleep 1; key tuil "make a plan"; ent tuil; wt tuil 'Would you like to proceed' 20; M=$?; p=$(req tuil '.tools[]|select(test("PlanMode"))' | sort -u | paste -sd,)
echo "  [tui] PlanMode 工具=[$p]"; cap tuil | grep -E 'MARK-D065|proceed|accept-|keep-planning' | head -6 | sed 's/^/    | /'
[ "$p" = "EnterPlanMode,ExitPlanMode" ] && [ $M = 0 ] && ok 5 "互動模式仍提供兩工具，ExitPlanMode 顯示計畫審批選單" || ng 5 "互動模式改變（工具=[$p]、審批選單 rc=$M）"
exit $fail
