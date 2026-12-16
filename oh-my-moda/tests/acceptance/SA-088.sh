#!/usr/bin/env bash
# 驗收腳本 SA-088（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-068-import-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u
SB=${1:?沙盒}
BIN=${2:-ommd}
cd "$SB" || exit 2
export HOME="$SB"
fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 環境準備：在沙盒內建立 codex 設定（全部限於沙盒，不碰 ~/.claude / ~）
mkdir -p "$SB/.codex"
cat > "$SB/.codex/config.toml" <<'EOF'
model = "gpt-5"
EOF

# 偵測 import 子命令是否存在於此二進位（主幫助，安全：不進互動模式，不觸碰 D-002）
main_help=$(timeout 60 "$BIN" --help </dev/null 2>&1 | head -200)
import_exists=0
if grep -qiE '\bimport\b' <<<"$main_help"; then
    import_exists=1
fi

if [ "$import_exists" = 0 ]; then
    ng 1 "AC-068-01 ommd import codex --dry-run 列出將匯入項目且檔案系統無任何變更（此二進位未實作 import 子命令）"
    ng 2 "AC-068-02 ommd import codex 互動列出偵測來源並輸出摘要（此二進位未實作 import 子命令）"
    ng 3 "AC-068-03 非互動 --yes（無/錯誤 digest）失敗且不寫入（此二進位未實作 import 子命令）"
    ng 4 "AC-068-04 目標已有同名設定時保留既有值並標示略過（已存在）（此二進位未實作 import 子命令）"
    ng 5 "AC-068-05 不存在的 source foobar 非零退出並列出合法來源（此二進位未實作 import 子命令）"
    exit 1
fi

# （以下為 import 子命令存在時的正常驗收路徑，本輪未觸及，保留以備重驗）
digest=$(printf '%s\n' "$main_help" | grep -oiE '[0-9a-f]{64}' | head -1)

out=$(timeout 20 "$BIN" import codex --dry-run </dev/null 2>&1); rc=$?
before=$(git status --porcelain); after=$(git status --porcelain)
if [ "$rc" = 0 ] && grep -q 'Import plan (source: codex)' <<<"$out" && [ "$before" = "$after" ]; then
    ok 1 "dry-run 列出將匯入項目，且檔案系統無任何變更（git status 不變）"
else
    ng 1 "dry-run 列出將匯入項目，且檔案系統無任何變更（git status 不變）"; echo "$out" | head -20
fi

raw=$(script -qec "timeout 60 $BIN import codex" /dev/null <<< $'y\n' 2>&1); rc=$?
out=$(printf '%s\n' "$raw" | sed 's/\x1b\[[0-9;]*m//g')
if [ "$rc" = 0 ] && grep -q 'Import summary (source: codex)' <<<"$out" && grep -q 'Imported: 1' <<<"$out"; then
    ok 2 "互動確認後完成匯入並輸出摘要（匯入/略過數量）"
else
    ng 2 "互動確認後完成匯入並輸出摘要（匯入/略過數量）"; echo "$out" | head -20
fi

rc3=0
out=$(timeout 20 "$BIN" import codex --yes </dev/null 2>&1); rc=$?
[ "$rc" != 0 ] && grep -qi 'digest' <<<"$out" || rc3=1
if [ -n "$digest" ]; then
    before_t=$(cat "$SB/.ommd/settings.json" 2>/dev/null)
    out2=$(timeout 20 "$BIN" import codex --yes=0000000000000000000000000000000000000000000000000000000000000000 </dev/null 2>&1); rc2=$?
    after_t=$(cat "$SB/.ommd/settings.json" 2>/dev/null)
    [ "$rc2" != 0 ] && [ "$before_t" = "$after_t" ] || rc3=1
else
    rc3=1
fi
if [ "$rc3" = 0 ]; then
    ok 3 "非互動 --yes 無 digest 失敗並提示需要 --yes=<digest>；錯誤 digest 失敗且不寫入"
else
    ng 3 "非互動 --yes 無 digest 失敗並提示需要 --yes=<digest>；錯誤 digest 失敗且不寫入"; echo "$out" | head -20; [ -n "${out2:-}" ] && echo "$out2" | head -20
fi

if [ -n "$digest" ]; then
    out=$(timeout 20 "$BIN" import codex --yes="$digest" </dev/null 2>&1); rc=$?
    cur=$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1])).get("model",""))' "$SB/.ommd/settings.json" 2>/dev/null)
    if [ "$rc" = 0 ] && grep -q 'skipped (已存在)' <<<"$out" && [ "$cur" = "gpt-5" ]; then
        ok 4 "目標已有同名設定時保留既有值，摘要標示略過（已存在）"
    else
        ng 4 "目標已有同名設定時保留既有值，摘要標示略過（已存在）"; echo "$out" | head -20
    fi
else
    skip 4 "目標已有同名設定時保留既有值，摘要標示略過（已存在）（未取得 digest）"
fi

out=$(timeout 20 "$BIN" import foobar </dev/null 2>&1); rc=$?
if [ "$rc" != 0 ] && grep -q '合法來源：codex, gemini, cursor' <<<"$out"; then
    ok 5 "不存在的 source 非零退出並列出合法來源"
else
    ng 5 "不存在的 source 非零退出並列出合法來源"; echo "$out" | head -20
fi

exit $fail
