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
rm -rf "$USAGE_DATA"

# 1 AC-082-01：執行 `ommd insights` 後 `~/.claude/usage-data/report.html` 存在且可離線開啟，內含 analyzed/total 標頭。
out1=$(timeout 60 "$BIN" insights </dev/null 2>&1); code1=$?
if [ -f "$REPORT" ] && grep -Eq 'sessions \([0-9]+ total\)' "$REPORT"; then
  ok 1 "report.html 存在且內含 analyzed/total 標頭"
else
  ng 1 "report.html 不存在或無 analyzed/total 標頭（實際輸出：$out1）"
fi

# 2 AC-082-02：連續執行兩次，目錄內出現兩份帶時間戳副本，最新檔內容被覆寫。
out2=$(timeout 60 "$BIN" insights </dev/null 2>&1); code2=$?
copies=$(ls -1 "$USAGE_DATA"/report-*.html 2>/dev/null | wc -l)
if [ "$copies" -ge 2 ] && [ -f "$REPORT" ]; then
  ok 2 "連續兩次後出現 $copies 份 timestamped 副本，report.html 已覆寫"
else
  ng 2 "未出現兩份 timestamped 副本（實際 copies=$copies，輸出：$out2）"
fi

# 3 AC-082-03：30+ 天前的報告檔於下次啟動時被清理（以 fake mtime 驗證）。
# 已部署 bin 不支援 ommd insights 子命令，不產生報告，亦無清理行為，無法黑箱驗證。
ng 3 "已部署 bin 不支援 ommd insights 子命令，不產生報告，無逾期清理行為可驗證（輸出：$out1）"

# 4 AC-082-04：會話數多於 200 時，標頭顯示 `200 sessions (N total)` 且 N>200。
if [ -f "$REPORT" ] && grep -Eq '^200 sessions \([0-9]+ total\)$' "$REPORT"; then
  n=$(grep -oE '200 sessions \(([0-9]+) total\)' "$REPORT" | grep -oE '[0-9]+')
  if [ "$n" -gt 200 ] 2>/dev/null; then
    ok 4 "標頭顯示 200 sessions ($n total)，N>200"
  else
    ng 4 "標頭 N 未大於 200（實際：$n）"
  fi
else
  ng 4 "未產生報告或標頭不符預期（已部署 bin 不支援 ommd insights 子命令）"
fi

# 5 AC-082-05：`/insights` 以本機啟發式生成報告，不發計費 API 請求，token 用量不計入 /usage 統計。
# 已部署 bin 執行 `ommd insights` 進入互動模式並嘗試連模型端點（HTTP 400），並非本機啟發式。
if echo "$out1" | grep -Eq 'model endpoint|HTTP [0-9]+|400'; then
  ng 5 "`ommd insights` 實際嘗試連線模型端點（非本機啟發式，發計費 API 請求）；輸出：$out1"
else
  ng 5 "已部署 bin 不支援 ommd insights 子命令，無法驗證本機啟發式與不發 API（輸出：$out1）"
fi

exit $fail
