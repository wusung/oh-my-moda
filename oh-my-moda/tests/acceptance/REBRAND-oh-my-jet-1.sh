#!/usr/bin/env bash
# 驗收腳本 REBRAND-oh-my-jet-1（依據：backlog REBRAND-oh-my-jet-1 列、handoff/REBRAND-oh-my-jet-pm.md、handoff/REBRAND-oh-my-jet-1-accept-qa.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 範圍：使用者可見商標 oh my moda → oh my jet（產品顯示名稱、歡迎框、--version、--help、changelog／GitHub Release 標題、docs/usage.md）。
# 不改（出現 oh-my-moda 不算失敗）：crate 名、執行檔名 ommd、設定目錄、repo／worktree 路徑、herdr workspace、skill 名、scripts 內寫死路徑。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

REPO=/home/ubuntu/Workspace/oh-my-moda
# 真實設定／認證檔只比 sha256，不讀內容
real_hash() { sha256sum "$HOME/.ommd/settings.json" "$HOME/.moda/auth.json" 2>/dev/null | awk '{print $1}' | tr '\n' ' '; }
REAL_HOME=$(getent passwd "$(id -u)" | cut -d: -f6); HOME=$REAL_HOME; PRE=$(real_hash)

# 隔離 HOME（INCIDENT-claude-json-purge 2026-12-20），清除會影響行為的環境變數
for v in $(env | grep -oE '^(OMMD|MODA|ANTHROPIC)_[A-Z0-9_]*'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
export HOME="$SB/REBRAND-oh-my-jet-1-home"; mkdir -p "$HOME"
JET='oh[ -]my[ -]jet'

# 127.0.0.1 stub（不連真實模型）＋隨機 key
PORT=$(python3 -I -c 'import socket;s=socket.socket();s.bind(("127.0.0.1",0));print(s.getsockname()[1])')
python3 -I -c '
import http.server,sys
class H(http.server.BaseHTTPRequestHandler):
    def _r(self):
        n=int(self.headers.get("Content-Length") or 0); self.rfile.read(n)
        b=b"{\"type\":\"error\",\"error\":{\"type\":\"not_found_error\",\"message\":\"stub\"}}"
        self.send_response(404); self.send_header("Content-Type","application/json"); self.send_header("Content-Length",str(len(b))); self.end_headers(); self.wfile.write(b)
    do_GET=do_POST=_r
    def log_message(self,*a): pass
http.server.HTTPServer(("127.0.0.1",int(sys.argv[1])),H).serve_forever()' "$PORT" &
STUB=$!; trap 'kill $STUB 2>/dev/null' EXIT; sleep 0.5
export OMMD_BASE_URL="http://127.0.0.1:$PORT"
export OMMD_API_KEY="sk-stub-$(python3 -I -c 'import secrets;print(secrets.token_hex(12))')"

ver=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200)
hlp=$(timeout 60 "$BIN" --help </dev/null 2>&1 | head -400)
UUID=$(python3 -I -c 'import uuid; print(uuid.uuid4())')
wel=$( ( sleep 3; printf '/exit\n'; sleep 2 ) | script -qec "timeout 60 $BIN --session-id $UUID --permission-prompts deny" /dev/null 2>&1 | tr -d '\r' | sed 's/\x1b\[[0-9;?]*[A-Za-z]//g' | head -200 )

# 1 產品顯示名稱：使用者可見輸出（歡迎畫面）顯示 oh my jet，且歡迎畫面／--version／--help 不再顯示舊名 oh my moda
if grep -qiE "$JET" <<<"$wel" && ! grep -qiE 'oh my moda' <<<"$wel$ver$hlp"; then
  ok 1 "產品顯示名稱為 oh my jet（歡迎畫面），三處輸出無「oh my moda」"
else
  ng 1 "產品顯示名稱：歡迎畫面 jet=$(grep -ciE "$JET" <<<"$wel")；三處含「oh my moda」=$(grep -ciE 'oh my moda' <<<"$wel$ver$hlp")"
fi

# 2 互動模式歡迎框：框線內標題為 oh my jet
if grep -qE '╭' <<<"$wel" && grep -qiE "Welcome to $JET" <<<"$wel"; then
  ok 2 "歡迎框：$(grep -oiE "Welcome to $JET!?" <<<"$wel" | head -1)"; grep -E '[╭│╰]' <<<"$wel" | head -6 | sed 's/^/  | /'
else
  ng 2 "歡迎框無 oh my jet 標題"; echo "$wel" | head -20
fi

# 3 --version 文字含 oh my jet（Lead 裁決：只印 crate 名 oh-my-moda-cli 判 FAIL）
if grep -qiE "$JET" <<<"$ver"; then ok 3 "--version：$ver"; else ng 3 "--version 無 oh my jet：$(head -1 <<<"$ver")"; fi

# 4 --help 文字含 oh my jet
if grep -qiE "$JET" <<<"$hlp"; then
  ok 4 "--help 含 oh my jet：$(grep -iE "$JET" <<<"$hlp" | head -1)"
else
  ng 4 "--help 全文（$(wc -l <<<"$hlp") 行）無 oh my jet；首行：$(head -1 <<<"$hlp")"
fi

# 5 changelog 與 GitHub Release 標題含 oh my jet
#   受測版本的 tag 由 --version 推得；找不到 tag（非出版的執行檔）、gh 未登入或連不上時缺前置，記 SKIP
TAG=v$(grep -oE '[0-9]+\.[0-9]+\.[0-9]+(-rc\.[0-9]+)?' <<<"$ver" | head -1); [ "$TAG" != v0.1.0 ] || TAG="（開發版 0.1.0）"   # 未出版的建置固定印 0.1.0，不能對到舊的 v0.1.0 tag
HASH=$(git -C "$REPO" rev-parse -q --verify "refs/tags/$TAG^{commit}" 2>/dev/null)
# gh 憑證在真實 HOME（隔離 HOME 下 gh 未登入）；gh 只讀 Release 標題，不動 ommd 設定
rel=$(HOME=$REAL_HOME timeout 60 gh release view "$TAG" --repo wusung/oh-my-moda --json name --jq .name 2>/dev/null | head -5)
clog=$(git -C "$REPO" ls-tree -r --name-only "$HASH" | grep -iE '(^|/)CHANGELOG(\.md)?$' | head -1)
chead=$( [ -n "$clog" ] && git -C "$REPO" show "$HASH:$clog" 2>/dev/null | grep -m1 '^#')
if [ -z "$HASH" ]; then skip 5 "受測版本 $TAG 沒有對應的 tag，無法比對 changelog"
elif [ -z "$rel" ]; then skip 5 "取不到 $TAG 的 GitHub Release（未建立、gh 未登入或沒有網路）"
elif grep -qiE "$JET" <<<"$rel" && grep -qiE "$JET" <<<"$chead"; then
  ok 5 "Release 標題「$rel」；changelog 最新條目「$chead」"
else
  ng 5 "tag=$TAG Release 標題「$rel」；changelog=${clog:-無} 最新條目「${chead:-無}」"
fi

# 6 docs/usage.md（oh-my-moda/docs/usage.md，部署版）含 oh my jet
u=$(git -C "$REPO" show "$HASH:oh-my-moda/docs/usage.md" 2>&1)
n=$(grep -ciE "$JET" <<<"$u")
if [ -z "$HASH" ]; then skip 6 "受測版本 $TAG 沒有對應的 tag，無法讀取部署版文件"
elif [ "$n" -gt 0 ]; then ok 6 "oh-my-moda/docs/usage.md 含 oh my jet ×$n"; else ng 6 "oh-my-moda/docs/usage.md（$(wc -l <<<"$u") 行，標題「$(head -1 <<<"$u")」）無 oh my jet"; fi

# 7 不改範圍維持：執行檔名仍為 ommd（Usage 行）
if grep -q '^Usage: ommd ' <<<"$hlp"; then ok 7 "執行檔名維持 ommd"; else ng 7 "Usage 行：$(head -1 <<<"$hlp")"; fi

# 8 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後不變
HOME=$REAL_HOME; POST=$(real_hash)
if [ "$PRE" = "$POST" ]; then ok 8 "真實設定／認證檔 sha256 不變"; else ng 8 "真實設定／認證檔 sha256 改變"; fi

exit $fail
