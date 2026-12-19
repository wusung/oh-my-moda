#!/usr/bin/env bash
# 驗收腳本 SA-273（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-267-plugin-redirects-managed-setting.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 隔離：HOME 指到沙盒內 .qa-SA-273/home（外掛 registry 在 $HOME/.ommd/plugins/registry.json）；
# 受管理設定用 OMMD_MANAGED_SETTINGS_FILE 指到沙盒內暫存檔；cwd 為沙盒內專屬空目錄，避免讀到 ./.claude/settings.json。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }

T="$SB/.qa-SA-273"; rm -rf "$T"; mkdir -p "$T/home/.ommd/plugins" "$T/proj"
export HOME="$T/home"
unset OMMD_SETTINGS_FILE OMD_SETTINGS_FILE OMMD_MANAGED_SETTINGS_FILE
cd "$T/proj" || exit 2
REG="$HOME/.ommd/plugins/registry.json"
MANAGED="$T/managed-settings.json"

seed_registry() {
  cat > "$REG" <<'EOF'
{"plugins":[
 {"name":"legacy-plugin","version":"1.0.0","enabled":true,"source":"local","installed_at":"2026-12-01T00:00:00Z","options":{"theme":"dark","level":3}},
 {"name":"off-plugin","version":"2.0.0","enabled":false,"source":"local","installed_at":"2026-12-01T00:00:00Z","options":{"mode":"strict"}},
 {"name":"unmanaged-plugin","version":"0.1.0","enabled":true,"source":"local","installed_at":"2026-12-01T00:00:00Z","options":{"x":1}}
]}
EOF
}
cat > "$MANAGED" <<'EOF'
{"pluginRedirects":{"legacy-plugin":"legacy-plugin@corp-marketplace","off-plugin":"off-plugin@corp-marketplace"}}
EOF

# ---- 情境 A：managed settings 設 pluginRedirects，執行 plugin list 觸發導向 ----
seed_registry
out=$(OMMD_MANAGED_SETTINGS_FILE="$MANAGED" timeout 60 "$BIN" plugin list </dev/null 2>&1); rc=$?
echo "--- 情境A plugin list（rc=$rc）"; echo "$out" | head -20
echo "--- 情境A registry"; jq -c '.plugins[] | {name,enabled,source,options}' "$REG" 2>&1

# 1 AC-267-01：設定 pluginRedirects 後，使用者從指定外掛被導向經審核的副本
t=$(jq -c '.plugins[] | select(.name=="legacy-plugin@corp-marketplace")' "$REG" 2>/dev/null)
if [[ $rc -eq 0 && -n "$t" ]] && grep -q 'legacy-plugin@corp-marketplace' <<<"$out"; then
  ok 1a "導向目標 legacy-plugin@corp-marketplace 出現在 registry 與 plugin list"
else ng 1a "導向目標未出現（rc=$rc）"; fi
src_en=$(jq -r '.plugins[] | select(.name=="legacy-plugin") | .enabled' "$REG" 2>/dev/null)
if [[ -z "$src_en" || "$src_en" == "false" ]]; then
  ok 1b "來源外掛 legacy-plugin 已不再生效（移除或停用）"
else ng 1b "來源外掛 legacy-plugin 仍在 registry 且 enabled=$src_en（使用者未被「移離」來源外掛，來源與副本同時啟用）"; fi

# 2 AC-267-02：導向後外掛的啟用狀態與非機密選項得以保留
e1=$(jq -cS '.plugins[] | select(.name=="legacy-plugin@corp-marketplace") | [.enabled,.options]' "$REG" 2>/dev/null)
e2=$(jq -cS '.plugins[] | select(.name=="off-plugin@corp-marketplace") | [.enabled,.options]' "$REG" 2>/dev/null)
if [[ "$e1" == '[true,{"level":3,"theme":"dark"}]' && "$e2" == '[false,{"mode":"strict"}]' ]]; then
  ok 2a "enabled 與 options 繼承：$e1 / $e2"
else ng 2a "繼承不符：legacy=$e1 off=$e2"; fi
# 2b 目標已存在時，以來源狀態覆寫目標
seed_registry
jq '.plugins += [{"name":"legacy-plugin@corp-marketplace","version":"1.0.1","enabled":false,"source":"corp","installed_at":"2026-12-02T00:00:00Z","options":{}}]' "$REG" > "$REG.new" && mv "$REG.new" "$REG"
out=$(OMMD_MANAGED_SETTINGS_FILE="$MANAGED" timeout 60 "$BIN" plugin list </dev/null 2>&1); rc=$?
e3=$(jq -cS '[.plugins[] | select(.name=="legacy-plugin@corp-marketplace")] | [length, .[0].enabled, .[0].options, .[0].version]' "$REG" 2>/dev/null)
if [[ $rc -eq 0 && "$e3" == '[1,true,{"level":3,"theme":"dark"},"1.0.1"]' ]]; then
  ok 2b "目標已存在：不重複、繼承 enabled/options、保留版本 $e3"
else ng 2b "目標已存在情境不符（rc=$rc）：$e3"; fi

# 3 NFR-267-01：未受管理的外掛不受影響
seed_registry
OMMD_MANAGED_SETTINGS_FILE="$MANAGED" timeout 60 "$BIN" plugin list </dev/null >/dev/null 2>&1
u=$(jq -cS '[.plugins[] | select(.name|startswith("unmanaged-plugin"))]' "$REG" 2>/dev/null)
if [[ "$u" == '[{"enabled":true,"installed_at":"2026-12-01T00:00:00Z","name":"unmanaged-plugin","options":{"x":1},"source":"local","version":"0.1.0"}]' ]]; then
  ok 3 "unmanaged-plugin 原樣保留、無導向副本"
else ng 3 "unmanaged-plugin 被改動：$u"; fi

# 4 FR-267-01 對照：無 pluginRedirects 時 registry 不被改寫
seed_registry; before=$(jq -S . "$REG")
echo '{}' > "$T/empty-managed.json"
out=$(OMMD_MANAGED_SETTINGS_FILE="$T/empty-managed.json" timeout 60 "$BIN" plugin list </dev/null 2>&1); rc=$?
after=$(jq -S . "$REG")
[[ $rc -eq 0 && "$before" == "$after" ]] && ok 4 "managed 未設 pluginRedirects：registry 不變" || ng 4 "未設導向時 registry 被改動（rc=$rc）"

# 5 觀察：僅使用者層 ./ommd.json 設 pluginRedirects（無 managed）是否也會導向（CC 為受管理設定專屬）
seed_registry
cp "$MANAGED" "$T/proj/ommd.json"
out=$(timeout 60 "$BIN" plugin list </dev/null 2>&1); rc=$?
rm -f "$T/proj/ommd.json"
if jq -e '.plugins[] | select(.name=="legacy-plugin@corp-marketplace")' "$REG" >/dev/null 2>&1; then
  echo "INFO 5 使用者層 ommd.json 的 pluginRedirects 亦生效（rc=$rc）"
else echo "INFO 5 使用者層 pluginRedirects 不生效（rc=$rc）"; fi

# 6 managed 優先：managed 有 pluginRedirects 時，使用者層的不同導向被忽略
seed_registry
echo '{"pluginRedirects":{"unmanaged-plugin":"unmanaged-plugin@user-mkt"}}' > "$T/proj/ommd.json"
OMMD_MANAGED_SETTINGS_FILE="$MANAGED" timeout 60 "$BIN" plugin list </dev/null >/dev/null 2>&1
rm -f "$T/proj/ommd.json"
if ! jq -e '.plugins[] | select(.name=="unmanaged-plugin@user-mkt")' "$REG" >/dev/null 2>&1 \
   && jq -e '.plugins[] | select(.name=="legacy-plugin@corp-marketplace")' "$REG" >/dev/null 2>&1; then
  ok 6 "managed 層導向生效、使用者層導向被忽略"
else ng 6 "managed 優先不成立"; jq -c '.plugins[].name' "$REG"; fi

exit $fail
