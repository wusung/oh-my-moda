#!/usr/bin/env bash
# 驗收腳本 D-266（來源：backlog D-266 列 Notes 之範圍 (1)(2)(3) 與驗收；D-266 無獨立 REQ，依 backlog 為準；另見 handoff/D-267-swe-20262385.md 第 7～9 點）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
export HOME="$SB/D-266-home"; rm -rf "$HOME"; mkdir -p "$HOME/tmp"
export OMMD_TMPDIR="$HOME/tmp" CLAUDE_CODE_TMPDIR="$HOME/tmp" OMMD_TRUST_WORKSPACE=1 DISABLE_AUTOUPDATER=1
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.invalid GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.invalid
WORK="$SB/D-266-work"; rm -rf "$WORK"; mkdir -p "$WORK"
REG="$HOME/.ommd/plugins/registry.json"
ESC=$(printf '\033')
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# run <參數…>：執行 ommd，結果存 OUT（stdout+stderr）與 RC
run() { OUT=$(timeout 60 "$BIN" "$@" </dev/null 2>&1); RC=$?; }
# raw_esc <字串>：含原始 ESC（0x1B）或 C1 CSI（U+009B）則回 0
raw_esc() { printf '%s' "$1" | LC_ALL=C grep -q -e $'\x1b' -e $'\xc2\x9b'; }

# mkplug <目錄> <plugin.json 內容> [SKILL.md install 欄位]：建立本機外掛目錄
mkplug() {
  local d=$1 json=$2 inst=${3:-}
  mkdir -p "$d/.claude-plugin" "$d/skills/s"
  printf '%s' "$json" > "$d/.claude-plugin/plugin.json"
  { echo '---'; echo 'name: s'; echo 'description: "desc\e[31mY"'; [ -n "$inst" ] && echo "install: '$inst'"; echo '---'; echo 'x'; } > "$d/skills/s/SKILL.md"
}

# ── 夾具 ──────────────────────────────────────────────
# esc：版本、說明含控制字元（JSON \u 跳脫，解析後為原始字元）
ESCJSON='{"name":"esc","version":"1.0.0\u001b[31mRED","description":"d\u001b]0;T\u0007","author":{"name":"a\u009bb"}}'
mkplug "$WORK/esc" "$ESCJSON"
# nov：清單沒有 version
mkplug "$WORK/nov" '{"name":"nov","description":"d"}'
# vflag：清單 version 1.0.0，安裝時以 --version 指定 9.9.9
mkplug "$WORK/vflag" '{"name":"vflag","version":"1.0.0","description":"d"}'
# 控制字元路徑（目錄名含 ESC）
VDIR="$WORK/v${ESC}[1m"; mkplug "$VDIR" "$ESCJSON"
IDIR="$WORK/i${ESC}[2m"; mkplug "$IDIR" '{"name":"ipath","version":"1.0.0","description":"d"}'

# git 夾具：demo 初版 1.0.0，install 命令固定失敗（exit 3）
GW="$WORK/gw"; BARE="$WORK/demo.git"; GFAIL='sh -c "echo boom >&2; exit 3"'
mkplug "$GW" '{"name":"demo","version":"1.0.0","description":"d"}' "$GFAIL"
git -C "$GW" init -qb main 2>/dev/null || { git init -q "$GW" && git -C "$GW" checkout -qb main; }
git -C "$GW" add . && git -C "$GW" commit -qm 1
rm -rf "$BARE"; git clone -q --bare "$GW" "$BARE"
printf '[url "%s"]\n\tinsteadOf = https://github.com/t/demo.git\n[protocol "file"]\n\tallow = always\n' "$BARE" > "$HOME/.gitconfig"

# ── 項目 1：印到終端機的欄位跳脫控制字元；安裝紀錄保存原值 ──
run plugin install "$WORK/esc"
run plugin install "$IDIR"
rc_i1=$RC; out_i1=$OUT
run plugin install https://github.com/t/demo.git
rc_i2=$RC; out_i2=$OUT
[ "$rc_i1" = 0 ] && [ "$rc_i2" = 0 ] || { echo "# 前置安裝失敗 rc=$rc_i1/$rc_i2"; echo "$out_i1" | head -5; echo "$out_i2" | head -5; }

# 1-a install：路徑含 ESC 時，安裝訊息無原始 ESC 且顯示跳脫形式
if [ "$rc_i1" = 0 ] && ! raw_esc "$out_i1" && grep -qF '\u{1b}' <<<"$out_i1"; then
  ok 1-a "install 路徑含 ESC：輸出已跳脫，無原始控制字元"
else ng 1-a "install 路徑含 ESC：rc=$rc_i1；$(head -3 <<<"$out_i1")"; fi

# 1-b list：版本含 ESC 時，清單已跳脫
run plugin list; list=$OUT; lrc=$RC
if [ "$lrc" = 0 ] && ! raw_esc "$list" && grep -qF '(v1.0.0\u{1b}[31mRED)' <<<"$list"; then
  ok 1-b "list 版本含 ESC：已跳脫，無原始控制字元"
else ng 1-b "list：rc=$lrc；$(head -8 <<<"$list")"; fi

# 1-c details：說明含 ESC（SKILL.md YAML \e 解析後為 ESC）時已跳脫
run plugin details "$WORK/esc"; drc=$RC; dout=$OUT
if [ "$drc" = 0 ] && ! raw_esc "$dout" && grep -qF 'desc\u{1b}[31mY' <<<"$dout"; then
  ok 1-c "details 說明含 ESC：已跳脫，無原始控制字元"
else ng 1-c "details：rc=$drc；$(head -8 <<<"$dout")"; fi

# 1-d validate：路徑含 ESC 時已跳脫
run plugin validate "$VDIR"; vrc=$RC; vout=$OUT
if [ "$vrc" = 0 ] && ! raw_esc "$vout" && grep -qF '\u{1b}' <<<"$vout"; then
  ok 1-d "validate 路徑含 ESC：已跳脫，無原始控制字元"
else ng 1-d "validate：rc=$vrc；$(head -4 <<<"$vout")"; fi

# 1-e 安裝紀錄保存原值（registry.json 內的 version 為原始 ESC 字元）
want=$(printf '1.0.0\033[31mRED')
got=$(jq -r '.plugins[] | select(.name=="esc") | .version' "$REG" 2>/dev/null)
if [ "$got" = "$want" ]; then ok 1-e "安裝紀錄保存 version 原值（含 ESC）"
else ng 1-e "registry version 非原值：$(printf '%s' "$got" | od -c | head -2)"; fi

# 1-f update：版本含 ESC 時，update 輸出已跳脫（先把 demo 改為含 ESC 的 2.0.0 再 update）
mkplug "$GW" '{"name":"demo","version":"2.0.0\u001b[31mRED","description":"d"}' "$GFAIL"
git -C "$GW" add . && git -C "$GW" commit -qm 2
rm -rf "$BARE"; git clone -q --bare "$GW" "$BARE"
run plugin update demo; urc=$RC; uout=$OUT
if [ "$urc" = 0 ] && ! raw_esc "$uout" && grep -qF '\u{1b}' <<<"$uout"; then
  ok 1-f "update 版本含 ESC：已跳脫，無原始控制字元"
else ng 1-f "update：rc=$urc；$(head -6 <<<"$uout")"; fi

# ── 項目 2：安裝時記錄清單 version；無 version 不印空 (v)；--version 值不變 ──
run plugin install "$WORK/nov"; nrc=$RC
run plugin install "$WORK/vflag" --version 9.9.9; frc=$RC
run plugin list; list2=$OUT
nov_line=$(grep -E '^  - nov( |$)' <<<"$list2")
if [ "$nrc" = 0 ] && [ -n "$nov_line" ] && ! grep -qF '(v' <<<"$nov_line"; then
  ok 2-a "清單無 version：list 不印空的 (v)（$nov_line）"
else ng 2-a "list nov：rc=$nrc；行=[$nov_line]"; fi

vf_line=$(grep -E '^  - vflag ' <<<"$list2")
if [ "$frc" = 0 ] && grep -qF '(v9.9.9)' <<<"$vf_line"; then
  ok 2-b "--version 9.9.9 指定值：list 顯示 (v9.9.9)，行為不變"
else ng 2-b "list vflag：rc=$frc；行=[$vf_line]"; fi

esc_line=$(grep -E '^  - esc ' <<<"$list2")
if grep -qF '(v1.0.0' <<<"$esc_line" && [ "$(jq -r '.plugins[] | select(.name=="esc") | .version' "$REG")" != "" ]; then
  ok 2-c "清單有 version：安裝時已記錄，list 顯示 (v1.0.0…)"
else ng 2-c "list esc：行=[$esc_line]"; fi

# ── 項目 3：update 的 install 命令失敗 → 說明哪個命令失敗；結束碼比照 install ──
# 沿用 1-f 的 update（同一次執行）；install 同一失敗命令的結束碼為 rc_i2
u3rc=$urc; u3out=$uout
if grep -qF 'install 命令' <<<"$u3out" && grep -qF 'exit 3' <<<"$u3out"; then
  ok 3-a "update 的 install 命令失敗：訊息指出命令（含 exit 3）"
else ng 3-a "update 未說明失敗命令：rc=$u3rc；$(head -6 <<<"$u3out")"; fi

if [ "$u3rc" = "$rc_i2" ]; then
  ok 3-b "update 結束碼（$u3rc）與 install 同一失敗命令之結束碼（$rc_i2）相同"
else ng 3-b "結束碼不一致：update=$u3rc install=$rc_i2"; fi

# 3-c 失敗後不還原（與 install 相同）：版本仍為 2.0.0
run plugin list; list3=$OUT
if grep -qF '(v2.0.0' <<<"$(grep -E '^  - demo ' <<<"$list3")"; then
  ok 3-c "install 命令失敗後不還原已完成的更新（版本維持 2.0.0）"
else ng 3-c "update 失敗後版本未維持：$(grep -E '^  - demo ' <<<"$list3")"; fi

exit $fail
