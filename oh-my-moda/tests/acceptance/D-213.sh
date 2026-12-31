#!/usr/bin/env bash
# 驗收腳本 D-213（REQ：REQ-315 FR-315-06 與 AC-315-06～09；驗收條件來源：backlog D-213 列「不需 sa：REQ-315 FR-315-06，AC-315-06～09」與 REQ-315）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 另含 PR #722 review 退回的 panic 輸入（反斜線後接 2、3、4 個反引號，於標題、清單、引用、表格儲存格）。
# 判定：互動畫面以 pty 擷取後去除控制序列比對；-p／json 以 stdout 與會話紀錄逐位元組比對。
# 範圍外（D-224，不判定）：巢狀編號縮排、程式碼長列折行、清單後引用、表格最小欄寬、www.、&nbsp;、256 色。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# stub 清理：腳本結束（正常、失敗、逾時、被中斷）時依記下的 PID 終止本腳本啟動的 stub；只終止仍是本 shell 子行程者（避免 PID 重用）。
QA_PIDS=()
qa_stop_stubs() { local p; for p in ${QA_PIDS[@]+"${QA_PIDS[@]}"}; do [ "$(ps -o ppid= -p "$p" 2>/dev/null | tr -d ' ')" = "$$" ] && kill "$p" 2>/dev/null; done; }
trap qa_stop_stubs EXIT
trap 'exit 130' INT; trap 'exit 143' TERM; trap 'exit 129' HUP
export HOME="$SB/D-213-home"; mkdir -p "$HOME/cases"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

PY=python3
if command -v uv >/dev/null 2>&1; then
  [ -x "$HOME/venv/bin/python" ] || uv venv -q "$HOME/venv" >/dev/null 2>&1
fi
[ -x "$HOME/venv/bin/python" ] && PY=$HOME/venv/bin/python

# 本機模型 stub：每次文字回覆都是 mdpath 檔案的內容（逐位元組）。
STUB="$HOME/stub.py"
cat >"$STUB" <<'PY'
import json, os, sys, threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

ready, mdpath = sys.argv[1], sys.argv[2]

class H(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass
    def _send(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b)))
        self.end_headers()
        self.wfile.write(b)
    def do_GET(self):
        self._send({"object": "list", "data": [{"id": "mock", "object": "model", "type": "model"}]})
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0))
        with open(mdpath, "rb") as f:
            text = f.read().decode("utf-8")
        self._send({"id": "msg_1", "type": "message", "role": "assistant", "model": "mock",
                    "content": [{"type": "text", "text": text}], "stop_reason": "end_turn", "stop_sequence": None,
                    "usage": {"input_tokens": 1, "output_tokens": 1}})

srv = ThreadingHTTPServer(("127.0.0.1", 0), H)
threading.Thread(target=srv.serve_forever, daemon=True).start()
tmp = ready + ".tmp"
with open(tmp, "w") as f:
    f.write(str(srv.server_address[1]))
os.replace(tmp, ready)
threading.Event().wait()
PY

# pty 驅動：以指定欄寬啟動互動 ommd，送出一句話，等待 END-QA 出現後擷取畫面。
PTYDRV="$HOME/ptydrv213.py"
cat >"$PTYDRV" <<'PYEOF'
import fcntl, os, pty, select, struct, sys, termios, time
argv, cols, outp = sys.argv[1], int(sys.argv[2]), sys.argv[3]
pid, fd = pty.fork()
if pid == 0:
    fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", 60, cols, 0, 0))
    os.execvp(argv, [argv, "--permission-mode", "bypassPermissions"])
buf = b""
def pump(sec):
    global buf
    end = time.time() + sec
    while time.time() < end:
        r, _, _ = select.select([fd], [], [], 0.1)
        if r:
            try:
                data = os.read(fd, 65536)
            except OSError:
                return
            if not data:
                return
            buf += data
pump(4)
os.write(fd, b"go\r")
end = time.time() + 40
while time.time() < end and b"END-QA" not in buf:
    pump(0.5)
pump(1.5)
try:
    os.kill(pid, 9)
except OSError:
    pass
open(outp, "wb").write(buf)
PYEOF

# 去除控制序列後的純文字比對器（畫面與樣式檢查）。
CHK="$HOME/chk213.py"
cat >"$CHK" <<'CHKEOF'
import json, re, sys, unicodedata
mode = sys.argv[1]
def plain(raw):
    s = raw.decode("utf-8", "replace").replace("\r", "")
    s = re.sub(r"\x1b\][^\x07\x1b]*(\x07|\x1b\\)", "", s)
    s = re.sub(r"\x1b\[[0-9;?]*[ -/]*[@-~]", "", s)
    s = re.sub(r"\x1b[@-_]", "", s)
    return s
def width(s):
    return sum(2 if unicodedata.east_asian_width(c) in "WF" else 1 for c in s)
def report(aid, ok, detail=""):
    print(("PASS " if ok else "FAIL ") + aid + " " + detail)

if mode == "screen6":
    raw = open(sys.argv[2], "rb").read(); p = plain(raw); bad = []
    chk = {
        "no-bold-stars": "**粗體**" not in p and "粗體與" in p,
        "no-hash-heading": not re.search(r"(?m)^\s*#{1,6}\s", p),
        "no-fence": "```" not in p,
        "no-table-rule": "|---" not in p,
        "quote-bar": "▎" in p,
        "h1-h2-text": "一級標題" in p and "二級標題" in p,
        "bold-sgr": re.search(rb"\x1b\[[0-9;]*1[;m]", raw) is not None,
        "italic-sgr": re.search(rb"\x1b\[[0-9;]*3[;m]", raw) is not None,
        "underline-sgr": re.search(rb"\x1b\[[0-9;]*4[;m]", raw) is not None,
        "inline-code-no-tick": "`code`" not in p and "code" in p,
        "link-text-url": "說明連結 (https://example.com/docs)" in p,
        "strike-verbatim": "~~刪除線~~" in p,
        "hr-verbatim": re.search(r"(?m)^\s*---\s*$", p) is not None,
        "code-block-content": 'print("**x**")' in p and "```python" not in p,
        "table-box": ("│" in p or "┃" in p) and "─" in p and "甲" in p and "中文說明" in p,
        "list-dash": re.search(r"(?m)^\s*-\s+清單一", p) is not None and re.search(r"(?m)^\s{2,}-\s+巢狀清單", p) is not None,
        "ordered": re.search(r"1\.\s+編號一", p) is not None,
    }
    bad = [k for k, v in chk.items() if not v]
    report("AC-315-06", not bad, "" if not bad else "未符合：" + ",".join(bad))
elif mode == "verbatim7":
    raw = open(sys.argv[2], "rb").read(); p = plain(raw)
    plain_ok = all(x in p for x in ["2 * 3 * 4", "a_b_c", "**未關閉", 'print("**x**")', "# y"])
    report("AC-315-07a", plain_ok, "" if plain_ok else "未原樣顯示")
elif mode == "ctrl7":
    raw = open(sys.argv[2], "rb").read(); p = plain(raw)
    ctl = [b"\x1b]52;c;", b"\x1b]0;TITLE", b"\x1b[2J"]
    ctl_ok = all(x not in raw for x in ctl) and ("標題仍在" in p) and ("# 標題仍在" not in p) and ("控制字元後的文字" in p)
    report("AC-315-07b", ctl_ok, "" if ctl_ok else "控制序列未過濾或標題／文字受影響")
    link_ok = "文字A (https://x.example/b)" in p
    report("AC-315-07c", link_ok, "" if link_ok else "連結文字與網址未同時顯示")
elif mode == "screen8":
    raw = open(sys.argv[2], "rb").read(); p = plain(raw)
    cells = ["名稱", "中文甲甲", "乙乙乙", "說明一", "丙丙", "說明二"]
    found = [c for c in cells if c in p]
    lines = p.split("\n")
    st = next((i for i, l in enumerate(lines) if "名稱" in l and "│" in l), None)
    en = next((i for i in range(st or 0, len(lines)) if "END-QA" in lines[i]), None) if st is not None else None
    tbl = lines[st:en] if st is not None and en is not None else []
    over = [l for l in tbl if width(l.rstrip()) > 40]
    ok = len(found) == len(cells) and not over and len(tbl) >= 5
    report("AC-315-08", bool(ok), "" if ok else f"找到格={len(found)}/{len(cells)} 超寬行={len(over)}")
elif mode == "json9":
    md = open(sys.argv[2], encoding="utf-8").read().rstrip("\n")
    out = open(sys.argv[3], encoding="utf-8").read()
    tr_dir = sys.argv[4]
    ok_json = False
    try:
        ok_json = json.loads(out).get("result", "").rstrip("\n") == md
    except Exception:
        ok_json = False
    import glob, os
    found = False
    for f in glob.glob(os.path.join(tr_dir, "**", "*.jsonl"), recursive=True):
        for line in open(f, encoding="utf-8"):
            if md in line:
                found = True
                break
            def walk(o):
                if isinstance(o, str):
                    return o.rstrip("\n") == md
                if isinstance(o, dict):
                    return any(walk(v) for v in o.values())
                if isinstance(o, list):
                    return any(walk(v) for v in o)
                return False
            try:
                if walk(json.loads(line)):
                    found = True
                    break
            except Exception:
                pass
        if found:
            break
    report("AC-315-09", ok_json and found, f"json.result一致={ok_json} 會話紀錄一致={found}")
elif mode == "text9":
    md = open(sys.argv[2], encoding="utf-8").read().rstrip("\n")
    out = open(sys.argv[3], encoding="utf-8").read().rstrip("\n")
    report("AC-315-09-text", out == md, "" if out == md else "-p text 與 markdown 不一致")
elif mode == "escape":
    raw = open(sys.argv[2], "rb").read(); p = plain(raw)
    ok = "段落 ` 內 ` 段落" in p
    report("FR315-06-esc", ok, "" if ok else "未配對反引號與跳脫反引號內容遺失（期望 段落 ` 內 ` 段落）")
elif mode == "panic":
    raw = open(sys.argv[2], "rb").read(); p = plain(raw)
    ok = b"panicked" not in raw and "END-QA" in p and "段落" in p and "清單" in p and "引用" in p
    report("PANIC-213", ok, "" if ok else "回覆未顯示或出現 panic")
CHKEOF

# newcase <名稱>：隔離目錄。
newcase() {
  local c="$HOME/cases/$1"
  rm -rf "$c"; mkdir -p "$c/home/.ommd" "$c/proj/.claude" "$c/tmp"
  echo '{}' >"$c/managed.json"
  echo "$c"
}

# start_stub <case> <md 檔>：啟動 stub（回傳該檔內容）；全域 SPID。
start_stub() {
  local c=$1 md=$2
  rm -f "$c/ready"
  "$PY" "$STUB" "$c/ready" "$md" >"$c/stub.log" 2>&1 &
  QA_PIDS+=($!)
  SPID=$!
  for _ in $(seq 200); do [ -s "$c/ready" ] && break; sleep 0.05; done
}

# ommd_envlist <case>：隔離環境。
ommd_envlist() {
  local c=$1
  printf '%s ' PATH="$PATH" LANG=C.UTF-8 HOME="$c/home" OMMD_TRUST_WORKSPACE=1 \
    OMMD_AUTH_TOKEN=test-fake-token OMMD_BASE_URL="http://127.0.0.1:$(cat "$c/ready")" OMMD_MODEL=mock \
    OMMD_MANAGED_SETTINGS_FILE="$c/managed.json" OMMD_TMPDIR="$c/tmp" \
    OMMD_SESSIONS_DIR="$c/home/sessions" OMMD_MEMORY_DIR="$c/home/memory" OMMD_INTERRUPT_DIR="$c/home/interrupts" \
    LC_ALL=C.UTF-8 TERM=xterm-256color
}

# 內容檔（逐位元組）。
MD1="$HOME/md1.md"; MD2="$HOME/md2.md"; MD3="$HOME/md3.md"; MD4="$HOME/md4.md"; MD5="$HOME/md5.md"
cat >"$MD1" <<'MDEOF'
# 一級標題

## 二級標題

**粗體**與*斜體*與`code`

- 清單一
  - 巢狀清單
1. 編號一
2. 編號二

> 引用文字

[說明連結](https://example.com/docs)

~~刪除線~~

---

```python
print("**x**")
```

| 名稱 | 說明 |
|---|---|
| 甲 | 中文說明 |
| 乙 | `code` |

END-QA
MDEOF

# md2：不配對符號與程式碼區塊內的符號，應原樣顯示。
cat >"$MD2" <<'MDEOF'
數字 2 * 3 * 4 與 a_b_c 與 **未關閉

```
print("**x**")
# y
```

END-QA
MDEOF

# md3：控制序列（OSC 0 標題、CSI 2J 清除、OSC 52 剪貼簿）與連結文字與網址不同。
printf '%b\n' '# 標題仍在' '' '控制字元後的文字 \033]0;TITLE\007 \033[2J \033]52;c;SGVsbG8=\007 結束' '' '[文字A](https://x.example/b)' '' 'END-QA' >"$MD3"

# md4：三欄中文表格（用於 40 欄終端）。
cat >"$MD4" <<'MDEOF'
| 名稱 | 乙乙乙 | 說明一 |
|---|---|---|
| 中文甲甲 | 丙丙 | 說明二 |

END-QA
MDEOF

# md5：反斜線後接 2、3、4 個反引號，位於段落、標題、清單、引用、表格儲存格；另有同長度反引號串。
cat >"$MD5" <<'MDEOF'
段落 \`` 後接兩個反引號 與 `` 相同長度
段落 \``` 三個反引號 與 ``` 相同長度 ```

# 標題 \```` 四個

- 清單 \`` 與 \``` 項目

> 引用 \``` 內 \``

| 欄 | 欄2 |
|---|---|
| \``` | \`` |

END-QA
MDEOF

# ─── 互動畫面（120 欄）：AC-315-06、07 ───
c=$(newcase screen-120); start_stub "$c" "$MD1"
(cd "$c/proj" && env -i $(ommd_envlist "$c") timeout 90 "$PY" "$PTYDRV" "$BIN" 120 "$c/pty1.out" </dev/null >/dev/null 2>&1)
kill "$SPID" 2>/dev/null; wait "$SPID" 2>/dev/null
"$PY" "$CHK" screen6 "$c/pty1.out" | while IFS= read -r line; do echo "$line"; done > "$c/chk6.txt"
cat "$c/chk6.txt"; grep -q '^PASS AC-315-06' "$c/chk6.txt" || fail=1
[ "$(grep -c '^PASS AC-315-06' "$c/chk6.txt")" = 1 ] || fail=1

c=$(newcase screen-md2); start_stub "$c" "$MD2"
(cd "$c/proj" && env -i $(ommd_envlist "$c") timeout 90 "$PY" "$PTYDRV" "$BIN" 120 "$c/pty2.out" </dev/null >/dev/null 2>&1)
kill "$SPID" 2>/dev/null; wait "$SPID" 2>/dev/null
"$PY" "$CHK" verbatim7 "$c/pty2.out" > "$c/chk7.txt"; cat "$c/chk7.txt"; grep -q '^FAIL' "$c/chk7.txt" && fail=1

c=$(newcase screen-md3); start_stub "$c" "$MD3"
(cd "$c/proj" && env -i $(ommd_envlist "$c") timeout 90 "$PY" "$PTYDRV" "$BIN" 120 "$c/pty3.out" </dev/null >/dev/null 2>&1)
kill "$SPID" 2>/dev/null; wait "$SPID" 2>/dev/null
"$PY" "$CHK" ctrl7 "$c/pty3.out" > "$c/chk7b.txt"; cat "$c/chk7b.txt"; grep -q '^FAIL AC-315-07[bc]' "$c/chk7b.txt" && fail=1

# ─── 40 欄終端：AC-315-08 ───
c=$(newcase screen-40); start_stub "$c" "$MD4"
(cd "$c/proj" && env -i $(ommd_envlist "$c") timeout 90 "$PY" "$PTYDRV" "$BIN" 40 "$c/pty4.out" </dev/null >/dev/null 2>&1)
kill "$SPID" 2>/dev/null; wait "$SPID" 2>/dev/null
"$PY" "$CHK" screen8 "$c/pty4.out" > "$c/chk8.txt"; cat "$c/chk8.txt"; grep -q '^FAIL' "$c/chk8.txt" && fail=1

# ─── panic 輸入（互動）：PR #722 退回項 ───
c=$(newcase panic); start_stub "$c" "$MD5"
(cd "$c/proj" && env -i $(ommd_envlist "$c") timeout 90 "$PY" "$PTYDRV" "$BIN" 120 "$c/pty5.out" </dev/null >/dev/null 2>&1)
kill "$SPID" 2>/dev/null; wait "$SPID" 2>/dev/null
"$PY" "$CHK" panic "$c/pty5.out" > "$c/chkp.txt"; cat "$c/chkp.txt"; grep -q '^FAIL' "$c/chkp.txt" && fail=1

# ─── 未配對反引號與反斜線跳脫（FR-315-06「沒有配對的符號原樣顯示」）：互動 ───
MD6="$HOME/md6.md"
printf '%s\n' '段落 ` 內 \` 段落' '' 'END-QA' >"$MD6"
c=$(newcase escape); start_stub "$c" "$MD6"
(cd "$c/proj" && env -i $(ommd_envlist "$c") timeout 90 "$PY" "$PTYDRV" "$BIN" 120 "$c/pty6.out" </dev/null >/dev/null 2>&1)
kill "$SPID" 2>/dev/null; wait "$SPID" 2>/dev/null
"$PY" "$CHK" escape "$c/pty6.out" > "$c/chke.txt"; cat "$c/chke.txt"; grep -q '^FAIL' "$c/chke.txt" && fail=1

# ─── -p 與 json、會話紀錄逐位元組：AC-315-09 ───
c=$(newcase p-mode); start_stub "$c" "$MD1"
(cd "$c/proj" && env -i $(ommd_envlist "$c") timeout 60 "$BIN" -p go --permission-mode bypassPermissions </dev/null >"$c/p.out" 2>"$c/p.err")
echo $? >"$c/p.rc"; kill "$SPID" 2>/dev/null; wait "$SPID" 2>/dev/null
"$PY" "$CHK" text9 "$MD1" "$c/p.out" | tee "$c/c9t.txt"; grep -q '^FAIL' "$c/c9t.txt" && fail=1
c=$(newcase json-mode); start_stub "$c" "$MD1"
(cd "$c/proj" && env -i $(ommd_envlist "$c") timeout 60 "$BIN" -p go --permission-mode bypassPermissions --output-format json </dev/null >"$c/j.out" 2>"$c/j.err")
echo $? >"$c/j.rc"; kill "$SPID" 2>/dev/null; wait "$SPID" 2>/dev/null
"$PY" "$CHK" json9 "$MD1" "$c/j.out" "$c/home/sessions" | tee "$c/c9j.txt"; grep -q '^FAIL' "$c/c9j.txt" && fail=1

exit $fail
