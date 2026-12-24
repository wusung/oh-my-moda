#!/usr/bin/env bash
# 驗收腳本 D-093（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-125-*.md 的 AC-125-05(a)；backlog D-093）。
# 用法：bash <本檔> <沙盒> [執行檔，預設 ommd]
# 隔離：每個情境以 env -i 與沙盒內假 HOME 執行，不連外網、不呼叫模型，不讀寫真實 HOME。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
BIN_ABS=$(command -v "$BIN") || { echo "ABORT 找不到執行檔 $BIN"; exit 2; }
echo "受測執行檔：$BIN_ABS；$(timeout 60 "$BIN_ABS" --version </dev/null 2>&1 | head -200 | head -1)；sha256 $(sha256sum "$BIN_ABS" | cut -d' ' -f1)"
ROOT=$(mktemp -d "$SB/acc-d093-XXXXXX") || exit 2; fail=0
ENVRUN() { env -i PATH=/usr/local/bin:/usr/bin:/bin HOME="$1" LANG=C.UTF-8 timeout 60 "$BIN_ABS" "${@:2}" </dev/null 2>&1; }

# 1 單段名稱、無 marketplace：rc=1、訊息逐字相符、registry 不建立、plugin list 不出現
H1="$ROOT/h1"; mkdir -p "$H1"
out1=$(ENVRUN "$H1" plugin install nonexist-d093); rc1=$?
exp='✘ Failed to install plugin "nonexist-d093": Plugin "nonexist-d093" not found in any configured marketplace.'
list1=$(ENVRUN "$H1" plugin list)
if [ "$rc1" -eq 1 ] && [ "$out1" = "$exp" ] && [ ! -e "$H1/.ommd/plugins/registry.json" ] && ! grep -q nonexist-d093 <<<"$list1"; then
  echo "PASS 1 單段名稱不存在：rc=1、訊息逐字相符、registry 未建立、plugin list 無該名稱"
else
  echo "FAIL 1 單段名稱不存在：rc=$rc1 out=$out1 registry=$( [ -e "$H1/.ommd/plugins/registry.json" ] && echo 已建立 || echo 未建立 ) list=$list1"; fail=1
fi

# 2 已註冊的 marketplace 含該名稱：應找得到（REQ-063 由 marketplace 安裝）
H2="$ROOT/h2"; MK="$ROOT/mk"; mkdir -p "$H2/.ommd" "$MK/.claude-plugin" "$MK/d093pl/.claude-plugin"
printf '{"name":"d093pl","version":"0.0.1"}\n' > "$MK/d093pl/.claude-plugin/plugin.json"
printf '{"name":"d093mk","owner":{"name":"qa"},"plugins":[{"name":"d093pl","source":"./d093pl"}]}\n' > "$MK/.claude-plugin/marketplace.json"
printf '{"extraKnownMarketplaces":{"d093mk":{"source":{"source":"directory","path":"%s"}}}}\n' "$MK" > "$H2/.ommd/settings.json"
out2=$(ENVRUN "$H2" plugin install d093pl); rc2=$?
if [ "$rc2" -eq 0 ] && ! grep -q 'not found in any configured marketplace' <<<"$out2"; then
  echo "PASS 2 已註冊 marketplace 含該名稱：找得到（rc=0）"
else
  echo "FAIL 2 已註冊 marketplace 含該名稱：找不到（rc=$rc2）；輸出：$out2"; fail=1
fi
# 原始碼證據（非黑箱，列於驗收檔）：crates/oh-my-moda-cli/src/commands/plugin/install.rs:384 is_plugin_in_marketplace 固定回傳 false
exit $fail
