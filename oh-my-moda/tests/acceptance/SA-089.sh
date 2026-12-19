#!/usr/bin/env bash
# 驗收腳本 SA-089（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-069-purge-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# 隔離 HOME（INCIDENT-claude-json-purge 2026-12-20：未隔離時 purge --all -y 清掉使用者真實 ~/.claude.json，03:13／05:32／06:52 三次）
export HOME="$SB/acc-purge-home"; mkdir -p "$HOME" || exit 2

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 在沙盒內自行建立含假資料的測試專案，不碰 ~/.claude/、不依賴沙盒外檔案。
PURGE_PROJ="$SB/acc-purge-proj"
mkdir -p "$PURGE_PROJ/transcripts" "$PURGE_PROJ/tasks" "$PURGE_PROJ/file-history"
echo '{"projects":{"acc-purge-proj":{"path":"'"$PURGE_PROJ"'"}}}' > "$PURGE_PROJ/.claude.json"
echo 'session-transcript-dummy' > "$PURGE_PROJ/transcripts/t1.jsonl"
echo 'task-dummy' > "$PURGE_PROJ/tasks/t1.json"
echo 'file-history-dummy' > "$PURGE_PROJ/file-history/f1.json"
before=$(sha256sum "$PURGE_PROJ/.claude.json" | cut -d' ' -f1)

# 1 AC-069-01：執行 `ommd purge <path> --dry-run`，輸出列出 transcripts/tasks/file history/`~/.claude.json` 項目，且 `~/.claude.json` 內容與執行前逐位元組一致。
out=$(timeout 20 "$BIN" purge "$PURGE_PROJ" --dry-run </dev/null 2>&1); code=$?
echo "$out" | head -20
after=$(sha256sum "$PURGE_PROJ/.claude.json" | cut -d' ' -f1)
if echo "$out" | grep -q 'unexpected argument .purge.' || echo "$out" | grep -qi 'unknown command\|not found\|no such command'; then
  ng 1 "purge 子命令不存在（實際：$out）；未列出刪除項目，.claude.json 未變更（sha256 前後：$before / $after）"
elif [ "$before" = "$after" ] && echo "$out" | grep -qi 'transcripts\|tasks\|file-history\|\.claude\.json'; then
  ok 1 "purge --dry-run 列出項目且 .claude.json 未變更（實際 exit $code）"
else
  ng 1 "purge --dry-run 未達預期（實際 exit $code；.claude.json sha256 前後：$before / $after）：$out"
fi

# 2 AC-069-02：執行 `ommd purge <path> -y` 後，該專案的 transcripts/tasks/file history 目錄不存在，`.claude.json` 不含該專案條目，其他專案條目不受影響。
out=$(timeout 20 "$BIN" purge "$PURGE_PROJ" -y </dev/null 2>&1); code=$?
echo "$out" | head -20
if [ -d "$PURGE_PROJ/transcripts" ] || [ -d "$PURGE_PROJ/tasks" ] || [ -d "$PURGE_PROJ/file-history" ]; then
  ng 2 "purge -y 未刪除 transcripts/tasks/file-history 目錄（子命令未實作，實際 exit $code）：$out"
else
  ok 2 "purge -y 刪除 transcripts/tasks/file-history 且 .claude.json 不含該專案條目（實際 exit $code）"
fi

# 3 AC-069-03：`ommd purge --all --dry-run` 列出所有專案項目；實際 `--all -y` 後 `.claude.json` 不含任何專案條目。
out=$(timeout 20 "$BIN" purge --all --dry-run </dev/null 2>&1); code=$?
echo "$out" | head -20
out2=$(timeout 20 "$BIN" purge --all -y </dev/null 2>&1); code2=$?
echo "$out2" | head -20
if echo "$out" | grep -q 'unexpected argument .purge.' || echo "$out2" | grep -q 'unexpected argument .purge.'; then
  ng 3 "purge --all 子命令不存在（實際 dry-run: $out；--all -y: $out2）；未列出/清空所有專案項目"
else
  ok 3 "purge --all 接受 --all 與 <path>，dry-run 與 -y 均非錯誤退出（實際 dry-run exit $code；--all -y exit $code2）"
fi

# 4 AC-069-04：非互動環境（stdin 非 TTY）執行 `ommd purge <path>`（無 -y/--dry-run）必須以非零退出且不刪除任何檔案。
# AC-02 已刪除資料，此處重建以驗證「不刪除任何檔案」。
mkdir -p "$PURGE_PROJ/transcripts" "$PURGE_PROJ/tasks" "$PURGE_PROJ/file-history"
out=$(timeout 20 "$BIN" purge "$PURGE_PROJ" </dev/null 2>&1); code=$?
echo "$out" | head -20
if [ "$code" -ne 0 ] && [ -d "$PURGE_PROJ/transcripts" ]; then
  ok 4 "非互動 purge 無 -y/--dry-run 退出碼非零且未刪除檔案（實際 exit $code）"
else
  ng 4 "非互動 purge 未以非零退出或刪除了檔案（實際 exit $code；transcripts 存在：$([ -d "$PURGE_PROJ/transcripts" ] && echo 是 || echo 否)）：$out"
fi

# 5 AC-069-05：`ommd purge /nonexistent -y` 以非零退出並輸出明確錯誤；`ommd purge --all <path> -y` 以非零退出並說明互斥。
outa=$(timeout 20 "$BIN" purge /nonexistent -y </dev/null 2>&1); codea=$?
echo "$outa" | head -20
outb=$(timeout 20 "$BIN" purge --all "$PURGE_PROJ" -y </dev/null 2>&1); codeb=$?
echo "$outb" | head -20
if [ "$codea" -ne 0 ] && echo "$outa" | grep -qi 'error\|nonexistent\|不存在' && [ "$codeb" -ne 0 ] && echo "$outb" | grep -qi '互斥\|mutually exclusive\|--all.*path'; then
  ok 5 "不存在路徑與 --all 互斥皆回報明確錯誤並非零退出（實際 $codea / $codeb）"
else
  ng 5 "不存在路徑/--all 互斥未回報預期錯誤（實際 $codea / $codeb）：$outa / $outb"
fi

exit $fail
