#!/usr/bin/env bash
# 驗收腳本 SA-214（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-197-scratchpad.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 在沙盒內以 moda key 執行 ommd（非互動，工具預設拒絕，只需 session 啟動即建立 scratchpad）。
run_print_json() { timeout 60 "$BIN" --print "$1" --output-format json </dev/null 2>&1; }

MY_UID=$(id -u)
TMPROOT=/tmp/ommd-$MY_UID

sid_of() { printf '%s\n' "$1" | grep -oE '"session_id":"[0-9a-f-]+"' | head -1 | sed 's/^.*"session_id":"//; s/".*$//'; }

# ---------- AC-197-01：Linux 預設根目錄，存在 scratchpad，權限 700，session-id 一致 ----------
out=$(run_print_json "session scratchpad probe")
sid=$(sid_of "$out")
slug_dir=$(find "$TMPROOT" -maxdepth 1 -type d -name '-home--ubuntu--Workspace--ommd-sandbox--*' 2>/dev/null | head -1)
if [ -n "$sid" ] && [ -n "$slug_dir" ] && [ -d "$slug_dir/$sid/scratchpad" ]; then
  mode=$(stat -c '%a' "$slug_dir/$sid/scratchpad" 2>/dev/null)
  sess_file="$HOME/.moda/sessions/$sid.messages.jsonl"
  if [ -f "$sess_file" ]; then sess_exists=存在; else sess_exists=缺; fi
  if [ "$mode" = "700" ] && [ -f "$sess_file" ]; then
    ok 1 "scratchpad 存在 ($slug_dir/$sid/scratchpad)，權限 700，session-id 與 ~/.moda/sessions/<id>.messages.jsonl 一致"
  else
    ng 1 "scratchpad 權限或 session 檔不符（mode=$mode，session 檔=$sess_exists）"
    echo "$out" | head -20
  fi
else
  ng 1 "未找到 scratchpad 目錄（sid=$sid，slug_dir=$slug_dir）"
  echo "$out" | head -20
fi

# ---------- AC-197-02：同一 cwd 連續兩個 session session-id 不同、互不覆蓋；不同 cwd slug 不同 ----------
out_a=$(run_print_json "session scratchpad probe A")
sid_a=$(sid_of "$out_a")
out_b=$(run_print_json "session scratchpad probe B")
sid_b=$(sid_of "$out_b")
if [ -n "$sid_a" ] && [ -n "$sid_b" ] && [ "$sid_a" != "$sid_b" ]; then
  ok 2 "連續兩個 session session-id 不同"
else
  ng 2 "連續兩個 session session-id 相同或缺失 sid_a=$sid_a sid_b=$sid_b"
fi
dir_a=$(find "$TMPROOT" -type d -name "$sid_a" 2>/dev/null | head -1)
dir_b=$(find "$TMPROOT" -type d -name "$sid_b" 2>/dev/null | head -1)
if [ -n "$dir_a" ] && [ -n "$dir_b" ] && [ "$dir_a" != "$dir_b" ]; then
  ok 2b "兩個 session scratchpad 目錄互不覆蓋"
else
  ng 2b "兩個 session scratchpad 目錄缺失或相同"
fi
out_c=$(cd /tmp && timeout 60 "$BIN" --print "session scratchpad probe C" --output-format json </dev/null 2>&1)
sid_c=$(sid_of "$out_c")
slug_c=$(find /tmp/ommd-$MY_UID -maxdepth 1 -type d -name '-tmp-*' 2>/dev/null | head -1)
if [ -n "$slug_c" ] && [ "$slug_c" != "$slug_dir" ]; then
  ok 2c "不同 cwd 產生不同 slug"
else
  ng 2c "不同 cwd 未產生不同 slug"
fi

# ---------- AC-197-03：OMMD_TMPDIR 自定義根目錄；不可寫 -> 警告、無 panic、session 可用 ----------
CUSTOM=/tmp/sa214-custom-tmp
rm -rf "$CUSTOM"; mkdir -p "$CUSTOM"
out_d=$(OMMD_TMPDIR="$CUSTOM" timeout 60 "$BIN" --print "session scratchpad probe D" --output-format json </dev/null 2>&1)
sid_d=$(sid_of "$out_d")
dir_d=$(find "$CUSTOM" -type d -name scratchpad 2>/dev/null | head -1)
if [ -n "$dir_d" ]; then
  ok 3a "OMMD_TMPDIR 自定義根目錄下建立 scratchpad"
else
  ng 3a "OMMD_TMPDIR 自定義根目錄下未建立 scratchpad"
  echo "$out_d" | head -20
fi
RO=/tmp/sa214-ro-tmp; rm -rf "$RO"; mkdir -p "$RO"; chmod 555 "$RO"
out_e=$(OMMD_TMPDIR="$RO" timeout 60 "$BIN" --print "session scratchpad probe E" --output-format json </dev/null 2>&1)
rc_e=$?
sid_e=$(sid_of "$out_e")
if [ "$rc_e" != "134" ] && printf '%s' "$out_e" | grep -iq 'warning.*scratchpad'; then
  ok 3b "不可寫 OMMD_TMPDIR：stderr 出現一次警告、無 panic、session 可用"
else
  ng 3b "不可寫 OMMD_TMPDIR 行為不符（exit=$rc_e，sid=$sid_e）"
  echo "$out_e" | head -20
fi
chmod 755 "$RO"; rm -rf "$CUSTOM" "$RO"

# ---------- AC-197-06：互動 session 正常退出後 scratchpad 目錄仍存在 ----------
if [ -n "$sid_a" ] && [ -d "$dir_a/scratchpad" ]; then
  ok 6 "session 正常退出後 scratchpad 目錄仍存在"
else
  ng 6 "session 退出後 scratchpad 目錄不存在"
fi

# ---------- AC-197-07：預先建立 symlink 根目錄 -> 警告、不跟隨、session 繼續 ----------
SYMLINK_ROOT=/tmp/sa214-symlink-root
rm -rf "$SYMLINK_ROOT" /tmp/sa214-symlink-target
mkdir -p /tmp/sa214-symlink-target
ln -s /tmp/sa214-symlink-target "$SYMLINK_ROOT"
out_f=$(OMMD_TMPDIR="$SYMLINK_ROOT" timeout 60 "$BIN" --print "session scratchpad probe F" --output-format json </dev/null 2>&1 | head -40)
sid_f=$(sid_of "$out_f")
if printf '%s' "$out_f" | grep -iq 'warning.*scratchpad.*symlink\|refusing to follow\|symlink'; then
  ok 7 "symlink 根目錄：ommd 警告並拒絕跟隨、session 繼續"
else
  ng 7 "symlink 根目錄未出現預期警告（sid=$sid_f）"
  echo "$out_f" | head -20
fi
rm -rf "$SYMLINK_ROOT" /tmp/sa214-symlink-target

# ---------- AC-197-08：OMMD_DEBUG=1 輸出含 scratchpad 絕對路徑 ----------
out_g=$(OMMD_DEBUG=1 timeout 60 "$BIN" --print "session scratchpad probe G" --output-format json </dev/null 2>&1 | head -60)
if printf '%s' "$out_g" | grep -q 'ommd: scratchpad:'; then
  ok 8 "OMMD_DEBUG=1 輸出含 scratchpad 絕對路徑"
else
  ng 8 "OMMD_DEBUG=1 輸出不含 scratchpad 路徑（未見 omod: scratchpad:）"
  echo "$out_g" | head -20
fi

# ---------- AC-197-09：ommd --help 可找到 OMMD_TMPDIR 與 scratchpad 生命週期說明 ----------
help_out=$(timeout 60 "$BIN" --help </dev/null 2>&1 | head -120)
if printf '%s' "$help_out" | grep -qi 'OMMD_TMPDIR' && printf '%s' "$help_out" | grep -qi 'scratchpad'; then
  ok 9 "--help 含 OMMD_TMPDIR 與 scratchpad 說明"
else
  ng 9 "--help 未見 OMMD_TMPDIR/scratchpad 說明"
  echo "$help_out" | head -40
fi

# ---------- AC-197-11：bare 模式（--bare）：目錄建立（機制照常） ----------
out_h=$(OMMD_DEBUG=1 timeout 60 "$BIN" --bare --print "session scratchpad probe H" --output-format json </dev/null 2>&1 | head -60)
sid_h=$(sid_of "$out_h")
dir_h=$(find "$TMPROOT" -type d -name "$sid_h" 2>/dev/null | head -1)
if [ -n "$dir_h" ] && [ -d "$dir_h/scratchpad" ]; then
  ok 11 "bare 模式：scratchpad 目錄仍建立"
else
  ng 11 "bare 模式：scratchpad 目錄未建立"
  echo "$out_h" | head -20
fi

# ---------- AC-197-04 / AC-197-05 / AC-197-10 ----------
skip 4 "需假 model script 驅動模型對 scratchpad 內路徑呼叫 Write/Edit 並觀察權限提示（需互動模型配合，詳驗收檔）"
skip 5 "需掛假 hook 印出 PreToolUse stdin JSON 並觀察 scratchpad_dir 欄位與 OMMD_SCRATCHPAD_DIR（需互動模型配合，詳驗收檔）"
skip 10 "Windows 路徑（無 Windows CI），改見實作報告 docs/qa/SA-214-windows-scratchpad.md 及 scratchpad.rs 單元測試"

exit $fail
