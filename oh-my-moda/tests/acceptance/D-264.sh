#!/usr/bin/env bash
# 驗收腳本 D-264（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-063-plugin-command.md；AC-063-15、FR-063-06 表格、AC-063-03）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
export HOME="$SB/D-264-home"; mkdir -p "$HOME"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

vrun() { OUT=$(timeout 20 "$BIN" plugin validate "$@" </dev/null 2>&1); RC=$?; }

# mkp <plugin.json 內容>：建新的外掛目錄（內容為空字串則不建 plugin.json）；輸出目錄路徑
mkp() {
  local d; d=$(mktemp -d "$SB/d264.XXXXXX") || return 1
  if [ -n "$1" ]; then mkdir -p "$d/.claude-plugin"; printf '%s' "$1" > "$d/.claude-plugin/plugin.json"; fi
  echo "$d"
}

# bad <json> <欄位或位置關鍵字>：目錄與直接指定 plugin.json 都必須 exit 1，且訊息含 plugin.json 與關鍵字
bad() {
  local d; d=$(mkp "$1")
  vrun "$d"; local rd=$RC od=$OUT
  vrun "$d/.claude-plugin/plugin.json"; local rf=$RC of=$OUT
  MSG="$(head -1 <<<"$od")"
  [ "$rd" = 1 ] && [ "$rf" = 1 ] || { MSG="exit 目錄=$rd 直接=$rf；$od"; return 1; }
  grep -qF 'plugin.json' <<<"$od" && grep -qF "$2" <<<"$od" && grep -qF 'plugin.json' <<<"$of" && grep -qF "$2" <<<"$of"
}

# good <json>：目錄與直接指定 plugin.json 都必須 exit 0
good() {
  local d; d=$(mkp "$1")
  vrun "$d"; local rd=$RC od=$OUT
  vrun "$d/.claude-plugin/plugin.json"; local rf=$RC of=$OUT
  MSG="exit 目錄=$rd 直接=$rf"
  [ "$rd" = 0 ] && [ "$rf" = 0 ]
}

# 多組變體：row_bad <json> <關鍵字> [<json> <關鍵字>]...
row_bad()  { while [ $# -ge 2 ]; do bad "$1" "$2" || return 1; shift 2; done; }
# 多組變體：row_good <json> [<json>]...
row_good() { for j in "$@"; do good "$j" || return 1; done; }

# unk：只有未知欄位 → 警告 exit 0；--strict 時 exit 1（目錄與直接指定都要檢查）
unk() {
  local d; d=$(mkp '{"name":"demo","zzz":1}')
  vrun "$d"; local rd=$RC od=$OUT
  vrun "$d/.claude-plugin/plugin.json"; local rf=$RC
  vrun --strict "$d"; local rs=$RC
  vrun --strict "$d/.claude-plugin/plugin.json"; local rsf=$RC
  MSG="exit 目錄=$rd 直接=$rf；--strict 目錄=$rs 直接=$rsf；$(head -1 <<<"$od")"
  [ "$rd" = 0 ] && [ "$rf" = 0 ] && [ "$rs" = 1 ] && [ "$rsf" = 1 ] && grep -qF 'zzz' <<<"$od"
}

# comp：沒有 plugin.json、只有技能 → 只檢查元件；好的元件 exit 0，壞的元件 exit 1
comp() {
  local d e; d=$(mkp ''); mkdir -p "$d/skills/s1"; printf -- '---\nname: s1\ndescription: x\n---\nbody\n' > "$d/skills/s1/SKILL.md"
  vrun "$d"; local r1=$RC o1=$OUT
  e=$(mkp ''); mkdir -p "$e/skills/s1"; printf -- '---\nname: s1\n' > "$e/skills/s1/SKILL.md"
  vrun "$e"; local r2=$RC
  MSG="好元件 exit $r1；壞元件 exit $r2"
  [ "$r1" = 0 ] && grep -qF 'Found 1 skill' <<<"$o1" && [ "$r2" = 1 ]
}

# empty：沒有清單，也沒有元件 → exit 1
empty() {
  local d; d=$(mkp ''); vrun "$d"
  MSG="exit $RC；$(head -1 <<<"$OUT")"
  [ "$RC" = 1 ]
}

# mix12：marketplace.json 正確、plugin.json 語法錯誤 → 目錄與直接指定 plugin.json 都 exit 1，並含行與欄
mix12() {
  local d; d=$(mkp '{"name":"demo",'); printf '%s' '{"name":"m","owner":{"name":"o"},"plugins":[]}' > "$d/.claude-plugin/marketplace.json"
  vrun "$d"; local rd=$RC od=$OUT
  vrun "$d/.claude-plugin/plugin.json"; local rf=$RC of=$OUT
  MSG="exit 目錄=$rd 直接=$rf；$(head -1 <<<"$od")"
  [ "$rd" = 1 ] && [ "$rf" = 1 ] && grep -qF 'plugin.json' <<<"$od" && grep -qE 'line [0-9]+, column [0-9]+' <<<"$od" && grep -qE 'line [0-9]+, column [0-9]+' <<<"$of"
}

# direct_no_mkt：marketplace.json 損壞、plugin.json 正確 → 目錄 exit 1；直接指定 plugin.json 不檢查同目錄 marketplace.json，exit 0
direct_no_mkt() {
  local d; d=$(mkp '{"name":"demo","version":"1.0.0"}'); printf '%s' '{"name":"m","owner":{"name":"o"},"plugins":[' > "$d/.claude-plugin/marketplace.json"
  vrun "$d"; local rd=$RC od=$OUT
  vrun "$d/.claude-plugin/plugin.json"; local rf=$RC
  MSG="exit 目錄=$rd 直接=$rf；$(head -1 <<<"$od")"
  [ "$rd" = 1 ] && grep -qF 'marketplace.json' <<<"$od" && [ "$rf" = 0 ]
}

# mkt_bad：AC-063-03，marketplace.json 語法錯誤 → 指定目錄與直接指定該檔都非零退出，輸出行與欄
mkt_bad() {
  local d; d=$(mkp ''); mkdir -p "$d/.claude-plugin"; printf '%s' '{"name":"m","owner":{"name":"o"},"plugins":[' > "$d/.claude-plugin/marketplace.json"
  vrun "$d"; local rd=$RC od=$OUT
  vrun "$d/.claude-plugin/marketplace.json"; local rf=$RC of=$OUT
  MSG="exit 目錄=$rd 直接=$rf；$(head -1 <<<"$od")"
  [ "$rd" != 0 ] && [ "$rf" != 0 ] && grep -qF 'marketplace.json' <<<"$of" && grep -qE 'line [0-9]+, column [0-9]+' <<<"$of"
}

# chk <編號> <說明> <函式> [參數...]
chk() {
  local id=$1 desc=$2; shift 2
  MSG=""
  if "$@"; then ok "$id" "$desc｜$MSG"; else ng "$id" "$desc｜$MSG"; echo "$OUT" | head -20; fi
}

# AC-063-15：FR-063-06 表格每一列（目錄執行一次；有 plugin.json 的列另直接指定該檔）
chk 15.1  "plugin.json 正確 → exit 0"                    row_good '{"name":"demo","version":"1.0.0","description":"d"}'
chk 15.2  "JSON 語法錯誤 → exit 1，含檔案與行、欄"       row_bad  '{"name":"demo",' 'line 1, column'
chk 15.3  "欄位型別錯誤（hooks: 5）→ exit 1，含欄位"     row_bad  '{"name":"demo","hooks":5}' 'hooks'
chk 15.4  "缺 name → exit 1，含欄位"                     row_bad  '{"version":"1.0.0"}' 'name'
chk 15.5  "author 是字串 → exit 1，含欄位"               row_bad  '{"name":"demo","author":"a"}' 'author'
chk 15.6  "author 物件但 name 缺少／非字串／空字串 → exit 1，欄位 author.name" \
          row_bad '{"name":"demo","author":{}}' 'author.name' '{"name":"demo","author":{"name":""}}' 'author.name' '{"name":"demo","author":{"name":5}}' 'author.name'
chk 15.7  "name 含半形空白或控制字元 → exit 1，含欄位"   row_bad  '{"name":"my demo"}' 'name' '{"name":"a\tb"}' 'name'
chk 15.8  "homepage 非絕對網址 → exit 1，含欄位"         row_bad  '{"name":"demo","homepage":"example.com"}' 'homepage' '{"name":"demo","homepage":""}' 'homepage' '{"name":"demo","homepage":"http://"}' 'homepage'
chk 15.9  "homepage 為 mailto: → exit 0（不限協定）"     row_good '{"name":"demo","homepage":"mailto:a@b.c"}'
chk 15.10 "只有未知欄位 → 警告 exit 0；--strict 時 exit 1" unk
chk 15.11 "沒有 plugin.json、只有技能 → 只檢查元件（好：exit 0；壞：exit 1）" comp
chk 15.12 "沒有清單也沒有元件 → exit 1"                  empty
chk 15.13 "marketplace.json 正確、plugin.json 語法錯誤 → exit 1" mix12
chk 15.14 "直接指定 plugin.json 不檢查同目錄 marketplace.json" direct_no_mkt

# AC-063-03 不退步
chk 03    "marketplace.json 語法錯誤 → 目錄與直接指定皆非零退出，輸出行與欄" mkt_bad

exit $fail
