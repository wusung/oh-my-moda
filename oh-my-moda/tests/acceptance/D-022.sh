#!/usr/bin/env bash
# 驗收腳本 D-022（REQ：依 handoff/D-022-swe-*.md 與 REQ-010-session-resume.md AC-010-02；Source=defect，無 SA REQ）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

SESS_DIR="${SB}/sessions-d-022"
rm -rf "$SESS_DIR"; mkdir -p "$SESS_DIR"
export OMMD_SESSIONS_DIR="$SESS_DIR"

# D-022 (a)：具名互動 session (--name) 改用獨立 UUID 建檔，不再共用佔位 UUID 000...0001，且 name 持久化
out=$(timeout 60 "$BIN" --name alpha --print "x" </dev/null 2>&1); rc=$?
rec_id=$(grep -ho '"id": *"[^"]*"' "$SESS_DIR"/*.json 2>/dev/null | head -1 | sed 's/.*"id": *"\([^"]*\)"/\1/')
rec_name=$(grep -ho '"name": *"[^"]*"' "$SESS_DIR"/*.json 2>/dev/null | head -1 | sed 's/.*"name": *"\([^"]*\)"/\1/')
if [ "$rc" -eq 0 ] && [ -n "$rec_id" ] && [ "$rec_id" != "00000000-0000-0000-0000-000000000001" ] && [ "$rec_name" = "alpha" ]; then
  ok 1 "--name alpha 建立獨立 UUID 記錄（id=$rec_id，name=alpha）"
else
  ng 1 "--name alpha 未建立獨立 UUID 具名記錄（rc=$rc，id=$rec_id，name=$rec_name，預期非佔位 UUID 與 name=alpha）"
  printf '%s\n' "$out" | head -20
fi

# D-022 (b) 相容：共享佔位檔保留相容讀取（--resume 佔位 UUID 仍可載入）
out=$(timeout 60 "$BIN" --session-id 00000000-0000-0000-0000-000000000001 --print "x" </dev/null 2>&1); rc=$?
if [ "$rc" -eq 0 ] && printf '%s\n' "$out" | grep -qi '00000000-0000-0000-0000-000000000001'; then
  ok 2 "佔位 UUID 記錄保留相容讀取（--resume 佔位 UUID 載入成功）"
else
  ng 2 "佔位 UUID 記錄無法讀取（rc=$rc）"; printf '%s\n' "$out" | head -20
fi

# REQ-010 AC-010-02（併入 D-022 同窗）：非 UUID --resume 零命中應 exit 2、訊息 invalid session id format
out=$(timeout 60 "$BIN" --resume foo --print "x" </dev/null 2>&1); rc=$?
if [ "$rc" -eq 2 ] && printf '%s\n' "$out" | grep -qi 'invalid session id format'; then
  ok 3 "--resume foo（非 UUID 零命中）exit 2 且訊息含 invalid session id format"
else
  ng 3 "--resume foo 未 exit 2 / 未出 invalid session id format（rc=$rc）"; printf '%s\n' "$out" | head -20
fi

# D-022：-c/--continue 無任何 session 時不得靜黙載入佔位記錄，應 no recent session to continue / exit 1
# 前置 #1 已建立 alpha session，此處清空後再跑，確保「無任何 session」前題
rm -rf "$SESS_DIR"/* 2>/dev/null || true
out=$(timeout 60 "$BIN" --continue --print "x" </dev/null 2>&1); rc=$?
if [ "$rc" -eq 1 ] && printf '%s\n' "$out" | grep -qi 'no recent session to continue'; then
  ok 4 "--continue 無 session 時 exit 1 並提示 no recent session to continue"
else
  ng 4 "--continue 無 session 時未正確拒絕（rc=$rc，可能靜黙載入佔位記錄）"; printf '%s\n' "$out" | head -20
fi

exit $fail
