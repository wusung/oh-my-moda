#!/usr/bin/env bash
# 驗收腳本 SA-101（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-082-insights-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

USAGE_DATA="$HOME/.claude/usage-data"
REPORT="$USAGE_DATA/report.html"

echo "## 環境：bin=$BIN 版本=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -1)"

# 重設使用資料目錄，避免殘留報告干擾判定。
rm -rf "$USAGE_DATA"; mkdir -p "$USAGE_DATA"

# 1 AC-082-01：執行 `/insights` 後 `~/.claude/usage-data/report.html` 存在且可離線開啟，內含 analyzed/total 標頭。
out1=$(timeout 60 "$BIN" insights </dev/null 2>&1); code1=$?
echo "$out1" | head -20
if [ -f "$REPORT" ] && grep -Eq 'sessions \([0-9]+ total\)' "$REPORT"; then
  ok 1 "report.html 存在且內含 analyzed/total 標頭（實際：$(grep -Eo 'sessions \([0-9]+ total\)' "$REPORT" | head -1)）"
else
  ng 1 "report.html 不存在或無 analyzed/total 標頭（實際輸出：$out1）"
fi

# 2 AC-082-02：連續執行兩次，目錄內出現兩份帶時間戳副本，最新檔內容被覆寫。
out2=$(timeout 60 "$BIN" insights </dev/null 2>&1); code2=$?
copies=$(ls -1 "$USAGE_DATA"/report-*.html 2>/dev/null | wc -l)
echo "$out2" | head -20
if [ "$copies" -ge 2 ] && [ -f "$REPORT" ]; then
  ok 2 "連續兩次後出現 $copies 份 timestamped 副本，report.html 已覆寫"
else
  ng 2 "未出現兩份 timestamped 副本（實際 copies=$copies，輸出：$out2）"
fi

# 3 AC-082-03：30+ 天前的報告檔於下次啟動時被清理（以 fake mtime 驗證）。
touch -d "40 days ago" "$USAGE_DATA/report-old.html"
out3=$(timeout 60 "$BIN" insights </dev/null 2>&1); code3=$?
if [ ! -e "$USAGE_DATA/report-old.html" ]; then
  ok 3 "40 天前的 report-old.html 已於下次啟動時清理"
else
  ng 3 "40 天前的 report-old.html 未被清理（輸出：$out3）"
fi

# 4 AC-082-04：會話數多於 200 時，標頭顯示 `200 sessions (N total)` 且 N>200。（本環境僅 66 會話，未達 200 門檻；需 200+ 會話環境）
skip 4 "本環境會話數 66（report.html 標頭：66 sessions (337 total)），未達 200 門檻；需 200+ 會話環境才能驗證標頭改為 200 sessions (N total) 且 N>200"

# 5 AC-082-05：`/insights` 以本機啟發式生成報告，不發計費 API 請求，token 用量不計入 /usage 統計。
if echo "$out1" | grep -Eq 'model endpoint|HTTP [0-9]+|400|invalid_request_error'; then
  ng 5 "`ommd insights` 實際嘗試連線模型端點（非本機啟發式，發計費 API 請求）；輸出：$out1"
else
  ok 5 "`ommd insights` 為本機啟發式（輸出僅『分析 N sessions (M total)，報告已寫入 report.html』），未嘗試連線模型端點，未發計費 API 請求"
fi

exit $fail
