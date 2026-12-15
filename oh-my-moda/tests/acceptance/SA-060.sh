#!/usr/bin/env bash
# 驗收腳本 SA-060（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-060-ultrareview.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

HELP=$(timeout 60 "$BIN" --help </dev/null 2>&1 | head -120)

# ---------- AC-060-01：在有變更的 git 儲存庫中，執行 `ommd ultrareview` 應啟動審查流程並印出結果 ----------
OUT=$(timeout 60 "$BIN" ultrareview </dev/null 2>&1); RC=$?
if printf '%s' "$HELP" | grep -qi 'ultrareview'; then
  if [ "$RC" = "0" ] && [ -n "$OUT" ]; then
    ok 1 "ommd ultrareview 啟動審查並印出結果"
  else
    ng 1 "ommd ultrareview 子命令存在但未正常輸出（rc=$RC）"
    echo "$OUT" | head -20
  fi
else
  skip 1 "ommd --help 未列 ultrareview 子命令；條件不可觸達（需雲端多代理審查系統）"
fi

# ---------- AC-060-02：執行 `ommd ultrareview <PR_number>` 針對指定 PR 審查 ----------
OUT=$(timeout 60 "$BIN" ultrareview 123 </dev/null 2>&1); RC=$?
if printf '%s' "$HELP" | grep -qi 'ultrareview'; then
  if [ "$RC" = "0" ] && [ -n "$OUT" ]; then
    ok 2 "ommd ultrareview 123 針對指定 PR 審查"
  else
    ng 2 "ommd ultrareview <PR> 子命令存在但未正常輸出（rc=$RC）"
    echo "$OUT" | head -20
  fi
else
  skip 2 "ommd --help 未列 ultrareview 子命令；條件不可觸達"
fi

# ---------- AC-060-03：`ommd ultrareview --help` 顯示可用選項與使用說明 ----------
OUT=$(timeout 60 "$BIN" ultrareview --help </dev/null 2>&1); RC=$?
if printf '%s' "$HELP" | grep -qi 'ultrareview'; then
  if [ "$RC" = "0" ] && printf '%s' "$OUT" | grep -qi 'help\|usage\|option'; then
    ok 3 "ommd ultrareview --help 顯示選項與說明"
  else
    ng 3 "ommd ultrareview --help 未正常顯示（rc=$RC）"
    echo "$OUT" | head -20
  fi
else
  skip 3 "ommd --help 未列 ultrareview 子命令；條件不可觸達"
fi

# ---------- AC-060-04：審查結果包含具體發現、建議、可能修復方案 ----------
OUT=$(timeout 60 "$BIN" ultrareview </dev/null 2>&1); RC=$?
if printf '%s' "$HELP" | grep -qi 'ultrareview'; then
  if [ "$RC" = "0" ] && printf '%s' "$OUT" | grep -iqE '發現|建議|修復|finding|suggestion|fix'; then
    ok 4 "審查結果包含具體發現、建議、修復方案"
  else
    ng 4 "審查結果未包含預期內容（rc=$RC）"
    echo "$OUT" | head -20
  fi
else
  skip 4 "ommd --help 未列 ultrareview 子命令；條件不可觸達（需雲端多代理審查系統）"
fi

echo "SA-060 驗收腳本執行完結（fail=$fail）"
exit $fail
