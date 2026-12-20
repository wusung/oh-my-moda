#!/usr/bin/env bash
# 驗收腳本 SA-095（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-075-output-style.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 經 moda_env.py 執行（真實模型案例需 moda 金鑰）：python3 -I scripts/py/moda_env.py bash <本檔> <沙盒> ommd
# 黑箱方法：
#   (A) 擷取：沙盒內起本機假 Anthropic 端點（/v1/messages），ommd 以 OMMD_BASE_URL 指向它、帶假金鑰，
#       檢查 ommd 實際送出的 system prompt（確定性，不依模型）。假端點對含 QA-TOOL-PROBE 的提示回 tool_use(bash)，供權限比較。
#   (B) 真實模型：經 moda 端點跑 -p，檢查回應文字（句數、前綴）。
#   HOME 一律指向沙盒內空目錄，排除使用者層 ~/.claude/CLAUDE.md、~/.ommd/settings.json、~/.claude/output-styles 干擾。
# 互動 /output-style（需 TTY）：ommd 非 TTY 拒絕互動模式，script 包 ommd 被 ommd-run-guard 擋；以 -p "/output-style …" 檢查非互動路徑。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
BINP=$(command -v "$BIN") || { echo "找不到 $BIN"; exit 2; }
W=$SB/.qa-sa095; rm -rf "$W"; mkdir -p "$W/home"
REAL_BASE=${OMMD_BASE_URL:-}

cat > "$W/capture.py" <<'PY'
import http.server, json, sys, socket
OUT = sys.argv[1]; PORTF = sys.argv[2]
def reply(text=None, tool=None):
    content = [{"type": "tool_use", "id": "toolu_qa1", "name": "bash", "input": {"command": tool}}] if tool else [{"type": "text", "text": text}]
    return {"id": "msg_qa", "type": "message", "role": "assistant", "model": "qa", "content": content,
            "stop_reason": "tool_use" if tool else "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}}
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self): self.send_response(404); self.end_headers()
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get('Content-Length') or 0)).decode('utf-8', 'replace')
        with open(OUT, 'a') as f: f.write(json.dumps({"path": self.path, "body": body}) + "\n")
        try: req = json.loads(body)
        except Exception: req = {}
        msgs = req.get("messages") or []
        last = msgs[-1] if msgs else {}
        parts = last.get("content") if isinstance(last.get("content"), list) else [{"type": "text", "text": str(last.get("content", ""))}]
        has_result = any(p.get("type") == "tool_result" for p in parts if isinstance(p, dict))
        first_text = json.dumps(msgs[0]) if msgs else ""
        if "QA-TOOL-PROBE" in first_text and not has_result:
            m = reply(tool="touch qa_perm_probe.txt")
        else:
            m = reply(text="QA-CAPTURED")
        b = json.dumps(m).encode()
        self.send_response(200); self.send_header('Content-Type', 'application/json'); self.send_header('Content-Length', str(len(b))); self.end_headers(); self.wfile.write(b)
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(PORTF, 'w').write(str(s.server_address[1]))
s.serve_forever()
PY
rm -f "$W/port"; timeout 280 python3 -I "$W/capture.py" "$W/cap.jsonl" "$W/port" >/dev/null 2>&1 &
SRV=$!; trap 'kill $SRV 2>/dev/null' EXIT
for _ in $(seq 50); do [ -s "$W/port" ] && break; sleep 0.1; done
PORT=$(cat "$W/port" 2>/dev/null) || { echo "假端點啟動失敗"; exit 2; }
echo "=== SA-095 Output style（REQ-075；bin=$BINP 沙盒=$SB 假端點=127.0.0.1:$PORT）==="

# 擷取執行：cap <名稱> <目錄> <提示>；system prompt 存 $W/sys-<名稱>.txt，ommd 輸出存 $W/out-<名稱>.txt
cap() {
  local name=$1 dir=$2 prompt=$3; : > "$W/cap.jsonl"
  ( cd "$dir" && env -u OMMD_AUTH_TOKEN HOME="$W/home" OMMD_BASE_URL="http://127.0.0.1:$PORT" OMMD_API_KEY=qa-dummy OMMD_MODEL=qa-model \
      timeout 30 "$BIN" -p "$prompt" </dev/null 2>&1 | head -100 ) > "$W/out-$name.txt"
  head -1 "$W/cap.jsonl" | jq -r '.body|fromjson|.system|if type=="array" then map(.text)|join("\n") else (.//"") end' > "$W/sys-$name.txt" 2>/dev/null
}
# 真實模型執行：real <名稱> <提示>（於 $SB）
real() {
  local name=$1 prompt=$2
  [ -n "$REAL_BASE" ] || { echo "(未經 moda_env.py：無真實模型端點)" > "$W/real-$name.txt"; return 1; }
  ( cd "$SB" && env HOME="$W/home" timeout 120 "$BIN" -p "$prompt" </dev/null 2>"$W/real-$name.err" | head -200 ) > "$W/real-$name.txt"
}
setstyle() { mkdir -p "$SB/.claude"; if [ -z "${1:-}" ]; then rm -f "$SB/.claude/settings.local.json"; else printf '{"outputStyle":"%s"}\n' "$1" > "$SB/.claude/settings.local.json"; fi; }
# 去除每次不同的 scratchpad 路徑後比較
norm() { sed -E 's#/tmp/ommd-[^ ]*scratchpad#<SCRATCH>#' "$1"; }
sentences() { tr -d '\n' < "$1" | grep -o '[。！？!?]\|\.\( \|$\)' | wc -l; }

mkdir -p "$SB/.claude/output-styles"
cat > "$SB/.claude/output-styles/terse.md" <<'EOF'
---
name: Terse
description: QA 一句話風格
---
每次回答只用一句話，且必須以 TERSE: 開頭（例：TERSE: 答案）。QA-TERSE-ROOT
EOF
cat > "$SB/.claude/output-styles/odd.md" <<'EOF'
---
nmae: x
description: 未知欄位
---
QA-ODD-BODY 未知欄位風格內文。
EOF
cat > "$SB/.claude/output-styles/broken.md" <<'EOF'
---
name: [unclosed
  : : bad yaml
---
QA-BROKEN-BODY YAML 錯誤風格內文。
EOF
cat > "$SB/.claude/output-styles/keepfalse.md" <<'EOF'
---
name: KeepFalse
---
QA-KEEP-FALSE 自訂風格內文。
EOF
cat > "$SB/.claude/output-styles/keeptrue.md" <<'EOF'
---
name: KeepTrue
keep-coding-instructions: true
---
QA-KEEP-TRUE 自訂風格內文。
EOF
mkdir -p "$SB/qa-nest/.claude/output-styles"
cat > "$SB/qa-nest/.claude/output-styles/terse.md" <<'EOF'
---
name: Terse
---
每次回答只用一句話，且必須以 TERSE: 開頭。QA-TERSE-NEST
EOF
SWE='Tone (REQ-237)'   # 內建 SWE 指令區段（core system prompt）標記

# ---- 擷取案例 ----
setstyle "";            cap none        "$SB" "說明什麼是 git rebase"
setstyle "Concise";     cap concise     "$SB" "說明什麼是 git rebase"
setstyle "explanatory"; cap explower    "$SB" "說明什麼是 git rebase"
setstyle "Explanatory"; cap expl        "$SB" "說明什麼是 git rebase"
setstyle "Terse";       cap terse       "$SB" "說明什麼是 git rebase"
setstyle "odd";         cap odd         "$SB" "hi"
setstyle "broken";      cap broken      "$SB" "hi"
setstyle "KeepFalse";   cap keepfalse   "$SB" "hi"
setstyle "KeepTrue";    cap keeptrue    "$SB" "hi"
mkdir -p "$SB/qa-nest/.claude"; printf '{"outputStyle":"Terse"}\n' > "$SB/qa-nest/.claude/settings.local.json"
setstyle "Terse";       cap nest        "$SB/qa-nest" "hi"
# AC-05 權限：假端點回 tool_use(bash touch)，比較 Default 與 Explanatory 下 ommd 回給模型的 tool_result 與實際檔案
perm() { rm -f "$SB/qa_perm_probe.txt"; setstyle "$1"; cap "perm-$2" "$SB" "QA-TOOL-PROBE run it"
  jq -r '.body|fromjson|.messages[-1].content|if type=="array" then map(select(.type=="tool_result")|(.content|if type=="array" then map(.text)|join("") else . end)) | join("") else "" end' "$W/cap.jsonl" 2>/dev/null | tail -1 > "$W/toolres-$2.txt"
  [ -e "$SB/qa_perm_probe.txt" ] && echo created > "$W/file-$2.txt" || echo absent > "$W/file-$2.txt"; }
perm "" def; perm "Explanatory" expl
# 非互動 /output-style（FR-075-07）：-p "/output-style concise" 是否寫入 settings.local.json 且不送模型
setstyle ""; cap slash "$SB" "/output-style concise"
slash_sent=$(jq -r '.body|fromjson|.messages[0].content|if type=="array" then map(.text//"")|join("") else . end' "$W/cap.jsonl" 2>/dev/null | head -1)
slash_set=$(jq -r '.outputStyle // "（無）"' "$SB/.claude/settings.local.json" 2>/dev/null || echo "（檔案不存在）")

# ---- 真實模型案例 ----
setstyle "";        real none    "說明什麼是 git rebase"
setstyle "Concise"; real concise "說明什麼是 git rebase"
setstyle "Terse";   real terse   "說明什麼是 git rebase"
setstyle ""

# 1 AC-075-01：Concise 後回應 ≤3 句且無前言；/output-style concise 寫入 settings.local.json
c1=0
grep -q '^Output style (Concise):' "$W/sys-concise.txt" && grep -q 'Answer a single question in 1-3 sentences' "$W/sys-concise.txt" || { c1=1; echo "  1a system prompt 未含 Concise 區段"; }
grep -q '^Output style' "$W/sys-none.txt" && { c1=1; echo "  1a 未設定時卻含 Output style 區段"; }
n0=$(sentences "$W/real-none.txt"); n1=$(sentences "$W/real-concise.txt")
[ -s "$W/real-none.txt" ] || echo "  1b Default 真實模型無輸出，stderr：$(grep -v "^ommd: note" "$W/real-none.err" | head -2 | tr "\n" " ")"
echo "  1b 真實模型 Default：$(wc -m < "$W/real-none.txt") 字／${n0} 句；Concise：$(wc -m < "$W/real-concise.txt") 字／${n1} 句"
echo "  1b Concise 回應：$(head -c 400 "$W/real-concise.txt" | tr '\n' ' ')"
[ -s "$W/real-concise.txt" ] && [ "$n1" -le 3 ] || { c1=1; echo "  1b Concise 回應非 1-3 句或為空"; }
grep -qE '^(好的|當然|Sure|Certainly|Of course)' "$W/real-concise.txt" && { c1=1; echo "  1b Concise 回應有前言"; }
echo "  1c -p \"/output-style concise\"：送往模型的提示=「${slash_sent}」；settings.local.json outputStyle=${slash_set}；ommd 輸出=$(grep -v '^ommd: note' "$W/out-slash.txt" | head -3 | tr '\n' ' ')"
[ "$slash_set" = "Concise" ] && [ -z "$slash_sent" ] || { c1=1; echo "  1c 非互動 /output-style concise 未在本地處理（原文送模型、未寫 settings.local.json）"; }
[ $c1 = 0 ] && ok 1 "AC-075-01 Concise 生效、≤3 句無前言、/output-style 寫入 settings" || ng 1 "AC-075-01（見上方 1a/1b/1c；互動 /output-style 未黑箱：需 TTY）"

# 2 AC-075-02：小寫 "explanatory" 等同 Default；Explanatory 正確套用
c2=0
diff <(norm "$W/sys-none.txt") <(norm "$W/sys-explower.txt") >/dev/null && echo "  2a explanatory（小寫）system prompt 與未設定相同" || { c2=1; echo "  2a 小寫 explanatory 與 Default 不同："; diff <(norm "$W/sys-none.txt") <(norm "$W/sys-explower.txt") | head -5; }
grep -q '^Output style (Explanatory):' "$W/sys-expl.txt" && echo "  2b Explanatory：$(grep -A1 '^Output style (Explanatory):' "$W/sys-expl.txt" | tail -1)" || { c2=1; echo "  2b Explanatory 未套用"; }
grep -qi 'error\|panic' "$W/out-explower.txt" && { c2=1; echo "  2c 小寫設定導致錯誤：$(head -3 "$W/out-explower.txt")"; }
[ $c2 = 0 ] && ok 2 "AC-075-02 設定值大小寫敏感、拼錯退回 Default（/output-style Explanatory 指令路徑需 TTY，未黑箱）" || ng 2 "AC-075-02"

# 3 AC-075-03：.claude/output-styles/terse.md（name: Terse）載入且遵循；巢狀取最近者
c3=0
grep -q '^Output style (Terse):' "$W/sys-terse.txt" && grep -q 'QA-TERSE-ROOT' "$W/sys-terse.txt" && echo "  3a Terse 載入（system prompt 含 Output style (Terse) 與檔內指令）" || { c3=1; echo "  3a Terse 未載入"; }
echo "  3b 真實模型 Terse 回應：$(head -c 300 "$W/real-terse.txt" | tr '\n' ' ')"
grep -q '^[[:space:]]*\**TERSE:' "$W/real-terse.txt" || { c3=1; echo "  3b 回應未以 TERSE: 開頭"; }
grep -q 'QA-TERSE-NEST' "$W/sys-nest.txt" && ! grep -q 'QA-TERSE-ROOT' "$W/sys-nest.txt" && echo "  3c 巢狀：於 qa-nest 執行取 qa-nest/.claude/output-styles/terse.md（最近者）" || { c3=1; echo "  3c 巢狀未取最近者：$(grep -o 'QA-TERSE-[A-Z]*' "$W/sys-nest.txt" | tr '\n' ' ')"; }
[ $c3 = 0 ] && ok 3 "AC-075-03 自訂風格載入、遵循、巢狀最近者優先（/output-style 列表需 TTY，未黑箱）" || ng 3 "AC-075-03"

# 4 AC-075-04：未知欄位以檔名載入；YAML 錯誤以檔名載入且不影響其他風格
c4=0
grep -q '^Output style (odd):' "$W/sys-odd.txt" && grep -q 'QA-ODD-BODY' "$W/sys-odd.txt" && echo "  4a odd.md（nmae: x）以檔名 odd 載入" || { c4=1; echo "  4a 未知欄位檔未以檔名載入：$(grep -A1 '^Output style' "$W/sys-odd.txt" | head -2 | tr '\n' ' ')"; }
grep -q '^Output style (broken):' "$W/sys-broken.txt" && grep -q 'QA-BROKEN-BODY' "$W/sys-broken.txt" && echo "  4b broken.md（YAML 錯誤）以檔名 broken 載入" || { c4=1; echo "  4b YAML 錯誤檔未以檔名載入：$(grep -A2 '^Output style' "$W/sys-broken.txt" | head -3 | tr '\n' ' ')；ommd 輸出：$(head -3 "$W/out-broken.txt" | tr '\n' ' ')"; }
grep -q 'QA-CAPTURED' "$W/out-broken.txt" || { c4=1; echo "  4c YAML 錯誤時會話中斷：$(head -3 "$W/out-broken.txt")"; }
grep -q '^Output style (Terse):' "$W/sys-terse.txt" || { c4=1; echo "  4d 異常檔存在時 Terse 受影響"; }
[ $c4 = 0 ] && ok 4 "AC-075-04 未知欄位／YAML 錯誤皆以檔名載入、會話不中斷、Terse 不受影響" || ng 4 "AC-075-04"

# 5 AC-075-05：Explanatory 下權限提示行為與 Default 一致（-p 預設 deny）
echo "  5 Default tool_result：$(head -c 200 "$W/toolres-def.txt")｜檔案 $(cat "$W/file-def.txt")"
echo "  5 Explanatory tool_result：$(head -c 200 "$W/toolres-expl.txt")｜檔案 $(cat "$W/file-expl.txt")"
if [ -s "$W/toolres-def.txt" ] && diff -q "$W/toolres-def.txt" "$W/toolres-expl.txt" >/dev/null && diff -q "$W/file-def.txt" "$W/file-expl.txt" >/dev/null; then
  ok 5 "AC-075-05 -p（deny）下 Default 與 Explanatory 的 bash 工具權限結果一致（互動權限提示需 TTY，未黑箱）"
else ng 5 "AC-075-05 權限結果不一致或未擷取到 tool_result"; fi

# 6 AC-075-06：keep-coding-instructions false 移除內建 SWE 指令；true 保留
c6=0
grep -qF "$SWE" "$W/sys-none.txt" && echo "  6a Default 含內建 SWE 區段（$SWE）" || { c6=1; echo "  6a Default 無 SWE 區段標記"; }
grep -qF "$SWE" "$W/sys-keepfalse.txt" && { c6=1; echo "  6b keep=false 仍含 SWE 區段"; } || echo "  6b keep=false：SWE 區段已移除，含 $(grep -c 'QA-KEEP-FALSE' "$W/sys-keepfalse.txt") 行風格內文"
grep -qF "$SWE" "$W/sys-keeptrue.txt" && grep -q 'QA-KEEP-TRUE' "$W/sys-keeptrue.txt" && echo "  6c keep=true：SWE 區段保留" || { c6=1; echo "  6c keep=true 未保留 SWE 區段"; }
grep -qF "$SWE" "$W/sys-concise.txt" && echo "  6d 內建 Concise 保留 SWE 區段" || { c6=1; echo "  6d 內建風格被移除 SWE 區段"; }
[ $c6 = 0 ] && ok 6 "AC-075-06 keep-coding-instructions false 移除／true 保留內建 SWE 指令" || ng 6 "AC-075-06"

rm -rf "$SB/qa-nest" "$SB/qa_perm_probe.txt"; rm -f "$SB/.claude/output-styles/"{terse,odd,broken,keepfalse,keeptrue}.md "$SB/.claude/settings.local.json"
echo "=== 結束（fail=$fail；工作檔 $W）==="
exit $fail
