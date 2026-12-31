#!/usr/bin/env bash
# 驗收腳本 D-107（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md 第 420 行；sa012 port 競態修法驗收）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

export HOME="$SB/D-107-home"; mkdir -p "$HOME"
REPO=/home/ubuntu/Workspace/oh-my-moda/oh-my-moda
# D-390：API 錯誤的 subtype 改為 success。部署版含該 commit 才要求新值，之前的版本新舊都接受（is_error、結束碼照查）。
BUILD=$(OMMD_BASE_URL=http://127.0.0.1:1 timeout 60 "$BIN" doctor </dev/null 2>&1 | head -200 | sed -n 's/^Commit: \([0-9a-f]\{12,\}\).*/\1/p' | head -1)
if [ -n "$BUILD" ] && git -C "$REPO" merge-base --is-ancestor 1bb91b53e "$BUILD" 2>/dev/null; then export D390_SUBTYPES='success'; else export D390_SUBTYPES='success|error_during_execution'; fi
echo "INFO 部署版 commit=${BUILD:-未知}；API 錯誤接受的 subtype：$D390_SUBTYPES"

# 1 sa012_json_error_unreachable_endpoint 用 127.0.0.1:1（不綁定後釋放隨機 port），子程序設 CLAUDE_CODE_MAX_RETRIES=1
body=$(awk '/^fn sa012_json_error_unreachable_endpoint\(/{f=1} f{print} f&&/^}/{exit}' "$REPO/crates/oh-my-moda-cli/tests/it/sa012_output_format.rs")
if grep -q '"http://127.0.0.1:1"' <<<"$body" && grep -q '"CLAUDE_CODE_MAX_RETRIES", "1"' <<<"$body" && ! grep -q 'TcpListener' <<<"$body"; then
  ok 1 "sa012_output_format.rs：sa012_json_error_unreachable_endpoint 用 127.0.0.1:1，設 CLAUDE_CODE_MAX_RETRIES=1"
else
  ng 1 "sa012_output_format.rs：未見 127.0.0.1:1 或 CLAUDE_CODE_MAX_RETRIES=1"
fi

# 2 refused-port 測試使用 127.0.0.1:1，斷言保留
if rg -q -- '--remote-control-client.*127\.0\.0\.1:1' "$REPO/crates/oh-my-moda-cli/tests/it/remote_control_client.rs" \
  && rg -q 'Failed to connect to 127\.0\.0\.1:1' "$REPO/crates/oh-my-moda-cli/tests/it/remote_control_client.rs"; then
  ok 2 "refused-port 測試：使用 127.0.0.1:1，斷言保留（未放寬、未 #[ignore]）"
else
  ng 2 "refused-port 測試：未見 127.0.0.1:1 或斷言缺失"
fi

# 3 d123_update.rs：unreachable endpoint 用 127.0.0.1:1；TcpListener 只於需持有 listener 的 mock server
if rg -q '127\.0\.0\.1:1/latest' "$REPO/crates/oh-my-moda-cli/tests/it/d123_update.rs" && rg -q 'TcpListener::bind\("127\.0\.0\.1:0"\)' "$REPO/crates/oh-my-moda-cli/tests/it/d123_update.rs"; then
  ok 3 "d123_update.rs：unreachable endpoint 用 127.0.0.1:1，TcpListener 僅於需持有 listener 的 mock server"
else
  ng 3 "d123_update.rs：未見預期的 127.0.0.1:1/latest 或 TcpListener 寫法"
fi

# 4 d216_mode_row_api_error.rs l4_connection_failure 使用 port 1（不綁定隨機 port）
if rg -q 'sandbox\.start\(1,' "$REPO/crates/oh-my-moda-cli/tests/it/d216_mode_row_api_error.rs" && rg -q 'Port 1 永遠不會被' "$REPO/crates/oh-my-moda-cli/tests/it/d216_mode_row_api_error.rs"; then
  ok 4 "d216_mode_row_api_error.rs：l4_connection_failure 使用 port 1，避免綁定後釋放競態"
else
  ng 4 "d216_mode_row_api_error.rs：未見 sandbox.start(1) 或註解說明"
fi

# 5 hooks/src/http/tests.rs 使用 127.0.0.1:1
if rg -q '127\.0\.0\.1:1' "$REPO/crates/oh-my-moda-hooks/src/http/tests.rs"; then
  ok 5 "hooks/src/http/tests.rs：使用 127.0.0.1:1"
else
  ng 5 "hooks/src/http/tests.rs：未見 127.0.0.1:1"
fi

# 6 mcp/health/tests.rs 已用 127.0.0.1:1
if rg -q '127\.0\.0\.1:1/mcp' "$REPO/crates/oh-my-moda-cli/src/commands/mcp/health/tests.rs"; then
  ok 6 "mcp/health/tests.rs：已用 127.0.0.1:1"
else
  ng 6 "mcp/health/tests.rs：未見 127.0.0.1:1/mcp"
fi

# 7 plugin_url_test.rs 已用 127.0.0.1:1
if rg -q '127\.0\.0\.1:1/plugin.zip' "$REPO/crates/oh-my-moda-agent/tests/it/plugin_url_test.rs"; then
  ok 7 "plugin_url_test.rs：已用 127.0.0.1:1"
else
  ng 7 "plugin_url_test.rs：未見 127.0.0.1:1/plugin.zip"
fi

# 8 d242_key_endpoint/request_paths.rs：伺服器持有 listener，無競態
if rg -q 'TcpListener::bind' "$REPO/crates/oh-my-moda-cli/tests/it/d242_key_endpoint/request_paths.rs"; then
  ok 8 "d242_key_endpoint/request_paths.rs：伺服器持有 listener，無競態（未修改）"
else
  ng 8 "d242_key_endpoint/request_paths.rs：未見 TcpListener"
fi

# 9 CLAUDE_CODE_MAX_RETRIES=1 的實際行為（docs/usage.md「模型請求自動重試」：值＝重試次數；用盡後 -p 非零結束）。需受測執行檔，只連 127.0.0.1。
command -v "$BIN" >/dev/null || { skip 9 "找不到 $BIN"; exit $fail; }
W=$(mktemp -d "$(pwd)/acc-d107-XXXXXX") || exit 2
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
timeout 200 python3 -I - "$W" "$(command -v "$BIN")" <<'PY' || fail=1
import http.server, json, os, subprocess, sys, threading, time
W, BIN = sys.argv[1:3]
N = {}
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def send(self, code, obj):
        b = json.dumps(obj).encode(); self.send_response(code); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self.send(200, {"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0))
        tag = self.path.split("/")[1]; N[tag] = N.get(tag, 0) + 1
        self.send(500, {"type": "error", "error": {"type": "api_error", "message": "qa-500"}})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); threading.Thread(target=s.serve_forever, daemon=True).start()
bad = [0]
def run(tag, url, retries, t=60):
    home = "%s/%s" % (W, tag); os.makedirs(home + "/proj"); os.makedirs(home + "/tmp")
    env = {"PATH": "/usr/bin:/bin", "HOME": home, "LANG": "C.UTF-8", "OMMD_TMPDIR": home + "/tmp", "OMMD_API_KEY": "qa-fake-key", "OMMD_BASE_URL": url, "OMMD_MODEL": "moda"}
    if retries is not None: env["CLAUDE_CODE_MAX_RETRIES"] = retries
    t0 = time.time()
    p = subprocess.run(["timeout", str(t), BIN, "-p", "hello", "--output-format", "json"], cwd=home + "/proj", env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True)
    return p.returncode, p.stdout, p.stderr, time.time() - t0
def J(i, c, d):
    print("PASS" if c else "FAIL", i, d)
    if not c: bad[0] = 1
base = "http://127.0.0.1:%d/" % s.server_address[1]
for tag, v, want in (("one", "1", 2), ("two", "2", 3)):
    rc, out, err, sec = run(tag, base + tag, v)
    J("9a-" + v, N.get(tag) == want and rc == 1 and "attempt %s/%s" % (v, v) in err, "HTTP 500、MAX_RETRIES=%s：請求 %s 次（預期 %d），exit %d，%.1f 秒，含 attempt %s/%s：%s" % (v, N.get(tag), want, rc, sec, v, v, "attempt %s/%s" % (v, v) in err))
def is_err(out):
    try:
        v = json.loads(out.strip()); return v["is_error"] is True and v["subtype"] in os.environ["D390_SUBTYPES"].split("|") and v["type"] == "result" and bool(v.get("result"))
    except Exception: return False
for tag, v in (("ref1", "1"), ("ref3", "3")):
    rc, out, err, sec = run(tag, "http://127.0.0.1:1", v)
    lines = [l for l in err.splitlines() if "attempt " in l]
    J("9b-" + v, rc == 1 and is_err(out) and len(lines) == int(v) and "attempt %s/%s" % (v, v) in err, "連不上 127.0.0.1:1、MAX_RETRIES=%s：exit %d，%.1f 秒，重試提示 %d 行 %r，stdout=%r" % (v, rc, sec, len(lines), lines[-1:], out.strip()[:160]))
rc, out, err, sec = run("unset", "http://127.0.0.1:1", None, t=4)
J("9c", "attempt 1/10" in err, "對照：未設變數時上限為 10（4 秒內截斷，rc=%d）：%r" % (rc, [l for l in err.splitlines() if "attempt " in l][:2]))
sys.exit(bad[0])
PY

exit $fail
