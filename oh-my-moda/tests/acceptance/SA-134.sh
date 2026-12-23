#!/usr/bin/env bash
# 驗收腳本 SA-134（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-125-plugin-install-git-address.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 不連外網：假 HOME 的 ~/.gitconfig 以 url.<file://fixture>.insteadOf 把 https://github.com/ 與 git@github.com: 改寫到沙盒內 bare repo；
# PATH 前置 git shim 記錄 ommd 叫用的 git 參數（判定「解析失敗不發網路請求」）；模型請求只送 127.0.0.1 stub（隨機假金鑰）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
unset GIT_CONFIG_COUNT GIT_CONFIG_GLOBAL GIT_DIR GIT_WORK_TREE https_proxy HTTPS_PROXY http_proxy HTTP_PROXY all_proxy ALL_PROXY no_proxy NO_PROXY
export HOME="$SB/SA-134-home"; mkdir -p "$HOME"
export GIT_CONFIG_NOSYSTEM=1 GIT_TERMINAL_PROMPT=0
REALGIT=$(command -v git) || { echo "需要 git"; exit 2; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }

ROOT="$HOME/run-$(date +%H%M%S)-$$"; mkdir -p "$ROOT/tools" "$ROOT/shim" "$ROOT/fix/qaowner" || exit 2
RAND=$(head -c6 /dev/urandom | od -An -tx1 | tr -d ' \n')
MARK="SA134-SKILL-MARK-$RAND"
KEY="sa134-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"

# git shim：記錄每次呼叫參數到 $GITLOG，再交給真 git
cat > "$ROOT/shim/git" <<SH
#!/usr/bin/env bash
[ -n "\${GITLOG:-}" ] && printf '%s\n' "\$*" >> "\$GITLOG"
exec "$REALGIT" "\$@"
SH
chmod +x "$ROOT/shim/git"
export PATH="$ROOT/shim:$PATH"

# fixture：bare repo qaowner/qafix.git（根目錄 SKILL.md，name=qafix，描述含唯一標記）
W="$ROOT/fix/work-qafix"; mkdir -p "$W"
printf -- '---\nname: qafix\ndescription: QA fixture skill %s\n---\nReply with %s.\n' "$MARK" "$MARK" > "$W/SKILL.md"
GQ() { "$REALGIT" -c user.name=qa -c user.email=qa@sandbox.invalid -c init.defaultBranch=main "$@"; }
(cd "$W" && GQ init -q && GQ add . && GQ commit -qm v1) || exit 2
GQ clone -q --bare "$W" "$ROOT/fix/qaowner/qafix.git" || exit 2

# newhome <名>：建獨立假 HOME（含 insteadOf 改寫）與專案目錄 $P（git repo）
newhome() { H="$ROOT/$1/home"; P="$ROOT/$1/proj"; mkdir -p "$H" "$P"
  cat > "$H/.gitconfig" <<CFG
[url "file://$ROOT/fix/"]
	insteadOf = https://github.com/
	insteadOf = git@github.com:
CFG
  (cd "$P" && GQ init -q && echo base > README && GQ add README && GQ commit -qm init); GITLOG="$ROOT/$1/git.log"; : > "$GITLOG"; }
# run <名> <ommd 參數…>：cwd=$P、HOME=$H 執行，stdout+stderr 存 $ROOT/<名>.out，退出碼存 RC
run() { local n=$1; shift
  (cd "$P" && HOME="$H" GITLOG="$GITLOG" timeout 120 "$BIN" "$@" </dev/null > "$ROOT/$n.raw" 2>&1; echo $? > "$ROOT/$n.rc")
  head -200 "$ROOT/$n.raw" > "$ROOT/$n.out"; RC=$(cat "$ROOT/$n.rc"); OUT=$(cat "$ROOT/$n.out"); }
show() { echo "  [$1] rc=$RC：$(head -c 400 <<<"$OUT" | tr '\n' ' ')"; }
staging_left() { find "$H/.ommd/plugins" -maxdepth 1 -name '.staging-*' 2>/dev/null | head -1; }
echo "  ROOT=$ROOT；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# ---------- AC-125-01：owner/repo 安裝成功、list 顯示來源、同會話立即可用 ----------
newhome c1
run c1-install plugin install qaowner/qafix; show c1-install
DEST="$H/.ommd/plugins/git/github.com/qaowner/qafix"
if [ "$RC" = 0 ] && grep -q '從 git 位址安裝外掛：qaowner/qafix' <<<"$OUT" && [ -f "$DEST/SKILL.md" ] && grep -q "$MARK" "$DEST/SKILL.md"; then
  ok 1a "plugin install qaowner/qafix rc=0、安裝前顯示來源、檔案落在 ~/.ommd/plugins/git/github.com/qaowner/qafix"
else ng 1a "plugin install qaowner/qafix 未成功安裝"; fi
run c1-list plugin list; show c1-list
LINE=$(grep -i 'qafix' <<<"$OUT" | head -3)
if grep -q 'qafix' <<<"$LINE" && grep -q 'qaowner/qafix' <<<"$LINE"; then ok 1b "plugin list 顯示 qafix 且來源為 qaowner/qafix"; else ng 1b "plugin list 未顯示 qafix 或未標來源"; fi
# 1c 互動 /plugin install（PTY 160x40，回 CPR）＋同會話叫用 /qafix
newhome c1p
cat > "$ROOT/tools/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, o):
        b = json.dumps(o).encode(); self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        open(LOG, "ab").write(raw + b"\n"); req = json.loads(raw); m = req.get("model", "moda")
        txt = "deny" if b"permission classifier" in raw else "STUB-OK"
        if not req.get("stream"):
            return self._json({"id": "msg_1", "type": "message", "role": "assistant", "model": m, "content": [{"type": "text", "text": txt}],
                               "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_1", "type": "message", "role": "assistant", "model": m, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": txt}}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
cat > "$ROOT/tools/pty.py" <<'PY'
# STEPS='[...]' python3 -I pty.py <timeout秒> <bin> [args...]；step: {"send":s} {"wait":regex,"t":秒} {"sleep":秒} {"mark":名}
import fcntl, json, os, pty, re, select, struct, subprocess, sys, termios, time
tmo, argv = sys.argv[1], sys.argv[2:]
m, s = pty.openpty(); fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
env = dict(os.environ, TERM="xterm-256color", COLUMNS="160", LINES="40")
p = subprocess.Popen(["timeout", tmo] + argv, stdin=s, stdout=s, stderr=s, close_fds=True, env=env, start_new_session=True)
os.close(s); fcntl.fcntl(m, fcntl.F_SETFL, os.O_NONBLOCK); out = bytearray(); CAP = 1 << 20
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
: > "$ROOT/stub.log"
timeout 300 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$ROOT/stub.log" & SP=$!; trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 25); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
export OMMD_MODEL=moda OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")" OMMD_API_KEY="$KEY"
STEPS='[{"wait":"[>❯] ","t":20},{"sleep":1.5},{"mark":"INSTALL"},{"send":"/plugin install qaowner/qafix"},{"sleep":0.5},{"send":"\r"},{"sleep":8},
 {"mark":"INVOKE"},{"send":"/qafix"},{"sleep":0.5},{"send":"\r"},{"sleep":6},{"mark":"END"},{"send":"/exit"},{"sleep":0.4},{"send":"\r"},{"sleep":1.5}]'
(cd "$P" && HOME="$H" GITLOG="$GITLOG" STEPS="$STEPS" timeout 60 python3 -I "$ROOT/tools/pty.py" 45 "$BIN" | head -c 1000000 > "$ROOT/c1p.screen")
SEG_I=$(sed -n '/<<MARK INSTALL>>/,/<<MARK INVOKE>>/p' "$ROOT/c1p.screen" | grep -v '^\s*$' | tail -8 | cut -c1-160)
SEG_V=$(sed -n '/<<MARK INVOKE>>/,/<<MARK END>>/p' "$ROOT/c1p.screen" | grep -v '^\s*$' | tail -6 | cut -c1-160)
echo "  [c1p /plugin install 畫面] $(tr '\n' ' ' <<<"$SEG_I" | cut -c1-500)"
echo "  [c1p /qafix 畫面] $(tr '\n' ' ' <<<"$SEG_V" | cut -c1-400)"
REG1=$(jq -r '.plugins[]?.name' "$H/.ommd/plugins/registry.json" 2>/dev/null | tr '\n' ' ')
echo "  [c1p] 互動後 registry 外掛：[$REG1]；git 呼叫：$(wc -l < "$GITLOG") 次；stub 收到含 $MARK 的請求：$(grep -c "$MARK" "$ROOT/stub.log")"
if grep -q 'Unknown command' <<<"$SEG_I" || ! grep -qw qafix <<<"$REG1"; then
  ng 1c "互動 /plugin install qaowner/qafix 未安裝（$(grep -o 'Unknown command[^ ]*: */plugin' <<<"$SEG_I" | head -1)；registry=[$REG1]）"
else ok 1c "互動 /plugin install qaowner/qafix 完成安裝"; fi
if grep -qw qafix <<<"$REG1" && grep -q "$MARK" "$ROOT/stub.log"; then ok 1d "同會話 /qafix 觸發，請求含外掛技能內容"
else ng 1d "同會話未能叫用剛安裝的外掛技能（stub 未收到 $MARK）"; fi

# ---------- AC-125-02：https 與 git@ 形式，結果同 AC-125-01（--json 一併檢查 FR-125-06） ----------
for f in "https://github.com/qaowner/qafix.git" "git@github.com:qaowner/qafix.git"; do
  tag=$([ "${f#https}" != "$f" ] && echo c2h || echo c2s); newhome $tag
  run $tag-install plugin install "$f" --json; show $tag-install
  J=$(grep '^{' <<<"$OUT" | tail -1)
  run $tag-list plugin list; show $tag-list
  if [ "$RC" = 0 ] && [ -f "$H/.ommd/plugins/git/github.com/qaowner/qafix/SKILL.md" ] && grep -q "qafix" <<<"$OUT" && grep -qF "$f" <<<"$OUT" \
     && [ "$(jq -r '.plugin' <<<"$J" 2>/dev/null)" = qafix ] && [ "$(jq -r '.source' <<<"$J" 2>/dev/null)" = "$f" ]; then
    ok 2 "$f：安裝成功、--json plugin=qafix source=位址、plugin list 顯示來源"
  else ng 2 "$f：安裝／list／--json 結果不符"; fi
done

# ---------- AC-125-03：不存在位址 → 非零＋原因；list 無該外掛；既有外掛不受影響（沿用 c1 HOME，已裝 qafix） ----------
H="$ROOT/c1/home"; P="$ROOT/c1/proj"; GITLOG="$ROOT/c1/git3.log"; : > "$GITLOG"
SUM0=$(cd "$H/.ommd/plugins" && find git -type f -not -path '*/.git/*' -exec sha256sum {} + | sort | sha256sum)
BAD="definitely-not-exist-$RAND"
run c3-install plugin install "qaowner/$BAD"; show c3-install
RC3=$RC; OUT3=$OUT
run c3-list plugin list; show c3-list
SUM1=$(cd "$H/.ommd/plugins" && find git -type f -not -path '*/.git/*' -exec sha256sum {} + | sort | sha256sum)
if [ "$RC3" != 0 ] && grep -q 'PLG_INSTALL_GIT_CLONE' <<<"$OUT3" && grep -qi '不存在\|not found\|does not exist' <<<"$OUT3" \
   && ! grep -q "$BAD" <<<"$OUT" && grep -q 'qafix' <<<"$OUT" && [ "$SUM0" = "$SUM1" ] && [ -z "$(staging_left)" ] && [ ! -e "$H/.ommd/plugins/git/github.com/qaowner/$BAD" ]; then
  ok 3 "不存在位址 rc=$RC3、錯誤含原因；list 無 $BAD、qafix 仍在且檔案未變、無暫存殘留"
else ng 3 "不存在位址處理不符（rc=$RC3）"; fi

# ---------- AC-125-04：網路不可達（無效 proxy）→ 明確錯誤；之後仍可操作 ----------
GITLOG="$ROOT/c1/git4.log"; : > "$GITLOG"
(cd "$P" && HOME="$H" GITLOG="$GITLOG" https_proxy=http://127.0.0.1:9 HTTPS_PROXY=http://127.0.0.1:9 \
  timeout 120 "$BIN" plugin install "https://git.example.invalid/qaowner/qafix.git" </dev/null > "$ROOT/c4-install.raw" 2>&1; echo $? > "$ROOT/c4-install.rc")
RC=$(cat "$ROOT/c4-install.rc"); OUT=$(head -200 "$ROOT/c4-install.raw"); show c4-install; RC4=$RC; OUT4=$OUT
run c4-list plugin list; show c4-list
if [ "$RC4" != 0 ] && grep -q 'PLG_INSTALL_GIT_CLONE' <<<"$OUT4" && grep -qi 'proxy\|connect\|網路不可達' <<<"$OUT4" && [ "$RC" = 0 ] && grep -q qafix <<<"$OUT" && [ -z "$(staging_left)" ]; then
  ok 4 "無效 proxy rc=$RC4、明確錯誤；後續 plugin list 正常且既有外掛仍在"
else ng 4 "網路不可達處理不符（rc=$RC4）"; fi

# ---------- AC-125-05：不符格式（單段 repo、含空白）→ 不發網路請求、直接格式錯誤 ----------
newhome c5
for a in "repo" "qaowner/re po"; do
  : > "$GITLOG"; run c5 plugin install "$a"; show "c5 '$a'"
  NG=$(wc -l < "$GITLOG")
  if [ "$RC" != 0 ] && [ "$NG" = 0 ] && grep -q 'git@github.com:owner/repo.git' <<<"$OUT" && grep -q 'owner/repo' <<<"$OUT"; then
    ok 5 "'$a'：rc=$RC、未呼叫 git、錯誤附格式範例"
  else ng 5 "'$a'：rc=$RC、git 呼叫 $NG 次、輸出未見格式錯誤／範例"; fi
done
run c5-list plugin list; show c5-list

# ---------- AC-125-06：重啟後仍在已安裝清單（c1 HOME 新行程 list）；另觀察新會話是否載入技能 ----------
H="$ROOT/c1/home"; P="$ROOT/c1/proj"; GITLOG="$ROOT/c1/git6.log"; : > "$GITLOG"
run c6-list plugin list; show c6-list
grep -q qafix <<<"$OUT" && grep -q 'qaowner/qafix' <<<"$OUT" && ok 6 "新行程 plugin list 仍列 qafix（來源 qaowner/qafix）" || ng 6 "新行程 plugin list 未列 qafix"
: > "$ROOT/stub.log"
(cd "$P" && HOME="$H" timeout 60 "$BIN" -p "hello" </dev/null 2>&1 | head -200 > "$ROOT/c6-p.out")
info 6 "新會話 ommd -p 請求含外掛技能標記：$(grep -c "$MARK" "$ROOT/stub.log") 筆（共 $(wc -l < "$ROOT/stub.log") 筆請求）"

# ---------- 補充：NFR-125-03／04、FR-125-05 update ----------
[ -z "$(git -C "$ROOT/c1/proj" status --porcelain)" ] && [ ! -e "$ROOT/c1/proj/qafix" ] && ok N3 "安裝未寫入專案工作目錄（git status 乾淨）" || ng N3 "專案工作目錄出現安裝檔"
newhome cn4; TOK="ghp_SECRET$RAND"
run cn4 plugin install "https://qauser:$TOK@github.com/qaowner/qafix.git"; show cn4
[ "$RC" != 0 ] && ! grep -q "$TOK" <<<"$OUT" && ok N4 "URL 含 token 被拒、輸出不回顯 token" || ng N4 "含 token 位址處理不符（rc=$RC）"
(cd "$W" && echo "v2 $MARK" >> SKILL.md && GQ commit -qam v2 && GQ push -q "$ROOT/fix/qaowner/qafix.git" HEAD:main) >/dev/null 2>&1
H="$ROOT/c1/home"; P="$ROOT/c1/proj"; GITLOG="$ROOT/c1/git5.log"; : > "$GITLOG"
run cf5 plugin update qafix; show cf5
[ "$RC" = 0 ] && grep -q "v2 $MARK" "$H/.ommd/plugins/git/github.com/qaowner/qafix/SKILL.md" && ok F5 "plugin update qafix 重新取得 v2 內容" || ng F5 "plugin update 未更新 git 來源外掛"

exit $fail
