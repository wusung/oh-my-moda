#!/usr/bin/env bash
# 驗收腳本 SA-202（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-202-agent-loop-parity.md）。
# 用法：bash <本檔> <沙盒路徑> [模型執行檔，預設 ommd-moda] [原始執行檔，預設 ommd]
#   - AC-202-01/03/04：用「原始執行檔」指向本機擷取端點（記錄送出的 request 後回 400），不耗模型、結果可重現。
#   - AC-202-02/05/06：用「模型執行檔」（AC-202-02 原文指定 ommd-moda；裸 ommd 未帶 --model 會被 litellm 回 HTTP 400 invalid model name）。
#   - `-p` 預設 deny 工具呼叫（Claude Code parity），需要改檔的條件一律帶 --permission-mode accept。
#   - AC-202-01 互動路徑（1c）與 AC-202-07：設 OMMD_REPO=<repo 內 oh-my-moda 目錄> 才跑 cargo test；未設則 SKIP（CI 為最終判定）。
# Redo 2026-12-20：舊版 `timeout 20 OMD_DEBUG=1 "$BIN"` 會讓 timeout 把 OMD_DEBUG=1 當執行檔（exit 127），#1/#5/#6 因此誤判；#1 預期清單為虛構工具名。
set -u
SB=${1:?沙盒}; BIN=${2:-ommd-moda}; RAW=${3:-ommd}
cd "$SB" || exit 2
# D-067：工作目錄外的讀取要核准（-p 直接拒絕）。#2 的 t.txt、#6 的 np.txt 要落在 cwd 內；
# 改用 cwd 的實體絕對路徑，避免傳入相對路徑或經過 symlink 的沙盒路徑時，提示中的路徑不在 cwd 底下。
SB=$(pwd -P)
fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
WORK=$(mktemp -d "$SB/sa202.XXXXXX")

# ---- 本機擷取端點：把每個 request body 依序寫到 $WORK/req.N.json，回 400 讓 ommd 立即結束 ----
cat > "$WORK/capture.py" <<'PY'
import http.server, sys, os
out = sys.argv[1]; n = [0]
class H(http.server.BaseHTTPRequestHandler):
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("Content-Length", 0)))
        n[0] += 1
        with open(os.path.join(out, "req.%d.json" % n[0]), "wb") as f: f.write(body)
        msg = b'{"type":"error","error":{"type":"invalid_request_error","message":"capture only"}}'
        self.send_response(400); self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(msg))); self.end_headers(); self.wfile.write(msg)
    def log_message(self, *a): pass
s = http.server.HTTPServer(("127.0.0.1", 0), H)
open(os.path.join(out, "port"), "w").write(str(s.server_port))
s.serve_forever()
PY
python3 -I "$WORK/capture.py" "$WORK" &
CAP_PID=$!
trap 'kill $CAP_PID 2>/dev/null; rm -rf "$WORK"' EXIT
for _ in $(seq 50); do [[ -s "$WORK/port" ]] && break; sleep 0.1; done
PORT=$(cat "$WORK/port")
CAPHOME="$WORK/home"; mkdir -p "$CAPHOME"
# 以擷取端點執行原始執行檔（隔離 HOME，避免讀到使用者設定）
cap_env() { env -u OMMD_API_KEY -u OMMD_SETTINGS_FILE HOME="$CAPHOME" OMMD_BASE_URL="http://127.0.0.1:$PORT" OMMD_AUTH_TOKEN=capture OMMD_MODEL=capture-model "$@"; }
last_req() { ls -1 "$WORK"/req.*.json 2>/dev/null | sort -t. -k2 -n | tail -1; }
# 從 request 取出 system 文字（Anthropic 格式：字串或 text block 陣列）
sys_text() { jq -r 'if (.system|type)=="string" then .system elif (.system|type)=="array" then ([.system[].text]|join("\n")) else "" end' "$1"; }
req_tools() { jq -r '[.tools[]?.name]|sort|join(", ")' "$1"; }

# 1 AC-202-01：OMMD_DEBUG=1 -p "hi" 的 stderr 印出 tools 清單＝實際送出的工具集合；互動路徑同一份清單。
err=$(cap_env OMMD_DEBUG=1 timeout 60 "$RAW" -p "hi" </dev/null 2>&1 >/dev/null | head -200)
lines=$(printf '%s\n' "$err" | grep -c '^ommd: tools: \[' || true)
printed=$(printf '%s\n' "$err" | grep '^ommd: tools: \[' | head -1 | sed -e 's/^ommd: tools: \[//' -e 's/\]$//')
req=$(last_req)
sent=$([[ -n "$req" ]] && req_tools "$req")
if [[ "$lines" -eq 1 && -n "$printed" && "$printed" == "$sent" ]]; then
    ok 1a "print 路徑 stderr 清單＝送出清單（1 行）：[$printed]"
else
    ng 1a "print 路徑：tools 行數=$lines；stderr=[$printed]；送出=[$sent]"
fi
if printf '%s' "$printed" | grep -q 'multi_tool_parallel'; then ng 1b "出現未註冊名稱 multi_tool_parallel"; else ok 1b "無未註冊幻覺名稱"; fi
# 互動模式需要真 tty；防護 hook 禁止以 script 等分離執行 ommd，改跑 pty 整合測試（需 OMMD_REPO）。
if [[ -n "${OMMD_REPO:-}" ]]; then
    if (cd "$OMMD_REPO" && timeout 1800 cargo test -p oh-my-moda-cli --test sa202_interactive_tools 2>&1 | tail -3 | grep -q 'test result: ok'); then
        ok 1c "互動路徑清單與 print 路徑一致（pty 整合測試 sa202_interactive_tools）"
    else
        ng 1c "互動路徑清單與 print 路徑不一致（sa202_interactive_tools 失敗）"
    fi
else
    skip 1c "互動路徑需 pty；設 OMMD_REPO 以跑 sa202_interactive_tools（CI 亦跑）"
fi

# 3 AC-202-03：送出的 system 含 base prompt（標記 "You are ommd"）；給 append 時同時含 APPEND_MARKER_XYZ。
rm -f "$WORK"/req.*.json
cap_env timeout 60 "$RAW" -p "hi" </dev/null >/dev/null 2>&1
req=$(last_req)
s0=$([[ -n "$req" ]] && sys_text "$req")
if [[ "$s0" == *"You are ommd"* ]]; then ok 3a "未給 append 時 system 非空且含 base prompt"; else ng 3a "system 缺 base prompt（request=${req:-無}）"; fi
rm -f "$WORK"/req.*.json
cap_env timeout 60 "$RAW" -p "hi" --append-system-prompt "APPEND_MARKER_XYZ" </dev/null >/dev/null 2>&1
req=$(last_req)
s1=$([[ -n "$req" ]] && sys_text "$req")
if [[ "$s1" == *"You are ommd"* && "$s1" == *"APPEND_MARKER_XYZ"* ]]; then
    ok 3b "system 同時含 base prompt 與 APPEND_MARKER_XYZ"
else
    ng 3b "append 後 system 缺 base 或 append 標記"
fi

# 4 AC-202-04：cwd 有專案指令檔時 system 含其內容，順序 base < 指令檔 < append。
#   ommd 的 REQ-008 階層檔名為 AGENTS.md（crates/oh-my-moda-agent/src/claude_md.rs）；建 .git 讓 project root 固定在 proj。
proj="$WORK/proj"; mkdir -p "$proj/.git"; echo "CLAUDEMD_MARKER_SA202" > "$proj/AGENTS.md"
rm -f "$WORK"/req.*.json
(cd "$proj" && cap_env timeout 60 "$RAW" -p "hi" --append-system-prompt "APPEND_MARKER_XYZ" </dev/null >/dev/null 2>&1)
req=$(last_req)
s2=$([[ -n "$req" ]] && sys_text "$req")
pos() { local t=${s2%%"$1"*}; [[ "$t" == "$s2" ]] && echo -1 || echo ${#t}; }
b=$(pos "You are ommd"); c=$(pos "CLAUDEMD_MARKER_SA202"); a=$(pos "APPEND_MARKER_XYZ")
if [[ $b -ge 0 && $c -gt $b && $a -gt $c ]]; then
    ok 4 "順序 base($b) < AGENTS.md($c) < append($a)"
else
    ng 4 "順序或內容不符：base=$b AGENTS.md=$c append=$a"
fi

# 2 AC-202-02：ommd-moda -p 改檔 → 檔案已改；stream-json 顯示 read 與 edit/write；無 bash sed -i／cat／grep。
tf="$SB/t.txt"; echo "alpha" > "$tf"
out2=$(timeout 180 "$BIN" -p "把 $tf 內的 alpha 改成 beta，只改一處" --permission-mode accept --output-format stream-json </dev/null 2>/dev/null | head -2000)
uses=$(printf '%s\n' "$out2" | jq -rc 'select(.type=="assistant")|.message.content[]?|select(.type=="tool_use")|[.name, (.input.command // "")]' 2>/dev/null)
if grep -qx "beta" "$tf"; then ok 2a "檔案已改為 beta"; else ng 2a "檔案未被正確修改（-p 套用 --permission-mode 屬 D-057；未合入前 Edit 會被 deny）：$(head -c 200 "$tf")"; fi
if printf '%s\n' "$uses" | grep -qi '^\["read"' && printf '%s\n' "$uses" | grep -Eqi '^\["(edit|write)"'; then
    ok 2b "呼叫了 Read 與 Edit/Write"
else
    ng 2b "未觀察到 Read 與 Edit/Write：$(printf '%s' "$uses" | head -c 400)"
fi
if printf '%s\n' "$uses" | grep -i '^\["bash"' | grep -Eq 'sed -i|cat |grep '; then
    ng 2c "以 bash sed -i／cat／grep 完成修改：$(printf '%s\n' "$uses" | grep -i '^\["bash"' | head -3)"
else
    ok 2c "無 bash sed -i／cat／grep"
fi

# 5 AC-202-05：OMMD_MAX_ITERATIONS=2 → error_max_turns，且最終訊息含進度摘要；不得空輸出。
mt="$SB/mt"; rm -rf "$mt"; mkdir -p "$mt"
out5=$(cd "$mt" && OMMD_MAX_ITERATIONS=2 timeout 180 "$BIN" -p "在目前目錄依序建立 file1.txt 到 file5.txt，每次只用一個工具呼叫建立一個檔案，內容為其編號。" --permission-mode accept --output-format json </dev/null 2>&1 | head -400)
if printf '%s' "$out5" | grep -q 'error_max_turns' && printf '%s' "$out5" | grep -qi 'progress\|completed\|exceeded maximum iterations'; then
    ok 5 "error_max_turns 且含進度摘要"
elif [[ -z "$out5" ]]; then
    ng 5 "空輸出"
else
    ng 5 "未見 error_max_turns：$(printf '%s' "$out5" | tail -c 600)"
fi

# 6 AC-202-06：OMMD_NO_PROGRESS_LIMIT=2 ＋ 連續相同工具呼叫 → 中止並列 progress；訊息含 no progress。
echo "np" > "$SB/np.txt"
out6=$(OMMD_NO_PROGRESS_LIMIT=2 timeout 180 "$BIN" -p "用 read 工具讀取 $SB/np.txt，共讀 3 次；每次都用完全相同的參數，一次只呼叫一個工具，讀完 3 次前不要回答。" --permission-mode accept </dev/null 2>&1 | head -400)
if printf '%s' "$out6" | grep -q 'no progress detected' && printf '%s' "$out6" | grep -q 'Progress so far'; then
    ok 6 "no progress 中止並列出進度"
else
    ng 6 "未見 no progress 中止訊息（模型未重複呼叫時亦會 FAIL，請重跑確認）：$(printf '%s' "$out6" | tail -c 600)"
fi

# 7 AC-202-07：cargo test（需 OMMD_REPO）。
if [[ -n "${OMMD_REPO:-}" ]]; then
    if (cd "$OMMD_REPO" && timeout 1800 cargo test -p oh-my-moda-cli --test sa202 --test sa202_interactive_tools 2>&1 | tail -3 | grep -q 'test result: ok') \
       && (cd "$OMMD_REPO" && timeout 1800 cargo test -p oh-my-moda-agent --lib -- debug_tools system_prompt_has_base_prompt no_progress 2>&1 | tail -3 | grep -q 'test result: ok'); then
        ok 7 "SA-202 相關測試通過（全 workspace 以 CI 為準）"
    else
        ng 7 "SA-202 相關測試未通過"
    fi
else
    skip 7 "未設 OMMD_REPO；以 CI cargo test --workspace 為準"
fi

# 8 AC-202-08：參考性，不自動化。
skip 8 "參考性驗收（lead 以 swe-ommd 重跑觀察），不作為 gate"

exit $fail
