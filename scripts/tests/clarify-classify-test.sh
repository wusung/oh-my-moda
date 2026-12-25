#!/usr/bin/env bash
# needs_clarify 分類行格式（2026-12-25 SA-119：「- **分類：需求待釐清**」漏判 → 派 swe；PR #814）。
set -uo pipefail
D=$(cd "$(dirname "$0")/../.." && pwd)
. "$D/scripts/lib-roles.sh"
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
fails=0
chk() { local want=$1 name=$2 file=$3; needs_clarify "$file"; got=$?; [ "$got" -eq "$want" ] && echo "PASS $name" || { echo "FAIL $name (want $want got $got)"; fails=$((fails+1)); }; }
f1="$T/a.md"; printf '## PM 判定\n- **分類：需求待釐清** —— REQ 衝突\n' > "$f1"; chk 0 "- **分類：需求待釐清**（SA-119 格式）" "$f1"
f2="$T/b.md"; printf '**分類：** 需求待釐清\n' > "$f2"; chk 0 "**分類：** 需求待釐清（舊格式）" "$f2"
f3="$T/c.md"; printf '**分類：需求待釐清**\n**釐清完成：** 不需重派\n' > "$f3"; chk 1 "釐清完成後不待釐清" "$f3"
f4="$T/d.md"; printf '**分類：實作缺陷**\n' > "$f4"; chk 1 "實作缺陷不待釐清" "$f4"
f5="$T/e.md"; printf -- '- **分類：實作缺陷** 此處提到需求待釐清\n' > "$f5"; chk 1 "提到詞但分類非需求待釐清" "$f5"
f6="$T/f.md"; printf '## 重驗（部署 abc）\n**分類：** 需求待釐清\n' > "$f6"; chk 0 "最新一輪仍待釐清" "$f6"
f7="$T/g.md"; printf '**分類：需求待釐清**\n## 重驗（部署 abc）\n**分類：** 實作缺陷\n' > "$f7"; chk 1 "最新一輪改為實作缺陷不待釐清" "$f7"
echo "失敗 $fails"; [ "$fails" -eq 0 ]
