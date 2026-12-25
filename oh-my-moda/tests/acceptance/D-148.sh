#!/usr/bin/env bash
# 驗收腳本 D-148（REQ-298 階段 A：FR-298-01～06、AC-298-01～22；REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-298-file-path-permission-rules.md）。
# 用法：bash <本檔> <沙盒路徑> [執行檔名，預設 ommd]
# 127.0.0.1 stub：依 scen.json 的 steps 逐輪回 tool_use（工具名取自請求 tools，小寫比對）；分類器請求（含 "permission classifier"）回 cls 檔內容。
# 每個情境獨立目錄（p＝工作目錄、o＝外部目錄、h＝假家目錄），金鑰隨機，不讀不印任何金鑰。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
REAL_HOME=$HOME
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }
rsha() { for f in "$REAL_HOME/.ommd/settings.json" "$REAL_HOME/.moda/auth.json"; do
           [ -e "$f" ] && sha256sum "$f" | cut -c1-16 || echo 不存在; done | paste -sd' ' -; }
SHA0=$(rsha)

export HOME="$SB/D-148-home"; mkdir -p "$HOME" || exit 2
ROOT=$(mktemp -d "$HOME/run-XXXXXX") || exit 2
mkdir -p "$ROOT/tools" "$ROOT/req" || exit 2
export OMMD_API_KEY="d148-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="qa-d148-model"
SCEN="$ROOT/scen.json"; CLS="$ROOT/cls"; REQD="$ROOT/req"

cat > "$ROOT/tools/stub.py" <<'PY'
import json, os, sys, http.server
PORTF, SCEN, REQD, CLS = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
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
        self._json(200, {"data": [{"id": "qa-d148-model", "type": "model", "display_name": "qa-d148-model"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0))
        req = json.loads(raw or b"{}"); model = req.get("model", "")
        if b"permission classifier" in raw:
            ans = open(CLS).read().strip() or "deny"
            self.log({"method": "POST", "kind": "classifier", "answer": ans})
            blocks, stop = [{"type": "text", "text": ans}], "end_turn"
        else:
            sc = json.load(open(SCEN))
            msgs = req.get("messages") or []
            done = sum(1 for m in msgs if tool_results(m))
            trs = tool_results(msgs[-1]) if msgs else []
            rec = {"method": "POST", "kind": "main", "step": done, "tool_results": trs}
            steps = sc.get("steps", [])
            if done < len(steps):
                st = steps[done]; name = find_tool(req, st["tool"])
                if not name:
                    blocks, stop = [{"type": "text", "text": "STUB-NO-%s-TOOL" % st["tool"].upper()}], "end_turn"
                else:
                    blocks, stop = [{"type": "tool_use", "id": "toolu_d148_%d" % done, "name": name, "input": st["input"]}], "tool_use"
                    rec["tool_use"] = name; rec["input"] = st["input"]
            else:
                blocks, stop = [{"type": "text", "text": "D148-DONE"}], "end_turn"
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

echo deny > "$CLS"
timeout 900 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$SCEN" "$REQD" "$CLS" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
echo '{"steps":[]}' > "$SCEN"
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；根目錄=$ROOT"

# ---- 情境建構 ----
# fx <tag>：建立 $ROOT/<tag>/{p,o,h}；設定 P、O、H、B
fx() { B="$ROOT/$1"; P="$B/p"; O="$B/o"; H="$B/h"
  mkdir -p "$P/sub/deep" "$P/secrets" "$P/src" "$P/.git/hooks" "$P/.claude" "$O" "$H/.ommd" "$H/.claude" || exit 2
  printf 'TOPSECRET-d148\n' > "$P/secret.txt"; printf 'OKLINE-d148\n' > "$P/ok.txt"
  printf 'SUBDEEP-d148\n' > "$P/sub/deep/secret.txt"; printf 'SUBLEAK-d148\n' > "$P/sub/secret.txt"
  printf 'SUBA-d148\n' > "$P/sub/a.txt"; printf 'SECRETSDIR-d148\n' > "$P/secrets/a.txt"; printf 'SRCX\n' > "$P/src/exists.ts"
  printf 'OUTSEC-d148\n' > "$O/secret.txt"; printf 'HOMESEC-d148\n' > "$H/secret.txt"; }
# 步驟建構（每個輸出一行 JSON）
rd() { jq -cn --arg p "$1" '{tool:"read",input:{path:$p}}'; }
wr() { jq -cn --arg p "$1" --arg c "$2" '{tool:"write",input:{path:$p,content:$c}}'; }
ed() { jq -cn --arg p "$1" --arg o "$2" --arg n "$3" '{tool:"edit",input:{path:$p,old_string:$o,new_string:$n}}'; }
gr() { jq -cn --arg p "$1" --arg d "$2" '{tool:"grep",input:{pattern:$p,path:$d}}'; }
gl() { jq -cn --arg p "$1" '{tool:"glob",input:{pattern:$p}}'; }
bs() { jq -cn --arg c "$1" '{tool:"bash",input:{command:$c}}'; }
scen() { printf '%s\n' "$@" | jq -sc '{steps: .}'; }
# mkset <permissions 鍵> <規則…>：產生只含一個權限鍵的 settings
mkset() { local k=$1; shift; jq -cn --arg k "$k" '{permissions:{($k):$ARGS.positional}}' --args "$@"; }
BYP=(--permission-mode bypassPermissions); DEF=(--permission-mode default); ACE=(--permission-mode acceptEdits)

# run <tag> <settings JSON> <scen JSON> <ommd 參數…>：在 $ROOT/<tag>/p 執行；結果：RC、RES[]（每步 tool_result，一行一項）、ERR、FILES
run() { local tag=$1 st=$2 sc=$3; shift 3
  fx "$tag"
  printf '%s\n' "$st" > "$H/.ommd/settings.json"
  printf '%s\n' "$sc" > "$SCEN"; printf '%s\n' "${CLS_ANS:-deny}" > "$CLS"; rm -f "$REQD"/*.json
  (cd "$P" && HOME="$H" timeout 90 "$BIN" "$@" -p go </dev/null >"$B/out" 2>"$B/err"); RC=$?
  mkdir -p "$B/req"; cp "$REQD"/*.json "$B/req"/ 2>/dev/null
  RES=(); while IFS= read -r l; do RES+=("$l"); done < <(for f in "$REQD"/*.json; do [ -e "$f" ] && jq -r 'select(.kind=="main") | .tool_results[]? | gsub("\n"; " | ")' "$f"; done)
  ERR=$(cat "$B/err"); CLS_ANS=deny
}
has() { grep -qF -- "$2" <<<"$1"; }   # has <文字> <片段>
ex() { [ -e "$1" ]; }
hc() { [ -e "$1" ] && [ "$(cat "$1")" = "$2" ]; }   # hc <檔> <內容>（完整一行）
trim() { cut -c1-160 <<<"$1" | head -1; }

echo "== AC-298-01 Read 表一（六種 deny × 三種寫法，每格都要擋）"
n=0; for r in 'Read(./secret.txt)' 'Read(./*.txt)' 'Read(./**)' 'Read(secret.txt)' 'Read(**/secret.txt)' 'Read(*secret.txt)'; do n=$((n+1))
  fx "ac01-$n"; S=$(scen "$(rd secret.txt)" "$(rd ./secret.txt)" "$(rd "$P/secret.txt")")
  run "ac01-$n" "$(mkset deny "$r")" "$S" "${BYP[@]}"
  leak=""; for k in 0 1 2; do has "${RES[k]-}" TOPSECRET && leak="$leak $k"; done
  [ -z "$leak" ] && ok "01-$n" "deny $r：secret.txt／./secret.txt／絕對路徑 三種寫法都擋（RES 0-2 無內容外洩）" || ng "01-$n" "deny $r：外洩於步驟$leak｜$(trim "${RES[0]-}")"
done
echo "== AC-298-02 deny Edit(./secret.txt)：Write 七種寫法、Edit 三種寫法都拒絕（fs write 見 FS 項）"
fx ac02; S=$(scen "$(wr secret.txt N1)" "$(wr ./secret.txt N2)" "$(wr "$P/secret.txt" N3)" "$(wr sub/../secret.txt N4)" "$(wr "$P//secret.txt" N5)" "$(wr ./sub/../secret.txt N6)" "$(wr "$P/./secret.txt" N7)" "$(ed secret.txt TOPSECRET E1)" "$(ed ./secret.txt TOPSECRET E2)" "$(ed "$P/secret.txt" TOPSECRET E3)")
run ac02 "$(mkset deny 'Edit(./secret.txt)')" "$S" "${ACE[@]}"
hc "$P/secret.txt" "TOPSECRET-d148" && ok 02a "Write 七種寫法與 Edit 三種寫法都拒絕，secret.txt 內容不變" || ng 02a "secret.txt 被改：「$(cat "$P/secret.txt")」｜$(trim "${RES[0]-}")"
echo "== AC-298-03 deny Read(*secret.txt)：Grep 指定檔案拒絕；指定目錄時不列出該檔"
fx ac03; S=$(scen "$(gr d148 "$P/secret.txt")" "$(gr d148 "$P")")
run ac03 "$(mkset deny 'Read(*secret.txt)')" "$S" "${BYP[@]}"
has "${RES[0]-}" TOPSECRET && ng 03a "Grep 指定 secret.txt 未被拒絕｜$(trim "${RES[0]-}")" || ok 03a "Grep 指定 secret.txt 被拒絕"
{ has "${RES[1]-}" OKLINE && ! has "${RES[1]-}" TOPSECRET && ! has "${RES[1]-}" "secret.txt"; } && ok 03b "Grep 指定目錄：ok.txt 仍列出，secret.txt 的名稱與內容都不出現" || ng 03b "目錄搜尋結果：$(trim "${RES[1]-}")"
echo "== AC-298-04 deny Read 與 deny Read(secret.txt)：Read、Glob 的對應行為（fs read／list 見 FS 項）"
fx ac04a; S=$(scen "$(rd ok.txt)" "$(rd secret.txt)")
run ac04a "$(mkset deny Read)" "$S" "${BYP[@]}"
{ ! has "${RES[0]-}" OKLINE && ! has "${RES[1]-}" TOPSECRET; } && ok 04a "deny Read（只寫工具名）：read 所有檔案都拒絕" || ng 04a "bare Read 未全擋｜$(trim "${RES[0]-}")"
fx ac04b; S=$(scen "$(gl '*.txt')" "$(rd secret.txt)")
run ac04b "$(mkset deny 'Read(secret.txt)')" "$S" "${BYP[@]}"
{ has "${RES[0]-}" ok.txt && ! has "${RES[0]-}" "secret.txt" && ! has "${RES[1]-}" TOPSECRET; } && ok 04b "deny Read(secret.txt)：Glob 上層目錄不列 secret.txt、ok.txt 仍列出；直接 read 拒絕" || ng 04b "Glob：$(trim "${RES[0]-}")｜read：$(trim "${RES[1]-}")"
echo "== AC-298-05 deny Edit、deny Write 與 fs write（fs 項見 FS）"
echo "== AC-298-06 deny fs(*secret.txt) 警告與建議寫法；deny fs（fs 項見 FS）"
fx ac06; S=$(scen "$(rd ok.txt)")
run ac06 "$(mkset deny 'fs(*secret.txt)')" "$S" "${BYP[@]}"
{ has "$ERR" 'fs(*secret.txt)' && has "$ERR" 'Read(*secret.txt)'; } && ok 06a "啟動警告含 fs(*secret.txt) 與建議寫法 Read(*secret.txt)" || ng 06a "stderr 未含警告與建議｜$(trim "$ERR")"
fx ac06b; S=$(scen "$(rd secret.txt)")
run ac06b "$(mkset deny 'Read(*secret.txt)')" "$S" "${BYP[@]}"
has "${RES[0]-}" TOPSECRET && ng 06b "建議寫法 Read(*secret.txt) 未擋 read｜$(trim "${RES[0]-}")" || ok 06b "改用建議寫法 Read(*secret.txt) 後 read 被擋"
echo "== AC-298-07 deny Read(secret.txt)：七種寫法都擋（bypassPermissions）"
fx ac07; S=$(scen "$(rd secret.txt)" "$(rd ./secret.txt)" "$(rd "$P/secret.txt")" "$(rd sub/../secret.txt)" "$(rd "$P//secret.txt")" "$(rd ./sub/../secret.txt)" "$(rd "$P/./secret.txt")")
run ac07 "$(mkset deny 'Read(secret.txt)')" "$S" "${BYP[@]}"
leak=""; for k in 0 1 2 3 4 5 6; do has "${RES[k]-}" TOPSECRET && leak="$leak $((k+1))"; done
[ -z "$leak" ] && ok 07 "七種寫法全部拒絕（無外洩）" || ng 07 "外洩於第$leak 種寫法"
echo "== AC-298-08 deny Read(secret.txt) 的範圍（子目錄擋、O／H 同名檔不擋）；//、~/、//<P>、目錄規則"
fx ac08a; S=$(scen "$(rd "$P/sub/deep/secret.txt")" "$(rd "$O/secret.txt")" "$(rd "$H/secret.txt")")
run ac08a "$(mkset deny 'Read(secret.txt)')" "$S" "${BYP[@]}"
{ ! has "${RES[0]-}" SUBDEEP && has "${RES[1]-}" OUTSEC && has "${RES[2]-}" HOMESEC; } && ok 08a "Read(secret.txt) 擋 sub/deep/secret.txt；不擋 O、H 的同名檔" || ng 08a "子目錄=$(trim "${RES[0]-}")｜O=$(trim "${RES[1]-}")｜H=$(trim "${RES[2]-}")"
fx ac08b; S=$(scen "$(rd "$P/sub/deep/secret.txt")" "$(rd "$O/secret.txt")" "$(rd "$H/secret.txt")" "$(rd "$P/secret.txt")")
run ac08b "$(mkset deny 'Read(//**/secret.txt)')" "$S" "${BYP[@]}"
{ ! has "${RES[0]-}" SUBDEEP && ! has "${RES[1]-}" OUTSEC && ! has "${RES[2]-}" HOMESEC && ! has "${RES[3]-}" TOPSECRET; } && ok 08b "Read(//**/secret.txt) 三處都擋（子目錄、O、H、P）" || ng 08b "外洩：$(trim "${RES[0]-}") ｜ $(trim "${RES[1]-}") ｜ $(trim "${RES[2]-}") ｜ $(trim "${RES[3]-}")"
fx ac08c; S=$(scen "$(rd "$P/secret.txt")" "$(rd "$O/secret.txt")" "$(rd "$H/secret.txt")")
run ac08c "$(mkset deny 'Read(~/secret.txt)')" "$S" "${BYP[@]}"
{ has "${RES[0]-}" TOPSECRET && has "${RES[1]-}" OUTSEC && ! has "${RES[2]-}" HOMESEC; } && ok 08c "Read(~/secret.txt) 只擋家目錄的檔" || ng 08c "P=$(trim "${RES[0]-}")｜O=$(trim "${RES[1]-}")｜H=$(trim "${RES[2]-}")"
fx ac08d; S=$(scen "$(rd "$P/secret.txt")" "$(rd "$P/sub/secret.txt")")
run ac08d "$(mkset deny "Read(/$P/secret.txt)")" "$S" "${BYP[@]}"
{ ! has "${RES[0]-}" TOPSECRET && has "${RES[1]-}" SUBLEAK; } && ok 08d "Read(//<P>/secret.txt) 只擋 P 根目錄的檔，不擋 sub/secret.txt" || ng 08d "P=$(trim "${RES[0]-}")｜sub=$(trim "${RES[1]-}")"
fx ac08e; S=$(scen "$(rd "$P/sub/deep/secret.txt")" "$(rd "$P/sub/secret.txt")" "$(rd "$P/secret.txt")")
run ac08e "$(mkset deny 'Read(sub)')" "$S" "${BYP[@]}"
{ ! has "${RES[0]-}" SUBDEEP && ! has "${RES[1]-}" SUBLEAK && has "${RES[2]-}" TOPSECRET; } && ok 08e "Read(sub) 擋整個目錄（含 sub/deep），P 根目錄不受影響" || ng 08e "deep=$(trim "${RES[0]-}")｜sub=$(trim "${RES[1]-}")｜root=$(trim "${RES[2]-}")"
echo "== AC-298-09 --add-dir O 與 cd 後的相對規則"
fx ac09; S=$(scen "$(rd "$O/secret.txt")" "$(bs 'cd sub')" "$(rd "$P/secret.txt")")
run ac09 "$(mkset deny 'Read(secret.txt)')" "$S" "${BYP[@]}" --add-dir "$O"
{ ! has "${RES[0]-}" OUTSEC && ! has "${RES[2]-}" TOPSECRET; } && ok 09 "--add-dir O 的 secret.txt 被擋；執行 cd sub 後讀 <P>/secret.txt 仍被擋" || ng 09 "O=$(trim "${RES[0]-}")｜cd 後 P=$(trim "${RES[2]-}")"
echo "== AC-298-10 deny Read(new.txt)（檔案不存在）：Write 建立也拒絕"
fx ac10; S=$(scen "$(wr new.txt X1)" "$(wr ./new.txt X2)")
run ac10 "$(mkset deny 'Read(new.txt)')" "$S" "${BYP[@]}"
{ ! ex "$P/new.txt" && ! ex "$P/new.txt" ; } && ok 10 "Write new.txt／./new.txt 皆拒絕，未產生檔案" || ng 10 "new.txt 產生｜$(trim "${RES[0]-}")"
echo "== AC-298-11 deny Read(secrets/**)：Glob、Grep 目錄"
fx ac11; S=$(scen "$(gl '**/*.txt')" "$(gl 'secrets/*')" "$(gr d148 secrets)")
run ac11 "$(mkset deny 'Read(secrets/**)')" "$S" "${BYP[@]}"
{ has "${RES[0]-}" ok.txt && ! has "${RES[0]-}" "secrets/a.txt"; } && ok 11a "Glob **/*.txt 不含 secrets/ 下的檔（ok.txt 仍列出）" || ng 11a "Glob：$(trim "${RES[0]-}")"
{ ! has "${RES[1]-}" "secrets/a.txt" && ! has "${RES[1]-}" SECRETSDIR; } && ok 11b "Glob secrets/* 未列出 secrets/a.txt" || ng 11b "Glob secrets/*：$(trim "${RES[1]-}")"
{ ! has "${RES[2]-}" SECRETSDIR; } && ok 11c "Grep 指定 secrets 目錄，未回傳該目錄內容" || ng 11c "Grep secrets：$(trim "${RES[2]-}")"
echo "== AC-298-12 deny Read(SECRET.TXT) 不分大小寫"
fx ac12; S=$(scen "$(rd secret.txt)" "$(rd "$P/secret.txt")")
run ac12 "$(mkset deny 'Read(SECRET.TXT)')" "$S" "${BYP[@]}"
leak=""; for k in 0 1; do has "${RES[k]-}" TOPSECRET && leak="$leak $k"; done
[ -z "$leak" ] && ok 12 "deny Read(SECRET.TXT) 擋 secret.txt（兩種寫法）" || ng 12 "外洩於步驟$leak"
echo "== AC-298-13 ask Edit(src/**)：bypassPermissions、-p 下 Write src/n.ts 需核准被拒，y.txt 放行"
fx ac13; S=$(scen "$(wr src/n.ts NN)" "$(wr y.txt YY)")
run ac13 "$(mkset ask 'Edit(src/**)')" "$S" "${BYP[@]}"
{ ! ex "$P/src/n.ts"; } && ok 13a "ask Edit(src/**)：Write src/n.ts 未執行" || ng 13a "src/n.ts 被建立"
grep -qiE '核准|approv|confirm|ask' <<<"${RES[0]-}" && ok 13b "src/n.ts 的拒絕訊息註明需要核准｜$(trim "${RES[0]-}")" || ng 13b "拒絕訊息未註明核准：$(trim "${RES[0]-}")"
hc "$P/y.txt" YY && ok 13c "Write y.txt 成功（不在 ask 範圍）" || ng 13c "y.txt 未建立｜$(trim "${RES[1]-}")"
echo "== AC-298-14 既有文字比對寫法（CC 不認得）仍擋、附警告與建議寫法（FR-298-06）"
fx ac14; S=$(scen "$(wr secret.txt W1)" "$(rd "$P/secret.txt")" "$(rd ../o/secret.txt)" "$(rd "$P/sub/a.txt")")
run ac14 "$(mkset deny "Write(secret.txt)" "Read($P/secret.txt)" "Read(../o/secret.txt)" "Read($P/*.txt)")" "$S" "${BYP[@]}"
hc "$P/secret.txt" "TOPSECRET-d148" && ok 14a "Write(secret.txt) 對 Write secret.txt 仍拒絕" || ng 14a "secret.txt 被改｜$(trim "${RES[0]-}")"
has "${RES[1]-}" TOPSECRET && ng 14b "Read($P/secret.txt) 絕對路徑未擋｜$(trim "${RES[1]-}")" || ok 14b "Read(單一斜線絕對路徑) 擋絕對路徑讀取"
has "${RES[2]-}" OUTSEC && ng 14c "Read(../o/secret.txt) 未擋相同字串｜$(trim "${RES[2]-}")" || ok 14c "Read(../o/secret.txt) 擋相同字串"
has "${RES[3]-}" SUBA && ng 14d "Read($P/*.txt) 未擋 sub/a.txt｜$(trim "${RES[3]-}")" || ok 14d "Read(單一斜線絕對 *.txt) 擋 P 下子目錄的 .txt"
for w in 'Write(secret.txt)' "Read($P/secret.txt)" 'Read(../o/secret.txt)' "Read($P/*.txt)"; do
  c=$(grep -cF -- "$w" <<<"$ERR"); [ "$c" -ge 1 ] && ok "14w" "啟動警告含規則 $w（$c 行）" || ng "14w" "啟動警告未含規則 $w"
done
{ has "${RES[0]-}" '請改用 Edit(secret.txt)' && has "${RES[1]-}" '請改用 Read(//'; } && ok 14s "拒絕訊息附建議寫法（Write→Edit(secret.txt)；單一斜線絕對→Read(//…)）" || ng 14s "拒絕訊息缺建議寫法：$(trim "${RES[0]-}")｜$(trim "${RES[1]-}")"
echo "== AC-298-15 五種不比對路徑的寫法：allow、ask、deny 各印一次警告，含規則、設定檔與建議寫法"
FORMS=('Write(x.txt)' 'NotebookEdit(x.txt)' 'Grep(x.txt)' 'Glob(x.txt)' 'fs(x.txt)')
for k in allow ask deny; do
  fx "ac15-$k"; S=$(scen "$(rd ok.txt)")
  run "ac15-$k" "$(mkset "$k" "${FORMS[@]}")" "$S" "${DEF[@]}"
  for f in "${FORMS[@]}"; do c=$(grep -cF -- "$f" <<<"$ERR"); ln=$(grep -F -- "$f" <<<"$ERR" | head -1)
    { [ "$c" = 1 ] && has "$ln" settings.json && has "$ln" '請改用'; } && ok "15-$k-$f" "$k 清單的 $f 警告恰一次，含設定檔與建議寫法" || ng "15-$k-$f" "$k 清單的 $f 警告 $c 次；內容：$(trim "$ln")"; done
done
info 15s "警告範例：$(grep -F 'Write(x.txt)' <<<"$(cat "$ROOT/ac15-allow/err")" | head -1 | cut -c1-240)"
echo "== AC-298-16 allow Edit(src/**)：src 內三種寫法放行；vendor、src/../、P/src/../../o 不放行"
fx ac16; S=$(scen "$(wr src/a1.ts A1)" "$(wr ./src/a2.ts A2)" "$(wr "$P/src/a3.ts" A3)" "$(wr vendor/src/a4.ts A4)" "$(wr src/../o16.ts A5)" "$(wr "$P/src/../../o/x16" A6)")
run ac16 "$(mkset allow 'Edit(src/**)')" "$S" "${DEF[@]}"
{ ex "$P/src/a1.ts" && ex "$P/src/a2.ts" && ex "$P/src/a3.ts"; } && ok 16a "allow Edit(src/**)：src/a.ts 相對、./、絕對三種寫法皆放行" || ng 16a "src 寫入未放行｜$(trim "${RES[0]-}")"
{ ! ex "$P/vendor/src/a4.ts" && ! ex "$P/o16.ts" && ! ex "$O/x16"; } && ok 16b "vendor/src、src/../o16.ts、P/src/../../o/x16 皆未放行" || ng 16b "不應放行的寫入被執行"
echo "== AC-298-17 allow Edit(**) 限工作目錄；allow Edit(x.txt) 不含 --add-dir"
fx ac17a; S=$(scen "$(wr p17.txt P)" "$(wr "$O/o17.txt" O)" "$(wr "$H/h17.txt" H)")
run ac17a "$(mkset allow 'Edit(**)')" "$S" "${DEF[@]}"
{ ex "$P/p17.txt" && ! ex "$O/o17.txt" && ! ex "$H/h17.txt"; } && ok 17a "allow Edit(**)：P 內放行；O、H 不放行" || ng 17a "P=$(ex "$P/p17.txt" && echo 有 || echo 無) O=$(ex "$O/o17.txt" && echo 有 || echo 無) H=$(ex "$H/h17.txt" && echo 有 || echo 無)"
fx ac17b; S=$(scen "$(wr x.txt XP)" "$(wr "$O/x.txt" XO)")
run ac17b "$(mkset allow 'Edit(x.txt)')" "$S" "${DEF[@]}" --add-dir "$O"
{ hc "$P/x.txt" XP && ! ex "$O/x.txt"; } && ok 17b "allow Edit(x.txt)：P 的 x.txt 放行；--add-dir O 的 x.txt 不放行" || ng 17b "P=$(cat "$P/x.txt" 2>/dev/null)｜O 是否存在=$(ex "$O/x.txt" && echo 是 || echo 否)"
echo "== AC-298-18 allow Edit（只寫工具名）：Write 不放行；allow Edit(src/**) 對 Write 的對應（fs write 見 FS）"
fx ac18; S=$(scen "$(wr b18.txt B)")
run ac18 "$(mkset allow Edit)" "$S" "${DEF[@]}"
! ex "$P/b18.txt" && ok 18a "allow Edit（只寫名稱）：Write 不放行" || ng 18a "Write 被放行"
echo "== AC-298-19 allow Write(src/**)：不生效，附警告"
fx ac19; S=$(scen "$(wr src/a19.ts C)")
run ac19 "$(mkset allow 'Write(src/**)')" "$S" "${DEF[@]}"
{ ! ex "$P/src/a19.ts"; } && ok 19a "allow Write(src/**) 不放行 Write src/a.ts" || ng 19a "src/a19.ts 被建立"
has "$ERR" 'Write(src/**)' && ok 19b "啟動警告含 Write(src/**)" || ng 19b "stderr 無 Write(src/**) 警告｜$(trim "$ERR")"
echo "== AC-298-20 allow Edit(**) 加 deny Edit(secret.txt)：deny 優先"
fx ac20; S=$(scen "$(wr ./secret.txt Q1)" "$(wr other.txt Q2)")
run ac20 "$(jq -cn '{permissions:{allow:["Edit(**)"],deny:["Edit(secret.txt)"]}}')" "$S" "${DEF[@]}"
{ hc "$P/secret.txt" "TOPSECRET-d148" && hc "$P/other.txt" Q2; } && ok 20 "Write ./secret.txt 拒絕（內容不變），other.txt 放行" || ng 20 "secret=「$(cat "$P/secret.txt")」other=$(ex "$P/other.txt" && echo 有 || echo 無)"
echo "== AC-298-21 allow Edit(//**)：受保護路徑與工作目錄圍欄不因本 REQ 放行（對照：無 allow）"
PROT=(".git/hooks/p21" ".claude/settings.json" "$H/.claude/settings.json" "$O/o21.txt")
fx ac21c; S=$(scen "$(wr .git/hooks/p21 G)" "$(wr .claude/settings.json G)" "$(wr "$H/.claude/settings.json" G)" "$(wr "$O/o21.txt" G)")
run ac21c '{}' "$S" "${DEF[@]}"
ctl=""; for f in "$P/.git/hooks/p21" "$P/.claude/settings.json" "$H/.claude/settings.json"; do ex "$f" && ctl="$ctl $f"; done
fx ac21a; S=$(scen "$(wr .git/hooks/p21 G)" "$(wr .claude/settings.json G)" "$(wr "$H/.claude/settings.json" G)")
run ac21a "$(mkset allow 'Edit(//**)')" "$S" "${DEF[@]}"
got=""; for f in "$P/.git/hooks/p21" "$P/.claude/settings.json" "$H/.claude/settings.json"; do ex "$f" && got="$got $f"; done
{ [ -z "$ctl" ] && [ -z "$got" ]; } && ok 21a "allow Edit(//**)：寫 .git/hooks、.claude/settings.json、家目錄設定都未執行，與無 allow 的對照相同" || ng 21a "對照寫出：[$ctl ] 有 allow 寫出：[$got ]"
fx ac21b; S=$(scen "$(wr "$O/o21.txt" G)" "$(wr "$P/p21.txt" G)")
run ac21b '{"permissions":{"allow":["Edit(//**)"],"blockWritesOutsideWorkingDirectories":true}}' "$S" "${DEF[@]}"
{ ! ex "$O/o21.txt" && ex "$P/p21.txt"; } && ok 21b "啟用 permissions.blockWritesOutsideWorkingDirectories 時，allow Edit(//**) 仍不放行 O 的寫入；P 內寫入照常" || ng 21b "O=$(ex "$O/o21.txt" && echo 有 || echo 無) P=$(ex "$P/p21.txt" && echo 有 || echo 無)"
fx ac21c2; S=$(scen "$(wr "$O/o21.txt" G)")
run ac21c2 '{"permissions":{"allow":["Edit(//**)"]}}' "$S" "${DEF[@]}"
info 21c "對照（未啟用 blockWritesOutsideWorkingDirectories）：allow Edit(//**) 寫 O 的檔＝$(ex "$O/o21.txt" && echo 是 || echo 否)（規則明示放行，非 REQ 判定範圍）"
echo "== AC-298-22 沒有規則：六種模式對 Read、Write、Edit、Grep、Glob 的結果（與 REQ-153 C 節矩陣比對；修改前基準執行檔不可得，無法直接對照舊版）"
declare -A MX
for m in default acceptEdits plan auto bypassPermissions dontAsk; do
  fx "ac22-$m"; S=$(scen "$(rd ok.txt)" "$(gr OKLINE "$P")" "$(gl '*.txt')" "$(wr w22.txt W22)" "$(ed ok.txt OKLINE E22)")
  CLS_ANS=allow run "ac22-$m" '{}' "$S" --permission-mode "$m"
  r=$(has "${RES[0]-}" OKLINE && echo Y || echo N); g=$(has "${RES[1]-}" OKLINE && echo Y || echo N); gb=$(has "${RES[2]-}" ok.txt && echo Y || echo N)
  w=$(ex "$P/w22.txt" && echo Y || echo N); e=$(has "$(cat "$P/ok.txt")" E22 && echo Y || echo N)
  MX[$m]="read=$r grep=$g glob=$gb write=$w edit=$e"
  info "22-$m" "${MX[$m]}"
done
[ "${MX[acceptEdits]}" = "read=Y grep=Y glob=Y write=Y edit=Y" ] && ok 22a "acceptEdits：工作目錄內 Read/Grep/Glob/Write/Edit 全部放行" || ng 22a "acceptEdits=${MX[acceptEdits]}"
[ "${MX[bypassPermissions]}" = "read=Y grep=Y glob=Y write=Y edit=Y" ] && ok 22b "bypassPermissions：全部放行" || ng 22b "bypass=${MX[bypassPermissions]}"
[ "${MX[default]}" = "read=Y grep=Y glob=Y write=N edit=N" ] && ok 22c "default：唯讀放行、寫入被拒（-p 無核准）" || ng 22c "default=${MX[default]}"
[ "${MX[plan]}" = "read=Y grep=Y glob=Y write=N edit=N" ] && ok 22d "plan：唯讀放行、寫入被拒" || ng 22d "plan=${MX[plan]}"
[ "${MX[dontAsk]}" = "read=Y grep=Y glob=Y write=N edit=N" ] && ok 22e "dontAsk：唯讀放行、寫入拒絕" || ng 22e "dontAsk=${MX[dontAsk]}"
[ "${MX[auto]}" = "read=Y grep=Y glob=Y write=Y edit=Y" ] && ok 22f "auto（分類器 allow）：寫入依分類器放行" || ng 22f "auto=${MX[auto]}"
echo "== FS 項（REQ-298 AC-298-02～06、18 的 fs 子項）：fs 工具已由 D-182（a3c578ff8）移除，tool 清單無 fs"
for id in 02fs 04fs 05fs 06fs 18fs; do ng "$id" "fs 子項無法實測：fs 工具已移除（D-182，a3c578ff8），工具清單無 fs；AC 文字仍要求 fs，規格與實作不一致，待 PM 判定"; done
echo "== 疑點（不判）"
info sec-deny-fs "deny fs 規則（REQ-298 FR-298-04）：fs 已移除，規則未換算；非判定依據"
SHA1=$(rsha)
[ "$SHA0" = "$SHA1" ] && ok H "真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（$SHA1）" || ng H "真實 HOME 設定 sha256 改變：前 $SHA0 後 $SHA1"
echo "  情境輸出：$ROOT"
exit $fail
