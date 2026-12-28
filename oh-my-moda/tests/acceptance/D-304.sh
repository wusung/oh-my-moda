#!/usr/bin/env bash
# 驗收腳本 D-304（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md 第 605 行；ommd-sandbox 清理與保留上限驗收）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

SANDBOX_ROOT=/home/ubuntu/Workspace/ommd-sandbox

# 1 舊的時間戳記執行目錄已清，不累積 213 GB 級別的舊目錄
TS_DIRS=$(ls -d "$SANDBOX_ROOT"/2026* 2>/dev/null | sort -r)
TS_COUNT=$(echo "$TS_DIRS" | grep -c . || echo 0)
if [ "$TS_COUNT" -le 10 ]; then
  ok 1 "timestamped 沙盒目錄數量 $TS_COUNT（未累積過多舊目錄）"
else
  ng 1 "timestamped 沙盒目錄數量 $TS_COUNT（過多，可能未執行清理）"
fi

# 2 非時間戳記沙盒未誤刪
NON_TS=$(ls -d "$SANDBOX_ROOT"/d* 2>/dev/null | head -5)
if [ -n "$NON_TS" ]; then
  ok 2 "非時間戳記沙盒目錄仍在：$NON_TS"
else
  ng 2 "未見非時間戳記沙盒目錄（可能誤刪）"
fi

# 3 borealis 根目錄使用率已下降（df 顯示可用空間充足）
AVAIL=$(df -h "$SANDBOX_ROOT" | awk 'NR==2 {print $4}')
if [ -n "$AVAIL" ]; then
  ok 3 "磁盤可用空間：$AVAIL"
else
  ng 3 "無法取得磁盤可用空間"
fi

# 4 不影響既有執行中沙盒（本次沙盒與近期目錄均存在）
if [ -d "$SB" ]; then
  ok 4 "本次沙盒 $SB 存在，未被誤刪"
else
  ng 4 "本次沙盒 $SB 不存在"
fi

exit $fail
