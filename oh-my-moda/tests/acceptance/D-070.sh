#!/usr/bin/env bash
# 驗收腳本 D-070（defect，無 REQ；依據 /home/ubuntu/Workspace/oh-my-moda/handoff/D-070-swe-20261997.md 修正範圍＋/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md D-070 列）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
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
ROOT="$SB/acc-D-070-$$"; mkdir -p "$ROOT"/{scen,log,out} || exit 2
export HOME="$SB/D-070-home"; mkdir -p "$HOME"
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

A='{"permissions":{"defaultMode":"auto"}}'; # 2026-12-24 修正（REGRESS-37f7cf48f 第 4 項；PM Q1）：echo 為唯讀，rc.1 依 D-172 不送分類器；改用非唯讀 touch，執行與否以 hello.txt 是否建檔判定。
# REQ-289 FR-289-05 e：工作目錄內、不帶選項的 touch 在 auto 直接放行、不送分類器；帶選項（-a）才送分類器。
B='{"turns":[{"tool":"bash","input":{"command":"touch -a hello.txt"}},{"text":"STUB-DONE"}],"classifier":"deny"}'
mk pa "$A" "$B"; mk no "$A" "$B"; mk nojson "$A" "$B"; mk nosj "$A" "$B"; mk cli '{}' "$B"; mk down "$A" "${B/\"deny\"/\"500\"}"; mk allow "$A" "${B/\"deny\"/\"allow\"}"
mk deny '{"permissions":{"defaultMode":"auto","deny":["Bash(touch -a hello.txt)"]}}' "$B"; mk tpa "$A" "$B"; mk tno "$A" "$B"
( run pa --permission-prompts auto -p "run echo hello" & run no -p "run echo hello" & run nojson --output-format json -p "run echo hello" & run nosj --output-format stream-json -p "run echo hello" & wait )
( run cli --permission-mode auto -p "run echo hello" & run deny --permission-prompts auto -p "run echo hello" & run down -p "run echo hello" & run allow -p "run echo hello" & wait )
for t in pa no nojson nosj cli deny down allow; do echo "  [$t] rc=$(rc $t) 分類器請求=$(ncls $t) tool_result=「$(tr1 $t)」"; done
hello() { [ -e "$ROOT/$1/proj/hello.txt" ]; }   # 2026-12-24：以 touch 建檔判定「已執行」（非唯讀命令）
OV='--permission-mode bypassPermissions.*acceptEdits'
# 1 明示 --permission-prompts auto：不走分類器、直接核准；啟動警告與行為一致
W=$(grep -m1 'auto-approved' "$ROOT/out/pa.err" | cut -c1-160); echo "  [pa] 警告：$W"
hello pa && [ "$(ncls pa)" = 0 ] && ok 1a "--permission-prompts auto：分類器請求 0、echo hello 已執行" || ng 1a "分類器請求 $(ncls pa)、tool_result=$(tr1 pa)"
[ -n "$W" ] && ! grep -q 'decided by the permission classifier' "$ROOT/out/pa.err" && ok 1b "啟動警告為 auto-approved，與實際行為一致，且未印分類器說明" || ng 1b "啟動警告與行為不一致"
# 2 deny 規則仍優先
! hello deny && req deny '.results[]|select(.is_error==true)|.text' | grep -qi 'den' && ok 2 "deny 規則在 --permission-prompts auto 下仍拒絕：$(tr1 deny | cut -c1-120)" || ng 2 "deny 規則未生效：$(tr1 deny)"
# 3 未明示：stderr 如實說明由分類器判定、不寫 auto-approved（settings 與 --permission-mode auto 各一）
for t in no cli; do N=$(grep -c 'decided by the permission classifier' "$ROOT/out/$t.err"); grep -m1 'permission classifier' "$ROOT/out/$t.err" | cut -c1-200 | sed "s/^/  [$t] /"
  [ "$N" = 1 ] && ! grep -q 'auto-approved' "$ROOT/out/$t.err" && ok "3-$t" "stderr 一行說明由分類器判定，無 auto-approved" || ng "3-$t" "說明 $N 行或仍寫 auto-approved"; done
# 4 json／stream-json 的 stdout 不混入說明
if jq -e . "$ROOT/out/nojson.out" >/dev/null 2>&1 && [ -s "$ROOT/out/nojson.out" ] && [ -s "$ROOT/out/nosj.out" ] && jq -e . "$ROOT/out/nosj.out" >/dev/null 2>&1 && ! grep -q 'decided by the permission classifier' "$ROOT/out/nojson.out" "$ROOT/out/nosj.out"; then ok 4 "json／stream-json stdout 皆可由 jq 解析，無說明文字"; else ng 4 "stdout 混入非 JSON 或說明文字"; fi
# 5 分類器拒絕／不可用 → is_error tool_result 寫明原因與覆寫方式
D=$(req no '.results[]|select(.is_error==true)|.text'); grep -q 'denied this tool call (分類器拒絕)' <<<"$D" && grep -qE -- "$OV" <<<"$D" && [ "$(ncls no)" -ge 1 ] && ok 5a "分類器拒絕：tool_result 寫明拒絕原因與覆寫方式" || ng 5a "tool_result=$(tr1 no)"
D=$(req down '.results[]|select(.is_error==true)|.text'); grep -q '分類器不可用' <<<"$D" && grep -qE -- "$OV" <<<"$D" && ! hello down && ok 5b "分類器不可用（HTTP 500）：未執行，tool_result 寫明不可用與覆寫方式" || ng 5b "tool_result=$(tr1 down)"
hello allow && [ "$(ncls allow)" -ge 1 ] && ok 5c "對照：分類器回 allow 時執行" || ng 5c "分類器 allow 仍未執行：$(tr1 allow)"
# 6 互動模式（tmux 120x40）
tui tpa --permission-prompts auto; tui tno; for t in tpa tno; do wt $t '❯' 20; done; sleep 1; for t in tpa tno; do key $t "run echo hello"; ent $t; done; for t in tpa tno; do wt $t 'STUB-DONE' 25; echo "  [$t] 分類器請求=$(ncls $t) tool_result=「$(tr1 $t)」"; done
hello tpa && [ "$(ncls tpa)" = 0 ] && ok 6a "互動 --permission-prompts auto：不走分類器、已執行" || ng 6a "互動：分類器 $(ncls tpa)、$(tr1 tpa)"
hist tno | tr -d '\n' | grep -q 'decided by the permission classifier' && [ "$(ncls tno)" -ge 1 ] && ! hello tno && ok 6b "互動未明示：啟動說明由分類器判定，拒絕後未執行" || ng 6b "互動未明示：分類器 $(ncls tno)、$(tr1 tno)"
exit $fail
