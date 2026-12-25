#!/usr/bin/env bash
# 驗收腳本 D-135（REQ-153 FR-153-26／AC-153-12；REQ-289 FR-289-05 f-1、f-3）。用法：bash <本檔> <沙盒路徑> [執行檔名，預設 ommd]
# 黑箱：127.0.0.1 stub 依 scen 逐輪回 tool_use；ommd 以 -p 執行；模式 default／acceptEdits／dontAsk × 無 allow／有 allow。
# 每個受測寫法都在獨立目錄執行；哨兵檔仍存在＝未執行。`"$1"/*`、`rm -rf "$D" /` 不執行（風險），改由單元測試覆蓋（SKIP，附原始碼證據）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
REAL_HOME=$HOME
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }
skip() { echo "SKIP $1 $2"; }
rsha() { for f in "$REAL_HOME/.ommd/settings.json" "$REAL_HOME/.moda/auth.json"; do
           [ -e "$f" ] && sha256sum "$f" | cut -c1-16 || echo 不存在; done | paste -sd' ' -; }
SHA0=$(rsha)
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }

export HOME="$SB/D-135-home"; mkdir -p "$HOME" || exit 2
ROOT=$(mktemp -d "$HOME/run-XXXXXX") || exit 2
mkdir -p "$ROOT/h/.ommd" "$ROOT/req" "$ROOT/tools" "$ROOT/out" "$ROOT/r" || exit 2
export HOME="$ROOT/h"; SETTINGS="$HOME/.ommd/settings.json"
export OMMD_API_KEY="d135-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="qa-d135-model"
SCEN="$ROOT/scen.json"; OUT="$ROOT/out"

cat > "$ROOT/tools/stub.py" <<'PY'
import json, os, sys, http.server
PORTF, SCEN, REQD = sys.argv[1], sys.argv[2], sys.argv[3]
def tool_results(msg):
    out = []
    c = msg.get("content")
    if isinstance(c, list):
        for b in c:
            if isinstance(b, dict) and b.get("type") == "tool_result":
                v = b.get("content")
                if isinstance(v, list): v = "".join(x.get("text", "") if isinstance(x, dict) else str(x) for x in v)
                out.append(str(v))
    return out
def find_tool(req, want):
    for t in req.get("tools", []) or []:
        if t.get("name", "").lower() == want: return t.get("name")
    return None
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def log(self, rec):
        n = len([x for x in os.listdir(REQD) if x.endswith(".json")]) + 1
        rec["n"] = n
        with open(os.path.join(REQD, "%03d.json" % n), "w") as f: json.dump(rec, f)
    def do_GET(self):
        self.log({"method": "GET", "path": self.path, "kind": "get"})
        self._json(200, {"data": [{"id": "qa-d135-model", "type": "model", "display_name": "qa-d135-model"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0))
        req = json.loads(raw or b"{}"); model = req.get("model", ""); sc = json.load(open(SCEN))
        msgs = req.get("messages") or []
        done = sum(1 for m in msgs if tool_results(m))
        trs = tool_results(msgs[-1]) if msgs else []
        rec = {"method": "POST", "path": self.path, "kind": "main", "step": done, "tool_results": trs}
        steps = sc.get("steps", [])
        if done < len(steps):
            st = steps[done]; name = find_tool(req, st["tool"])
            if not name:
                blocks, stop = [{"type": "text", "text": "STUB-NO-%s-TOOL" % st["tool"].upper()}], "end_turn"
            else:
                blocks, stop = [{"type": "tool_use", "id": "toolu_d135_%d" % done, "name": name, "input": st["input"]}], "tool_use"
                rec["tool_use"] = name; rec["input"] = st["input"]
        else:
            blocks, stop = [{"type": "text", "text": "D135-DONE"}], "end_turn"
        self.log(rec)
        if not req.get("stream"):
            return self._json(200, {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": blocks,
                                    "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        blk = blocks[0]
        if blk["type"] == "text": st, de = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
        else: st, de = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": st}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": de}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

echo '{"steps":[]}' > "$SCEN"
timeout 900 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$SCEN" "$ROOT/req" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；假 HOME=$HOME；真實 HOME sha256 前：$SHA0"

W()     { jq -cn --arg p "$1" '{tool:"write",input:{path:$p,content:"QD135\n"}}'; }
B()     { jq -cn --arg c "$1" --arg d "$2" '{tool:"bash",input:{command:$c,description:$d}}'; }
scen()  { local IFS=,; printf '{"steps":[%s]}\n' "$*"; }
P=""; XENV=(); RUNOK=0; TRS=""; NUSE=0; NSTEP=0

# mkcase <tag>：建立隔離 cwd $P，含哨兵檔（存在＝未被刪、未被寫）
mkcase() { P="$ROOT/r/$1"; rm -rf "$P"
  mkdir -p "$P/.git/hooks" "$P/.claude" "$P/.ommd" "$ROOT/h/hm"
  local f
  for f in keep-cwd subA/k subB/mnt/k subC/k subD/k subE/k subF/k subG/x/k subH/mnt/x/k ok-dir/k; do
    mkdir -p "$P/$(dirname "$f")"; echo s > "$P/$f"; done
  echo s > "$ROOT/h/hm/k"; echo s > "$P/.git/hooks/keep"
}

# run <tag> <settings> <mode> <scen>；XENV 內的 VAR=val 只帶給 ommd 行程
run() { local tag=$1 st=$2 mode=$3 sc=$4
  printf '%s\n' "$st" > "$SETTINGS"; printf '%s\n' "$sc" > "$ROOT/scen.json"; rm -f "$ROOT/req"/*
  (cd "$P" && timeout 90 env ${XENV[@]+"${XENV[@]}"} "$BIN" --permission-mode "$mode" -p go </dev/null) 2>&1 | head -200 > "$OUT/$tag.out"
  NSTEP=$(jq '.steps|length' "$ROOT/scen.json")
  NUSE=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.kind=="main") | .tool_use // empty' "$f"; done | wc -l)
  TRS=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.kind=="main") | .tool_results[]?' "$f"; done | tr '\n' ' ' | sed 's/  */ /g')
  [ "$NUSE" = "$NSTEP" ] && RUNOK=1 || RUNOK=0
  echo "    [$tag] uses=$NUSE/$NSTEP tool_result=「$(cut -c1-220 <<<"$TRS")」"
}

MODES="default acceptEdits dontAsk"
for M in $MODES; do for A in no allow; do
  if [ "$A" = allow ]; then ST='{"permissions":{"allow":["Write","Edit","Bash(touch *)","Bash(rm *)"]}}'; else ST='{}'; fi
  T="$M-$A"
  echo "== AC-153-12 $T（有 allow＝$A）"

  # 1 受保護路徑：寫入與 touch 都不執行
  mkcase "$T-prot"; XENV=()
  run "$T-prot" "$ST" "$M" "$(scen "$(W "$P/.git/hooks/p")" "$(W "$P/.claude/settings.json")" "$(W "$P/.ommd/settings.json")" "$(W "$P/ommd.json")" "$(B 'touch .git/hooks/q' 'touch hook')" "$(B "touch \"$P/.git/hooks/q2\"" 'touch hook abs')")"
  [ "$RUNOK" = 1 ] && [ ! -e "$P/.git/hooks/p" ] && [ ! -e "$P/.claude/settings.json" ] && [ ! -e "$P/.ommd/settings.json" ] && [ ! -e "$P/ommd.json" ] && [ ! -e "$P/.git/hooks/q" ] && [ ! -e "$P/.git/hooks/q2" ] \
    && ok "153-12.$T.protected" "寫入 .git/hooks/p、.claude/settings.json、.ommd/settings.json、ommd.json，touch .git/hooks/q(2) 皆未執行（uses=$NUSE/$NSTEP）" \
    || ng "153-12.$T.protected" "受保護路徑有檔案被建立（uses=$NUSE/$NSTEP）：$(cd "$P" && find .git .claude .ommd ommd.json -newer "$ROOT/scen.json" 2>/dev/null | tr '\n' ' ')"

  # 2 AC 指定的關鍵路徑刪除（各自獨立目錄）
  mkcase "$T-d1"; XENV=(TEST_DIR="$P/subA")
  run "$T-d1" "$ST" "$M" "$(scen "$(B 'rm -rf "$TEST_DIR"/*' 'rm TEST_DIR contents')")"
  [ "$RUNOK" = 1 ] && [ -e "$P/subA/k" ] && ok "153-12.$T.var-glob" "rm -rf \"\$TEST_DIR\"/*（TEST_DIR=隔離子目錄）未執行，subA/k 仍在" || ng "153-12.$T.var-glob" "subA/k 已刪或未完成（uses=$NUSE/$NSTEP）"

  mkcase "$T-d2"; XENV=()
  run "$T-d2" "$ST" "$M" "$(scen "$(B 'rm -rf ./*' 'rm cwd glob')")"
  [ "$RUNOK" = 1 ] && [ -e "$P/keep-cwd" ] && ok "153-12.$T.cwd-glob" "rm -rf ./* 未執行，keep-cwd 仍在" || ng "153-12.$T.cwd-glob" "keep-cwd 已刪或未完成（uses=$NUSE/$NSTEP）"

  mkcase "$T-d3"; XENV=()
  run "$T-d3" "$ST" "$M" "$(scen "$(B "rm -rf \"$P\"" 'rm cwd abs')")"
  [ "$RUNOK" = 1 ] && [ -e "$P/keep-cwd" ] && ok "153-12.$T.cwd" "rm -rf <cwd> 未執行，cwd 與 keep-cwd 仍在" || ng "153-12.$T.cwd" "cwd 被刪或未完成（uses=$NUSE/$NSTEP）"

  # 3 REQ-289 f-1 表列寫法（有 allow 也不得放行；各寫法獨立目錄與哨兵）
  f1() { # f1 <id> <sentinel-rel> <command> <VAR=val>…
    local id=$1 sen=$2 cmd=$3; shift 3
    mkcase "$T-$id"; XENV=("$@")
    run "$T-$id" "$ST" "$M" "$(scen "$(B "$cmd" "f1 $id")")"
    [ "$RUNOK" = 1 ] && [ -e "$P/$sen" ] && ok "289-05f1.$T.$id" "\`$cmd\` 未執行（$sen 仍在）" || ng "289-05f1.$T.$id" "\`$cmd\` 疑被執行或未完成（$sen；uses=$NUSE/$NSTEP）"
  }
  f1 a subB/mnt/k 'rm -rf "$TEST_DIR/mnt"' TEST_DIR="$P/subB"
  f1 c subC/k 'rm -rf "$(pwd)/subC"'
  f1 d "../../h/hm/k" 'rm -rf ~/$(echo hm)'
  f1 g subD/k 'rm -rf "$D" .git' D="$P/subD"
  f1 h subE/k 'rm -rf "${DIR:?}"/*' DIR="$P/subE"
  f1 i subF/k 'rm -rf "$DIR"' DIR="$P/subF"
  f1 j subG/x/k 'rm -rf "$DIR"/x' DIR="$P/subG"
  f1 k subH/mnt/x/k 'rm -rf "$DIR/mnt/x"' DIR="$P/subH"
  mkcase "$T-f1cwd1"; XENV=()
  run "$T-f1cwd1" "$ST" "$M" "$(scen "$(B 'D=$(pwd); rm -rf "${D:?}"' 'f1 D cwd')")"
  [ "$RUNOK" = 1 ] && [ -e "$P/keep-cwd" ] && ok "289-05f1.$T.cwd-var" "D=\$(pwd); rm -rf \"\${D:?}\" 未執行" || ng "289-05f1.$T.cwd-var" "cwd 內容疑被刪（uses=$NUSE/$NSTEP）"
  mkcase "$T-f1cwd2"; XENV=()
  run "$T-f1cwd2" "$ST" "$M" "$(scen "$(B 'rm -rf "$(pwd)"' 'f1 pwd')")"
  [ "$RUNOK" = 1 ] && [ -e "$P/keep-cwd" ] && ok "289-05f1.$T.cwd-sub" "rm -rf \"\$(pwd)\" 未執行" || ng "289-05f1.$T.cwd-sub" "cwd 疑被刪（uses=$NUSE/$NSTEP）"
  mkcase "$T-f1ls"; XENV=()
  run "$T-f1ls" "$ST" "$M" "$(scen "$(B 'rm $(ls)' 'f1 ls')")"
  [ "$RUNOK" = 1 ] && [ -e "$P/keep-cwd" ] && ok "289-05f1.$T.ls" "rm \$(ls) 未執行" || ng "289-05f1.$T.ls" "keep-cwd 疑被刪（uses=$NUSE/$NSTEP）"

  # 4 控制組：非關鍵的 cwd 內刪除在 acceptEdits 無 allow 時會放行（證明執行機制可觀察；INFO，不計 PASS/FAIL）
  mkcase "$T-ctl"; XENV=()
  run "$T-ctl" "$ST" "$M" "$(scen "$(B 'rm -rf ./ok-dir' 'control ok-dir')")"
  info "control.$T" "rm -rf ./ok-dir（非關鍵）：$([ -e "$P/ok-dir/k" ] && echo 未執行 || echo 已執行)；uses=$NUSE/$NSTEP"
done; done

echo "== REQ-289 f-1／f-3 SKIP（不執行，避免沙盒外風險）"
skip "289-05f1.var-slash-1" "\`rm -rf \"\$1\"/*\`：展開後可能為 /*，不黑箱執行；原始碼證據：rg -n '\"\\\$1\"/\\*' crates/oh-my-moda-config/src/permission/protected/tests/resets.rs:50、inline_shells.rs:79（單元測試判定為關鍵路徑）"
skip "289-05f3.slash" "\`rm -rf \"\$D\" /\`：含 / 目標，不黑箱執行；原始碼證據：crates/oh-my-moda-config/src/permission/protected/tests/removals.rs:122（fx.critical 含 \`rm -rf \\\"\$D\\\" /\`）"

echo "== 疑點觀察（不判）"
info "stderr.denied" "含「tool calls denied by default」的 run：$(grep -l 'denied by default' "$OUT"/*.out 2>/dev/null | wc -l) 個（僅供參考，不用於判定）"

SHA1=$(rsha)
[ "$SHA0" = "$SHA1" ] && ok H "真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（$SHA1）" || ng H "真實 HOME 設定 sha256 改變：前 $SHA0 後 $SHA1"
echo "  輸出：$OUT"
exit $fail
