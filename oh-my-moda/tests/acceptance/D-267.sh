#!/usr/bin/env bash
# 驗收腳本 D-267（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-063-plugin-command.md；涵蓋 AC-063-04、AC-063-15～19）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
export HOME="$SB/D-267-home"; W="$SB/D-267-w"
rm -rf "$HOME" "$W"; mkdir -p "$HOME" "$W" "$SB/D-267-nogit"
export GIT_CONFIG_NOSYSTEM=1 XDG_CONFIG_HOME="$HOME/.config" XDG_DATA_HOME="$HOME/.local/share" XDG_STATE_HOME="$HOME/.local/state" XDG_CACHE_HOME="$HOME/.cache"
BINP=$(command -v "$BIN") || { echo "FAIL 0 找不到執行檔 $BIN"; exit 1; }
RC=0; OUT=""
v() { OUT=$(cd "$W" && timeout 30 "$BINP" plugin validate "$@" 2>&1 </dev/null); RC=$?; }
expect() { # 編號 說明 期望RC 需含字串（可空）
  local id=$1 d=$2 want=$3 pat=${4:-}
  if [ "$RC" = "$want" ] && { [ -z "$pat" ] || grep -qE -- "$pat" <<<"$OUT"; }; then ok "$id" "$d"
  else ng "$id" "$d（rc=$RC 期望 $want 含 '$pat'）"; echo "$OUT" | head -8; fi
}
mk() { # 目錄 JSON → 建 .claude-plugin/plugin.json
  mkdir -p "$W/$1/.claude-plugin"; printf '%s' "$2" > "$W/$1/.claude-plugin/plugin.json"; }
B='"name":"x","version":"0.1.0","description":"d"'

# ---- AC-063-15：FR-063-06 表格每列：目錄執行一次；有 plugin.json 的列另直接指定該檔 ----
mk r-ok "{$B,\"author\":{\"name\":\"a\"}}"
v "$W/r-ok"; expect 15.01 "正確清單 目錄 exit 0" 0
v "$W/r-ok/.claude-plugin/plugin.json"; expect 15.02 "正確清單 直接指定檔 exit 0" 0
mkdir -p "$W/r-syn/.claude-plugin"; printf '{\n "name": "x",\n "version": "0.1.0",\n' > "$W/r-syn/.claude-plugin/plugin.json"
v "$W/r-syn"; expect 15.03 "JSON 語法錯誤 目錄 exit 1 含檔案與行欄" 1 "plugin.json.*line [0-9]+.*column [0-9]+|plugin.json.*行.*欄"
v "$W/r-syn/.claude-plugin/plugin.json"; expect 15.04 "JSON 語法錯誤 直接指定檔 exit 1 含行欄" 1 "line [0-9]+.*column [0-9]+|行.*欄"
mk r-hooks "{$B,\"hooks\":5}"
v "$W/r-hooks"; expect 15.05 "欄位型別錯誤 hooks:5 目錄 exit 1 指出 hooks" 1 "hooks"
v "$W/r-hooks/.claude-plugin/plugin.json"; expect 15.06 "欄位型別錯誤 hooks:5 直接指定檔 exit 1" 1 "hooks"
mk r-noname '{"version":"0.1.0","description":"d"}'
v "$W/r-noname"; expect 15.07 "缺 name 目錄 exit 1" 1 "name"
v "$W/r-noname/.claude-plugin/plugin.json"; expect 15.08 "缺 name 直接指定檔 exit 1" 1 "name"
mk r-authstr "{$B,\"author\":\"a\"}"
v "$W/r-authstr"; expect 15.09 "author 字串 目錄 exit 1" 1 "author"
v "$W/r-authstr/.claude-plugin/plugin.json"; expect 15.10 "author 字串 直接指定檔 exit 1" 1 "author"
mk r-authname "{$B,\"author\":{}}"
v "$W/r-authname"; expect 15.11 "author 物件缺 name 目錄 exit 1 欄位 author.name" 1 "author\.name"
v "$W/r-authname/.claude-plugin/plugin.json"; expect 15.12 "author 物件缺 name 直接指定檔 exit 1" 1 "author\.name"
mk r-space "{\"name\":\"my demo\",\"version\":\"0.1.0\",\"description\":\"d\"}"
v "$W/r-space"; expect 15.13 "name 含空白 目錄 exit 1" 1 "name"
v "$W/r-space/.claude-plugin/plugin.json"; expect 15.14 "name 含空白 直接指定檔 exit 1" 1 "name"
mk r-home '{"name":"x","version":"0.1.0","description":"d","homepage":"example.com"}'
v "$W/r-home"; expect 15.15 "homepage 非絕對網址 目錄 exit 1" 1 "homepage"
v "$W/r-home/.claude-plugin/plugin.json"; expect 15.16 "homepage 非絕對網址 直接指定檔 exit 1" 1 "homepage"
mk r-unk "{$B,\"zzz\":1}"
v "$W/r-unk"; expect 15.17 "只有未知欄位 目錄 exit 0 含警告" 0 "warning|警告"
v "$W/r-unk/.claude-plugin/plugin.json"; expect 15.18 "只有未知欄位 直接指定檔 exit 0" 0
v --strict "$W/r-unk"; expect 15.19 "只有未知欄位 --strict exit 1" 1
mkdir -p "$W/r-comp/skills/s1"; printf -- '---\nname: s1\ndescription: "d"\n---\n' > "$W/r-comp/skills/s1/SKILL.md"
v "$W/r-comp"; expect 15.20 "沒有清單但有技能 目錄 exit 0" 0
mkdir -p "$W/r-empty"; v "$W/r-empty"; expect 15.21 "沒有清單也沒有元件 exit 1" 1
mkdir -p "$W/r-mkt/.claude-plugin"; printf '{"name":"mk","plugins":[]}' > "$W/r-mkt/.claude-plugin/marketplace.json"
printf '{\n "name": "x",\n' > "$W/r-mkt/.claude-plugin/plugin.json"
v "$W/r-mkt"; expect 15.22 "marketplace.json 正確、plugin.json 語法錯 目錄 exit 1" 1 "plugin.json"
v "$W/r-mkt/.claude-plugin/plugin.json"; expect 15.23 "同上 直接指定 plugin.json exit 1" 1 "plugin.json"
mkdir -p "$W/r-sym/.claude-plugin"; ln -s "$W/r-sym/nope.json" "$W/r-sym/.claude-plugin/plugin.json"
v "$W/r-sym"; expect 15.24 ".claude-plugin/plugin.json 失效符號連結 目錄 exit 1" 1 "plugin.json"
mkdir -p "$W/r-root"; printf '%s' "{$B}" > "$W/r-root/plugin.json"
v "$W/r-root"; expect 15.25 "只有根目錄 plugin.json 正確 目錄 exit 0 含位置警告" 0 "Claude Code|\.claude-plugin"
v "$W/r-root/plugin.json"; expect 15.26 "根目錄 plugin.json 直接指定 exit 0 且不警告位置" 0
if grep -qE "Claude Code|\.claude-plugin" <<<"$OUT"; then ng 15.27 "直接指定根目錄清單不應警告位置"; else ok 15.27 "直接指定根目錄清單不警告位置"; fi
v --strict "$W/r-root"; expect 15.28 "根目錄 plugin.json --strict exit 1" 1

# ---- AC-063-16：.claude-plugin/plugin.json 欄位（目錄與直接指定檔各一次）----
bad16() { # 名稱 JSON 期望欄位關鍵字
  mk "b16-$1" "$2"
  v "$W/b16-$1"; local r1=$RC o1=$OUT
  expect "16.$1.dir" "$3 目錄 exit 1 含 $4" 1 "$4"
  v "$W/b16-$1/.claude-plugin/plugin.json"; expect "16.$1.file" "$3 直接指定檔 exit 1 含 $4" 1 "$4"
}
bad16 a1 "{$B,\"author\":\"a\"}" "author 字串" "author"
bad16 a2 "{$B,\"author\":{}}" "author 空物件" "author\.name"
bad16 a3 "{$B,\"author\":{\"name\":\"\"}}" "author.name 空字串" "author\.name"
bad16 a4 "{$B,\"author\":{\"name\":5}}" "author.name 數字" "author\.name"
bad16 n1 "{\"name\":\"my demo\",\"version\":\"0.1.0\",\"description\":\"d\"}" "name 含空白" "name"
bad16 n2 "{\"name\":\"a\\tb\",\"version\":\"0.1.0\",\"description\":\"d\"}" "name 含 tab" "name"
bad16 h1 "{$B,\"homepage\":\"example.com\"}" "homepage 無協定" "homepage"
bad16 h2 "{$B,\"homepage\":\"\"}" "homepage 空字串" "homepage"
bad16 h3 "{$B,\"homepage\":\"http://\"}" "homepage http:// 無主機" "homepage"
mk g1 "{$B,\"author\":{\"name\":\"a\"}}"; v "$W/g1"; expect 16.g1.dir "author 物件 exit 0（目錄）" 0
mk g2 "{$B}"; v "$W/g2"; expect 16.g2.dir "沒有 author exit 0（目錄）" 0
mk g3 "{$B,\"homepage\":\"https://e.invalid/x\"}"; v "$W/g3"; expect 16.g3.dir "homepage https exit 0" 0
mk g4 "{$B,\"homepage\":\"mailto:a@b.c\"}"; v "$W/g4"; expect 16.g4.dir "homepage mailto exit 0" 0
mk g5 "{$B,\"author\":{\"name\":\"a\"}}"; v "$W/g5/.claude-plugin/plugin.json"; expect 16.g5.file "author 物件 exit 0（直接指定檔）" 0
mk m3 '{"name":"my demo","version":"0.1.0","description":"d","author":"a","homepage":"x"}'
v "$W/m3"; expect 16.m3.dir "三項同時錯誤 目錄 exit 1 全部列出 name" 1 "name"
if grep -q "author" <<<"$OUT" && grep -q "homepage" <<<"$OUT"; then ok 16.m3.all "三項同時錯誤全部列出（author、homepage）"; else ng 16.m3.all "三項同時錯誤未全部列出"; echo "$OUT"|head -8; fi
v "$W/m3/.claude-plugin/plugin.json"; if grep -q "author" <<<"$OUT" && grep -q "homepage" <<<"$OUT" && grep -q "name" <<<"$OUT"; then ok 16.m3.file "直接指定檔三項全列出"; else ng 16.m3.file "直接指定檔未三項全列出"; echo "$OUT"|head -8; fi

# ---- AC-063-17：根目錄 plugin.json 與失效連結 ----
mk_root() { mkdir -p "$W/$1"; printf '%s' "$2" > "$W/$1/plugin.json"; }
mk_root c0 "{$B}"; printf -- '---\nname: c0\ndescription: "d"\n---\n' > "$W/c0/SKILL.md"
v "$W/c0"; expect 17.00 "只有根目錄 plugin.json＋根目錄 SKILL.md 目錄 exit 0 且有位置警告" 0 "Claude Code|\.claude-plugin"
v --strict "$W/c0"; expect 17.00s "同上 --strict exit 1" 1
mk_root c1 "{$B}"; mkdir -p "$W/c1/skills/s1"; printf -- '---\nname: s1\ndescription: "d"\n---\n' > "$W/c1/skills/s1/SKILL.md"
v "$W/c1"; expect 17.01 "根目錄清單正確 含根 SKILL.md 與 skills/<名>/SKILL.md 目錄 exit 0 且有位置警告" 0 "Claude Code|\.claude-plugin"
v --strict "$W/c1"; expect 17.02 "同上 --strict exit 1" 1
mk_root c2 "{\"name\":\"x\",\"version\":\"0.1.0\",\"description\":\"d\",\"author\":\"a\"}"
v "$W/c2"; expect 17.03 "根目錄清單 author 字串 exit 1 指出該檔且有位置警告" 1 "plugin.json.*author|author"
if grep -q "plugin.json" <<<"$OUT" && grep -qE "Claude Code|\.claude-plugin" <<<"$OUT"; then ok 17.03b "author 字串時指出檔案並警告位置"; else ng 17.03b "缺檔案或位置警告"; fi
mk_root c3 '{"name": "x",'
v "$W/c3"; expect 17.04 "根目錄清單語法錯誤 exit 1 指出該檔" 1 "plugin.json"
if grep -qE "Claude Code|\.claude-plugin" <<<"$OUT"; then ok 17.04b "語法錯誤時也有位置警告"; else ng 17.04b "語法錯誤時缺位置警告"; fi
mkdir -p "$W/c4/.claude-plugin"; printf '%s' "{$B}" > "$W/c4/.claude-plugin/plugin.json"; printf '{"name": "x",' > "$W/c4/plugin.json"
v "$W/c4"; expect 17.05 "兩處都有清單、只有根目錄損壞 exit 0" 0
if grep -qE "Claude Code|\.claude-plugin" <<<"$OUT"; then ng 17.05b "兩處都有清單時不應有位置警告"; else ok 17.05b "兩處都有清單時無位置警告"; fi
mkdir -p "$W/c5/.claude-plugin"; ln -s "$W/c5/nope.json" "$W/c5/.claude-plugin/plugin.json"; printf '%s' "{$B}" > "$W/c5/plugin.json"
v "$W/c5"; expect 17.06 ".claude-plugin/plugin.json 失效符號連結（根目錄另有正確清單）exit 1" 1
v "$W/c5/.claude-plugin/plugin.json"; expect 17.07 "失效符號連結直接指定 exit 1" 1

# ---- AC-063-18：init（隔離 HOME，git 設定只來自測試建立的檔案）----
newhome() { H="$W/h-$1"; rm -rf "$H"; mkdir -p "$H"; }
mkgit() { printf '[user]\n\tname = %s\n\temail = %s\n' "$2" "$3" > "$H/.gitconfig"; }
author_of() { jq -rcS 'if has("author") then .author else "MISSING" end' "$1" 2>/dev/null || echo ERR; }
newhome a; mkgit a G g@example.invalid
(cd "$W" && HOME="$H" timeout 30 "$BINP" plugin init demo </dev/null >"$W/init-a.out" 2>&1); rc=$?
D="$H/.claude/skills/demo"
if [ $rc = 0 ]; then ok 18.01 "init demo exit 0"; else ng 18.01 "init demo exit $rc"; cat "$W/init-a.out"|head; fi
files=$(cd "$D" 2>/dev/null && find . -type f | sort | tr '\n' ' ')
if [ "$files" = "./.claude-plugin/plugin.json ./SKILL.md " ]; then ok 18.02 "產物只有 .claude-plugin/plugin.json 與 SKILL.md"; else ng 18.02 "產物檔案：$files"; fi
if jq -e '.skills == ["./"]' "$D/.claude-plugin/plugin.json" >/dev/null 2>&1; then ok 18.03 "清單含 skills [\"./\"]"; else ng 18.03 "清單 skills 不符"; fi
if grep -qi "author" "$D/SKILL.md"; then ng 18.04 "SKILL.md 含作者"; else ok 18.04 "SKILL.md 不含作者"; fi
if grep -q "Unknown" "$D/.claude-plugin/plugin.json" "$D/SKILL.md"; then ng 18.05 "產物含 Unknown"; else ok 18.05 "產物不含 Unknown"; fi
if [ "$(author_of "$D/.claude-plugin/plugin.json")" = '{"email":"g@example.invalid","name":"G"}' ]; then ok 18.06 "git 設定 G/g@example.invalid 無參數 → author 含兩者"; else ng 18.06 "author=$(author_of "$D/.claude-plugin/plugin.json")"; fi
cat "$W/init-a.out" | sed 's/^/    /' | head -8

# 作者表（每列一個新 HOME）
run18() { # id 描述 期望JSON 期望rc 設定 名稱 參數...
  local id=$1 d=$2 want=$3 wrc=$4 setup=$5; shift 5
  newhome "$id"; $setup
  local got
  (cd "$W" && HOME="$H" timeout 30 "$BINP" plugin init "p-$id" "$@" </dev/null >"$W/init-$id.out" 2>&1); local rc=$?
  got=$(author_of "$H/.claude/skills/p-$id/.claude-plugin/plugin.json")
  if [ "$rc" = "$wrc" ] && [ "$got" = "$want" ]; then ok "$id" "$d → author=$got exit=$rc"
  else ng "$id" "$d：author=$got exit=$rc 期望 $want exit $wrc"; head -5 "$W/init-$id.out"; fi
}
s_gg() { mkgit x G g@example.invalid; }
s_gonly() { printf '[user]\n\tname = G\n' > "$H/.gitconfig"; }
s_email() { printf '[user]\n\temail = g@example.invalid\n' > "$H/.gitconfig"; }
s_none() { :; }
run18 18.t1 "user.name=G user.email=g@ 無參數" '{"email":"g@example.invalid","name":"G"}' 0 s_gg
run18 18.t2 "同上 --author Me" '{"email":"g@example.invalid","name":"Me"}' 0 s_gg --author Me
run18 18.t3 "同上 --author 空字串" 'MISSING' 0 s_gg --author ""
run18 18.t4 "只有 user.name=G" '{"name":"G"}' 0 s_gonly
run18 18.t5 "只有 user.email" 'MISSING' 0 s_email
run18 18.t6 "沒有設定 無參數" 'MISSING' 0 s_none
run18 18.t7 "沒有設定 --author Me" '{"name":"Me"}' 0 s_none --author Me
# 沒有 git（PATH 不含 git）
newhome t8; s_none
(cd "$W" && env PATH="$SB/D-267-nogit" HOME="$H" "$BINP" plugin init p-t8 </dev/null >"$W/init-t8.out" 2>&1); rc=$?
got=$(author_of "$H/.claude/skills/p-t8/.claude-plugin/plugin.json")
if [ $rc = 0 ] && [ "$got" = MISSING ]; then ok 18.t8 "PATH 無 git 無參數 → author 省略 exit 0"; else ng 18.t8 "PATH 無 git：author=$got exit=$rc"; head -3 "$W/init-t8.out"; fi
# 全域與專案層
newhome t9; mkgit t9 G g@example.invalid
mkdir -p "$W/proj9" && (cd "$W/proj9" && git init -q && git config user.name P && git config user.email p@example.invalid)
(cd "$W/proj9" && HOME="$H" timeout 30 "$BINP" plugin init p-t9 </dev/null >"$W/init-t9.out" 2>&1); rc=$?
got=$(author_of "$H/.claude/skills/p-t9/.claude-plugin/plugin.json")
if [ $rc = 0 ] && [ "$got" = '{"email":"p@example.invalid","name":"P"}' ]; then ok 18.t9 "全域 G、專案 P → 專案層值"; else ng 18.t9 "專案層：author=$got exit=$rc"; fi
# 輸出顯示作者
if grep -q "Author" "$W/init-t9.out" && grep -q "P" "$W/init-t9.out"; then ok 18.t9b "輸出顯示寫入的作者"; else ng 18.t9b "輸出未顯示作者"; fi
newhome t10; s_none
(cd "$W" && HOME="$H" timeout 30 "$BINP" plugin init p-t10 </dev/null >"$W/init-t10.out" 2>&1)
if grep -qiE "沒有寫入|未寫入|省略|not written|omitted" "$W/init-t10.out"; then ok 18.t10 "省略作者時輸出有說明"; else ng 18.t10 "省略作者時無說明"; cat "$W/init-t10.out"|head -5; fi

# description 驗證（產物必須通過 validate）
for spec in "d1|a: b" "d2|say \"hi\" #x" "d3|line1
line2"; do
  id=${spec%%|*}; desc=${spec#*|}
  newhome $id; mkgit $id G g@example.invalid
  (cd "$W" && HOME="$H" timeout 30 "$BINP" plugin init "p-$id" --description "$desc" </dev/null >"$W/init-$id.out" 2>&1); rc=$?
  pd="$H/.claude/skills/p-$id"
  if [ $rc = 0 ]; then v "$pd"; expect "18.$id" "description 含特殊字元產物通過 validate" 0; else ng "18.$id" "init 失敗 exit=$rc"; fi
done

# 名稱驗證與 new／--directory
for nm in "my demo" ""; do
  newhome nm; mkgit nm G g@example.invalid
  (cd "$W" && HOME="$H" timeout 30 "$BINP" plugin init "$nm" </dev/null >"$W/init-nm.out" 2>&1); rc=$?
  n=$(find "$H/.claude/skills" -mindepth 1 -maxdepth 1 2>/dev/null | wc -l)
  if [ $rc = 1 ] && [ "$n" = 0 ]; then ok "18.name[$nm]" "名稱 '${nm:-空}' exit 1 且未建立檔案"; else ng "18.name[$nm]" "rc=$rc 新檔數=$n"; fi
done
newhome sl; mkgit sl G g@example.invalid
(cd "$W" && HOME="$H" timeout 30 "$BINP" plugin new nw-demo </dev/null >/dev/null 2>&1); rc=$?
if [ $rc = 0 ] && [ "$(cd "$H/.claude/skills/nw-demo" && find . -type f | sort | tr '\n' ' ')" = "./.claude-plugin/plugin.json ./SKILL.md " ]; then ok 18.new "new 別名產物結構相同 exit 0"; else ng 18.new "new 別名 rc=$rc 結構不符"; fi
mkdir -p "$W/dirx"; (cd "$W" && HOME="$H" timeout 30 "$BINP" plugin init dd --directory "$W/dirx" </dev/null >/dev/null 2>&1); rc=$?
if [ $rc = 0 ] && [ "$(cd "$W/dirx/dd" 2>/dev/null && find . -type f | sort | tr '\n' ' ')" = "./.claude-plugin/plugin.json ./SKILL.md " ]; then ok 18.dir "--directory 產物結構相同 exit 0"; else ng 18.dir "--directory rc=$rc"; fi
newhome pt; mkgit pt G g@example.invalid
for nm in ../up a/b; do
  (cd "$W" && HOME="$H" timeout 30 "$BINP" plugin init "$nm" </dev/null >"$W/init-pt.out" 2>&1); rc=$?
  if [ $rc = 1 ] && [ ! -e "$H/.claude/up" ] && [ ! -e "$H/.claude/skills/a" ]; then ok "18.path[$nm]" "init $nm exit 1 且無新檔案"; else ng "18.path[$nm]" "rc=$rc"; fi
done

# 重複執行與 --force
newhome dup; mkgit dup G g@example.invalid
(cd "$W" && HOME="$H" timeout 30 "$BINP" plugin init demo </dev/null >/dev/null 2>&1)
D="$H/.claude/skills/demo"; cp "$D/.claude-plugin/plugin.json" "$W/dup-m1"; cp "$D/SKILL.md" "$W/dup-s1"
(cd "$W" && HOME="$H" timeout 30 "$BINP" plugin init demo </dev/null >"$W/init-dup.out" 2>&1); rc=$?
if [ $rc = 1 ] && cmp -s "$D/.claude-plugin/plugin.json" "$W/dup-m1" && cmp -s "$D/SKILL.md" "$W/dup-s1"; then ok 18.dup "重複 init exit 1 且兩檔逐位元組不變"; else ng 18.dup "重複 init rc=$rc 或檔案改變"; fi
(cd "$W" && HOME="$H" timeout 30 "$BINP" plugin init demo --force --description NEWDESC </dev/null >"$W/init-force.out" 2>&1); rc=$?
if [ $rc = 0 ] && grep -q NEWDESC "$D/.claude-plugin/plugin.json" "$D/SKILL.md"; then ok 18.force "--force exit 0 且以新內容覆寫"; else ng 18.force "--force rc=$rc"; head -3 "$W/init-force.out"; fi
newhome mine; mkgit mine G g@example.invalid; mkdir -p "$H/.claude/skills/mine"; printf 'MINE' > "$H/.claude/skills/mine/SKILL.md"
(cd "$W" && HOME="$H" timeout 30 "$BINP" plugin init mine </dev/null >"$W/init-mine.out" 2>&1); rc=$?
if [ $rc = 0 ] && [ "$(cat "$H/.claude/skills/mine/SKILL.md")" = MINE ] && [ -f "$H/.claude/skills/mine/.claude-plugin/plugin.json" ]; then ok 18.mine "只有 MINE 的 SKILL.md → exit 0、該檔不變、產生清單"; else ng 18.mine "rc=$rc 或 SKILL.md 被改"; fi

# ---- AC-063-19：既有外掛不受影響（ommd.prev 為修改前基準；安裝、列出、停用、啟用）----
PREV=$(command -v ommd.prev 2>/dev/null || true)
newhome old; mkdir -p "$H/.claude/skills"
mkdir -p "$H/.claude/skills/oldroot/skills/oldroot"; printf '%s' "{\"name\":\"oldroot\",\"version\":\"0.1.0\",\"description\":\"d\",\"author\":\"a\",\"skills\":[\"./\"]}" > "$H/.claude/skills/oldroot/plugin.json"; printf -- '---\nname: oldroot\ndescription: "d"\n---\n' > "$H/.claude/skills/oldroot/SKILL.md"
mkdir -p "$W/ex-clp/.claude-plugin"; printf '%s' '{"name":"clp","version":"0.1.0","description":"d","author":"a","skills":["./"]}' > "$W/ex-clp/.claude-plugin/plugin.json"; printf -- '---\nname: clp\ndescription: "d"\n---\n' > "$W/ex-clp/SKILL.md"
mkdir -p "$W/ex-space/.claude-plugin"; printf '%s' '{"name":"my demo","version":"0.1.0","description":"d","skills":["./"]}' > "$W/ex-space/.claude-plugin/plugin.json"; printf -- '---\nname: my-demo\ndescription: "d"\n---\n' > "$W/ex-space/SKILL.md"
mkdir -p "$W/ex-home/.claude-plugin"; printf '%s' '{"name":"hp","version":"0.1.0","description":"d","homepage":"x","skills":["./"]}' > "$W/ex-home/.claude-plugin/plugin.json"; printf -- '---\nname: hp\ndescription: "d"\n---\n' > "$W/ex-home/SKILL.md"
for pd in "$H/.claude/skills/oldroot" "$W/ex-clp" "$W/ex-space" "$W/ex-home"; do
  nm=$(basename "$pd")
  (cd "$W" && HOME="$H" timeout 30 "$BINP" plugin install "$pd" </dev/null >"$W/inst-$nm.out" 2>&1); rc=$?
  lst=$(cd "$W" && HOME="$H" timeout 30 "$BINP" plugin list 2>&1)
  (cd "$W" && HOME="$H" timeout 30 "$BINP" plugin disable "$nm" </dev/null >/dev/null 2>&1); rc2=$?
  (cd "$W" && HOME="$H" timeout 30 "$BINP" plugin enable "$nm" </dev/null >/dev/null 2>&1); rc3=$?
  if [ $rc = 0 ] && [ $rc2 = 0 ] && [ $rc3 = 0 ] && grep -qiE "$nm.*enabled" <<<"$lst"; then ok "19.$nm" "既有格式 $nm：install/list/disable/enable 全部成功"; else ng "19.$nm" "install=$rc disable=$rc2 enable=$rc3"; echo "$lst" | head -5; head -3 "$W/inst-$nm.out"; fi
done
# 修改前安裝、升級後載入（以 ommd.prev 安裝，再以目前執行檔列出與停用／啟用）
if [ -x "$PREV" ]; then
  newhome up; mkdir -p "$H/.claude/skills"
  mkdir -p "$W/up-root/skills/uproot"; printf '%s' '{"name":"uproot","version":"0.1.0","description":"d","author":"a","skills":["./"]}' > "$W/up-root/plugin.json"; printf -- '---\nname: uproot\ndescription: "d"\n---\n' > "$W/up-root/SKILL.md"
  (cd "$W" && HOME="$H" timeout 30 "$PREV" plugin install "$W/up-root" </dev/null >"$W/up-inst.out" 2>&1); prc=$?
  lst=$(cd "$W" && HOME="$H" timeout 30 "$BINP" plugin list 2>&1)
  if [ $prc = 0 ] && grep -q "up-root" <<<"$lst"; then ok 19.up "修改前（ommd.prev）安裝的根目錄外掛，目前版本 plugin list 仍列出"; else ng 19.up "升級後：prev=$prc；list 不含 up-root"; echo "$lst"|head -5; fi
else
  skip 19.up "環境限制：找不到 ommd.prev 基準執行檔（$PREV）"
fi

# ---- AC-063-04：init my-test-plugin 產生的目錄可被識別（合法 manifest）----
newhome t04; mkgit t04 G g@example.invalid
(cd "$W" && HOME="$H" timeout 30 "$BINP" plugin init my-test-plugin </dev/null >"$W/init-t04.out" 2>&1); rc=$?
P04="$H/.claude/skills/my-test-plugin"
if [ $rc = 0 ] && [ -f "$P04/.claude-plugin/plugin.json" ]; then ok 04.1 "init my-test-plugin exit 0，~/.claude/skills/my-test-plugin/ 含 manifest"; else ng 04.1 "rc=$rc"; fi
v "$P04"; expect 04.2 "產物 manifest 合法（validate exit 0）" 0
(cd "$W" && HOME="$H" timeout 30 "$BINP" plugin install "$P04" </dev/null >"$W/inst-t04.out" 2>&1); rc=$?
lst=$(cd "$W" && HOME="$H" timeout 30 "$BINP" plugin list 2>&1)
if [ $rc = 0 ] && grep -q "my-test-plugin" <<<"$lst"; then ok 04.3 "產物安裝後 plugin list 列出 my-test-plugin"; else ng 04.3 "install rc=$rc；list 不含"; fi

# ---- AC-063-18 續：產物安裝後下一個會話可用技能，且只出現一次（以模型列出技能名驗證）----
probe_skills() { # 家目錄
  (cd "$W" && HOME="$1" timeout 150 "$BINP" -p "List the exact names of every skill available to you in this session, one per line, nothing else." </dev/null 2>&1)
}
newhome sess; mkgit sess G g@example.invalid
(cd "$W" && HOME="$H" timeout 30 "$BINP" plugin init demo-s </dev/null >/dev/null 2>&1)
pr=$(probe_skills "$H")
if grep -qi "no model configured\|could not be fetched" <<<"$pr"; then skip 18.sess "環境限制：模型端點不可用，無法驗證下一個會話載入"
else
  n=$(grep -cE "^demo-s(:demo-s)?$" <<<"$pr")
  if [ "$n" = 1 ]; then ok 18.sess "產物技能 demo-s 於新會話出現一次"; else ng 18.sess "新會話技能 demo-s 出現 $n 次"; echo "$pr" | head -10; fi
fi

# ---- AC-063-19 續：既有格式外掛於新會話仍可載入（技能名列出）----
newhome sess19; mkdir -p "$H/.claude/skills"
for pd in "$W/ex-clp" "$W/ex-home"; do (cd "$W" && HOME="$H" timeout 30 "$BINP" plugin install "$pd" </dev/null >/dev/null 2>&1); done
pr=$(probe_skills "$H")
if grep -qi "no model configured\|could not be fetched" <<<"$pr"; then skip 19.sess "環境限制：模型端點不可用，無法驗證新會話載入"
else
  for sk in clp hp; do if grep -qE "^$sk(:$sk)?$" <<<"$pr"; then ok "19.sess.$sk" "既有格式外掛技能 $sk 於新會話可用"; else ng "19.sess.$sk" "新會話未列出 $sk"; echo "$pr" | head -10; fi; done
fi

exit $fail
