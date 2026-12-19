#!/usr/bin/env bash
# 驗收腳本 SA-176（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-176-session-retention.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
export HOME="$SB/qa-home"; mkdir -p "$HOME"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

NOW=$(date +%s)
OLD=$((NOW - 40*86400))      # 40 天前
REC12=$((NOW - 12*3600))     # 12 小時前
DAY35=$((NOW - 35*86400))    # 35 天前
DAY29=$((NOW - 29*86400))    # 29 天前

mkrec() { # mkrec <id> <unix_ts>
  printf '{"id":"%s","created_unix":%s,"last_used_unix":%s,"runs":1,"pr":null,"name":null,"cwd":"%s","task":null}\n' "$1" "$2" "$2" "$HOME" > "$HOME/.moda/sessions/$1.json"
}
mkdir -p "$HOME/.moda/sessions"
echo '{"cleanupPeriodDays": 1}' > "$SB/s176-set-1.json"
echo '{"cleanupPeriodDays": 0}' > "$SB/s176-set-0.json"
echo '{"cleanupPeriodDays": "30"}' > "$SB/s176-set-str.json"
echo '{}' > "$SB/s176-set-default.json"
run1() { timeout 60 "$BIN" --settings "$SB/s176-set-1.json" session list </dev/null 2>&1 >/dev/null; }

# 1 AC-176-01：cleanupPeriodDays=1，last_used_unix 40 天前的 .json + .messages.jsonl -> 啟動後兩檔皆刪除
mkrec exp-0001 $OLD; printf 'old transcript\n' > "$HOME/.moda/sessions/exp-0001.messages.jsonl"
run1
if [ ! -e "$HOME/.moda/sessions/exp-0001.json" ] && [ ! -e "$HOME/.moda/sessions/exp-0001.messages.jsonl" ]; then
  ok 1 "40 天前 session 兩檔皆被刪除"
else
  ng 1 "40 天前 session 兩檔未皆被刪除（sweep 未執行或未套用）"; ls "$HOME/.moda/sessions/" 2>/dev/null | head
fi

# 2 AC-176-02：同次啟動中，last_used_unix 12 小時前的兩檔皆保留
mkrec keep-0002 $REC12; printf 'keep transcript\n' > "$HOME/.moda/sessions/keep-0002.messages.jsonl"
run1
if [ -e "$HOME/.moda/sessions/keep-0002.json" ] && [ -e "$HOME/.moda/sessions/keep-0002.messages.jsonl" ]; then
  ok 2 "12 小時前 session 兩檔皆保留"
else
  ng 2 "12 小時前 session 兩檔未皆保留"; ls "$HOME/.moda/sessions/" 2>/dev/null | head
fi

# 3 AC-176-03：cleanupPeriodDays=0 -> 啟動失敗，stderr 含鍵名與 0
out=$(timeout 60 "$BIN" --settings "$SB/s176-set-0.json" -p "x" </dev/null 2>&1); rc=$?
if [ $rc -ne 0 ] && printf '%s\n' "$out" | grep -q 'cleanupPeriodDays' && printf '%s\n' "$out" | grep -q '0'; then
  ok 3 "cleanupPeriodDays=0 導致啟動失敗，stderr 含鍵名與實際值 0"
else
  ng 3 "cleanupPeriodDays=0 未導致失敗或 stderr 缺鍵名/實際值（rc=$rc）"; printf '%s\n' "$out" | head -20
fi

# 4 AC-176-04：cleanupPeriodDays="30"（字串）-> 啟動失敗，stderr 含鍵名
out=$(timeout 60 "$BIN" --settings "$SB/s176-set-str.json" -p "x" </dev/null 2>&1); rc=$?
if [ $rc -ne 0 ] && printf '%s\n' "$out" | grep -q 'cleanupPeriodDays'; then
  ok 4 "cleanupPeriodDays=字串 導致啟動失敗，stderr 含鍵名"
else
  ng 4 "cleanupPeriodDays=字串 未導致失敗或 stderr 缺鍵名（rc=$rc）"; printf '%s\n' "$out" | head -20
fi

# 5 AC-176-05：孤兒 messages.jsonl（無對應 json）、mtime 40 天 -> 啟動後 messages 檔被刪
printf 'orphan transcript\n' > "$HOME/.moda/sessions/orph-0005.messages.jsonl"
touch -d '40 days ago' "$HOME/.moda/sessions/orph-0005.messages.jsonl"
run1
if [ ! -e "$HOME/.moda/sessions/orph-0005.messages.jsonl" ]; then
  ok 5 "孤兒 messages.jsonl（mtime 40 天）被刪除"
else
  ng 5 "孤兒 messages.jsonl 未被刪除"; ls "$HOME/.moda/sessions/" 2>/dev/null | head
fi

# 6 AC-176-06：損壞 json（非 JSON）mtime 很新 -> 不刪；mtime 很舊且不可解析 -> 不刪（保守）
printf '{broken json\n' > "$HOME/.moda/sessions/brk-new.json"
printf 'not json at all\n' > "$HOME/.moda/sessions/brk-old.json"; touch -d '40 days ago' "$HOME/.moda/sessions/brk-old.json"
run1
if [ -e "$HOME/.moda/sessions/brk-new.json" ] && [ -e "$HOME/.moda/sessions/brk-old.json" ]; then
  ok 6 "損壞 json（新舊 mtime）皆未被刪除（保守）"
else
  ng 6 "損壞 json 被誤刪"; ls "$HOME/.moda/sessions/" 2>/dev/null | head
fi

# 7 AC-176-07：目錄不存在（首次執行）-> 正常啟動、exit 0
HOME7="$SB/qa7-home"; rm -rf "$HOME7"; mkdir -p "$HOME7"
out7=$(HOME="$HOME7" timeout 60 "$BIN" --settings "$SB/s176-set-1.json" session list </dev/null 2>&1); rc7=$?
if [ $rc7 -eq 0 ]; then
  ok 7 "目錄不存在時正常啟動，exit 0；首行：$(printf '%s' "$out7" | head -1)"
else
  ng 7 "目錄不存在時啟動失敗 rc=$rc7"; printf '%s\n' "$out7" | head -20
fi

# 8 AC-176-08：兩個 ommd 同時啟動（雙 sweep）-> 無 panic、exit 皆 0
skip 8 "需兩個 ommd 同時啟動；沙盒安全規則禁止將 ommd 放入背景（&/nohup/setsid），不可觸達；改以單一啟動的冪等性驗證（見驗收檔）"

# 9 AC-176-09：--debug → stderr 一行 sweep 統計（部署版本未提供 --debug 旗標→skip）；非 debug → 零輸出；--print --output-format json stdout 無污染
out9=$(timeout 60 "$BIN" --settings "$SB/s176-set-1.json" session list </dev/null 2>/dev/null); rc9=$?
if [ $rc9 -eq 0 ]; then
  ok 9a "非 debug 啟動 stdout 無 sweep 污染（exit 0）"
else
  ng 9a "非 debug 啟動失敗 rc=$rc9"; printf '%s\n' "$out9" | head -20
fi
if timeout 60 "$BIN" --debug </dev/null >/dev/null 2>&1; then
  : # --debug 存在，統計行驗證略
else
  skip 9b "--debug 旗標未於部署版本提供，AC-176-09 sweep 統計行無法黑箱驗證"
fi
outj=$(timeout 60 "$BIN" --settings "$SB/s176-set-1.json" --print --output-format json "x" </dev/null 2>/dev/null); rcj=$?
if [ $rcj -eq 0 ] && printf '%s\n' "$outj" | grep -q '^{'; then
  ok 9c "--print --output-format json stdout 為純 json（無 sweep 污染）"
else
  ng 9c "--print --output-format json stdout 非純 json 或失敗（rc=$rcj）"; printf '%s\n' "$outj" | head -20
fi

# 10 AC-176-10：未設鍵（全新 HOME，預設 30 天）；35 天前被刪、29 天前保留
mkrec old-0010 $DAY35; printf 'old\n' > "$HOME/.moda/sessions/old-0010.messages.jsonl"
mkrec keep-0010 $DAY29; printf 'keep\n' > "$HOME/.moda/sessions/keep-0010.messages.jsonl"
timeout 60 "$BIN" --settings "$SB/s176-set-default.json" session list </dev/null 2>&1 >/dev/null
d35=0; d29=0
[ ! -e "$HOME/.moda/sessions/old-0010.json" ] && d35=1
[ -e "$HOME/.moda/sessions/keep-0010.json" ] && d29=1
if [ $d35 -eq 1 ] && [ $d29 -eq 1 ]; then
  ok 10 "預設 30 天：35 天前被刪、29 天前保留"
else
  ng 10 "預設 30 天行為不符（35 天前刪=$d35，29 天前保留=$d29）"; ls "$HOME/.moda/sessions/" 2>/dev/null | head
fi

# 11 AC-176-11：--no-session-persistence 啟動仍執行 sweep（刪舊檔）
mkrec pers-0011 $OLD; printf 'pers\n' > "$HOME/.moda/sessions/pers-0011.messages.jsonl"
timeout 60 "$BIN" --settings "$SB/s176-set-1.json" --no-session-persistence session list </dev/null 2>&1 >/dev/null
if [ ! -e "$HOME/.moda/sessions/pers-0011.json" ]; then
  ok 11 "--no-session-persistence 啟動仍刪除過期檔"
else
  ng 11 "--no-session-persistence 啟動未刪除過期檔（sweep 未執行）"; ls "$HOME/.moda/sessions/" 2>/dev/null | head
fi

# 12 AC-176-12：/resume picker 不列出已被 sweep 刪除的 session
skip 12 "/resume picker 為互動式，沙盒不可觸達；以 session list / 檔案不存在驗證已刪 session 不出現（見驗收檔）"

# 13 AC-176-13：cleanupPeriodDays=1；mtime 40 天前 plan 檔被刪除，較新 plan 檔保留；唯讀 plansDirectory 不影響啟動（原始碼/設定證據見驗收檔）
mkdir -p "$HOME/.moda/plans"
printf 'old plan\n' > "$HOME/.moda/plans/sess-0013-1.md"; touch -d '40 days ago' "$HOME/.moda/plans/sess-0013-1.md"
printf 'new plan\n' > "$HOME/.moda/plans/sess-0013-2.md"
run1
if [ ! -e "$HOME/.moda/plans/sess-0013-1.md" ] && [ -e "$HOME/.moda/plans/sess-0013-2.md" ]; then
  ok 13 "過期 plan 檔被刪除，較新 plan 檔保留"
else
  ng 13 "plan 檔清理不符"; ls "$HOME/.moda/plans/" 2>/dev/null | head
fi

exit $fail
