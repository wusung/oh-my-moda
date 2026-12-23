#!/usr/bin/env bash
# 驗收腳本 SA-252（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-242-code-conventions.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱：模型請求只打 127.0.0.1 stub（隨機假金鑰），stub 把每個 POST 請求本文記成 JSONL。
# AC-242-01／02 屬模型行為：以 stub 記錄的 system prompt 是否帶入「偵測到的專案慣例」為準（對照組：4 空格／camelCase 專案），
#   另以 tools／整份請求本文搜尋偵測結果，排除只放在其他欄位的可能。
# AC-242-03：stub 驅動模型呼叫 edit 改一行、write 新增檔，比對既有檔案（含非標準格式）逐位元組未被重格式化。
# HOME＝沙盒假 HOME。約 20 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
# 版本閘：印出受測執行檔完整路徑與版本；設 QA_EXPECT_VER（例 0.9.0-rc.5）時版本不符即停止
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
[ -z "${QA_EXPECT_VER:-}" ] || python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/ommd_version.py check "$QA_EXPECT_VER" <<<"$VER" || { echo "版本不符：預期 $QA_EXPECT_VER，停止"; exit 2; }

ROOT="$SB/acc-sa252-$(date +%H%M%S)-$$"; mkdir -p "$ROOT" || exit 2
export HOME="$SB/SA-252-home"; mkdir -p "$HOME/.ommd"
export OMMD_API_KEY="sa252-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="sa252-model" NO_COLOR=1

cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
def flat(c):
    if isinstance(c, str): return c
    out = []
    for b in c or []:
        if b.get("type") == "text": out.append(b.get("text", ""))
        elif b.get("type") == "tool_result": out.append("[tool_result]" + json.dumps(b.get("content"), ensure_ascii=False))
    return "\n".join(out)
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "sa252-model", "type": "model", "display_name": "sa252-model"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        req = json.loads(raw)
        with open(LOG, "a") as f: f.write(json.dumps({"path": self.path, "body": req}) + "\n")
        model = req.get("model", "sa252-model")
        rawtxt = raw.decode("utf-8", "replace")
        msgs = req.get("messages") or []
        last = flat(msgs[-1].get("content")) if msgs else ""
        first = flat(msgs[0].get("content")) if msgs else ""
        tool = None; txt = "SA252-OK"
        if "permission classifier" in rawtxt: txt = "allow"
        elif "[tool_result]" in last: txt = "SA252-DONE"
        elif "SA252-EDIT" in first:
            tool = ("edit", {"path": "src/app.js", "old_string": "  return a + b;", "new_string": "  return a + b + 0;"})
        elif "SA252-WRITE" in first:
            tool = ("write", {"path": "src/new_mod.js", "content": "function new_helper(x) {\n  return x;\n}\n"})
        if not req.get("stream"):
            if self.path.endswith("/chat/completions"):
                return self._json({"id": "c", "object": "chat.completion", "model": model, "choices": [{"index": 0, "message": {"role": "assistant", "content": txt}, "finish_reason": "stop"}]})
            return self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [{"type": "text", "text": txt}],
                               "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        ev = [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}})]
        if tool:
            ev += [("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "tool_use", "id": "toolu_sa252", "name": tool[0], "input": {}}}),
                   ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "input_json_delta", "partial_json": json.dumps(tool[1])}}),
                   ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                   ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "tool_use", "stop_sequence": None}, "usage": {"output_tokens": 1}})]
        else:
            ev += [("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                   ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": txt}}),
                   ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                   ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}})]
        ev += [("message_stop", {"type": "message_stop"})]
        for e, d in ev:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 300 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/req.jsonl" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# run <tag> <dir> <prompt> [ommd 參數…]：在 dir 跑 ommd -p；system → sys-<tag>.txt，整份請求 → req-<tag>.jsonl
run() { local tag=$1 dir=$2 prompt=$3; shift 3; : > "$ROOT/req.jsonl"
  (cd "$dir" && GIT_CEILING_DIRECTORIES="$ROOT" timeout 60 "$BIN" -p "$prompt" "$@" </dev/null 2>&1 | head -200) > "$ROOT/out-$tag.txt"
  cp "$ROOT/req.jsonl" "$ROOT/req-$tag.jsonl"
  jq -r 'select(.path|test("/messages")) | select((.body|tostring)|test("permission classifier")|not) | .body | (.system // "") | if type=="array" then (map(.text // "")|join("\n")) else . end' "$ROOT/req.jsonl" 2>/dev/null | head -c 400000 > "$ROOT/sys-$tag.txt"
  echo "  [$tag] 請求數=$(wc -l <"$ROOT/req.jsonl")；system 長度=$(wc -c <"$ROOT/sys-$tag.txt")；輸出=$(grep -v 'tool calls denied' "$ROOT/out-$tag.txt" | head -3 | cut -c1-120 | paste -sd'|')"
}

# 專案 P2：全部 2 空格縮排、snake_case 函式（git repo，3 個原始碼檔）
P2="$ROOT/proj-two-snake"; mkdir -p "$P2/src"
cat > "$P2/src/app.js" <<'JS'
function add_numbers(a, b) {
  return a + b;
}

function compute_total_price(items) {
  let total_sum = 0;
  for (const item_entry of items) {
    if (item_entry.price_value > 0) {
      total_sum = add_numbers(total_sum, item_entry.price_value);
    }
  }
  return total_sum;
}
JS
cat > "$P2/src/util.js" <<'JS'
function format_user_name(first_name, last_name) {
  if (first_name) {
    return first_name + " " + last_name;
  }
  return last_name;
}

function parse_input_line(raw_line) {
  return raw_line.trim().split(",");
}
JS
cat > "$P2/src/main.py" <<'PY2'
def load_config_file(path_name):
  with open(path_name) as fh:
    return fh.read()


def run_main_loop(config_text):
  for line_item in config_text.splitlines():
    if line_item:
      print(line_item)
PY2
git -C "$P2" init -q -b main; git -C "$P2" add -A; git -C "$P2" -c user.name=qa -c user.email=qa@example.invalid commit -q -m init

# 對照組 P4：全部 4 空格縮排、camelCase 函式
P4="$ROOT/proj-four-camel"; mkdir -p "$P4/src"
cat > "$P4/src/app.js" <<'JS'
function addNumbers(a, b) {
    return a + b;
}

function computeTotalPrice(items) {
    let totalSum = 0;
    for (const itemEntry of items) {
        if (itemEntry.priceValue > 0) {
            totalSum = addNumbers(totalSum, itemEntry.priceValue);
        }
    }
    return totalSum;
}
JS
cat > "$P4/src/util.js" <<'JS'
function formatUserName(firstName, lastName) {
    if (firstName) {
        return firstName + " " + lastName;
    }
    return lastName;
}

function parseInputLine(rawLine) {
    return rawLine.trim().split(",");
}
JS
git -C "$P4" init -q -b main; git -C "$P4" add -A; git -C "$P4" -c user.name=qa -c user.email=qa@example.invalid commit -q -m init

run S2 "$P2" "Add a new function that doubles a number to src/app.js."
run S4 "$P4" "Add a new function that doubles a number to src/app.js."
S2="$ROOT/sys-S2.txt"; S4="$ROOT/sys-S4.txt"
[ -s "$S2" ] || { ng 0 "stub 未收到含 system 的 /messages 請求"; head -20 "$ROOT/out-S2.txt"; }
echo "  INFO tools=$(jq -r 'select(.path|test("/messages")) | [.body.tools[]?.name] | join(",")' "$ROOT/req-S2.jsonl" | head -1 | cut -c1-400)"
echo "  INFO system 中含 convention／indent／naming／format 的行（P2）："
grep -niE 'convention|indent|snake|camel|naming|formatt|style' "$S2" | cut -c1-200 | head -15 | sed 's/^/    /'
# 兩專案的 system 差異（只應差在 cwd／偵測結果等專案相依內容）
echo "  INFO P2 vs P4 system 差異行（去除路徑）："
diff <(sed "s#$P2#<P>#g" "$S2") <(sed "s#$P4#<P>#g" "$S4") | grep '^[<>]' | cut -c1-200 | head -10 | sed 's/^/    /'

# 1 AC-242-01 2 空格專案 → 偵測結果（2 空格）帶入 system prompt；對照組 4 空格專案應帶 4 空格
re2='(2[- ]space|two[- ]space|2 個空格|2 空格|Spaces\(2\)|indent[a-z]*[^.\n]{0,40}\b2\b)'
re4='(4[- ]space|four[- ]space|4 個空格|4 空格|Spaces\(4\)|indent[a-z]*[^.\n]{0,40}\b4\b)'
L2=$(grep -m1 -iE "$re2" "$S2" | cut -c1-200); L4=$(grep -m1 -iE "$re4" "$S4" | cut -c1-200)
if [ -n "$L2" ] && [ -n "$L4" ] && ! grep -qiE "$re2" "$S4"; then ok 1 "system prompt 帶入偵測縮排：P2『$L2』／P4『$L4』"
else ng 1 "system prompt 未帶入偵測縮排：P2 2 空格行『${L2:-<無>}』；P4 4 空格行『${L4:-<無>}』"; fi
# 整份請求本文（含 tools、messages）是否任何位置帶 2 空格偵測結果
grep -qiE "$re2" "$ROOT/req-S2.jsonl" && echo "  INFO 1 整份請求本文有 2 空格字樣" || echo "  INFO 1 整份請求本文（system／tools／messages）皆無 2 空格偵測字樣"

# 2 AC-242-02 snake_case 專案 → 偵測結果（snake_case）帶入 system prompt；對照組 camelCase
N2=$(grep -m1 -iE 'snake[_ ]?case' "$S2" | cut -c1-200); N4=$(grep -m1 -iE 'camel[_ ]?case' "$S4" | cut -c1-200)
# 泛用說明（兩邊都同一句）不算偵測結果：snake_case 行必須只出現在 P2
if [ -n "$N2" ] && [ -n "$N4" ] && ! grep -qiF -- "$N2" "$S4"; then ok 2 "system prompt 帶入偵測命名：P2『$N2』／P4『$N4』"
else ng 2 "system prompt 未帶入偵測命名：P2 snake_case 行『${N2:-<無>}』；P4 camelCase 行『${N4:-<無>}』"; fi
grep -qiE 'snake[_ ]?case' "$ROOT/req-S2.jsonl" && echo "  INFO 2 整份請求本文有 snake_case 字樣" || echo "  INFO 2 整份請求本文皆無 snake_case 字樣"

# 1n AC-242-01 巢狀較深的專案：所有檔案仍全為 2 空格縮排（類別方法內文在第 2 層＝4 個前導空白，行數最多）→ 仍須偵測為 2 空格
PN="$ROOT/proj-two-nested"; mkdir -p "$PN/src"
cat > "$PN/src/cart.js" <<'JS'
class Cart {
  constructor(items) {
    this.items = items;
    this.total = 0;
    this.count = 0;
  }

  add(item) {
    this.items.push(item);
    this.total += item.price;
    this.count += 1;
    return this.total;
  }
}
JS
git -C "$PN" init -q -b main; git -C "$PN" add -A; git -C "$PN" -c user.name=qa -c user.email=qa@example.invalid commit -q -m init
run SN "$PN" "Add a new method to src/cart.js."
LN=$(grep -m1 'Detected project conventions' "$ROOT/sys-SN.txt" | cut -c1-200)
grep -qiE "$re2" <<<"$LN" && ok 1n "類別方法為主的 2 空格專案：『$LN』" || ng 1n "類別方法為主的 2 空格專案未偵測為 2 空格：『${LN:-<無>}』"
# 2r 對照（不判）：Rust 專案的 snake_case 函式
PR="$ROOT/proj-rust"; mkdir -p "$PR/src"
printf 'fn add_numbers(a: i32, b: i32) -> i32 {\n    a + b\n}\n\nfn compute_total(x: i32) -> i32 {\n    add_numbers(x, 1)\n}\n' > "$PR/src/lib.rs"
git -C "$PR" init -q -b main; git -C "$PR" add -A; git -C "$PR" -c user.name=qa -c user.email=qa@example.invalid commit -q -m init
run SR "$PR" "Add a function to src/lib.rs."
echo "INFO 2r 對照 Rust（fn 語法）專案：『$(grep -m1 'Detected project conventions' "$ROOT/sys-SR.txt" | cut -c1-200)』"

# 3 AC-242-03 不自動修改既有檔案格式：模型 edit 一行、write 新檔後，其他既有檔逐位元組不變，被改檔只差該行
P3="$ROOT/proj-nonstd"; mkdir -p "$P3/src"
cp "$P2/src/app.js" "$P3/src/app.js"
printf 'function  odd_spacing( a,b ){\n\treturn a+b ;   \n}\nconst  x=[1,2,3 ]\n' > "$P3/src/messy.js"   # 非標準格式（tab、多空白、行尾空白、無分號）
printf 'def  f( x ):\n    return x\n' > "$P3/src/messy.py"
git -C "$P3" init -q -b main; git -C "$P3" add -A; git -C "$P3" -c user.name=qa -c user.email=qa@example.invalid commit -q -m init
sha_before=$(cd "$P3" && sha256sum src/messy.js src/messy.py)
run E "$P3" "SA252-EDIT change app.js" --permission-mode bypassPermissions
run W "$P3" "SA252-WRITE add new module" --permission-mode bypassPermissions
sha_after=$(cd "$P3" && sha256sum src/messy.js src/messy.py)
appdiff=$(git -C "$P3" diff --unified=0 -- src/app.js | grep -E '^[-+][^-+]' | paste -sd'|')
tr_e=$(jq -r 'select(.path|test("/messages")) | .body.messages[]?.content | if type=="array" then .[] | select(.type=="tool_result") | (.content|tostring) else empty end' "$ROOT/req-E.jsonl" | head -1 | cut -c1-160)
status=$(git -C "$P3" status --porcelain | paste -sd'|')
if [ "$sha_before" = "$sha_after" ] && [ "$appdiff" = "-  return a + b;|+  return a + b + 0;" ] && [ -f "$P3/src/new_mod.js" ] \
   && [ "$(git -C "$P3" status --porcelain | wc -l)" -eq 2 ]; then
  ok 3 "edit 只改目標行（$appdiff）、write 新增 new_mod.js；messy.js／messy.py 未被重格式化；git status『$status』"
else ng 3 "既有檔被動或編輯未如預期：appdiff『$appdiff』；messy 未變=$([ "$sha_before" = "$sha_after" ] && echo 是 || echo 否)；git status『$status』；edit tool_result『$tr_e』"; fi
echo "  INFO 3 edit tool_result：$tr_e"

exit $fail
