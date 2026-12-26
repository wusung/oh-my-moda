#!/usr/bin/env bash
# 驗收腳本 D-212（REQ-073 FR-073-04、AC-073-05；backlog D-212 的 excludedCommands 寫法判定）。
# 不複製 SA-093 的項目：呼叫 SA-093.sh 一次，只篩出 AC-073-05 相關項目（5o、5i、5p、5m、5u、5v、5n、5-SA-358、補1～補3），並沿用其結果與 EXIT。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 1～2 分鐘（SA-093.sh 全跑，NFR-073-01 於其內執行）。
# 任一篩出項目為 FAIL，或 SA-093.sh 本身非零結束，本腳本以非零結束。
set -u; HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); SB=${1:?沙盒}; BIN=${2:-ommd}
LOG="$SB/D-212-via-SA-093.log"
bash "$HERE/SA-093.sh" "$SB" "$BIN" > "$LOG" 2>&1; rc=$?
echo "來源：SA-093.sh（完整輸出 $LOG，EXIT $rc）"
grep -E '^(PASS|FAIL|SKIP|INFO) (5[oipmuvn]|5-SA-358|補[123])' "$LOG"
fail=$(grep -cE '^FAIL (5[oipmuvn]|補[123])' "$LOG")
[ "$rc" -eq 0 ] && [ "$fail" -eq 0 ]
