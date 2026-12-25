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
f8="$T/h.md"; printf '**分類：需求待釐清**\n**釐清完成：** 不需重派\n' > "$f8"; chk 1 "釐清完成（粗體冒號）" "$f8"
f9="$T/i.md"; printf -- '- **分類：需求待釐清**\n- **釐清完成：** 2026-12-25 PM —— 不需重派：理由\n' > "$f9"; chk 1 "釐清完成（列首 - 格式）" "$f9"
f10="$T/j.md"; printf '**分類：需求待釐清**\n**釐清完成:** 不需重派\n' > "$f10"; chk 1 "釐清完成（半形冒號）" "$f10"
f11="$T/k.md"; printf -- '- **分類：需求待釐清**\n- **釐清完成：** 不需重派\n' > "$f11"; chk 1 "列首 - 釐清完成" "$f11"
note=$(clarify_note "$f8"); [ "$note" = "不需重派" ] && echo "PASS clarify_note 粗體冒號" || { echo "FAIL clarify_note 粗體冒號 ($note)"; fails=$((fails+1)); }
note=$(clarify_note "$f9"); [ "$note" = "2026-12-25 PM —— 不需重派：理由" ] && echo "PASS clarify_note 列首 -" || { echo "FAIL clarify_note 列首 - ($note)"; fails=$((fails+1)); }
echo "失敗 $fails"; [ "$fails" -eq 0 ]
