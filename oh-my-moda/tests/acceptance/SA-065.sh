#!/usr/bin/env bash
# 驗收腳本 SA-065（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-065-doctor-command.md，
# 格式規則以 commit dae43dbf3「輸出範例與格式規則」為準）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# rc.7 重驗版（2026-12-20）：HOME＝沙盒假 HOME；開頭 unset OMMD_*／MODA_*／ANTHROPIC_*；
# API 連線改指向 127.0.0.1 stub（OMMD_BASE_URL＋隨機 OMMD_API_KEY=K），stub 記錄 TCP 連線次數（doctor 只做 TCP 探測），
# 用來證明「有測／沒測」API 連線。不讀、不印任何真實金鑰；真實 ~/.ommd/settings.json、~/.moda/auth.json 只比 sha256。
# 每個 ommd 呼叫：timeout 60 <bin> … </dev/null 2>&1 | head -200。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; SB=$(pwd -P); fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }

REAL_HOME=$HOME
sha_real() { sha256sum "$REAL_HOME/.ommd/settings.json" "$REAL_HOME/.moda/auth.json" 2>/dev/null | cut -c1-16 | tr '\n' ' '; }
real_before=$(sha_real)
EXPECT=$(jq -r .hash "$REAL_HOME/.local/state/oh-my-moda/deployed.json" 2>/dev/null); EXPECT=${EXPECT:-82b21a054}

unset $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\)_[A-Za-z0-9_]*\)=.*/\1/p') 2>/dev/null
unset CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC DISABLE_AUTOUPDATER
ROOT="$SB/acc-sa065"; rm -rf "$ROOT"; mkdir -p "$ROOT/home" "$ROOT/nogit" "$ROOT/fixrepo" "$ROOT/out" || exit 2
export HOME="$ROOT/home" GIT_CEILING_DIRECTORIES="$SB"
OUT="$ROOT/out"; K="sa065-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"

# ---- fixture：非 oh-my-moda 的 git repo（已知 HEAD）＋非 git 目錄 ----
git -C "$ROOT/fixrepo" init -q && GIT_AUTHOR_NAME=sa065 GIT_AUTHOR_EMAIL=sa065@invalid GIT_COMMITTER_NAME=sa065 \
  GIT_COMMITTER_EMAIL=sa065@invalid git -C "$ROOT/fixrepo" commit -q --allow-empty -m fixture
FIXHEAD=$(git -C "$ROOT/fixrepo" rev-parse HEAD)

# ---- 127.0.0.1 stub：記錄每個 TCP 連線（verify_request）與 HTTP 請求（金鑰只記 ==K／!=K） ----
cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server
K = os.environ["STUB_VALID_KEY"]; PORTF, LOG = sys.argv[1], sys.argv[2]
def log(s):
    with open(LOG, "a") as f: f.write(s + "\n")
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _any(self):
        v = self.headers.get("x-api-key") or (self.headers.get("authorization") or "").removeprefix("Bearer ")
        log(f"{self.command} {self.path} key={'==K' if v == K else ('none' if not v else '!=K')}")
        b = json.dumps({"data": [], "has_more": False}).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    do_GET = do_POST = do_HEAD = _any
class S(http.server.ThreadingHTTPServer):
    def verify_request(self, request, client_address):
        log(f"CONNECT from {client_address[0]}"); return True
s = S(("127.0.0.1", 0), H)
open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
STUB_VALID_KEY="$K" timeout 200 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/stub.log" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
STUB="http://127.0.0.1:$(cat "$ROOT/port")"; : > "$ROOT/stub.log"
conns() { grep -c '^CONNECT' "$ROOT/stub.log"; }
echo "  stub=$STUB；假 HOME=$HOME；fixture HEAD=$FIXHEAD；預期 build commit=$EXPECT"

# doctor <名稱> <cwd> [env …]：輸出存 $OUT/<名稱>.txt，回傳 doctor 的 exit code；DMS＝耗時 ms
doctor() { local name=$1 dir=$2; shift 2; local t0; t0=$(date +%s%N)
  ( cd "$dir" && env OMMD_BASE_URL="$STUB" OMMD_API_KEY="$K" "$@" timeout 60 "$BIN" doctor </dev/null 2>&1 | head -200
    exit "${PIPESTATUS[0]}" ) >"$OUT/$name.txt"; local rc=$?
  DMS=$(( ($(date +%s%N) - t0) / 1000000 )); echo "--- [$name] cwd=${dir#$SB/} env=[$*] exit=$rc ${DMS}ms"; return $rc; }
field() { sed -n "s/^$2: //p" "$OUT/$1.txt" | head -1; }

# =========================== AC-065-01 ===========================
: > "$ROOT/stub.log"
doctor base "$ROOT/nogit"; rc_base=$?; ms_base=$DMS; n_base=$(conns)
cat "$OUT/base.txt"
doctor repo "$ROOT/fixrepo"; rc_repo=$?
grep -E '^Commit:' "$OUT/repo.txt"
c1=$(field base Commit); c2=$(field repo Commit)
miss=""; for k in Running Commit Platform Path 'Config install method'; do [ -n "$(field base "$k")" ] || miss="$miss [$k]"; done
if [ "$rc_base" -ne 0 ] || [ "$rc_repo" -ne 0 ]; then ng 1 "exit 非 0（非 git=$rc_base、fixture repo=$rc_repo）"
elif [ -n "$miss" ]; then ng 1 "缺欄位：$miss"
elif [ "$c1" != "$c2" ] || [ "$c1" = unknown ] || ! [[ "$c1" =~ ^[0-9a-f]{12}$ ]] || [ "${FIXHEAD:0:12}" = "$c1" ] \
     || [[ "$c1" != "$EXPECT"* && "$EXPECT" != "$c1"* ]]; then
  ng 1 "Commit 非 build commit：非 git='$c1'、fixture repo='$c2'、fixture HEAD=${FIXHEAD:0:12}、預期前綴 $EXPECT"
else ok 1 "Commit 非 git=$c1、fixture repo=$c2（相同、前綴 $EXPECT、≠ fixture HEAD ${FIXHEAD:0:12}）；Running=$(field base Running) Platform=$(field base Platform) Path=$(field base Path)；exit 0"
fi

# =========================== AC-065-02 ===========================
r2=""; add() { r2="$r2 $*"; }
grep -qE '^Search: OK' "$OUT/base.txt" || add "baseline Search 非 OK"
grep -qx 'Auto-updates: enabled' "$OUT/base.txt" || add "baseline Auto-updates 非 enabled"
grep -qE '^Organization policy: ' "$OUT/base.txt" || add "缺 Organization policy"
grep -qx 'API connectivity' "$OUT/base.txt" || add "缺 API connectivity 段"
grep -qx 'Remote Control' "$OUT/base.txt" || add "缺 Remote Control 段"
grep -qE '^- Subscription verification: ' "$OUT/base.txt" || add "缺 Subscription verification"
grep -qxF -- "- $STUB: OK" "$OUT/base.txt" || add "API 連線對 stub 非 OK"
[ "$n_base" -ge 1 ] || add "stub 未收到 TCP 連線（$n_base）"
# Search 實際檢查：(a) PATH 不含 rg（內建引擎，不應依賴 rg）；(b) TMPDIR 指向不存在目錄 → 自測無法建立探測檔 → failed
mkdir -p "$ROOT/norgbin"; for t in sh bash env git timeout "$BIN"; do ln -sf "$(command -v "$t")" "$ROOT/norgbin/${t##*/}"; done
command -v rg >/dev/null && echo "    系統 PATH 有 rg：$(command -v rg)；norgbin 內 rg：$(PATH="$ROOT/norgbin" command -v rg || echo 無)"
doctor norg "$ROOT/nogit" PATH="$ROOT/norgbin"; s_norg=$(field norg Search)
doctor tmpbad "$ROOT/nogit" TMPDIR="$ROOT/no-such-tmp"; s_bad=$(field tmpbad Search); sum_bad=$(grep -E 'installation issues? found\.$' "$OUT/tmpbad.txt")
echo "    Search：PATH 無 rg → '$s_norg'；TMPDIR 不存在 → '$s_bad'；總結 → '$sum_bad'"
[[ "$s_bad" == failed* ]] || add "TMPDIR 壞掉時 Search 未變 failed"
[ "$sum_bad" = "1 installation issue found." ] || add "Search failed 未反映到總結"
# Auto-updates 讀設定：沙盒 HOME settings autoUpdates=false；settings env.DISABLE_AUTOUPDATER；process env DISABLE_AUTOUPDATER=1
mkdir -p "$HOME/.ommd"
echo '{"autoUpdates": false}' > "$HOME/.ommd/settings.json"; doctor au_cfg "$ROOT/nogit"; a_cfg=$(field au_cfg 'Auto-updates')
echo '{"env": {"DISABLE_AUTOUPDATER": "1"}}' > "$HOME/.ommd/settings.json"; doctor au_senv "$ROOT/nogit"; a_senv=$(field au_senv 'Auto-updates')
rm -f "$HOME/.ommd/settings.json"; doctor au_env "$ROOT/nogit" DISABLE_AUTOUPDATER=1; a_env=$(field au_env 'Auto-updates')
echo "    Auto-updates：baseline='$(field base Auto-updates)'；autoUpdates=false → '$a_cfg'；settings env → '$a_senv'；env → '$a_env'"
[[ "$a_cfg" == "disabled (set by config: autoUpdates in $HOME/.ommd/settings.json)" ]] || add "autoUpdates=false 未反映"
[[ "$a_senv" == disabled*DISABLE_AUTOUPDATER* ]] || add "settings env.DISABLE_AUTOUPDATER 未反映"
[ "$a_env" = "disabled (set by env: DISABLE_AUTOUPDATER)" ] || add "env DISABLE_AUTOUPDATER=1 未反映"
# API 連線死埠（覆寫 OMMD_BASE_URL）
doctor dead "$ROOT/nogit" OMMD_BASE_URL=http://127.0.0.1:9
d_line=$(grep -E '^- http://127\.0\.0\.1:9: ' "$OUT/dead.txt"); echo "    死埠：$d_line"
[[ "$d_line" == "- http://127.0.0.1:9: failed"* ]] || add "死埠 API 連線未 failed"
if [ -z "$r2" ]; then ok 2 "六項皆輸出；API stub OK（TCP 連線 $n_base 次）、死埠 failed；Search 隨 TMPDIR 變 failed；Auto-updates 隨 settings/env 變 disabled"
else ng 2 "$r2"; fi
[[ "$s_norg" == "OK (bundled)" ]] && info 2 "PATH 不含 rg 時 Search 仍 OK (bundled)：搜尋為內建 regex 引擎（GrepTool），不依賴 rg"

# =========================== AC-065-03 ===========================
: > "$ROOT/stub.log"
doctor off "$ROOT/nogit" CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1; rc_off=$?; n_off=$(conns)
grep -E '^Auto-updates:|^- Not tested' "$OUT/off.txt"
if [ "$rc_off" -eq 0 ] && grep -qx 'Auto-updates: disabled (set by env: CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC)' "$OUT/off.txt" \
   && grep -qx -- '- Not tested: CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC is set' "$OUT/off.txt" && [ "$n_off" -eq 0 ] && [ "$n_base" -ge 1 ]; then
  ok 3 "Auto-updates: disabled (set by env: …)；API connectivity「- Not tested: … is set」；stub TCP 連線 0 次（對照組 $n_base 次）"
else ng 3 "exit $rc_off；stub 連線 $n_off（對照 $n_base）；$(grep -E '^Auto-updates:|^- (Not tested|http)' "$OUT/off.txt" | tr '\n' ' ')"; fi

# =========================== AC-065-04（dae43dbf3 格式規則逐條） ===========================
cat > "$ROOT/fmt.py" <<'PY'
import re, sys
KEYS = ["Running", "Commit", "Platform", "Path", "Config install method", "Search", "Auto-updates",
        "Auto-update channel", "Last update attempt", "Managed settings (remote)", "Organization policy"]
SECTIONS = ["API connectivity", "Remote Control", "This machine"]
text = open(sys.argv[1], encoding="utf-8").read()
L = text.split("\n")
if L and L[-1] == "": L = L[:-1]
res = []
def chk(name, cond, why=""): res.append((name, bool(cond), why))
# 1 標題
chk("R1 標題", L[0:2] == ["ommd doctor", ""] and not any(re.fullmatch(r"[=\-]{3,}", x) for x in L), repr(L[0:2]))
# 段落切分
blocks, cur = [], []
for x in L[2:]:
    if x == "": blocks.append(cur); cur = []
    else: cur.append(x)
blocks.append(cur)
chk("R4 段間恰一空白行", all(blocks), "存在連續空白行" if not all(blocks) else "")
info = blocks[0] if blocks else []
# 2 基本資訊區
keys = [x.split(": ", 1)[0] for x in info]
kv_ok = all(re.fullmatch(r"[A-Z][a-z0-9 ()\-]*: \S.*", x) and not x.endswith(".") and not re.match(r"[^:]+:  ", x) for x in info)
chk("R2 Key: value 不縮排／冒號後一空白／sentence case／行尾無句號", kv_ok, [x for x in info if not re.fullmatch(r"[A-Z][a-z0-9 ()\-]*: \S.*", x) or x.endswith(".")])
chk("R2 Key 順序", keys == KEYS, keys)
# 4/5/6 段落、條列、段說明句（依標題尋找；「Agent files」段列略過的代理檔，REQ-332 FR-332-03，只在有略過檔時可出現）
mid = blocks[1:-2]
titles = [b[0] for b in mid if b]
secs = [next((b for b in mid if b and b[0] == w), []) for w in SECTIONS]
sec_ok, why = True, []
if [t for t in titles if t != "Agent files"] != SECTIONS or titles.count("Agent files") > 1:
    sec_ok = False; why.append(f"段落順序／多出段落 {titles}")
for want, b in zip(SECTIONS + ["Agent files"], secs + [b for b in mid if b and b[0] == "Agent files"]):
    if not b: sec_ok = False; why.append(f"缺段落 {want}"); continue
    body = b[1:]; items = [x for x in body if x.startswith("- ")]
    nonitem = [x for x in body if not x.startswith("- ")]
    if not items: sec_ok = False; why.append(f"{want} 無條列")
    if len(nonitem) > 1 or (nonitem and (body[0] != nonitem[0] or not nonitem[0].endswith("."))): sec_ok = False; why.append(f"{want} 說明句不合規 {nonitem}")
chk("R4 段標題（API connectivity／Remote Control／This machine，不縮排、無冒號、無底線）", sec_ok and len(secs) == 3, why)
chk("R5 條列行首 `- ` 不縮排、無 └├•／兩空白縮排", not any(re.match(r"\s", x) or re.search("[└├•]", x) for x in L), "")
chk("R6 段說明句（Remote Control 前提句，句號結尾）", len(secs) >= 2 and len(secs[1]) > 1 and not secs[1][1].startswith("- ") and secs[1][1].endswith("."), secs[1][1:2] if len(secs) > 1 else "")
# 7 狀態值
vals = [x.split(": ", 1)[1] for x in info if ": " in x] + [x[2:].split(": ", 1)[1] for x in L if x.startswith("- ") and ": " in x[2:]]
bad_bool = [v for v in vals if re.match(r"(yes|no|true|false)\b", v, re.I)]
kv = dict(x.split(": ", 1) for x in info if ": " in x)
st_ok = (kv.get("Search", "").startswith(("OK", "failed")) and re.match(r"(enabled|disabled)\b", kv.get("Auto-updates", "")) is not None
         and kv.get("Managed settings (remote)", "").startswith("not fetched"))
chk("R7 狀態值不用 yes/no/true/false；用 OK／enabled／disabled／not fetched", not bad_bool and st_ok, bad_bool or kv)
# 3 補充說明／em dash
dash_bad = [x for x in L if re.search(r"(?<! )—|—(?! )|  —|—  ", x) or re.search(r"\s--?\s", x[2:] if x.startswith("- ") else x)]
paren_bad = [x for x in L if re.search(r"[A-Za-z0-9]\((?!s\))", re.sub(r"\b\d+\.\d+\.\d+\(\d+\)", "", x))]   # 版號如 bash 的 5.3.9(1) 不是補充說明
chk("R3 補充說明 ` (…)` 前有空白；原因用 ` — `（U+2014），不用 -／--", not dash_bad and not paren_bad, dash_bad + paren_bad)
# 8 數值
ms = [x for x in L if re.search(r"\d+ms\b", x)]
chk("R8 數字與單位間一空白", not ms and any(re.search(r"\d+ ms\b", x) for x in L), ms)
# 9 結尾
tail = blocks[-2:] if len(blocks) >= 6 else []
end_ok = len(blocks) >= 6 and len(blocks[-2]) == 1 and len(blocks[-1]) == 1 \
    and re.fullmatch(r"(No installation issues found|\d+ installation issues? found)\.", blocks[-2][0]) and blocks[-1][0].endswith(".")
chk("R9 結尾總結句＋提示句（各獨立段、句號結尾）", end_ok, tail)
# 10 標點
nonascii = sorted({c for x in L for c in x if ord(c) > 127 and c != "—"})
trail = [x for x in L if x != x.rstrip()]
chk("R10 半形 ASCII（em dash 除外）、行尾無多餘空白", not nonascii and not trail and not text.endswith("\n\n"), nonascii + trail)
for n, okk, why in res: print(("OK  " if okk else "BAD ") + n + ("" if okk else f"  ← {why}"))
sys.exit(0 if all(o for _, o, _ in res) else 1)
PY
fmt_all=0; fmt_sum=""
for f in off base tmpbad au_cfg; do
  echo "--- 格式檢查 [$f]"; python3 -I "$ROOT/fmt.py" "$OUT/$f.txt" | tee "$OUT/fmt-$f.log"; r=${PIPESTATUS[0]}
  [ "$r" -eq 0 ] || { fmt_all=1; fmt_sum="$fmt_sum [$f: $(grep '^BAD' "$OUT/fmt-$f.log" | cut -c5- | tr '\n' ';')]"; }
done
if [ "$fmt_all" -eq 0 ] && [ "$ms_base" -lt 5000 ]; then ok 4 "10 條格式規則在 4 份輸出（traffic off／baseline／Search failed／autoUpdates=false）全數符合；耗時 ${ms_base}ms（NFR<5s）"
else ng 4 "格式不符：${fmt_sum:-無}；耗時 ${ms_base}ms"; fi

# 對照：把 base 輸出改壞（拿掉 Remote Control 標題／加一個緊貼括號）格式檢查必須判 BAD
sed '/^Remote Control$/d' "$OUT/base.txt" > "$OUT/ctl_sec.txt"
sed 's/^Commit: .*/&(x)/' "$OUT/base.txt" > "$OUT/ctl_paren.txt"
if ! python3 -I "$ROOT/fmt.py" "$OUT/ctl_sec.txt" > "$OUT/fmt-ctl_sec.log" && grep -q '^BAD R4 段標題' "$OUT/fmt-ctl_sec.log" \
   && ! python3 -I "$ROOT/fmt.py" "$OUT/ctl_paren.txt" > "$OUT/fmt-ctl_paren.log" && grep -q '^BAD R3' "$OUT/fmt-ctl_paren.log"; then
  ok 4c "對照：缺段落標題判 R4 BAD、緊貼括號判 R3 BAD"
else ng 4c "對照失效：改壞的輸出仍通過格式檢查"; fi

grep -q 'key=' "$ROOT/stub.log" && info 0 "stub 收到 HTTP 請求：$(grep 'key=' "$ROOT/stub.log" | sort | uniq -c | tr '\n' ' ')"
real_after=$(sha_real)
echo "INFO 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前：$real_before／後：$real_after"
[ "$real_before" = "$real_after" ] || ng 0 "真實設定／憑證檔被改動"
grep -rlF "$K" "$OUT" >/dev/null 2>&1 && ng 0 "測試金鑰 K 出現在 doctor 輸出（不應印出金鑰）"
exit $fail
