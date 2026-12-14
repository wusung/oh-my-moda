#!/usr/bin/env bash
# 下一個候選版號：release.sh（next_rc）與 .github/workflows/ci.yml（job release-bin 的 OMMD_VERSION）共用，兩邊過濾規則一致。
# 用法：bash scripts/next-rc.sh <X.Y.Z> [git 目錄（預設 .）]
# 輸出：<X.Y.Z>-rc.<N>，N＝既有 tag v<X.Y.Z>-rc.<n> 中 n 的最大值＋1（只認 n 為十進位、無前導零；v0.2.0-rc.3x、v0.2.0-rc.03 不算）；沒有就 rc.1。
# exit：0 成功；2 參數錯誤（訊息在 stderr）
set -uo pipefail
v=${1:-}; d=${2:-.}
[[ $v =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "next-rc.sh：版號格式錯誤（要 X.Y.Z）：$v" >&2; exit 2; }
n=$(git -C "$d" tag -l "v$v-rc.*" | sed -nE "s/^v${v//./\\.}-rc\.(0|[1-9][0-9]*)$/\1/p" | sort -n | tail -1)
echo "$v-rc.$(( ${n:-0} + 1 ))"
