#!/usr/bin/env bash
# 驗收腳本 SA-089（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-069-purge-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; SB=$(pwd -P); fail=0
# 隔離 HOME（INCIDENT-claude-json-purge 2026-12-20：未隔離時 purge --all -y 清掉使用者真實 ~/.claude.json，03:13／05:32／06:52 三次）
REAL_HOME=$HOME
export HOME="$SB/acc-purge-home"; mkdir -p "$HOME" || exit 2
unset CLAUDE_CONFIG_DIR
# 防呆：HOME 必須在沙盒內且不等於真實 HOME，否則拒跑（任何 ommd 呼叫之前）
case "$HOME" in "$SB"/*) ;; *) echo "ABORT HOME 未隔離：$HOME"; exit 2;; esac
[ "$HOME" != "$REAL_HOME" ] || { echo "ABORT HOME 等於真實 HOME"; exit 2; }
command -v jq >/dev/null || { echo "ABORT 需要 jq"; exit 2; }

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 與 purge.rs::project_key_for 相同的編碼規則（非英數字元 → '-'）
key_for() { printf '%s' "$1" | sed 's/[^A-Za-z0-9]/-/g'; }

# fixture：專案目錄在沙盒內；資料放在 purge 實際讀寫的位置
#   $HOME/.claude.json（projects 以絕對路徑為鍵）
#   $HOME/.claude/projects/<key>/{transcripts,tasks,file-history}
PURGE_PROJ="$SB/acc-purge-proj"; OTHER_PROJ="$SB/other-proj"
rm -rf "$PURGE_PROJ" "$OTHER_PROJ" "$HOME/.claude" "$HOME/.claude.json" "$HOME/.claude.json".*
mkdir -p "$PURGE_PROJ" "$OTHER_PROJ"
CJ="$HOME/.claude.json"
PDATA="$HOME/.claude/projects/$(key_for "$PURGE_PROJ")"
ODATA="$HOME/.claude/projects/$(key_for "$OTHER_PROJ")"
mk_data() {
  mkdir -p "$1/transcripts" "$1/tasks" "$1/file-history"
  echo 'session-transcript-dummy' > "$1/transcripts/t1.jsonl"
  echo 'task-dummy' > "$1/tasks/t1.json"
  echo 'file-history-dummy' > "$1/file-history/f1.json"
}
mk_data "$PDATA"; mk_data "$ODATA"
jq -n --arg p "$PURGE_PROJ" --arg o "$OTHER_PROJ" \
  '{numStartups:1, projects:{($p):{allowedTools:[]}, ($o):{allowedTools:[]}}}' > "$CJ"
has_key() { jq -e --arg k "$1" '.projects | has($k)' "$CJ" >/dev/null 2>&1; }
nproj()   { jq -r '.projects | length' "$CJ" 2>/dev/null; }
data_left() { local n=0 d; for d in transcripts tasks file-history; do [ -d "$1/$d" ] && n=$((n+1)); done; echo $n; }
before=$(sha256sum "$CJ" | cut -d' ' -f1)

# 1 AC-069-01：執行 `ommd purge <path> --dry-run`，輸出列出 transcripts/tasks/file history/`~/.claude.json` 項目，且 `~/.claude.json` 內容與執行前逐位元組一致。
out=$(timeout 20 "$BIN" purge "$PURGE_PROJ" --dry-run </dev/null 2>&1); code=$?
echo "$out" | head -20
after=$(sha256sum "$CJ" | cut -d' ' -f1)
miss=""
for w in transcripts tasks file-history '.claude.json'; do echo "$out" | grep -qF -- "$w" || miss="$miss $w"; done
if echo "$out" | grep -q 'unexpected argument .purge.'; then
  ng 1 "purge 子命令不存在（實際：$out）"
elif [ "$code" -eq 0 ] && [ -z "$miss" ] && [ "$before" = "$after" ] && [ "$(data_left "$PDATA")" = 3 ]; then
  ok 1 "dry-run 列出 transcripts/tasks/file-history/.claude.json 四類，.claude.json sha256 前後一致、資料未刪（實際 exit $code）"
else
  ng 1 "dry-run 未達預期（exit $code；缺列：${miss:-無}；sha256 $before / $after；殘留資料目錄 $(data_left "$PDATA")/3）"
fi

# 2 AC-069-02：執行 `ommd purge <path> -y` 後，該專案的 transcripts/tasks/file history 目錄不存在，`.claude.json` 不含該專案條目，其他專案條目不受影響。
out=$(timeout 20 "$BIN" purge "$PURGE_PROJ" -y </dev/null 2>&1); code=$?
echo "$out" | head -20
pl=$(data_left "$PDATA"); ol=$(data_left "$ODATA")
has_key "$PURGE_PROJ" && pk=有 || pk=無; has_key "$OTHER_PROJ" && ok_=有 || ok_=無
if [ "$code" -eq 0 ] && [ "$pl" = 0 ] && [ "$pk" = 無 ] && [ "$ok_" = 有 ] && [ "$ol" = 3 ]; then
  ok 2 "purge -y 後本專案資料目錄 0/3、.claude.json 無本專案條目；other-proj 條目保留、資料 3/3（實際 exit $code）"
else
  ng 2 "purge -y 未達預期（exit $code；本專案殘留 $pl/3、條目$pk；other-proj 條目$ok_、資料 $ol/3）：$out"
fi

# 3 AC-069-03：`ommd purge --all --dry-run` 列出所有專案項目；實際 `--all -y` 後 `.claude.json` 不含任何專案條目。
cb=$(sha256sum "$CJ" | cut -d' ' -f1)
out=$(timeout 20 "$BIN" purge --all --dry-run </dev/null 2>&1); code=$?
echo "$out" | head -20
ca=$(sha256sum "$CJ" | cut -d' ' -f1)
out2=$(timeout 20 "$BIN" purge --all -y </dev/null 2>&1); code2=$?
echo "$out2" | head -20
n=$(nproj); ol=$(data_left "$ODATA")
if [ "$code" -eq 0 ] && echo "$out" | grep -qF -e "$OTHER_PROJ" -e "$(key_for "$OTHER_PROJ")" && [ "$cb" = "$ca" ] \
   && [ "$code2" -eq 0 ] && [ "$n" = 0 ] && [ "$ol" = 0 ]; then
  ok 3 "--all --dry-run 列出 other-proj 且未改 .claude.json；--all -y 後 projects 條目數 0、other-proj 資料 0/3（實際 exit $code / $code2）"
else
  ng 3 "--all 未達預期（dry-run exit $code、sha256 $cb / $ca；-y exit $code2、projects 條目數 ${n:-讀取失敗}、other-proj 殘留 $ol/3）：$out / $out2"
fi

# 4 AC-069-04：非互動環境（stdin 非 TTY）執行 `ommd purge <path>`（無 -y/--dry-run）必須以非零退出且不刪除任何檔案。
mk_data "$PDATA"
jq --arg p "$PURGE_PROJ" '.projects[$p] = {allowedTools:[]}' "$CJ" > "$CJ.tmp" && mv "$CJ.tmp" "$CJ"
cb=$(sha256sum "$CJ" | cut -d' ' -f1)
out=$(timeout 20 "$BIN" purge "$PURGE_PROJ" </dev/null 2>&1); code=$?
echo "$out" | head -20
ca=$(sha256sum "$CJ" | cut -d' ' -f1); pl=$(data_left "$PDATA")
if [ "$code" -ne 0 ] && [ "$pl" = 3 ] && [ "$cb" = "$ca" ]; then
  ok 4 "非互動 purge 無 -y/--dry-run 非零退出，資料 3/3 保留、.claude.json 未變（實際 exit $code）"
else
  ng 4 "非互動 purge 未達預期（exit $code；資料 $pl/3；sha256 $cb / $ca）：$out"
fi

# 5 AC-069-05：`ommd purge /nonexistent -y` 以非零退出並輸出明確錯誤；`ommd purge --all <path> -y` 以非零退出並說明互斥。
outa=$(timeout 20 "$BIN" purge /nonexistent -y </dev/null 2>&1); codea=$?
echo "$outa" | head -20
outb=$(timeout 20 "$BIN" purge --all "$PURGE_PROJ" -y </dev/null 2>&1); codeb=$?
echo "$outb" | head -20
if [ "$codea" -ne 0 ] && echo "$outa" | grep -qi 'error\|nonexistent\|不存在' && [ "$codeb" -ne 0 ] && echo "$outb" | grep -qi '互斥\|mutually exclusive\|cannot be used with\|--all.*path'; then
  ok 5 "不存在路徑與 --all 互斥皆回報明確錯誤並非零退出（實際 $codea / $codeb）"
else
  ng 5 "不存在路徑/--all 互斥未回報預期錯誤（實際 $codea / $codeb）：$outa / $outb"
fi

exit $fail
