#!/usr/bin/env bash
# 驗收腳本 SA-249（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-238-environment-memory-injection.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# v0.9.0-rc.1 重驗版：模型請求只打 127.0.0.1 stub（隨機假金鑰），stub 把每個 POST 請求本文記錄成 JSONL；
# 直接從記錄擷取「送出之 system prompt」比對 cwd／平台／日期／git 狀態（AC 原文要求擷取 system prompt），不再依賴模型轉述。
# HOME＝沙盒假 HOME。約 15 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done

ROOT="$SB/acc-sa249-$(date +%H%M%S)-$$"; mkdir -p "$ROOT" || exit 2
export HOME="$SB/SA-249-home"; mkdir -p "$HOME/.ommd"
export OMMD_API_KEY="sa249-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="sa249-model" NO_COLOR=1

cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "sa249-model", "type": "model", "display_name": "sa249-model"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        req = json.loads(raw)
        with open(LOG, "a") as f: f.write(json.dumps({"path": self.path, "body": req}) + "\n")
        model = req.get("model", "sa249-model"); txt = "SA249-OK"
        if not req.get("stream"):
            if self.path.endswith("/chat/completions"):
                return self._json({"id": "c", "object": "chat.completion", "model": model, "choices": [{"index": 0, "message": {"role": "assistant", "content": txt}, "finish_reason": "stop"}]})
            return self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [{"type": "text", "text": txt}],
                               "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": txt}}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 300 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/req.jsonl" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# run <tag> <dir> [env…]：在 dir 跑 ommd -p，取該次第一個 /v1/messages 請求的 system（字串或 block 陣列皆攤平）→ $ROOT/sys-<tag>.txt
run() { local tag=$1 dir=$2; shift 2; : > "$ROOT/req.jsonl"
  (cd "$dir" && env "$@" timeout 60 "$BIN" -p "hi" </dev/null 2>&1 | head -200) > "$ROOT/out-$tag.txt"
  jq -r 'select(.path|test("/messages")) | .body | (.system // "") | if type=="array" then (map(.text // "")|join("\n")) else . end' "$ROOT/req.jsonl" 2>/dev/null | head -c 200000 > "$ROOT/sys-$tag.txt"
  jq -r 'select(.path|test("/messages")) | .body.messages[0].content | if type=="array" then (map(.text // "")|join("\n")) else (. // "") end' "$ROOT/req.jsonl" 2>/dev/null | head -c 200000 > "$ROOT/msg0-$tag.txt"
  echo "  [$tag] 請求數=$(wc -l <"$ROOT/req.jsonl")；system 長度=$(wc -c <"$ROOT/sys-$tag.txt")；回覆=$(grep -m1 SA249-OK "$ROOT/out-$tag.txt" || echo 無)"
  echo "  [$tag] 環境段落：$(grep -A6 -m1 -iE '^#+ *Environment' "$ROOT/sys-$tag.txt" | paste -sd'|' | cut -c1-400)"
}

# 情境 A：git repo、唯一分支名、乾淨
RA="$ROOT/repo-alpha-$$"; mkdir -p "$RA"
git -C "$RA" init -q -b sa249-alpha-branch
echo "a" >"$RA/f.txt"; git -C "$RA" add f.txt; git -C "$RA" -c user.name=qa -c user.email=qa@example.invalid commit -q -m f
run A "$RA" GIT_CEILING_DIRECTORIES="$ROOT"
SA="$ROOT/sys-A.txt"
[ -s "$SA" ] || { ng 0 "stub 未收到含 system 的 /messages 請求"; head -20 "$ROOT/out-A.txt"; }

# 1 AC-238-01 cwd 絕對路徑
grep -qF -- "$RA" "$SA" && ok 1 "system prompt 含 cwd：$(grep -m1 -F -- "$RA" "$SA" | cut -c1-160)" \
  || { ng 1 "system prompt 未含 cwd $RA"; grep -m3 -i 'cwd\|directory' "$SA" | cut -c1-160; }

# 2 AC-238-02 平台（OS、架構）
real_os=$(uname -s); real_arch=$(uname -m)
L2=$(grep -m1 -iE 'platform|os[: ]' "$SA" | cut -c1-160)
grep -qi -- "$real_os" "$SA" && ok 2a "含 OS $real_os：$L2" || ng 2a "system prompt 未含 $real_os"
grep -q -- "$real_arch" "$SA" && ok 2b "含架構 $real_arch：$L2" || ng 2b "system prompt 未含 $real_arch"

# 3 AC-238-03 當前日期
today=$(date +%F)
grep -qF -- "$today" "$SA" && ok 3 "含今日 $today：$(grep -m1 -F -- "$today" "$SA" | cut -c1-160)" || ng 3 "system prompt 未含今日 $today"

# 4 AC-238-04 不同 git 狀態
gl() { grep -m1 -iE '^[-* ]*git:' "$1" | cut -c1-200; }
gA=$(gl "$SA")
grep -q 'sa249-alpha-branch' <<<"$gA" && grep -qiE 'clean' <<<"$gA" && ! grep -qiE 'dirty|uncommitted|modified' <<<"$gA" \
  && ok 4a "乾淨 repo：$gA" || ng 4a "乾淨 repo（分支 sa249-alpha-branch、clean）git 行『$gA』"

# 4b 同 repo 切新分支＋未提交變更（即時性 NFR-238-01）
git -C "$RA" checkout -q -b sa249-beta-dirty; echo "changed" >>"$RA/f.txt"; echo "new" >"$RA/untracked.txt"
run B "$RA" GIT_CEILING_DIRECTORIES="$ROOT"; gB=$(gl "$ROOT/sys-B.txt")
grep -q 'sa249-beta-dirty' <<<"$gB" && grep -qiE 'dirty|uncommitted|modified|change' <<<"$gB" && ! grep -qi 'clean' <<<"$gB" \
  && ok 4b "切分支＋未提交變更：$gB" || ng 4b "分支 sa249-beta-dirty、有未提交變更；git 行『$gB』"

# 4c 同分支恢復乾淨（commit）→ clean
git -C "$RA" add -A; git -C "$RA" -c user.name=qa -c user.email=qa@example.invalid commit -q -m g
run C "$RA" GIT_CEILING_DIRECTORIES="$ROOT"; gC=$(gl "$ROOT/sys-C.txt")
grep -q 'sa249-beta-dirty' <<<"$gC" && grep -qi 'clean' <<<"$gC" \
  && ok 4c "提交後恢復乾淨：$gC" || ng 4c "commit 後應為 sa249-beta-dirty clean；git 行『$gC』"

# 4d 非 git 目錄（GIT_CEILING_DIRECTORIES 阻止往上找到其他 repo）：cwd 正確、不得帶入任何分支
NG="$ROOT/nogit-$$"; mkdir -p "$NG"
run D "$NG" GIT_CEILING_DIRECTORIES="$ROOT"; gD=$(gl "$ROOT/sys-D.txt")
grep -qF -- "$NG" "$ROOT/sys-D.txt" && ! grep -qE 'sa249-(alpha|beta)-|^[-* ]*git: *branch' "$ROOT/sys-D.txt" \
  && ok 4d "非 git 目錄：cwd 正確、無分支資訊；git 行『${gD:-<無>}』" || ng 4d "非 git 目錄 $NG：git 行『$gD』"

# 資訊：環境資訊是否同時出現在第一則 user message（對照 CC 放對話）
grep -qF -- "$RA" "$ROOT/msg0-A.txt" && echo "INFO 第一則 user message 亦含 cwd" || echo "INFO 第一則 user message 不含 cwd（環境資訊只在 system prompt）"
echo "INFO stderr 摘要（A）：$(grep -v SA249-OK "$ROOT/out-A.txt" | head -3 | cut -c1-160 | paste -sd'|')"
exit $fail
