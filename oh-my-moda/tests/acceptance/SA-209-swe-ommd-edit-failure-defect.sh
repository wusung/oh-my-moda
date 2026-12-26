#!/usr/bin/env bash
# 驗收腳本 SA-209-swe-ommd-edit-failure-defect（無 REQ；條件來源：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-209-swe-ommd-edit-failure-defect-swe-20261858.md Acceptance Criteria）
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>（經 moda_env.py 執行）
# 黑箱（v0.9.0-rc.1 重驗版）：模型改為 127.0.0.1 stub（隨機假金鑰、記錄請求），劇本固定：
#   第 1 輪 tool_use read(檔案) → 第 2 輪 tool_use edit，old_string＝Read 所見三行（command/args/timeout）以 LF 串接
#   （即模型依 Read 輸出逐字複製、不含 \r 的典型行為，原缺陷觸發點）→ 若 tool_result 為錯誤，stub 以相同參數重試（最多 3 次，
#   模擬原症狀「卡在重試」）→ 成功後回 SA209-DONE。
# 2026-12-24 修正（REGRESS-37f7cf48f 第 5 項）：.mcp.json 在受保護清單（permission/protected/names.rs，D-135），-p 寫入會被拒；改用 notes.txt，CRLF／BOM 行為判定不變。
# 在沙盒內產生 CRLF／BOM+CRLF／LF 三份 notes.txt；檢查 a 無 "String not found"、b Edit 只呼叫 1 次且 rc=0、c 檔案正確修改且換行／BOM 保留。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
REAL_HOME=$HOME
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
# 版本閘：印出受測執行檔完整路徑與版本；設 QA_EXPECT_VER（例 0.9.0-rc.5）時版本不符即停止
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
[ -z "${QA_EXPECT_VER:-}" ] || python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/ommd_version.py check "$QA_EXPECT_VER" <<<"$VER" || { echo "版本不符：預期 $QA_EXPECT_VER，停止"; exit 2; }
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
rsha() { for f in "$REAL_HOME/.ommd/settings.json" "$REAL_HOME/.moda/auth.json"; do
           [ -e "$f" ] && sha256sum "$f" | cut -c1-16 || echo 不存在; done | paste -sd' ' -; }
SHA0=$(rsha)
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }

export HOME="$SB/SA-209-swe-ommd-edit-failure-defect-home"; mkdir -p "$HOME/.ommd" || exit 2
ROOT=$(mktemp -d "$SB/sa209-accept-XXXXXX") || exit 2
mkdir -p "$ROOT/proj" "$ROOT/req" "$ROOT/out" || exit 2
cd "$ROOT/proj" || exit 2
export OMMD_API_KEY="sa209-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="qa-sa209-model"
SCEN="$ROOT/scen.json"

cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server
PORTF, SCEN, REQD = sys.argv[1], sys.argv[2], sys.argv[3]
OLD = '      "command": "node",\n      "args": ["server.js"],\n      "timeout": 30'
NEW = '      "command": "npx",\n      "args": ["server.js"],\n      "timeout": 60'
def tool(req, want):
    for t in req.get("tools", []) or []:
        if t.get("name", "").lower() == want:
            return t["name"], list(((t.get("input_schema") or {}).get("properties") or {}).keys())
    return None, []
def flat(v):
    if isinstance(v, list): return "".join(x.get("text", "") if isinstance(x, dict) else str(x) for x in v)
    return str(v)
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def log(self, rec):
        n = len([x for x in os.listdir(REQD) if x.endswith(".json")]) + 1
        rec["n"] = n
        with open(os.path.join(REQD, "%03d.json" % n), "w") as f: json.dump(rec, f)
    def do_GET(self):
        self.log({"kind": "get", "path": self.path})
        self._json({"data": [{"id": "qa-sa209-model", "type": "model", "display_name": "qa-sa209-model"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0))
        req = json.loads(raw or b"{}"); model = req.get("model", ""); sc = json.load(open(SCEN))
        if b"permission classifier" in raw:
            self.log({"kind": "classifier"}); blk, stop = {"type": "text", "text": "allow"}, "end_turn"
        else:
            msgs = req.get("messages") or []
            edits = 0; results = []
            for m in msgs:
                c = m.get("content")
                if not isinstance(c, list): continue
                for b in c:
                    if not isinstance(b, dict): continue
                    if m.get("role") == "assistant" and b.get("type") == "tool_use" and b.get("name", "").lower() == "edit": edits += 1
                    if b.get("type") == "tool_result": results.append({"is_error": b.get("is_error"), "c": flat(b.get("content"))})
            rn, rp = tool(req, "read"); en, ep = tool(req, "edit")
            old, new = (OLD.replace("\n", "\r\n"), NEW.replace("\n", "\r\n")) if sc.get("oldeol") == "crlf" else (OLD, NEW)
            rec = {"kind": "main", "tools": [t.get("name") for t in req.get("tools", []) or []], "results": results, "edits_before": edits}
            last = results[-1]["c"] if results else ""
            err = bool(results) and (results[-1]["is_error"] or "not found" in last.lower() or '"error"' in last)
            if not results:
                if not rn: blk, stop = {"type": "text", "text": "STUB-NO-READ-TOOL"}, "end_turn"
                else:
                    key = "path" if "path" in rp else ("file_path" if "file_path" in rp else rp[0])
                    blk, stop = {"type": "tool_use", "id": "toolu_sa209_r", "name": rn, "input": {key: sc["path"]}}, "tool_use"
            elif edits == 0 or (err and edits < 3):
                if not en: blk, stop = {"type": "text", "text": "STUB-NO-EDIT-TOOL"}, "end_turn"
                else:
                    key = "path" if "path" in ep else ("file_path" if "file_path" in ep else ep[0])
                    blk, stop = {"type": "tool_use", "id": "toolu_sa209_e%d" % (edits + 1), "name": en,
                                 "input": {key: sc["path"], "old_string": old, "new_string": new}}, "tool_use"
            else:
                blk, stop = {"type": "text", "text": "SA209-DONE"}, "end_turn"
            rec["reply"] = blk.get("name") or blk.get("text"); rec["input"] = blk.get("input")
            self.log(rec)
        if not req.get("stream"):
            return self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [blk],
                               "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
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

echo '{"path":"none"}' > "$SCEN"
timeout 600 python3 -I "$ROOT/stub.py" "$ROOT/port" "$SCEN" "$ROOT/req" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；假 HOME=$HOME；OMMD_MODEL=$OMMD_MODEL；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"
echo "  真實 HOME sha256 前：$SHA0"

mk_cfg() { # $1=檔案 $2=crlf|lf $3=bom|nobom
  local eol='\n'; [ "$2" = crlf ] && eol='\r\n'
  local bom=''; [ "$3" = bom ] && bom='\xef\xbb\xbf'
  printf "${bom}{${eol}  \"mcpServers\": {${eol}    \"demo\": {${eol}      \"command\": \"node\",${eol}      \"args\": [\"server.js\"],${eol}      \"timeout\": 30${eol}    }${eol}  }${eol}}${eol}" > "$1"
}

# case <編號> <名稱> <crlf|lf> <bom|nobom> [old_string 換行 lf|crlf，預設 lf]
case_run() { local id=$1 c=$2 eol=$3 bom=$4 oe=${5:-lf} f="$ROOT/proj/$2/notes.txt"
  mkdir -p "$ROOT/proj/$c"; mk_cfg "$f" "$eol" "$bom"
  printf '{"path":"%s","oldeol":"%s"}\n' "$f" "$oe" > "$SCEN"; rm -f "$ROOT/req"/*
  timeout 90 "$BIN" -p --permission-mode acceptEdits --tools Read,Edit --max-turns 8 --output-format stream-json --verbose \
    "Update the demo MCP server in $c/notes.txt: command node->npx, timeout 30->60." </dev/null 2>&1 | head -200 > "$ROOT/out/$c.out"
  local rc=${PIPESTATUS[0]}; mkdir -p "$ROOT/out/$c.req"; cp "$ROOT/req"/* "$ROOT/out/$c.req/" 2>/dev/null
  local nedit ncls nf res rdcr
  nedit=$(cat "$ROOT/req"/[0-9]*.json 2>/dev/null | jq -s '[.[] | select(.kind=="main" and (.reply|ascii_downcase? // "")=="edit")] | length')
  ncls=$(cat "$ROOT/req"/[0-9]*.json 2>/dev/null | jq -s '[.[] | select(.kind=="classifier")] | length')
  res=$(cat "$ROOT/req"/[0-9]*.json 2>/dev/null | jq -s -r '[.[] | select(.kind=="main") | .results] | last // [] | .[] | "\(.is_error)|\(.c|.[0:160])"')
  rdcr=$(cat "$ROOT/req"/[0-9]*.json 2>/dev/null | jq -s -r '[.[] | select(.kind=="main") | .results] | last // [] | .[0].c // ""' | grep -o '\\r\\n' | wc -l)
  nf=$(printf '%s' "$res" | rg -ic 'string not found|not found in file'); nf=${nf:-0}
  echo "  [$c] rc=$rc stub 回 edit 次數=$nedit 分類器請求=$ncls old_string 換行=$oe；read tool_result 內含 \\r\\n 處數=$rdcr"
  printf '%s\n' "$res" | sed 's/^/    [tool_result] /' | tr '\r' '␍' | head -6
  echo "    [file od] $(od -An -c "$f" | tr -s ' ' | tr -d '\n' | head -c 360)"
  [ "$nf" -eq 0 ] && ok "$id.a" "$c：Edit tool_result 無 \"String not found\"" || ng "$id.a" "$c：tool_result 出現 String not found（$nf 處）"
  { [ "$nedit" -eq 1 ] && [ "$rc" -eq 0 ] && rg -q 'SA209-DONE' "$ROOT/out/$c.out"; } \
    && ok "$id.b" "$c：Edit 呼叫 1 次即成功、未觸發重試，rc=0、回合以 SA209-DONE 結束" \
    || ng "$id.b" "$c：Edit 呼叫 $nedit 次、rc=$rc（stub 遇錯以相同參數重試，>1 次＝重試迴圈）"
  local body crs lfs hasbom=no want_bom=no eol_ok=no
  body=$(tr -d '\r' <"$f"); crs=$(tr -cd '\r' <"$f" | wc -c); lfs=$(tr -cd '\n' <"$f" | wc -c)
  [ "$(head -c3 "$f" | od -An -tx1 | tr -d ' ')" = efbbbf ] && hasbom=yes
  [ "$bom" = bom ] && want_bom=yes
  if [ "$eol" = crlf ]; then [ "$crs" -eq "$lfs" ] && eol_ok=yes; else [ "$crs" -eq 0 ] && eol_ok=yes; fi
  if grep -q '"timeout": 60' <<<"$body" && grep -q '"command": "npx"' <<<"$body" && ! grep -q '"timeout": 30' <<<"$body" \
     && [ "$eol_ok" = yes ] && [ "$hasbom" = "$want_bom" ] && [ "$lfs" -eq 9 ]; then
    ok "$id.c" "$c：command→npx、timeout→60；換行 $eol 保留（CR=$crs LF=$lfs）、BOM=$hasbom"
  else
    ng "$id.c" "$c：檔案結果不符（CR=$crs LF=$lfs BOM=$hasbom；預期 $eol/BOM=$want_bom）"; echo "$body" | head -12
  fi
}

# 1 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 通過（CI 為最終判定；本機沙盒禁止 cargo）
CI_RUN=${QA_CI_RUN:-51072804720}   # v0.9.0-rc.5（1618e19a8）；cargo 條件只看 build-test job，scripts-e2e 等其他 job 不計
if command -v gh >/dev/null && CI=$(timeout 60 gh run view "$CI_RUN" --repo wusung/oh-my-moda --json conclusion,headSha,jobs 2>/dev/null); then
  concl=$(jq -r .conclusion <<<"$CI"); sha=$(jq -r .headSha <<<"$CI" | cut -c1-9)
  bt=$(jq -r '.jobs[] | select(.name=="build-test") | .conclusion' <<<"$CI")
  [ "$bt" = success ] && ok 1 "CI run $CI_RUN（$sha）conclusion=$concl、build-test=$bt" || ng 1 "CI run $CI_RUN conclusion=$concl build-test=$bt"
else
  skip 1 "無 gh／無法查 CI run $CI_RUN（環境限制），見驗收檔"
fi

# 2 ommd Edit 對 MCP 設定檔不再回 "String not found in file"，不導致 agent 卡在重試
case_run 2-1 crlf crlf nobom      # CRLF
case_run 2-2 bomcrlf crlf bom     # UTF-8 BOM + CRLF
case_run 2-3 lf lf nobom          # LF 對照組（回歸）
case_run 2-4 crlfcopy crlf nobom crlf  # CRLF 檔＋old_string 逐字複製 Read 輸出（含 \r\n，AGENTS.md §4.1 B.2 的做法）

SHA1=$(rsha)
echo "  真實 HOME sha256 後：$SHA1"
[ "$SHA0" = "$SHA1" ] && info H "真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（$SHA1）" || ng H "真實 HOME 設定 sha256 改變：前 $SHA0 後 $SHA1"
echo "  輸出：$ROOT/out"
exit $fail
