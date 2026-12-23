#!/usr/bin/env bash
# 驗收腳本 SA-099（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-080-context-command.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# /context context window 視覺化。純 CLI 子命令，不依賴模型端點；經 moda_env.py 執行以符合程序。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# HOME 隔離：所有 ommd 呼叫不讀寫真實 ~/.ommd、~/.claude（moda_env.py 找不到金鑰時照跑、不帶金鑰；/context 不需模型端點）。
export HOME="$SB/.home"; rm -rf "$HOME"; mkdir -p "$HOME"
unset COLUMNS   # 避免呼叫端的 COLUMNS 影響 #1/#4 的網格模式；#5 自行指定 COLUMNS=60
BINP=$(command -v "$BIN") || { echo "找不到 $BIN"; exit 2; }
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
strip_ansi() { sed 's/\x1b\[[0-9;]*m//g'; }
run() { # run <label> <ommd args...> -> out rc
  local lab=$1; shift
  timeout 60 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py "$BINP" "$@" </dev/null > "$LOG/$lab.out" 2>&1
  echo $? > "$LOG/$lab.rc"; return 0;
}
LOG="$SB/sa099-acc/logs"; mkdir -p "$LOG"

echo "=== SA-099 /context 驗收（bin=$BINP 沙盒=$SB）==="

# AC-080-01：網格各類別百分比，四類 token 總等於「已用」，與上限一致（誤差<5%）
run c01 context all
c01o=$(strip_ansi < "$LOG/c01.out"); c01r=$(cat "$LOG/c01.rc")
if [ "$c01r" -ne 0 ]; then ng 1 "ommd context all 非零退出 (rc=$c01r)：$c01o"
elif ! echo "$c01o" | grep -q '128000 tokens'; then ng 1 "未顯示 context window 上限：$c01o"
else
  # 提取四類 token 與已用/上限（去除 ANSI；各類別行的第一個數字即 token 數；已用行取第 1 與第 2 個數字）
  s_tool=$(echo "$c01o" | grep '系統提示詞／工具' | grep -oE '[0-9]+' | head -1)
  s_mem=$(echo "$c01o" | grep '記憶／AGENTS.md' | grep -oE '[0-9]+' | head -1)
  s_oth=$(echo "$c01o" | grep '其他' | grep -oE '[0-9]+' | head -1)
  s_hist=$(echo "$c01o" | grep '對話歷史' | grep -oE '[0-9]+' | head -1)
  used=$(echo "$c01o" | grep '已用' | grep -oE '[0-9]+' | head -1)
  limit=$(echo "$c01o" | grep '已用' | grep -oE '[0-9]+' | sed -n '2p')
  sum=$(( s_tool + s_mem + s_oth + s_hist ))
  if [ -n "$used" ] && [ -n "$limit" ] && [ "$sum" = "$used" ]; then
    ok 1 "網格四類 token 總和($sum) == 已用($used)，上限($limit)，各類別皆有百分比"
  else
    ng 1 "總和不符：tool=$s_tool mem=$s_mem oth=$s_oth hist=$s_hist sum=$sum used=$used limit=$limit"
  fi
fi

# AC-080-02：建議區含可執行動作（如 /compact）
run c02 context all
c02o=$(cat "$LOG/c02.out")
if echo "$c02o" | grep -qi '/compact'; then
  ok 2 "建議區含 /compact 等可執行動作"
else
  ng 2 "建議區未見 /compact：$c02o"
fi

# AC-080-03：模擬超限（>100% usage）輸出包含超出量與釋放空間指令 → 無法在 CLI 注入 mock，標 SKIP
skip 3 "超限模擬需注入 >100% usage 的 mock，CLI 層無法註冊，標 SKIP（需模擬端點）"

# AC-080-04：/context all 條目數多於預設，且每個條目附 token 數
run c04 context all
c04o=$(cat "$LOG/c04.out"); c04r=$(cat "$LOG/c04.rc")
if [ "$c04r" -ne 0 ]; then ng 4 "context all 非零退出：$c04o"
elif ! echo "$c04o" | grep -q '逐項明細'; then ng 4 "context all 未展開逐項明細：$c04o"
else
  # 依 REQ 原文「條目數多於預設模式」：與預設模式（MODE=default，壓縮網格）比較條目數。
  # 條目＝「逐項明細」之後、行尾為「數字║」的行（乾淨沙盒無會話時只有 4 個類別條目，不設固定門檻）。
  run c04d context default
  c04do=$(strip_ansi < "$LOG/c04d.out")
  c04s=$(strip_ansi < "$LOG/c04.out")
  cnt_items() { awk '/逐項明細/{f=1;next} f&&/[0-9]+║$/{n++} END{print n+0}'; }
  entries=$(cnt_items <<<"$c04s"); dentries=$(cnt_items <<<"$c04do")
  nonum=$(awk '/逐項明細/{f=1;next} f&&/^║  /&&!/[0-9]+║$/{n++} END{print n+0}' <<<"$c04s")
  if [ "$entries" -gt "$dentries" ] && [ "$entries" -ge 1 ] && [ "$nonum" -eq 0 ]; then
    ok 4 "context all 逐項明細條目數=$entries > 預設模式=$dentries，每條附 token 數"
  else
    ng 4 "條目數 all=$entries 預設=$dentries 無數字條目=$nonum：$c04s"
  fi
fi

# AC-080-05：終端寬度 60 欄時降級為列表且不斷行錯亂
run c05 context all
c05o=$(COLUMNS=60 timeout 60 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py "$BINP" context all </dev/null > "$LOG/c05.out" 2>&1; echo $?)
# 排除 moda_env.py 包裝器自身的 stderr 提示行（HOME 隔離後無金鑰檔會印 MODA-ENV WARN），只判定 ommd 輸出。
c05out=$(strip_ansi < "$LOG/c05.out" | grep -v '^MODA-ENV ')
# 判定依 REQ 原文：(a) 不含 box-drawing 網格字元；(b) 以列表項（「- 類別: N tokens」）呈現；
# (c) 不斷行錯亂＝每行顯示寬度（CJK 算 2 欄、ANSI 不計）≤ 60。輸出本身不含「列表／降級」字樣，不以字樣判定。
c05max=$(python3 -I -c 'import sys,unicodedata as u
print(max([sum(2 if u.east_asian_width(c) in "WF" else 0 if u.combining(c) else 1 for c in l) for l in sys.stdin.read().splitlines()] or [0]))' <<<"$c05out")
c05items=$(grep -cE '^ *- .+: [0-9]+ tokens' <<<"$c05out")
if [ "$c05o" -ne 0 ]; then
  ng 5 "COLUMNS=60 context all 非零退出 (rc=$c05o)：$c05out"
elif echo "$c05out" | grep -qE '[║╔╗╚╝═]'; then
  ng 5 "寬度 60 欄時仍為 box-drawing 網格（未降級列表）"
elif [ "$c05items" -lt 1 ]; then
  ng 5 "寬度 60 欄輸出未見列表項：$c05out"
elif [ "$c05max" -gt 60 ]; then
  ng 5 "列表模式有行顯示寬度 $c05max > 60 欄（會被終端斷行）"
else
  ok 5 "寬度 60 欄降級為列表（列表項 $c05items 條、無網格字元、最寬行 $c05max 欄 ≤ 60）"
fi

echo "=== 結束（fail=$fail；日誌 $LOG）==="
exit $fail
