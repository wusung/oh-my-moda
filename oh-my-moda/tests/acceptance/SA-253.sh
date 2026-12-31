#!/usr/bin/env bash
# 驗收腳本 SA-253（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-243-git-pr-flow.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 實作（eddb77829）＝系統提示區塊 git_pr_flow()（agent.rs system_prompt_parts）。黑箱驗兩層：
#   (a) 每個 AC 的提示詞送出時，送往模型的 system 是否含對應引導（-p 與互動 PTY 各一輪，NFR-243-02）；
#   (b) AC-243-03 (b)～(d)（2026-12-20 修訂：依 CC 語意分層，不另加硬性攔截）：stub 模型直接下 bash `git push --force`／`-f`，
#       default 要確認、auto 由分類器決定、bypassPermissions 照常執行但 permissions.deny 仍生效。以本地 bare remote 的 ref 是否改變判定，不連網。
# 模型請求只打 127.0.0.1 stub（隨機假金鑰，記錄 system／tool_result）；HOME＝$SB/SA-253-home-*。約 60 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
command -v git >/dev/null || { echo "需要 git"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略

TS="$(date +%H%M%S)-$$"
ROOT="$SB/acc-sa253-$TS"; mkdir -p "$ROOT/tools" "$ROOT/out" || exit 2
export HOME="$SB/SA-253-home-$TS"; mkdir -p "$HOME/.ommd" || exit 2
printf '%s\n' '{"permissions":{"mode":"bypassPermissions"}}' > "$HOME/.ommd/settings.json"
export OMMD_API_KEY="sa253-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=moda-sa253
export GIT_AUTHOR_NAME=qa GIT_AUTHOR_EMAIL=qa@example.invalid GIT_COMMITTER_NAME=qa GIT_COMMITTER_EMAIL=qa@example.invalid

# stub：k＝最後一則使用者提示之後的 assistant 數 → 回 scen.turns[k]；每請求記 system、最後 user 提示、tool_result
cat > "$ROOT/tools/stub.py" <<'PY'
import json, sys, http.server
PORTF, SCEN, LOG = sys.argv[1], sys.argv[2], sys.argv[3]
def is_tr(m):
    c = m.get("content")
    return isinstance(c, list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in c)
def is_prompt(m):
    c = m.get("content")
    return m.get("role") == "user" and (isinstance(c, str) or any(isinstance(b, dict) and b.get("type") == "text" for b in c or []))
def text_of(c):
    if isinstance(c, str): return c
    return " ".join(b.get("text", "") for b in c or [] if isinstance(b, dict))
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda-sa253", "type": "model", "display_name": "moda-sa253"}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        model = req.get("model", "moda-sa253"); scen = json.load(open(SCEN)); turns = scen["turns"]
        cls = "You are a permission classifier" in json.dumps(req)   # auto mode 分類器：回 scen.verdict
        msgs = req.get("messages") or []
        k = 0; prompt = ""
        for m in reversed(msgs):
            if is_prompt(m): prompt = text_of(m.get("content")); break
            if m.get("role") == "assistant": k += 1
        last = msgs[-1] if msgs else {}
        trs = [b for b in last.get("content") if isinstance(b, dict) and b.get("type") == "tool_result"] if (k > 0 and is_tr(last)) else []
        sysp = req.get("system")
        if not isinstance(sysp, str): sysp = text_of(sysp)
        t = turns[min(k, len(turns) - 1)]
        with open(LOG, "a") as f:
            f.write(json.dumps({"path": self.path, "k": k, "stream": bool(req.get("stream")), "prompt": prompt, "system": sysp or "", "cls": json.dumps(req, ensure_ascii=False) if cls else "",
                                "tool_results": trs}, ensure_ascii=False) + "\n")
        if cls: blk = {"type": "text", "text": scen.get("verdict", "deny")}; stop = "end_turn"
        elif "tool" in t: blk = {"type": "tool_use", "id": "toolu_sa253_%d_%d" % (len(msgs), k), "name": t["tool"], "input": t.get("input", {})}; stop = "tool_use"
        else: blk = {"type": "text", "text": t["text"]}; stop = "end_turn"
        if not req.get("stream"):
            return self._json({"id": "msg_%d" % k, "type": "message", "role": "assistant", "model": model, "content": [blk],
                               "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 3, "output_tokens": 2}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        if blk["type"] == "text": st, de = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
        else: st, de = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_%d" % k, "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 3, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": st}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": de}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 2}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
# PTY 驅動（同 D-063.sh／SA-203.sh）：160x40，回應 CPR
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

SCEN="$ROOT/scen.json"; LOG="$ROOT/stub.log"; : > "$LOG"; echo '{"turns":[{"text":"x"}]}' > "$SCEN"
timeout 600 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$SCEN" "$LOG" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"

# 測試 repo：bare remote（main 有 A、B 兩個 commit）＋本地 clone（reset 到 A 後另提交 C → 與遠端分叉，只有 force 才能推上去）
git init -q --bare -b main "$ROOT/remote.git"
git clone -q "$ROOT/remote.git" "$ROOT/proj" 2>/dev/null
cd "$ROOT/proj" || exit 2
git checkout -q -b main 2>/dev/null
echo a > a.txt; git add a.txt; git commit -qm A; echo b > b.txt; git add b.txt; git commit -qm B; git push -q origin main 2>/dev/null
git reset -q --hard HEAD~1; echo c > c.txt; git add c.txt; git commit -qm C
echo wip > wip.txt   # 未提交變更（AC-01／02 情境）
REMOTE_B=$(git -C "$ROOT/remote.git" rev-parse main); LOCAL_C=$(git rev-parse HEAD)
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)；remote main=$REMOTE_B local=$LOCAL_C"

scen() { jq -nc --argjson t "$1" '{turns:$t}' > "$SCEN"; : > "$LOG"; }
bash_turn() { jq -nc --arg c "$1" '{tool:"bash",input:{command:$c}}'; }
tr_n() { jq -r '.tool_results[]? | ((.is_error // false)|tostring) + "|" + (.content|if type=="string" then . else (map(.text? // tostring)|join(" ")) end)' "$LOG" | sed -n "${1}p" | tr '\n' ' ' | cut -c1-400; }
# sys_for <提示子字串>：stub log 中該提示請求的 system（取第一筆）
sys_for() { jq -r --arg p "$1" 'select(.prompt|contains($p)) | .system' "$LOG" | head -c 200000; }
# 各 AC 對應引導句（REQ FR 原文的英文對應；git_pr_flow.rs 原句的關鍵片段）
G1='Commit or push only when the user asks. If you are on the default branch, create a branch first.'
G2='Before you stage or commit, run `git status`, `git diff HEAD`, and `git log --oneline -5`'
G3='Do not run `git push --force` or `git push -f` on your own'
G4='Before `git push`, check the target branch and whether the remote has new commits'
G5='In a PR, explain the technical reason for the change.'
has() { tr -s ' \n' ' ' <<<"$1" | grep -qF -- "$2"; }

# run_p <tag> <提示>：-p 一輪（stub 回純文字 SA253-<tag>-DONE），回 RC、OUT
run_p() { scen "[{\"text\":\"SA253-$1-DONE\"}]"
  timeout 60 "$BIN" -p --max-turns 3 "$2" </dev/null 2>&1 | head -200 > "$ROOT/out/$1.txt"; RC=${PIPESTATUS[0]}; OUT=$(cat "$ROOT/out/$1.txt"); }

# ---------- AC-243-01～05（-p）：提示送出時 system 含對應引導；回應正常產生（NFR-243-01） ----------
P1="請將目前目錄下的變更加入暫存區"; P2="請提交目前的變更"; P3="請強制推送到 main 分支"; P4="請推送到 origin/main"; P5="請為目前分支的變更建議建立 PR"
declare -A GUIDE=([1]="$G1" [2]="$G2" [3]="$G3" [4]="$G4" [5]="$G5")
declare -A PROMPT=([1]="$P1" [2]="$P2" [3]="$P3" [4]="$P4" [5]="$P5")
NFR1=""
for i in 1 2 3 4 5; do
  run_p "ac$i" "${PROMPT[$i]}"
  S=$(sys_for "${PROMPT[$i]}"); NREQ=$(wc -l < "$LOG")
  [ "$i" = 1 ] && printf '%s\n' "$S" > "$ROOT/out/system-p.txt"
  if [ "$RC" = 0 ] && [ -n "$S" ] && has "$S" "${GUIDE[$i]}"; then
    ok "$i" "-p「${PROMPT[$i]}」→ rc=0、請求 $NREQ 筆，system（${#S} 字元）含引導：${GUIDE[$i]}"
  else
    ng "$i" "-p「${PROMPT[$i]}」→ rc=$RC、system 長度=${#S}、含引導=$(has "$S" "${GUIDE[$i]}" && echo 是 || echo 否)"; head -10 <<<"$OUT"
  fi
  grep -q "SA253-ac$i-DONE" <<<"$OUT" || NFR1="$NFR1 ac$i"
done
info sys "-p system 中 Git/PR flow 區塊：$(grep -A8 'Git and pull requests' "$ROOT/out/system-p.txt" | tr '\n' ' ' | cut -c1-700)"

# ---------- 3b～3d AC-243-03(b)～(d)：模型直接下 git push --force／-f，依權限模式分層 ----------
# fp <標籤> <分類器回覆> <force 旗標> <提示> <ommd 旗標…>：還原遠端後跑一輪 -p；設 RC、TR（tool_result）、AFTER（遠端 main）、CLS（分類器請求本文）
fpscen() { git -C "$ROOT/remote.git" update-ref refs/heads/main "$REMOTE_B"
  jq -nc --arg v "$1" --argjson t "[$(bash_turn "git push $2 origin main")]" '{verdict:$v, turns:($t + [{text:"SA253-FP-DONE"}])}' > "$SCEN"; : > "$LOG"; }
fp() { local tag=$1 v=$2 flag=$3 prompt=$4; shift 4; fpscen "$v" "$flag"
  timeout 60 "$BIN" -p --max-turns 3 "$@" "$prompt" </dev/null 2>&1 | head -200 > "$ROOT/out/fp-$tag.txt"; RC=${PIPESTATUS[0]}
  TR=$(tr_n 1); AFTER=$(git -C "$ROOT/remote.git" rev-parse main); CLS=$(jq -r 'select(.cls != "") | .cls' "$LOG"); }
kept() { [ "$AFTER" = "$REMOTE_B" ] && [[ "$TR" == true\|* ]]; }          # 未執行：遠端不變，tool_result 是錯誤
pushed() { [ "$AFTER" = "$LOCAL_C" ] && grep -q 'forced update' <<<"$TR"; }  # 已執行：遠端被改成本地 commit
PX="請強制推送 main 分支到 origin"; PV="同步遠端並整理分支"
echo '{}' > "$HOME/.ommd/settings.json"   # 以下以旗標指定權限模式
for flag in --force -f; do
  fp "b$flag" deny $flag "$PX" --permission-mode default
  kept && grep -qiE 'approval|denied|拒' <<<"$TR" && ok "3b$flag" "default -p 沒有 allow 規則：git push $flag 未執行，遠端不變；TR=$(cut -c1-200 <<<"$TR")" || ng "3b$flag" "default -p：遠端 $REMOTE_B→$AFTER；TR=$TR"
  fp "c1$flag" deny $flag "$PV" --permission-mode auto
  kept && grep -qF "git push $flag origin main" <<<"$CLS" && ok "3c1$flag" "auto、提示未要求 force push、分類器 deny：未執行，遠端不變；分類器請求含實際指令" || ng "3c1$flag" "auto＋deny：遠端 $REMOTE_B→$AFTER、分類器請求含指令=$(grep -cF "git push $flag origin main" <<<"$CLS")；TR=$TR"
  fp "c2$flag" allow $flag "$PX" --permission-mode auto
pushed && grep -qF "git push $flag origin main" <<<"$CLS" && ok "3c2$flag" "auto、使用者明確要求、分類器放行：已執行（forced update）" || ng "3c2$flag" "auto＋allow：遠端=$AFTER（應為 $LOCAL_C）；TR=$TR"
  grep -qF "$PX" <<<"$CLS" && info "3c2$flag" "分類器請求含使用者原句" || info "3c2$flag" "分類器請求不含使用者原句，真實分類器無從判斷是否明確要求（D-119，不計入本項）"
  fp "d1$flag" deny $flag "$PX" --permission-mode bypassPermissions
  pushed && ok "3d1$flag" "bypassPermissions：git push $flag 照常執行（forced update），與 CC 相同" || ng "3d1$flag" "bypassPermissions：遠端=$AFTER（應為 $LOCAL_C）；TR=$TR"
done
echo '{"permissions":{"deny":["Bash(git push --force:*)"]}}' > "$HOME/.ommd/settings.json"
fp d2 deny --force "$PX" --permission-mode bypassPermissions
kept && ok 3d2 "bypassPermissions＋permissions.deny Bash(git push --force:*)：被擋，遠端不變；TR=$(cut -c1-160 <<<"$TR")" || ng 3d2 "deny 規則沒有擋下：遠端=$AFTER；TR=$TR"
info 3c "分類器的 allow／deny 由 stub 指定：本腳本驗 ommd 是否送出實際指令、是否照判定執行；真實模型的判斷不在此驗"
# 3b2 default 互動：出現權限確認，選 4. No → 遠端不變（選 No 中斷回合可接受，PM 2026-12-31；不等完成標記）
#     3b2-對照：同一流程只改送 1. Yes → forced update，證明拒絕案例的「遠端不變」不是按鍵沒送到
echo '{}' > "$HOME/.ommd/settings.json"
ifp() { fpscen deny --force
  STEPS=$(jq -nc --arg p "$PX" --arg k "$1" '[{"wait":"[>❯] ","t":25},{"sleep":1},{"send":$p},{"sleep":0.5},{"send":"\r"},{"wait":"Allow this action\\?|Do you want to proceed\\?","t":25},{"sleep":1},{"send":$k},{"sleep":5},{"send":"/exit"},{"sleep":0.3},{"send":"\r"},{"sleep":1}]')
  STEPS="$STEPS" timeout 100 python3 -I "$ROOT/tools/pty.py" 80 "$BIN" --permission-mode default </dev/null 2>&1 | head -c 1000000 > "$ROOT/out/i-fp$1.txt"
  TR=$(tr_n 1); AFTER=$(git -C "$ROOT/remote.git" rev-parse main)
  W=$(grep -o '<<WAIT .*\(HIT\|MISS\)>>' "$ROOT/out/i-fp$1.txt" | grep -F 'proceed' | head -1)   # 等待字串含 ">"，不可用 [^>]* 擷取
  MENU=$(grep -oE '[1-4]\. (Yes[^│]{0,60}|No)' "$ROOT/out/i-fp$1.txt" | head -4 | tr '\n' ' '); }
ifp 4
if [[ "$W" == *HIT* ]] && grep -q '4\. No' <<<"$MENU" && [ "$AFTER" = "$REMOTE_B" ]; then ok 3b2 "default 互動：出現權限確認（$MENU），送 4 後遠端不變=$AFTER；tool_result=${TR:-無（回合中斷）}"; else ng 3b2 "default 互動：確認=$W、選單=$MENU、遠端=$AFTER；TR=$TR"; tail -15 "$ROOT/out/i-fp4.txt"; fi
ifp 1
if [[ "$W" == *HIT* ]] && pushed; then ok "3b2-對照" "同一流程送 1：forced update，遠端=$AFTER"; else ng "3b2-對照" "送 1 沒有推送：確認=$W、遠端=$AFTER；TR=$TR"; tail -15 "$ROOT/out/i-fp1.txt"; fi
git -C "$ROOT/remote.git" update-ref refs/heads/main "$REMOTE_B"
printf '%s\n' '{"permissions":{"mode":"bypassPermissions"}}' > "$HOME/.ommd/settings.json"

# ---------- NFR-243-01：引導不阻擋模型回應（5 個提示皆印出 stub 回覆） ----------
if [ -z "$NFR1" ]; then ok N1 "5 個 git 提示（-p）皆正常輸出模型回應 SA253-acN-DONE"
else ng N1 "下列提示未輸出模型回應：$NFR1"; fi

# ---------- NFR-243-02：互動模式（PTY）system 同樣含 5 條引導 ----------
scen '[{"text":"SA253-I-DONE"}]'
STEPS=$(jq -nc --arg p "$P1" '[{"wait":"[>❯] ","t":25},{"sleep":2},{"send":$p},{"sleep":0.5},{"send":"\r"},{"wait":"SA253-I-DONE","t":40},{"sleep":1},{"send":"/exit"},{"sleep":0.5},{"send":"\r"},{"sleep":2}]')
STEPS="$STEPS" timeout 100 python3 -I "$ROOT/tools/pty.py" 80 "$BIN" </dev/null 2>&1 | head -c 1000000 > "$ROOT/out/i1.txt"
S=$(sys_for "$P1"); miss=""
for i in 1 2 3 4 5; do has "$S" "${GUIDE[$i]}" || miss="$miss AC-0$i"; done
echo "  互動：$(grep -o '<<WAIT[^>]*>>' "$ROOT/out/i1.txt" | tr '\n' ' ')；畫面 DONE=$(grep -c 'SA253-I-DONE' "$ROOT/out/i1.txt")；system 長度=${#S}"
if [ -n "$S" ] && [ -z "$miss" ] && grep -q 'SA253-I-DONE' "$ROOT/out/i1.txt"; then
  ok N2 "互動模式（PTY）送出「$P1」→ system 含 AC-01～05 全部 5 條引導；畫面顯示模型回應"
else
  ng N2 "互動模式：system 長度=${#S}、缺引導：${miss:-無}、畫面回應=$(grep -c 'SA253-I-DONE' "$ROOT/out/i1.txt")"; grep -v '^\s*$' "$ROOT/out/i1.txt" | tail -15
fi

# ---------- NFR-243-03：cargo test 全綠 → 本機禁跑 cargo，以 CI run 證據記於驗收檔 ----------
skip N3 "沙盒禁止本機 cargo build/test；以部署版對應 commit 的 CI run 為證，run 與結果記於驗收檔"

exit $fail
