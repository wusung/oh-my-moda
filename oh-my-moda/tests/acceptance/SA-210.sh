#!/usr/bin/env bash
# 驗收腳本 SA-210（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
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
ROOT="$SB/acc-SA-210-$$"; mkdir -p "$ROOT"/{scen,log,out} || exit 2
export HOME="$SB/SA-210-home"; mkdir -p "$HOME"
export OMMD_API_KEY="qa-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"

# 127.0.0.1 stub：base URL 帶情境名（http://127.0.0.1:PORT/<tag>），各情境互不干擾、可同時跑。
# scen/<tag>.json：{"turns":[…],"by":{"關鍵字":[…]},"sub":[…],"classifier":"deny|allow|500"}；turn＝{"tool","input"} 或 {"text","chunks","delay"}
# 不含 D-077 的版本會把整段歷史併進同一則使用者訊息，因此只看最後一段輸入：取最後一段文字，其中有多個關鍵字時以最後出現的為準。
# 回合序號＝最後一段輸入之後含 tool_result 的訊息數；log/<tag>.jsonl 逐請求記錄工具清單與 tool_result（含 is_error）。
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
            hit = False
            for b in reversed(blocks(m)):
                if b.get("type") == "tool_result": hit = True
                elif b.get("text"): text = b["text"]; break
            n += hit
            if text: break
        turns = sc.get("turns") or [{"text": "STUB-DONE"}]
        if users and any("SUBPROBE" in b.get("text", "") for b in blocks(users[0])): rec["kind"] = "sub"; turns = sc.get("sub") or turns
        by = {k: t for k, t in (sc.get("by") or {}).items() if k in text}
        if by: turns = by[max(by, key=text.rfind)]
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
VER=$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -1); echo "  ROOT=$ROOT；stub=$URL；$VER"
# D-195（FR-207-15）自 v0.11.0 起：會話名稱在上分隔線右端，輸入列只有「❯ 」；v0.10.x 以前是「[名稱] ❯ 」。未出版的建置（0.1.0）視為新版。
grep -qE '(^|[^0-9.])0\.([2-9]|10)\.[0-9]' <<<"$VER" && NAME_AT=prompt || NAME_AT=divider
# D-198（FR-308-01／02）自 v0.11.0 起：工作中按 Enter 後清空輸入列並列入排隊區；v0.10.x 以前文字留在輸入列。
[ $NAME_AT = prompt ] && QUEUE=no || QUEUE=yes
# D-200（REQ-315 FR-315-02）自 v0.11.0 起：使用者訊息與排隊項目以「❯ 」開頭；v0.10.x 以前是「> 」。
[ $NAME_AT = prompt ] && UP='>' || UP='❯'

# 2026-12-22 重驗改寫：全部以 tmux 120x40 真 TTY 擷取「目前畫面」判定（REQ AC-207-14／15），模型用 stub（可控制回應速度與工具呼叫），不依賴外部模型。
# 欄位：L=畫面 40 列；底部區六列（FR-207-14）＝進度列／分隔線／輸入列 ❯／分隔線／狀態列／模式列（閒置時進度列可空白，只驗後五列）。
T60=$(for i in $(seq 1 60); do printf 'LONG-LINE-%02d\\n' "$i"; done)
SLOW='{"text":"SLOW-BEGIN aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj SLOW-END","chunks":10,"delay":0.9}'
LONGCMD="sleep 3; echo $(printf 'abcdefghij%.0s' $(seq 1 20)) TOOLOUT"
SCEN=$(jq -nc --argjson slow "$SLOW" --arg long "$(printf '%b' "$T60")" --arg cmd "$LONGCMD" '{by:{"ask-fast":[{text:"FAST-REPLY"}],"ask-slow":[$slow],"ask-long":[{text:$long}],"ask-tool":[{tool:"bash",input:{command:$cmd}},{tool:"read",input:{path:"README"}},{text:"TOOLS-DONE"}],"queued-msg":[{text:"QUEUED-REPLY"}],"typed-while-busy":[{text:"OTHER-REPLY"}]},turns:[{text:"OTHER-REPLY"}]}')
HSUB=""; for t in fast slow esc tool auto long size name; do mk $t '{}' "$SCEN"; done
tui fast; tui slow; tui esc; tui tool --permission-mode bypassPermissions; tui auto --permission-prompts auto; tui long; tui size; tui name --name acc-name
for t in fast slow esc tool auto long size name; do wt $t '❯' 30 || echo "  [$t] 30 秒內未見提示符"; done; sleep 2
show() { echo "  ---- $1"; tail -n "${3:-8}" <<<"$2" | cut -c1-124 | sed 's/^/  | /'; }
# bottom <畫面> <working|idle> [欄寬] [會話名稱]：最後六列結構；不符時印原因
bottom() { python3 -I - "$1" "$2" "${3:-120}" "${4:-}" "$NAME_AT" <<'PY'
import re, sys
L = sys.argv[1].split("\n"); L = (L + [""] * 40)[:40] if len(L) < 40 else L[:40]
w = int(sys.argv[3]); name = sys.argv[4]; on_divider = sys.argv[5] == "divider"; b = [x.rstrip() for x in L[-6:]]; bad = []
div = lambda s: len(s) == w and set(s) == {"─"}
if sys.argv[2] == "working" and not re.search(r"… ?\(.*(s|tokens)", b[0]): bad.append("倒數第6列非進度列")
top = "─" * (w - len(name) - 3) + " " + name + " ─" if name and on_divider else "─" * w   # 名稱只用 ASCII
if b[1] != top: bad.append("倒數第5列上分隔線為「%s」，預期「%s」" % (b[1][-40:], top[-40:]))
prompt = "[%s] ❯" % name if name and not on_divider else "❯"
if not (b[2] == prompt or b[2].startswith(prompt + " ")): bad.append("倒數第4列為「%s」，預期以「%s 」開頭" % (b[2][:40], prompt))
if not div(b[3]): bad.append("倒數第3列非全寬分隔線")
if not ("moda" in b[4] and "proj" in b[4]): bad.append("倒數第2列非狀態列（cwd／模型）")
esc = " · esc to interrupt" if sys.argv[2] == "working" else ""   # 新格式（D-216，FR-315-10）只在工作中顯示
OLD_MODE = r"^(⏵⏵|⏸)( .+ on ·)? \(shift\+tab to cycle\) esc to interrupt \d+ agents(  .*)?$"
NEW_MODE = r"^  (⏵⏵|⏸) .+ on \(shift\+tab to cycle\)" + esc + r"( · (1 agent|[1-9]\d* agents))?(  .*)?$"
if not (re.search(OLD_MODE, b[5]) or re.search(NEW_MODE, b[5])): bad.append("末列「%s」不是%s的模式列" % (b[5], "工作中" if esc else "閒置"))
print("；".join(bad)); sys.exit(1 if bad else 0)
PY
}
IDLE=$(cap fast); show "閒置畫面末 12 列（[空白]列照印）" "$IDLE" 12
# 1 AC-207-01 歡迎框（產品名依 REQ-249 OQ-1 裁定為 oh my jet；其餘格式照 REQ）
W=$(hist fast | grep -A6 -m1 '^╭'); sed 's/^/  | /' <<<"$W"
grep -q '^│ Welcome to oh my jet!' <<<"$W" && grep -q '^│ Current directory: .*proj' <<<"$W" && grep -q '^│ Model: moda' <<<"$W" && grep -q '^╰─*╯' <<<"$W" && ok 1 "歡迎框含 Welcome／Current directory／Model，框線完整" || ng 1 "歡迎框不符"
# 9 AC-207-09（閒置輸入，尚未 Enter）＋3 AC-207-03＋14 AC-207-14 閒置
key fast "typed-idle"; sleep 1; C=$(cap fast); R=$(grep -m1 'typed-idle' <<<"$C"); echo "  [輸入列] $R"
grep -qE '^❯ typed-idle' <<<"$R" && ok 9 "提示符 ❯ 後緊接輸入文字" || ng 9 "輸入列為「$R」"
r=$(grep -n '❯' <<<"$C" | tail -1 | cut -d: -f1); up=$(sed -n "$((r-1))p" <<<"$C"); dn=$(sed -n "$((r+1))p" <<<"$C"); full=$(printf '─%.0s' $(seq 1 120))
[ "$up" = "$full" ] && [ "$dn" = "$full" ] && ok 3 "輸入列上下皆為全寬（120）分隔線" || ng 3 "輸入列（第 $r 列）上緣=$([ "$up" = "$full" ] && echo 全寬分隔線 || echo "「${up:0:40}」") 下緣=$([ "$dn" = "$full" ] && echo 全寬分隔線 || echo "「${dn:0:60}」")"
X=$(bottom "$C" idle) && ok 14a "閒置：畫面最後六列結構符合" || ng 14a "閒置：$X；輸入列在第 $r／40 列"
tm send-keys -t fast C-u; sleep 0.3
# 16 AC-207-16 會話名稱的位置：依版本只接受一種版面；縮放後重算
N1=$(cap name); X1=$(bottom "$N1" idle 120 acc-name); a=$?; tm resize-window -t name -x 60 -y 40; sleep 1.5; N2=$(cap name); X2=$(bottom "$N2" idle 60 acc-name); b=$?; show "具名會話 60 欄末 6 列" "$N2" 6
[ $a = 0 ] && [ $b = 0 ] && ok 16 "會話名稱位置符合（$NAME_AT），120 與 60 欄" || ng 16 "預期名稱在 $NAME_AT；120 欄：${X1:-符合}；60 欄：${X2:-符合}"
# 7a 空輸入 Enter 不產生任何輸出（對話區不得新增文字）
N0=$(hist fast | grep -c .); ent fast; sleep 1; N1=$(hist fast | grep -c .); D7=$(hist fast | grep . | tail -n +$N0 | cut -c1-50 | paste -sd/)
# 2／6／7 快速回應
key fast "ask-fast"; ent fast; wt fast 'FAST-REPLY' 20; sleep 1.5; C=$(hist fast); show "快速回應後畫面末 16 列" "$(cap fast | sed -e :a -e '/^\n*$/{$d;N;ba' -e '}')" 16
U=$(grep -nE "^$UP ask-fast" <<<"$C" | head -1 | cut -d: -f1); As=$(grep -nE '^● ?FAST-REPLY' <<<"$C" | head -1 | cut -d: -f1); B=""; [ -n "$U" ] && [ -n "$As" ] && B=$(sed -n "$((As-1))p" <<<"$C")
[ -n "$U" ] && [ -n "$As" ] && [ "$As" -gt "$U" ] && [ -z "$B" ] && ok 2 "「$UP 」使用者訊息、空行、「● 」助手回應" || ng 2 "對話區：使用者訊息「$UP ask-fast」$([ -n "$U" ] && echo 有 || echo "無（實際「$(grep -m1 'ask-fast' <<<"$C")」）")、助手「● 」$([ -n "$As" ] && echo 有 || echo 無)、前一列空行=$([ -n "$As" ] && [ -z "$(sed -n "$((As-1))p" <<<"$C")" ] && echo 是 || echo 否)"
DN='^✻ [^ ]+ for ([0-9]+m )?[0-9]+s · done [0-9]{1,2}:[0-9]{2} (AM|PM)$'; DC=$(grep -cE "$DN" <<<"$C")
[ "$DC" = 1 ] && ! grep -q 'Completed in' <<<"$C" && ok 6 "$(grep -E "$DN" <<<"$C")" || ng 6 "回應完成後「✻ <動詞過去式> for <時間> · done <時刻>」列數=$DC（預期 1）、舊字串 Completed in=$(grep -c 'Completed in' <<<"$C")（預期 0）"
AFTER=$(sed -n "${As:-1},\$p" <<<"$C"); SUG=$(grep -cE '^ *[0-9]+[.)] ' <<<"$AFTER"); LAB=$(grep -cE '^ *assistant *$' <<<"$C")
SUP=$(sed '/ask-fast/,$d' <<<"$C" | grep -cE 'Suggestions|^ *[0-9]+[.)] |^ *(/help|/exit|/clear|/config) *$')
[ "$N0" = "$N1" ] && [ "$SUP" = 0 ] && [ "$SUG" = 0 ] && [ "$LAB" = 0 ] && ok 7 "啟動時無建議清單、空 Enter 無任何輸出、回應後無編號建議清單、無獨立 assistant 標籤" || ng 7 "啟動與空 Enter 後建議 $SUP 列（預期 0）、空 Enter 非空白列 $N0→$N1（預期不變；尾端：$D7）、回應後編號建議 $SUG 列、assistant 標籤 $LAB 列"
# 4 AC-207-04：等待輸入時輸入框下方就要有模式列；送出後的字串另外印出供對照
M=$(cap auto | grep -m1 'shift+tab'); key auto ask-fast; ent auto; wt auto FAST-REPLY 20; echo "  [auto 模式列] 等待輸入時「$M」；送出後「$(hist auto | grep -m1 'shift+tab')」"; grep -qE '^ *⏵⏵ \(shift\+tab to cycle\) esc to interrupt [0-9]+ agents *$|^  ⏸ manual mode on \(shift\+tab to cycle\) *$' <<<"$M" && ok 4 "$M" || ng 4 "等待輸入時模式列「$M」；預期「⏵⏵ (shift+tab to cycle) esc to interrupt [數字] agents」，D-216 之後「  ⏸ manual mode on (shift+tab to cycle)」"
# 5／11／14b／12 模型工作中（stub 約 9 秒逐段輸出）
key slow "ask-slow"; ent slow; key esc "ask-slow"; ent esc; for i in $(seq 1 75); do [ -s "$ROOT/log/slow.jsonl" ] && [ -s "$ROOT/log/esc.jsonl" ] && break; sleep 0.2; done; sleep 2; key slow "typed-while-busy"; key esc "discard-me"; sleep 1; C=$(cap slow); ent slow; tm send-keys -t esc Escape; sleep 0.6; CQ=$(cap slow); show "工作中（已輸入 typed-while-busy）末 14 列" "$(sed -e :a -e '/^\n*$/{$d;N;ba' -e '}' <<<"$C")" 14
grep -q 'SLOW-END' <<<"$C" && echo "  注意：擷取時回應已結束"
PR='^(·|✢|\*|✶|✻|✽) [^ ]+… \(([0-9]+m )?[0-9]+s · ↓ ([0-9]{1,3}|[1-9][0-9]*\.[0-9]k) tokens( · (thinking|still thinking|thinking more|thinking some more|thought for [0-9]+s))?\)$'; P=$(grep -cE "$PR" <<<"$C"); wt slow 'SLOW-END' 20; sleep 2; Q=$(cap slow | grep -cE '^(·|✢|\*|✶|✻|✽) [^ ]+…')
[ "$P" = 1 ] && [ "$Q" = 0 ] && ok 5 "工作中：$(grep -E "$PR" <<<"$C")；完成後消失" || ng 5 "工作中「<符號> <動詞>… (<時間> · ↓ <n> tokens)」列數=$P（預期 1）、完成後=$Q（預期 0）"
grep -qE '^❯ .*typed-while-busy' <<<"$C" && [ "$P" -ge 1 ] && ok 11 "工作中輸入列可編輯且進度列同時顯示" || ng 11 "工作中輸入列 ❯ 含所輸入文字=$(grep -qE '^❯ .*typed-while-busy' <<<"$C" && echo 是 || echo "否（實際「$(grep -m1 'typed-while-busy' <<<"$C" | cut -c1-90)」）")、進度列=$P"
X=$(bottom "$C" working) && ok 14b "工作中：畫面最後六列結構符合" || ng 14b "工作中：$X"
# 11b 工作中按 Enter：依版本只接受一種畫面
n=$(grep -n '^❯' <<<"$CQ" | tail -1 | cut -d: -f1); IQ=$(sed -n "${n:-1}p" <<<"$CQ" | grep -cE '^❯ .*typed-while-busy'); LQ=$(sed "${n:-1}d" <<<"$CQ" | grep -cE "^$UP typed-while-busy\$");   # 最後一個 ❯ 列是輸入列
MQ=$(grep -cE '^  ⎿  Queued$' <<<"$CQ"); show "工作中按 Enter 後末 10 列" "$CQ" 10
if [ $QUEUE = yes ]; then WANT=0/1/1; else WANT=1/0/0; fi
if grep -q 'SLOW-END' <<<"$CQ"; then skip 11b "擷取時回應已結束，無法判定"
elif [ "$IQ/$LQ/$MQ" = $WANT ]; then ok 11b "工作中按 Enter 後的畫面符合版本（有排隊區=$QUEUE）"
else ng 11b "輸入列含該文字／排隊項目／Queued 列數=$IQ/$LQ/$MQ，預期 $WANT（有排隊區=$QUEUE）"; fi
# 12 Enter 送出工作中輸入的文字；Esc 取消且不提交；左右鍵移動游標
wt slow 'OTHER-REPLY' 12; E1=$(req slow 'select(.kind=="main")|.user' | grep -c 'typed-while-busy')
E2=$(hist esc | grep -c 'SLOW-END'); E3=$(req esc 'select(.kind=="main")|.user' | grep -c 'discard-me'); show "Esc 後末 8 列" "$(cap esc | sed -e :a -e '/^\n*$/{$d;N;ba' -e '}')" 8
# 輸入列＝畫面最後一個以 ❯ 開頭的列（對話區的使用者訊息也以 ❯ 開頭）。左右鍵移動游標不在本條驗收（REQ-207 FR-207-12，屬 SA-303／REQ-335），只記錄。
key long "ac"; tm send-keys -t long Left; key long "b"; sleep 0.8; LR=$(cap long | grep '^❯' | tail -1 | cut -c1-60); echo "  [左鍵後插入] $LR"; grep -qE '^❯ abc *$' <<<"$LR" && E4=1 || E4=0; tm send-keys -t long C-u; sleep 0.3
info 12-cursor "左鍵後插入得 abc=$E4（不判定）；輸入列「$LR」"
[ "$E1" -ge 1 ] && [ "$E2" = 0 ] && [ "$E3" = 0 ] && ok 12 "Enter 送出、Esc 中斷不提交" || ng 12 "Enter 送出=$E1（≥1）、Esc 後仍輸出到結尾=$E2（0）、Esc 後文字被提交=$E3（0）"
# 8 AC-207-08 長輸出自動捲動
key long "ask-long"; ent long; wt long 'LONG-LINE-60' 20; sleep 1.5; C=$(cap long); grep -q 'LONG-LINE-60' <<<"$C" && ! grep -q 'LONG-LINE-01' <<<"$C" && hist long | grep -q 'LONG-LINE-01' && ok 8 "60 行輸出後最新行可見、舊行捲入歷史" || ng 8 "最新行不可見或未捲動"
# 13／15 工具呼叫中與完成後
key tool "ask-tool"; ent tool; wt tool 'Bash|bash' 15; sleep 1; key tool "busy-tool"; sleep 0.6; C1=$(cap tool); wt tool 'TOOLS-DONE' 20; sleep 1.5; C2=$(cap tool)
show "工具執行中末 12 列" "$(sed -e :a -e '/^\n*$/{$d;N;ba' -e '}' <<<"$C1")" 12; show "工具完成後末 14 列" "$(sed -e :a -e '/^\n*$/{$d;N;ba' -e '}' <<<"$C2")" 14
HD=$(hist tool | grep -nE '^(●|\*|⏺) ?(Bash|bash)' | head -1); NX=$(hist tool | sed -n "$(( ${HD%%:*} + 1 ))p" 2>/dev/null); HL=${HD#*:}
[ -n "$HD" ] && [ ${#HL} -le 120 ] && ! grep -qE '^ *[a-j]{10}' <<<"$NX" && ok 13 "工具標頭單行 ${#HL} 字元、未折行：$(cut -c1-90 <<<"$HL")" || ng 13 "標頭「$HL」（${#HL} 字元）、下一列「$(cut -c1-60 <<<"$NX")」"
X1=$(bottom "$C1" working); a=$?; X2=$(bottom "$C2" idle); b=$?; grep -qE '^❯ .*busy-tool' <<<"$C1"; c=$?
[ $a = 0 ] && [ $b = 0 ] && [ $c = 0 ] && ok 15 "工具執行中與完成後底部區皆固定、執行中可輸入" || ng 15 "執行中：${X1:-符合}；完成後：${X2:-符合}；執行中輸入列可輸入=$([ $c = 0 ] && echo 是 || echo 否)"
# FR-207-14 終端縮放後分隔線跟著變寬（AC-207-14 的補測，只記錄）
tm resize-window -t size -x 90 -y 40; sleep 1.5; echo "  [縮放 120→90] 分隔線寬：$(cap size | grep -E '^─+' | while read -r l; do echo ${#l}; done | sort -u | paste -sd,)"
skip 10 "cargo test --workspace 需原始碼與編譯，沙盒內不可單獨重跑（CI 證據見驗收檔）"
exit $fail
