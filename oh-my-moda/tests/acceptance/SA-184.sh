#!/usr/bin/env bash
# 驗收腳本 SA-184（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-184-ommd-naming.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd> [部署修訂，預設取執行檔版號的 hash／tag]
# 文件檢查（AC-07、AC-26）取自部署修訂的 README.md 與 docs/（git archive），不取工作樹。
# 執行環境：須於獨立網路命名空間執行（例 bwrap --unshare-net），AC-19 才能在 127.0.0.1:4000 放 stub。
#           4000 已被佔用時，AC-19 的 4000 子項略過（環境限制，於輸出說明）。
# 金鑰：全部為 *184 字樣的假值；每個 ommd 呼叫以 env -i 清空環境；不讀取、不印出真實金鑰。
# stub、PTY 驅動、紀錄查詢都由本腳本在沙盒內產生（$SB/SA-184-w）。
set -u
# stub 清理：腳本結束（正常、失敗、逾時、被中斷）時依記下的 PID 終止本腳本啟動的 stub；只終止仍是本 shell 子行程者（避免 PID 重用）。
QA_PIDS=()
qa_stop_stubs() { local p; for p in ${QA_PIDS[@]+"${QA_PIDS[@]}"}; do [ "$(ps -o ppid= -p "$p" 2>/dev/null | tr -d ' ')" = "$$" ] && kill "$p" 2>/dev/null; done; }
trap qa_stop_stubs EXIT
trap 'exit 130' INT; trap 'exit 143' TERM; trap 'exit 129' HUP
SB=${1:?沙盒路徑}; BIN=${2:-ommd}
cd "$SB" || exit 2
ulimit -f 20480
W="$SB/SA-184-w"; rm -rf "$W"; mkdir -p "$W/cwd"
export HOME="$SB/SA-184-home"; rm -rf "$HOME"; mkdir -p "$HOME"
# 未指定修訂時取受測執行檔版號內的部署 hash（<版號>-main.g<hash>）或 rc／正式版 tag；不可固定在舊修訂（檔頭：文件取自部署修訂）
ver=$(env -i PATH="$PATH" HOME="$HOME" timeout 20 "$BIN" --version </dev/null 2>/dev/null | head -1)
dhash=$(sed -nE 's/.*-main\.g([0-9a-f]{7,40}).*/\1/p' <<<"$ver")
dsem=$(grep -oE '[0-9]+\.[0-9]+\.[0-9]+(-rc\.[0-9]+)?' <<<"$ver" | head -1)
REV=${3:-${dhash:-v$dsem}}
DOC="$SB/SA-184-doc"; rm -rf "$DOC"; mkdir -p "$DOC"
echo "INFO 0 文件取自修訂 $REV"
git -C "$SB" archive "$REV" README.md docs | tar -x -C "$DOC" || { echo "FAIL 0 無法取出文件 $REV"; exit 1; }
BINP=$(command -v "$BIN") || { echo "FAIL 0 找不到執行檔 $BIN"; exit 1; }
fail=0

# ---------- 產生的輔助檔 ----------
cat >"$W/stub.py" <<'PY'
import json, sys
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler

# argv: 埠 紀錄檔 [模型清單，逗號分隔] [工具輸入 JSON 檔（有則第一次請求回 bash tool_use）]
PORT = int(sys.argv[1])
LOG = sys.argv[2]
MODELS = (sys.argv[3] if len(sys.argv) > 3 and sys.argv[3] else "stub-model").split(",")
MODEL = MODELS[0]
TOOL_INPUT = sys.argv[4] if len(sys.argv) > 4 else ""


def sse_text(text):
    ev = [
        ("message_start", {"type": "message_start", "message": {"id": "msg_1", "type": "message", "role": "assistant", "model": MODEL, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}}}),
        ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
        ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": text}}),
        ("content_block_stop", {"type": "content_block_stop", "index": 0}),
        ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
        ("message_stop", {"type": "message_stop"}),
    ]
    return "".join(f"event: {e}\ndata: {json.dumps(d)}\n\n" for e, d in ev).encode()


def sse_tool(inp):
    ev = [
        ("message_start", {"type": "message_start", "message": {"id": "msg_2", "type": "message", "role": "assistant", "model": MODEL, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}}}),
        ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "tool_use", "id": "toolu_1", "name": "bash", "input": {}}}),
        ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "input_json_delta", "partial_json": json.dumps(inp)}}),
        ("content_block_stop", {"type": "content_block_stop", "index": 0}),
        ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "tool_use", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
        ("message_stop", {"type": "message_stop"}),
    ]
    return "".join(f"event: {e}\ndata: {json.dumps(d)}\n\n" for e, d in ev).encode()


class H(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *a):
        pass

    def _rec(self, body):
        rec = {"method": self.command, "path": self.path,
               "headers": {k.lower(): v for k, v in self.headers.items()},
               "body": body}
        with open(LOG, "a", encoding="utf-8") as f:
            f.write(json.dumps(rec, ensure_ascii=False) + "\n")

    def _send(self, code, ctype, data):
        self.send_response(code)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Connection", "close")
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        self._rec("")
        data = [{"id": m, "type": "model", "display_name": m, "created_at": "2026-01-01T00:00:00Z"} for m in MODELS]
        body = json.dumps({"data": data, "has_more": False, "first_id": MODELS[0], "last_id": MODELS[-1]}).encode()
        self._send(200, "application/json", body)

    def do_POST(self):
        n = int(self.headers.get("Content-Length") or 0)
        raw = self.rfile.read(n).decode("utf-8", "replace")
        self._rec(raw)
        if self.path.endswith("/chat/completions"):
            body = json.dumps({"id": "cc_1", "object": "chat.completion", "created": 0, "model": MODEL, "choices": [{"index": 0, "message": {"role": "assistant", "content": "STUB-OK"}, "finish_reason": "stop"}], "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}}).encode()
            self._send(200, "application/json", body)
            return
        try:
            stream = bool(json.loads(raw).get("stream"))
        except Exception:
            stream = False
        if TOOL_INPUT and '"tool_result"' not in raw:
            with open(TOOL_INPUT, encoding="utf-8") as f:
                inp = json.load(f)
            self._send(200, "text/event-stream", sse_tool(inp))
            return
        if stream:
            self._send(200, "text/event-stream", sse_text("STUB-OK"))
        else:
            body = json.dumps({"id": "msg_1", "type": "message", "role": "assistant", "model": MODEL, "content": [{"type": "text", "text": "STUB-OK"}], "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}}).encode()
            self._send(200, "application/json", body)


ThreadingHTTPServer(("127.0.0.1", PORT), H).serve_forever()
PY

cat >"$W/pty_drive.py" <<'PY'
import fcntl, json, os, pty, re, select, struct, sys, termios, time

# 用法：python3 -I pty_drive.py <設定 JSON>；步驟：["wait", 正規式, 秒]、["send", 文字]、["sleep", 秒]、["exit", 秒]
# 輸出一行 JSON：{"ok": 全部步驟完成, "failed": 失敗步驟序號, "alive": 步驟結束時子行程仍在, "exit": 結束碼}
cfg = json.load(open(sys.argv[1], encoding="utf-8"))
buf = bytearray()
pos = 0
pid, fd = pty.fork()
if pid == 0:
    os.chdir(cfg["cwd"])
    os.execvpe(cfg["argv"][0], cfg["argv"], cfg["env"])
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0))
status = None
dead = False


def pump(t):
    global dead
    end = time.time() + t
    while True:
        left = end - time.time()
        if left <= 0:
            return
        try:
            r, _, _ = select.select([fd], [], [], min(left, 0.2))
        except (OSError, ValueError):
            return
        if r:
            try:
                chunk = os.read(fd, 65536)
            except OSError:
                dead = True
                return
            if not chunk:
                dead = True
                return
            if b"\x1b[6n" in chunk:
                os.write(fd, b"\x1b[40;1R")
            buf.extend(chunk)


def reap():
    global status
    if status is None:
        try:
            p, st = os.waitpid(pid, os.WNOHANG)
            if p:
                status = st
        except ChildProcessError:
            status = 0


failed = None
for i, step in enumerate(cfg["steps"]):
    kind, ok = step[0], True
    if kind == "wait":
        rx, end = re.compile(step[1]), time.time() + step[2]
        ok = False
        while time.time() < end:
            m = rx.search(buf.decode("utf-8", "replace"), pos)
            if m:
                pos, ok = m.end(), True
                break
            if dead:
                break
            pump(0.2)
            reap()
    elif kind == "send":
        try:
            os.write(fd, step[1].encode("utf-8"))
        except OSError:
            ok = False
    elif kind == "sleep":
        pump(step[1])
    elif kind == "exit":
        end = time.time() + step[1]
        # 讀到 EOF（子行程關閉終端）不代表行程已結束：繼續等到 waitpid 回收或逾時，否則會把正常結束誤判成仍在執行
        while time.time() < end and status is None:
            if dead:
                time.sleep(0.1)
            else:
                pump(0.2)
            reap()
        reap()
        ok = status is not None
    if not ok:
        failed = i
        break
pump(0.5)
reap()
was_alive = status is None
if status is None:
    try:
        os.kill(pid, 9)
    except OSError:
        pass
    time.sleep(0.2)
    reap()
ex = os.waitstatus_to_exitcode(status) if status is not None else None
with open(cfg["log"], "wb") as f:
    f.write(bytes(buf))
print(json.dumps({"ok": failed is None, "failed": failed, "alive": was_alive, "exit": ex}))
PY

cat >"$W/logq.py" <<'PY'
import json, sys
# logq.py <指令> <檔案> [參數]：count｜hascred KEY｜post_models｜wire｜authjson
cmd, path = sys.argv[1], sys.argv[2]
recs = []
try:
    with open(path, encoding="utf-8") as f:
        recs = [json.loads(line) for line in f if line.strip()]
except FileNotFoundError:
    pass
if cmd == "count":
    print(len(recs))
elif cmd == "hascred":
    n = 0
    for r in recs:
        h = r["headers"]
        if (h.get("x-api-key") or h.get("authorization", "").replace("Bearer ", "")) == sys.argv[3]:
            n += 1
    print(n)
elif cmd == "post_models":
    out = []
    for r in recs:
        if r["method"] == "POST":
            try:
                out.append(str(json.loads(r["body"]).get("model", "")))
            except Exception:
                out.append("?")
    print(",".join(out))
elif cmd == "wire":
    ok = any(r["method"] == "POST" and r["headers"].get("anthropic-version") == "2023-06-01" and "x-api-key" in r["headers"] for r in recs)
    print("ok" if ok else "no")
elif cmd == "authjson":
    d = json.load(open(path, encoding="utf-8"))
    print(str(d.get("loggedIn")).lower(), d.get("source"))
PY

cat >"$W/mkcfg.py" <<'PY'
import json, os, sys
# mkcfg.py <輸出> <家目錄> <紀錄檔> <步驟 JSON> <K=V…> -- <命令列…>
out, home, log, steps = sys.argv[1:5]
rest = sys.argv[5:]
i = rest.index("--")
env = {"PATH": os.environ["PATH"], "HOME": home, "TERM": "xterm-256color", "SHELL": "/bin/bash", "LANG": "C.UTF-8"}
for kv in rest[:i]:
    k, v = kv.split("=", 1)
    env[k] = v
json.dump({"argv": rest[i + 1:], "env": env, "cwd": home, "log": log, "steps": json.loads(steps)}, open(out, "w", encoding="utf-8"))
PY

# ---------- stub 與埠 ----------
PB=$(python3 -I -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
P1=$PB; P2=$((PB + 1)); P3=$((PB + 2)); P5=$((PB + 3))
U1="http://127.0.0.1:$P1"; U2="http://127.0.0.1:$P2"; U3="http://127.0.0.1:$P3"; U5="http://127.0.0.1:$P5"
MODELS="stub-model,OPUS-X184,SONNET-X184,HAIKU-X184"
L1="$W/s1.log"; L2="$W/s2.log"; L3="$W/s3.log"; L5="$W/s5.log"; L4="$W/s4000.log"
A="ANTHKEY-A184"; AT="ANTHTOK-AT184"; M="MODAKEY-M184"; O="OMMDKEY-O184"; T="OMMDTOK-T184"
K="SETKEY-K184"; K2="OLDCLAUDE-K184"; E="EXPLKEY-E184"; P="PROJKEY-P184"; T2="SETUPTOK-T2184"

cat >"$W/mktool.py" <<'PY'
import json, sys
# mktool.py <輸出 JSON> <env 輸出檔>：產生 bash 工具輸入（env -0 轉成逐行後寫檔）
cmd = "env -0 | tr '\\0' '\\n' > " + sys.argv[2]
json.dump({"command": cmd, "description": "dump env"}, open(sys.argv[1], "w", encoding="utf-8"))
PY
python3 -I "$W/mktool.py" "$W/tool17a.json" "$W/env17a.txt"
python3 -I "$W/mktool.py" "$W/tool17b.json" "$W/env17b.txt"

python3 -I "$W/stub.py" "$P1" "$L1" "$MODELS" >/dev/null 2>&1 &
QA_PIDS+=($!)
python3 -I "$W/stub.py" "$P2" "$L2" "$MODELS" >/dev/null 2>&1 &
QA_PIDS+=($!)
python3 -I "$W/stub.py" "$P3" "$L3" "$MODELS" "$W/tool17a.json" >/dev/null 2>&1 &
QA_PIDS+=($!)
python3 -I "$W/stub.py" "$P5" "$L5" "$MODELS" "$W/tool17b.json" >/dev/null 2>&1 &
QA_PIDS+=($!)
HAVE4000=0
if python3 -I -c 'import socket,sys; s=socket.socket(); s.bind(("127.0.0.1",4000))' 2>/dev/null; then
  python3 -I "$W/stub.py" 4000 "$L4" "$MODELS" >/dev/null 2>&1 &
  QA_PIDS+=($!)
  HAVE4000=1
fi
for p in "$P1" "$P2" "$P3" "$P5" $([ "$HAVE4000" = 1 ] && echo 4000); do
  for _ in $(seq 1 50); do python3 -I -c "import socket,sys; socket.create_connection(('127.0.0.1',int(sys.argv[1])),1).close()" "$p" 2>/dev/null && break; sleep 0.1; done
done

# ---------- 小工具 ----------
RC=0; OUT=""; ERR=""; PTYRES=""
lq(){ python3 -I "$W/logq.py" "$@"; }
clearlogs(){ : >"$L1"; : >"$L2"; : >"$L3"; : >"$L5"; [ "$HAVE4000" = 1 ] && : >"$L4"; return 0; }
fresh(){ rm -rf "$W/home-$1"; mkdir -p "$W/home-$1"; echo "$W/home-$1"; }
wset(){ mkdir -p "$(dirname "$1")"; printf '%s\n' "$2" >"$1"; }
# go <標籤> <家目錄> [K=V…] -- <ommd 參數…>；結果：RC、OUT、ERR
go(){
  local tag=$1 h=$2; shift 2
  local ev=(); while [ "$1" != "--" ]; do ev+=("$1"); shift; done; shift
  OUT="$W/$tag.out"; ERR="$W/$tag.err"
  ( cd "${CWD:-$W/cwd}" && env -i PATH="$PATH" HOME="$h" LANG=C.UTF-8 "${ev[@]}" timeout 40 "$BINP" "$@" </dev/null >"$OUT" 2>"$ERR" ); RC=$?
}
# ptyrun <標籤> <家目錄> <步驟 JSON> [K=V…] -- <命令列…>；結果：PTYRES（JSON）、SCREEN
ptyrun(){
  local tag=$1 h=$2 st=$3; shift 3
  SCREEN="$W/$tag.screen"
  python3 -I "$W/mkcfg.py" "$W/$tag.pty.json" "$h" "$SCREEN" "$st" "$@"
  PTYRES=$(timeout 150 python3 -I "$W/pty_drive.py" "$W/$tag.pty.json" 2>"$W/$tag.pty.err")
}
pj(){ python3 -I -c 'import json,sys; print(json.loads(sys.argv[1]).get(sys.argv[2]))' "$PTYRES" "$1"; }

# ---------- 結果彙整 ----------
ac=0; acfail=0; acdet=""; acskip=""
begin(){ ac=$1; acfail=0; acdet=""; acskip=""; }
chk(){ if [ "$1" = 0 ]; then acdet="$acdet [ok:$2]"; else acdet="$acdet [NG:$2]"; acfail=1; fi; }
end(){
  if [ -n "$acskip" ]; then echo "SKIP $ac $acskip"; return; fi
  if [ "$acfail" = 0 ]; then echo "PASS $ac$acdet"; else echo "FAIL $ac$acdet"; fail=1; fi
}
skipac(){ acskip="$1"; }

# ================= AC-01：新名與舊名後備 =================
begin 1
h=$(fresh ac01a); clearlogs; go ac01a "$h" OMMD_BASE_URL="$U1" OMMD_API_KEY="$O" OMMD_MODEL=stub-model -- -p hi
[ "$RC" = 0 ]; chk $? "OMMD_BASE_URL rc=0"
[ "$(lq hascred "$L1" "$O")" -gt 0 ]; chk $? "OMMD_BASE_URL 請求到 stub"
h=$(fresh ac01b); clearlogs; go ac01b "$h" ANTHROPIC_BASE_URL="$U1" OMMD_API_KEY="$O" OMMD_MODEL=stub-model -- -p hi
[ "$RC" = 0 ] && [ "$(lq hascred "$L1" "$O")" -gt 0 ]; chk $? "ANTHROPIC_BASE_URL 後備生效"
[ "$(grep -c '偵測到舊版' "$ERR")" = 1 ]; chk $? "舊名棄用警告恰一次"
h=$(fresh ac01c); clearlogs; go ac01c "$h" OMMD_BASE_URL="$U2" ANTHROPIC_BASE_URL="$U1" OMMD_API_KEY="$O" OMMD_MODEL=stub-model -- -p hi
[ "$(lq count "$L2")" -gt 0 ] && [ "$(lq count "$L1")" = 0 ]; chk $? "新舊同設以 OMMD_BASE_URL 為準"
end

# ================= AC-02：OMMD_AUTH_TOKEN 與 model.api_key 優先序 =================
begin 2
h=$(fresh ac02a); clearlogs; go ac02a "$h" OMMD_AUTH_TOKEN="$T" OMMD_BASE_URL="$U1" OMMD_MODEL=stub-model -- -p hi
[ "$(lq hascred "$L1" "$T")" -gt 0 ]; chk $? "OMMD_AUTH_TOKEN 帶到請求"
h=$(fresh ac02b); wset "$h/.ommd/settings.json" "{\"model\":{\"name\":\"stub-model\",\"endpoint\":\"$U1\",\"api_key\":\"$K\"}}"
clearlogs; go ac02b "$h" OMMD_API_KEY="$O" -- -p hi
[ "$(lq hascred "$L1" "$K")" -gt 0 ] && [ "$(lq hascred "$L1" "$O")" = 0 ]; chk $? "model.api_key 優先於 OMMD_API_KEY"
end

# ================= AC-03：別名表 OMMD_DEFAULT_* 與舊名後備 =================
begin 3
for f in opus sonnet haiku; do
  F=$(echo "$f" | tr a-z A-Z)
  h=$(fresh "ac03-$f"); wset "$h/.ommd/settings.json" "{\"model\":\"$f\"}"; clearlogs
  go "ac03-$f" "$h" OMMD_BASE_URL="$U1" OMMD_API_KEY="$O" OMMD_MODEL=stub-model "OMMD_DEFAULT_${F}_MODEL=${F}-X184" -- -p hi
  [ "$(lq post_models "$L1")" = "${F}-X184" ]; chk $? "OMMD_DEFAULT_${F}_MODEL 覆寫 $f"
done
h=$(fresh ac03-old); wset "$h/.ommd/settings.json" '{"model":"sonnet"}'; clearlogs
go ac03-old "$h" OMMD_BASE_URL="$U1" OMMD_API_KEY="$O" OMMD_MODEL=stub-model ANTHROPIC_DEFAULT_SONNET_MODEL=SONNET-X184 -- -p hi
[ "$(lq post_models "$L1")" = "SONNET-X184" ] && [ "$(grep -c '偵測到舊版' "$ERR")" -ge 1 ]; chk $? "舊名 ANTHROPIC_DEFAULT_SONNET_MODEL 後備並警告"
end

# ================= AC-04：user 層 ~/.ommd 優先、OMMD_SETTINGS_FILE 最高 =================
begin 4
h=$(fresh ac04a)
wset "$h/.ommd/settings.json" "{\"model\":{\"name\":\"stub-model\",\"endpoint\":\"$U1\",\"api_key\":\"$K\"}}"
wset "$h/.claude/settings.json" "{\"model\":{\"name\":\"stub-model\",\"endpoint\":\"$U2\",\"api_key\":\"$K2\"}}"
clearlogs; go ac04a "$h" -- -p hi
[ "$(lq hascred "$L1" "$K")" -gt 0 ] && [ "$(lq count "$L2")" = 0 ]; chk $? "~/.ommd 優先於 ~/.claude (s1 K=$(lq hascred "$L1" "$K") s1n=$(lq count "$L1") s2n=$(lq count "$L2") rc=$RC)"
h=$(fresh ac04b)
wset "$h/.ommd/settings.json" "{\"model\":{\"name\":\"stub-model\",\"endpoint\":\"$U1\",\"api_key\":\"$K\"}}"
wset "$h/exp.json" "{\"model\":{\"name\":\"stub-model\",\"endpoint\":\"$U2\",\"api_key\":\"$E\"}}"
clearlogs; go ac04b "$h" OMMD_SETTINGS_FILE="$h/exp.json" -- -p hi
[ "$(lq hascred "$L2" "$E")" -gt 0 ] && [ "$(lq count "$L1")" = 0 ]; chk $? "OMMD_SETTINGS_FILE 顯式路徑最高優先"
h=$(fresh ac04c)
wset "$h/.ommd/settings.json" "{\"model\":{\"name\":\"stub-model\",\"endpoint\":\"$U1\",\"api_key\":\"$K\"}}"
wset "$h/exp.json" "{\"model\":{\"name\":\"stub-model\",\"endpoint\":\"$U2\",\"api_key\":\"$E\"}}"
clearlogs; go ac04c "$h" OMD_SETTINGS_FILE="$h/exp.json" -- -p hi
[ "$(lq hascred "$L2" "$E")" -gt 0 ] && [ "$(grep -c '偵測到舊版' "$ERR")" -ge 1 ]; chk $? "舊 OMD_SETTINGS_FILE 後備＋警告"
h=$(fresh ac04d); proj="$W/proj-04d"; rm -rf "$proj"; mkdir -p "$proj"
wset "$proj/ommd.json" "{\"model\":{\"name\":\"stub-model\",\"endpoint\":\"$U1\",\"api_key\":\"$P\"}}"
clearlogs; CWD="$proj" go ac04d "$h" -- --trust-workspace -p hi
[ "$(lq hascred "$L1" "$P")" -gt 0 ]; chk $? "project ./ommd.json 維持讀取"
end

# ================= AC-05：--help 與無金鑰錯誤訊息不含 ANTHROPIC_ =================
begin 5
h=$(fresh ac05a); go ac05a "$h" -- --help
! grep -q 'ANTHROPIC_' "$OUT" "$ERR"; chk $? "--help 不含 ANTHROPIC_"
h=$(fresh ac05b); clearlogs; go ac05b "$h" OMMD_BASE_URL="$U1" OMMD_MODEL=stub-model -- -p hi
grep -q 'no API key configured' "$ERR" && ! grep -q 'ANTHROPIC_' "$ERR"; chk $? "no API key 訊息存在且不含 ANTHROPIC_"
end

# ================= AC-06：wire 協議標頭不變 =================
begin 6
h=$(fresh ac06); clearlogs; go ac06 "$h" OMMD_BASE_URL="$U1" OMMD_API_KEY="$O" OMMD_MODEL=stub-model -- -p hi
[ "$(lq wire "$L1")" = ok ]; chk $? "POST 帶 anthropic-version 2023-06-01 與 x-api-key"
end

# ================= AC-07：文件 ANTHROPIC_ 僅見於棄用說明 =================
begin 7
hits=$(grep -rn 'ANTHROPIC_' "$DOC/README.md" "$DOC/docs" 2>/dev/null | grep -v -E '相容|棄用|後備|deprecat|legacy|舊名|舊版' || true)
n=$(printf '%s' "$hits" | grep -c . || true)
[ "$n" = 0 ]; chk $? "README／docs 中非棄用段落的 ANTHROPIC_ 命中數=$n"
end

# ================= AC-08：OMD_* 舊名後備與一次性警告 =================
begin 8
h=$(fresh ac08a); clearlogs; go ac08a "$h" OMMD_BASE_URL="$U1" OMMD_API_KEY="$O" OMMD_MODEL=stub-model OMD_MAX_ITERATIONS=5 -- -p hi
[ "$RC" = 0 ] && [ "$(lq hascred "$L1" "$O")" -gt 0 ]; chk $? "OMD_MAX_ITERATIONS 後備 rc=0 且請求送出"
[ "$(grep -c '偵測到舊版' "$ERR")" = 1 ]; chk $? "OMD_* 警告恰一次"
! grep -q -F -- "$O" "$ERR"; chk $? "警告不含金鑰值"
h=$(fresh ac08b); wset "$h/exp.json" "{\"model\":{\"name\":\"stub-model\",\"endpoint\":\"$U1\",\"api_key\":\"$E\"}}"
clearlogs; go ac08b "$h" OMD_SETTINGS_FILE="$h/exp.json" -- -p hi
[ "$(lq hascred "$L1" "$E")" -gt 0 ]; chk $? "OMD_SETTINGS_FILE 後備生效"
end

# ================= AC-09：ANTHROPIC_* 金鑰不得送往非 Anthropic 端點 =================
begin 9
ign(){ # 標籤 家目錄 K=V…：rc=1、stub 無 A 請求、「已忽略」提示恰一行、不含金鑰
  local tag=$1 h=$2; shift 2
  clearlogs; go "$tag" "$h" "$@" -- -p hi
  [ "$RC" = 1 ]; chk $? "$tag rc=1"
  [ "$(lq hascred "$L1" "$A")" = 0 ]; chk $? "$tag stub 無帶 A 的請求"
  [ "$(grep -c '已忽略' "$ERR")" = 1 ]; chk $? "$tag 提示恰一行"
  grep '已忽略' "$ERR" | grep -q 'ANTHROPIC_' && grep '已忽略' "$ERR" | grep -q '127.0.0.1'; chk $? "$tag 提示含變數名與主機"
  ! grep -q -F -- "$A" "$OUT" "$ERR"; chk $? "$tag 輸出不含金鑰"
}
ign 9a "$(fresh 9a)" OMMD_BASE_URL="$U1" ANTHROPIC_API_KEY="$A" OMMD_MODEL=stub-model
ign 9b "$(fresh 9b)" OMMD_BASE_URL="$U1" ANTHROPIC_AUTH_TOKEN="$A" OMMD_MODEL=stub-model
ign 9c "$(fresh 9c)" OMMD_BASE_URL="$U1" ANTHROPIC_API_KEY="$A" ANTHROPIC_AUTH_TOKEN="$A" OMMD_MODEL=stub-model
h=$(fresh 9d); wset "$h/.ommd/settings.json" "{\"model\":{\"name\":\"stub-model\",\"endpoint\":\"$U1\"}}"
ign 9d "$h" ANTHROPIC_API_KEY="$A"
end

# ================= AC-10：MODA_API_KEY 優先於被忽略的 ANTHROPIC_API_KEY（一次性提示）；互動與子代理 =================
begin 10
h=$(fresh ac10a); clearlogs
go ac10a "$h" OMMD_BASE_URL="$U1" ANTHROPIC_API_KEY="$A" MODA_API_KEY="$M" OMMD_MODEL=stub-model -- -p hi
[ "$RC" = 0 ] && [ "$(lq hascred "$L1" "$M")" -gt 0 ]; chk $? "-p 送出 MODA_API_KEY"
[ "$(lq hascred "$L1" "$A")" = 0 ] && ! grep -q -F -- "$A" "$OUT" "$ERR"; chk $? "-p 不含 A"
[ "$(grep -c '已忽略' "$ERR")" = 1 ]; chk $? "-p 提示一次"
h=$(fresh ac10b); clearlogs
ptyrun ac10b "$h" '[["wait","[>❯] ",40],["send","hi\r"],["wait","STUB-OK",40],["sleep",1]]' OMMD_BASE_URL="$U1" ANTHROPIC_API_KEY="$A" MODA_API_KEY="$M" OMMD_MODEL=stub-model -- "$BINP" --trust-workspace
[ "$(pj ok)" = True ]; chk $? "互動送出完成"
[ "$(lq hascred "$L1" "$M")" -gt 0 ] && [ "$(lq hascred "$L1" "$A")" = 0 ]; chk $? "互動 stub 收到 M 且無 A"
[ "$(grep -c '已忽略' "$SCREEN")" = 1 ]; chk $? "互動提示一次"
h=$(fresh ac10c); clearlogs
go ac10c "$h" OMMD_BASE_URL="$U1" ANTHROPIC_API_KEY="$A" MODA_API_KEY="$M" OMMD_MODEL=stub-model -- agent-prompt general-purpose hi
[ "$(lq hascred "$L1" "$M")" -gt 0 ] && [ "$(lq hascred "$L1" "$A")" = 0 ] && ! grep -q -F -- "$A" "$OUT" "$ERR"; chk $? "子代理 agent-prompt 送 M 不送 A"
[ "$(grep -c '已忽略' "$ERR")" = 1 ]; chk $? "子代理提示一次"
end

# ================= AC-11：前面來源已有金鑰時不提示 =================
begin 11
h=$(fresh ac11a); clearlogs; go ac11a "$h" ANTHROPIC_BASE_URL="$U1" ANTHROPIC_AUTH_TOKEN="$AT" OMMD_API_KEY="$O" OMMD_MODEL=stub-model -- -p hi
[ "$(lq hascred "$L1" "$O")" -gt 0 ] && [ "$(lq hascred "$L1" "$AT")" = 0 ]; chk $? "ANTHROPIC_BASE_URL 端點下仍用 OMMD_API_KEY"
! grep -q '已忽略' "$ERR"; chk $? "無已忽略提示"
h=$(fresh ac11b); clearlogs; go ac11b "$h" OMMD_BASE_URL="$U1" ANTHROPIC_AUTH_TOKEN="$AT" OMMD_API_KEY="$O" OMMD_MODEL=stub-model -- -p hi
[ "$(lq hascred "$L1" "$O")" -gt 0 ] && [ "$(lq hascred "$L1" "$AT")" = 0 ]; chk $? "OMMD_BASE_URL 端點下仍用 OMMD_API_KEY"
! grep -q '已忽略' "$ERR"; chk $? "無已忽略提示（b）"
end

# ================= AC-12：ANTHROPIC_BASE_URL 時相容保留，auth status 顯示舊名 =================
begin 12
h=$(fresh ac12); clearlogs; go ac12 "$h" ANTHROPIC_BASE_URL="$U1" ANTHROPIC_API_KEY="$A" OMMD_MODEL=stub-model -- -p hi
[ "$(lq hascred "$L1" "$A")" -gt 0 ]; chk $? "stub 收到 A（相容保留）"
go ac12s "$h" ANTHROPIC_BASE_URL="$U1" ANTHROPIC_API_KEY="$A" -- auth status
[ "$(lq authjson "$OUT")" = "true env:ANTHROPIC_API_KEY" ]; chk $? "auth status source=env:ANTHROPIC_API_KEY"
end

# ================= AC-13：兩個端點都不得收到 ANTHROPIC_API_KEY =================
begin 13
h=$(fresh ac13); clearlogs; go ac13 "$h" ANTHROPIC_BASE_URL="$U1" OMMD_BASE_URL="$U2" ANTHROPIC_API_KEY="$A" OMMD_MODEL=stub-model -- -p hi
[ "$(lq hascred "$L1" "$A")" = 0 ] && [ "$(lq hascred "$L2" "$A")" = 0 ]; chk $? "stub1 與 stub2 均無 A"
! grep -q -F -- "$A" "$OUT" "$ERR"; chk $? "輸出不含 A"
end

# ================= AC-14：設定檔 env 區塊的 ANTHROPIC_API_KEY 規則 =================
begin 14
h=$(fresh ac14a); wset "$h/.claude/settings.json" "{\"env\":{\"ANTHROPIC_API_KEY\":\"$A\"}}"; clearlogs
go ac14a "$h" OMMD_BASE_URL="$U1" OMMD_MODEL=stub-model -- -p hi
[ "$(lq hascred "$L1" "$A")" = 0 ]; chk $? "OMMD_BASE_URL 端點時 ~/.claude env 的 A 未送出"
! grep -q -F -- "$A" "$OUT" "$ERR"; chk $? "輸出不含 A"
h=$(fresh ac14b); wset "$h/.claude/settings.json" "{\"env\":{\"ANTHROPIC_API_KEY\":\"$A\",\"ANTHROPIC_BASE_URL\":\"$U1\"}}"; clearlogs
go ac14b "$h" OMMD_MODEL=stub-model -- -p hi
[ "$(lq hascred "$L1" "$A")" -gt 0 ]; chk $? "ANTHROPIC_BASE_URL 寫在 ~/.claude env 時送出 A"
end

# ================= AC-15：Anthropic 端點判斷（黑箱：auth status 的 source） =================
begin 15
# 端點由 OMMD_BASE_URL 提供（非 ANTHROPIC_BASE_URL，否則條件 1 直接成立），金鑰只給 ANTHROPIC_API_KEY
for c in "https://api.anthropic.com|use" "https://API.ANTHROPIC.COM/v1|use" "http://api.anthropic.com|ignore" \
  "https://api.anthropic.com:8443|ignore" "https://api.anthropic.com.example.com|ignore" \
  "https://example.com/api.anthropic.com|ignore" "https://api.anthropic.com@example.com|ignore"; do
  url=${c%|*}; exp=${c##*|}; h=$(fresh ac15)
  go ac15 "$h" OMMD_BASE_URL="$url" ANTHROPIC_API_KEY="$A" -- auth status
  got=$(lq authjson "$OUT" 2>/dev/null || echo "parse-error")
  if [ "$exp" = use ]; then [ "$got" = "true env:ANTHROPIC_API_KEY" ]; else [ "$got" = "false None" ] || [ "$got" = "false none" ]; fi
  chk $? "$exp $url got=[$got]"
done
h=$(fresh ac15d); go ac15d "$h" ANTHROPIC_API_KEY="$A" -- auth status
got=$(lq authjson "$OUT" 2>/dev/null || echo "parse-error"); case "$got" in false*) : ;; *) false ;; esac; chk $? "內建預設端點忽略 got=[$got]"
end

# ================= AC-16：auth status／doctor 在 AC-09 環境 =================
begin 16
h=$(fresh ac16a); go ac16a "$h" ANTHROPIC_API_KEY="$A" OMMD_BASE_URL="$U1" -- auth status
[ "$RC" = 0 ] && [ "$(lq authjson "$OUT" 2>/dev/null | cut -d' ' -f1)" = false ]; chk $? "auth status loggedIn=false 且 stdout 為合法 JSON"
h=$(fresh ac16b); go ac16b "$h" ANTHROPIC_API_KEY="$A" OMMD_BASE_URL="$U1" -- doctor
! grep -q -F -- "$A" "$OUT" "$ERR"; chk $? "doctor 不顯示金鑰"
end

# ================= AC-17：子程序環境不含 ANTHROPIC_API_KEY／ANTHROPIC_AUTH_TOKEN =================
begin 17
h=$(fresh ac17a); clearlogs; rm -f "$W/env17a.txt"
go ac17a "$h" ANTHROPIC_BASE_URL="$U3" ANTHROPIC_API_KEY="$A" OMMD_MODEL=stub-model -- -p --permission-mode bypassPermissions "run it"
[ -s "$W/env17a.txt" ]; chk $? "AC-12 環境：Bash 工具已執行（env 輸出存在）"
! grep -q -E '^(ANTHROPIC_API_KEY|ANTHROPIC_AUTH_TOKEN)=' "$W/env17a.txt" 2>/dev/null; chk $? "AC-12 環境：子程序無 ANTHROPIC_API_KEY／AUTH_TOKEN"
h=$(fresh ac17b); clearlogs; rm -f "$W/env17b.txt"
go ac17b "$h" OMMD_BASE_URL="$U5" ANTHROPIC_API_KEY="$A" OMMD_API_KEY="$O" OMMD_MODEL=stub-model -- -p --permission-mode bypassPermissions "run it"
[ -s "$W/env17b.txt" ]; chk $? "AC-09 環境（另加 OMMD_API_KEY 讓請求送出）：Bash 工具已執行"
! grep -q -E '^(ANTHROPIC_API_KEY|ANTHROPIC_AUTH_TOKEN)=' "$W/env17b.txt" 2>/dev/null; chk $? "AC-09 環境：子程序無 ANTHROPIC_API_KEY／AUTH_TOKEN"
end

# ================= AC-18：單一判斷處（原始碼檢查，未黑箱） =================
begin 18
skipac "原始碼證據，未黑箱：rg -n 'ANTHROPIC_API_KEY|ANTHROPIC_AUTH_TOKEN' oh-my-moda/crates --glob '!*test*' 之判斷處；changelog／usage.md 以 AC-26 檢查"
end

# ================= AC-19：moda 專用金鑰遇 ANTHROPIC_BASE_URL 報錯、0 請求 =================
src19(){ # 標籤 家目錄 來源標籤 K=V…
  local tag=$1 h=$2 label=$3; shift 3
  clearlogs; [ "$HAVE4000" = 1 ] && : >"$L4"
  go "$tag" "$h" ANTHROPIC_BASE_URL="$U1" OMMD_MODEL=stub-model "$@" -- -p hi
  [ "$RC" = 1 ]; chk $? "$tag rc=1"
  [ ! -s "$OUT" ]; chk $? "$tag stdout 空白"
  [ "$(lq count "$L1")" = 0 ]; chk $? "$tag stub 0 請求"
  grep -q -F -- "$label" "$ERR"; chk $? "$tag 來源 $label"
  grep -q -F -- "127.0.0.1" "$ERR" && grep -q -F -- "OMMD_BASE_URL" "$ERR"; chk $? "$tag 含主機與 OMMD_BASE_URL"
  ! grep -q -F -- "$M" "$OUT" "$ERR"; chk $? "$tag 不含金鑰"
  if [ "$HAVE4000" = 1 ]; then [ "$(lq count "$L4")" = 0 ]; chk $? "$tag 4000 stub 0 請求"; else acdet="$acdet [note:4000 未佔用測試]"; fi
}
begin 19
src19 19a "$(fresh 19a)" "MODA_API_KEY" MODA_API_KEY="$M"
h=$(fresh 19b); wset "$h/.ommd/settings.json" "{\"providers\":{\"moda\":{\"apiKey\":\"$M\"}}}"; src19 19b "$h" "providers.moda.apiKey"
h=$(fresh 19c); printf '%s\n' "$M" | env -i PATH="$PATH" HOME="$h" timeout 20 "$BINP" auth login --provider moda >"$W/19c.login.out" 2>&1; chk $? "19c 憑證庫登入成功"
src19 19c "$h" "ommd auth login"
# REQ-079 FR-079-01：setup-token 先向 moda 端點驗證、成功才儲存 → 須指定本機 stub 端點，不可打本機預設端點
h=$(fresh 19d); clearlogs; printf '%s\n' "$M" | env -i PATH="$PATH" HOME="$h" OMMD_BASE_URL="$U2" timeout 20 "$BINP" setup-token >"$W/19d.token.out" 2>&1; chk $? "19d setup-token 成功"
[ "$(lq hascred "$L2" "$M")" -gt 0 ]; chk $? "19d setup-token 有向 stub 驗證"
src19 19d "$h" "ommd setup-token"
if [ "$HAVE4000" = 1 ]; then
  h=$(fresh 19ctl); clearlogs; go ac19ctl "$h" OMMD_BASE_URL="http://127.0.0.1:4000" OMMD_API_KEY="$O" OMMD_MODEL=stub-model -- -p hi
  [ "$(lq hascred "$L4" "$O")" -gt 0 ]; chk $? "4000 對照：OMMD_BASE_URL 指向 4000 時 stub 有收到請求"
fi
end

# ================= AC-20：~/.claude/settings.json env 改寫 ANTHROPIC_BASE_URL =================
begin 20
h=$(fresh ac20); wset "$h/.claude/settings.json" "{\"env\":{\"ANTHROPIC_BASE_URL\":\"$U1\"}}"; clearlogs
go ac20 "$h" MODA_API_KEY="$M" OMMD_MODEL=stub-model -- -p hi
[ "$RC" = 1 ] && [ "$(lq count "$L1")" = 0 ]; chk $? "rc=1 且 0 請求"
grep -q -F 'not sending' "$ERR" && ! grep -q -F -- "$M" "$ERR"; chk $? "錯誤訊息且不含 M"
end

# ================= AC-21：OMMD_BASE_URL／model.endpoint 指向同一端點時 MODA 金鑰正常送出 =================
begin 21
h=$(fresh ac21a); clearlogs; go ac21a "$h" OMMD_BASE_URL="$U1" ANTHROPIC_BASE_URL="$U1" MODA_API_KEY="$M" OMMD_MODEL=stub-model -- -p hi
[ "$RC" = 0 ] && [ "$(lq hascred "$L1" "$M")" -gt 0 ]; chk $? "OMMD_BASE_URL 同端點送出 M"
h=$(fresh ac21b); wset "$h/.ommd/settings.json" "{\"model\":{\"name\":\"stub-model\",\"endpoint\":\"$U1\",\"api_key\":\"\"}}"; clearlogs
go ac21b "$h" MODA_API_KEY="$M" -- -p hi
[ "$RC" = 0 ] && [ "$(lq hascred "$L1" "$M")" -gt 0 ]; chk $? "model.endpoint 指向同一端點送出 M"
end

# ================= AC-22：ANTHROPIC_BASE_URL 端點下 OMMD／model.api_key／A 的送出規則 =================
begin 22
h=$(fresh ac22a); clearlogs; go ac22a "$h" ANTHROPIC_BASE_URL="$U1" OMMD_API_KEY="$O" OMMD_MODEL=stub-model -- -p hi
[ "$(lq hascred "$L1" "$O")" -gt 0 ]; chk $? "OMMD_API_KEY 正常送出"
h=$(fresh ac22b); wset "$h/.ommd/settings.json" "{\"model\":{\"name\":\"stub-model\",\"endpoint\":\"\",\"api_key\":\"$K\"}}"; clearlogs
go ac22b "$h" ANTHROPIC_BASE_URL="$U1" -- -p hi
[ "$(lq hascred "$L1" "$K")" -gt 0 ]; chk $? "model.api_key 正常送出"
h=$(fresh ac22c); clearlogs; go ac22c "$h" ANTHROPIC_BASE_URL="$U1" MODA_API_KEY="$M" ANTHROPIC_API_KEY="$A" OMMD_MODEL=stub-model -- -p hi
[ "$RC" = 0 ] && [ "$(lq hascred "$L1" "$A")" -gt 0 ] && [ "$(lq hascred "$L1" "$M")" = 0 ] && ! grep -q -F -- "$M" "$OUT" "$ERR"; chk $? "MODA 與 ANTHROPIC 同設時送 A、不送 M、不報錯"
end

# ================= AC-23：憑證庫 M + ANTHROPIC_BASE_URL + ANTHROPIC_API_KEY → 報錯、不改用 A =================
begin 23
h=$(fresh ac23); printf '%s\n' "$M" | env -i PATH="$PATH" HOME="$h" timeout 20 "$BINP" auth login --provider moda >"$W/ac23.login.out" 2>&1; chk $? "憑證庫登入成功"
clearlogs; go ac23 "$h" ANTHROPIC_BASE_URL="$U1" ANTHROPIC_API_KEY="$A" OMMD_MODEL=stub-model -- -p hi
[ "$RC" = 1 ] && [ "$(lq count "$L1")" = 0 ]; chk $? "rc=1 且 0 請求（未改用 A）"
! grep -q -F -- "$A" "$OUT" "$ERR"; chk $? "輸出不含 A"
end

# ================= AC-24：--list-models、setup-token、auth status、doctor、互動啟動 =================
begin 24
h=$(fresh ac24); printf '%s\n' "$M" | env -i PATH="$PATH" HOME="$h" timeout 20 "$BINP" auth login --provider moda >"$W/ac24.login.out" 2>&1
cred="$h/.ommd/.credentials.json"; before=$(sha256sum "$cred" 2>/dev/null | cut -d' ' -f1)
clearlogs; go ac24a "$h" ANTHROPIC_BASE_URL="$U1" OMMD_MODEL=stub-model -- --list-models
[ "$RC" = 1 ] && [ "$(lq count "$L1")" = 0 ]; chk $? "--list-models rc=1 且 0 請求"
printf '%s\n' "$T2" | env -i PATH="$PATH" HOME="$h" ANTHROPIC_BASE_URL="$U1" timeout 20 "$BINP" setup-token >"$W/ac24b.out" 2>"$W/ac24b.err"; rc_st=$?
[ "$rc_st" = 1 ]; chk $? "setup-token rc=1"
after=$(sha256sum "$cred" 2>/dev/null | cut -d' ' -f1)
[ -n "$before" ] && [ "$before" = "$after" ]; chk $? "既有憑證檔 sha256 不變"
go ac24c "$h" ANTHROPIC_BASE_URL="$U1" -- auth status
[ "$RC" = 0 ]; chk $? "auth status rc=0"
go ac24d "$h" ANTHROPIC_BASE_URL="$U1" -- doctor
grep -q 'blocked' "$OUT" "$ERR"; chk $? "doctor 標示端點問題（blocked）"
ptyrun ac24e "$h" '[["wait","not sending|不送",30],["exit",20]]' ANTHROPIC_BASE_URL="$U1" OMMD_MODEL=stub-model -- "$BINP" --trust-workspace
[ "$(pj ok)" = True ] && [ "$(pj alive)" = False ]; chk $? "互動啟動顯示訊息並結束"
end

# ================= AC-25：互動中 /login 存入 M 後下一次送出報錯、會話仍在 =================
begin 25
h=$(fresh ac25); clearlogs
ptyrun ac25 "$h" '[["wait","[>❯] ",40],["send","hi\r"],["wait","STUB-OK",40],["wait","[>❯] ",20],["sleep",2],["send","/login\r"],["wait","選擇提供者",20],["send","1\r"],["wait","貼上|金鑰",20],["send","MODAKEY-M184\r"],["wait","已登入|登入取消|錯誤|Error",20],["send","hi\r"],["wait","not sending|不送",30],["sleep",2]]' ANTHROPIC_BASE_URL="$U1" ANTHROPIC_API_KEY="$A" OMMD_MODEL=stub-model -- "$BINP" --trust-workspace
[ "$(pj ok)" = True ]; chk $? "互動流程完成"
[ "$(lq hascred "$L1" "$A")" -gt 0 ]; chk $? "第一輪以 A 送出"
[ "$(lq hascred "$L1" "$M")" = 0 ]; chk $? "stub 未收到 M"
[ "$(pj alive)" = True ]; chk $? "會話仍在"
! grep -q -F -- "$M" "$SCREEN"; chk $? "畫面不含 M"
end

# ================= AC-26：changelog 與 usage.md 有 FR-184-09 行為變更與改法 =================
begin 26
cl="$DOC/docs/changelog.md"; us="$DOC/docs/usage.md"
grep -q 'OMMD_BASE_URL' "$cl" 2>/dev/null && grep -q 'OMMD_BASE_URL' "$us" 2>/dev/null; chk $? "changelog 與 usage.md 提及 OMMD_BASE_URL"
grep -q -E 'not sending|不送|moda 金鑰|moda API' "$cl" 2>/dev/null; chk $? "changelog 記錄 FR-184-09 行為變更"
grep -q -E 'not sending|不送|moda 金鑰|moda API' "$us" 2>/dev/null; chk $? "usage.md 記錄 FR-184-09 改法"
end

kill $(jobs -p) 2>/dev/null || true
exit $fail
