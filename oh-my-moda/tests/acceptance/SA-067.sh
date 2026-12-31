#!/usr/bin/env bash
# 驗收腳本 SA-067（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-067-auto-mode-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 隔離：所有 ommd 呼叫在 $SB/.qa-sa067/proj 執行，HOME 指向 $SB/.qa-sa067/home（空），
# 使用者設定檔＝假 HOME 的 .ommd/settings.json（REQ-067 FR-067-07：專案層 autoMode 不採用）。
# 不碰真實 ~/.claude/、~/.ommd/；不讀不印金鑰。結束時刪除 .qa-sa067。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }

W="$SB/.qa-sa067"; rm -rf "$W"; mkdir -p "$W/home/.ommd" "$W/proj"
trap 'rm -rf "$W"' EXIT
cd "$W/proj" || exit 2
unset OMMD_SETTINGS_FILE OMD_SETTINGS_FILE OMMD_MANAGED_SETTINGS_FILE
SF="$W/home/.ommd/settings.json"
# om <args...>：stdout→$W/out，stderr→$W/err，回傳退出碼
om() { HOME="$W/home" timeout 30 "$BIN" "$@" </dev/null >"$W/out" 2>"$W/err"; }
canon() { jq -S . "$1" 2>/dev/null; }

# 取得內建預設（後續各條比對基準）
om auto-mode defaults; rc=$?
cp "$W/out" "$W/defaults.json"
if [ $rc -ne 0 ] || ! jq -e 'type=="object" and has("environment") and has("allow") and has("soft_deny") and has("hard_deny")' "$W/defaults.json" >/dev/null 2>&1; then
  echo "defaults 無法取得或結構不符（rc=$rc）："; head -20 "$W/out" "$W/err"
fi

# AC-067-01 使用者未設定任何 autoMode 時，config 輸出 JSON 與 defaults 等價
rm -f "$SF"
om auto-mode config; rc=$?
if [ $rc -eq 0 ] && jq -e . "$W/out" >/dev/null 2>&1 && [ "$(canon "$W/out")" = "$(canon "$W/defaults.json")" ] && [ -n "$(canon "$W/out")" ]; then
  # 再驗：設定檔存在但無 autoMode 區段
  echo '{"qaKeep":"sa067"}' >"$SF"
  om auto-mode config; rc2=$?
  if [ $rc2 -eq 0 ] && [ "$(canon "$W/out")" = "$(canon "$W/defaults.json")" ]; then
    ok AC-067-01 "無 autoMode（無設定檔／設定檔無區段）時 config == defaults（jq -S 比對，stdout 純 JSON）"
  else ng AC-067-01 "設定檔無 autoMode 區段時 config != defaults（rc=$rc2）"; head -20 "$W/out" "$W/err"; fi
else ng AC-067-01 "無設定檔時 config != defaults 或非 JSON（rc=$rc）"; head -20 "$W/out" "$W/err"; fi

# AC-067-02（REQ-067 現行版 93eed8937）：自訂 allow 為字串規則，整組取代預設 allow；其餘三類同 defaults；reset -y 後 config == defaults
R2='Deploy Staging: running ./deploy.sh staging is allowed'
jq -n --arg r "$R2" '{qaKeep:"sa067", autoMode:{allow:[$r]}}' >"$SF"
om auto-mode config; rc=$?; cp "$W/out" "$W/cfg-custom.json"
a2a=0
if [ $rc -eq 0 ] \
 && jq -e --arg r "$R2" '.allow == [$r]' "$W/cfg-custom.json" >/dev/null 2>&1 \
 && jq -e --slurpfile d "$W/defaults.json" '.environment==$d[0].environment and .soft_deny==$d[0].soft_deny and .hard_deny==$d[0].hard_deny' "$W/cfg-custom.json" >/dev/null 2>&1; then
  a2a=1
else echo "AC-067-02 自訂階段 config（rc=$rc）："; head -40 "$W/out" "$W/err"; fi
om auto-mode reset -y; rrc=$?; rmsg=$(cat "$W/out" "$W/err")
om auto-mode config; rc=$?
a2b=0
if [ $rrc -eq 0 ] && [ $rc -eq 0 ] && [ "$(canon "$W/out")" = "$(canon "$W/defaults.json")" ] \
 && jq -e 'has("autoMode")|not' "$SF" >/dev/null 2>&1 && jq -e '.qaKeep=="sa067"' "$SF" >/dev/null 2>&1; then
  a2b=1
else echo "AC-067-02 reset 階段（reset rc=$rrc，config rc=$rc）：$rmsg"; head -20 "$W/out" "$W/err"; cat "$SF"; fi
if [ $a2a = 1 ] && [ $a2b = 1 ]; then
  ok AC-067-02 "自訂 allow 字串規則整組取代預設 allow（config.allow==[\"$R2\"]）、其餘三類同 defaults；reset -y（rc=0）後 config == defaults，設定檔移除 autoMode、保留 qaKeep"
else ng AC-067-02 "自訂階段=$a2a reset 階段=$a2b"; fi

# AC-067-03（REQ-067 現行版，D-099）：defaults --label 對規則字串做不分大小寫的前綴比對；比對前去掉所有 **；前綴可跨冒號；
# 四鍵恆在、沒命中為 []、命中字串原樣輸出、exit 0。
# 註：--label 只存在於 `auto-mode defaults`，且只篩選內建預設（實測寫入使用者自訂規則不影響 defaults 輸出），無法以自訂規則當測試資料；
#     故分兩段：3a 照 REQ 原文案例（依賴預設規則內容）；3b 以部署版 defaults 實際規則字串推導 label，驗比對語意（不依賴內容、want 非空）。
# lbl_want <label>：依 REQ 語意由 defaults.json 推導預期輸出
lbl_want() { jq -c --arg l "$1" 'def k: gsub("\\*\\*";"")|ascii_downcase; ($l|k) as $p | with_entries(.value |= [.[]|select(type=="string" and (k|startswith($p)))])' "$W/defaults.json"; }
# lbl_check <label> <預期 JSON 或空（以 lbl_want 推導）>：回傳 0＝符合；結果附加到 $res3
lbl_check() { local lb=$1 want=${2:-}; [ -n "$want" ] || want=$(lbl_want "$lb")
  om auto-mode defaults --label "$lb"; local rc=$?; local got; got=$(jq -cS . "$W/out" 2>/dev/null); want=$(jq -cS . <<<"$want")
  local keys; keys=$(jq -c 'keys' "$W/out" 2>/dev/null)
  res3="$res3
    --label \"$lb\"：rc=$rc keys=$keys 預期=$want 實際=$(tr -d '\n' <<<"$got" | cut -c1-300)"
  [ $rc -eq 0 ] && [ "$keys" = '["allow","environment","hard_deny","soft_deny"]' ] && [ "$got" = "$want" ]; }
res3=""; a3a=1; a3b=1
# 3a REQ 原文案例
ORG=$(jq -c '[.environment[]?|select(type=="string" and startswith("**Organization**: None configured"))]' "$W/defaults.json")
SEC=$(jq -c '[.allow[]?|select(type=="string" and startswith("Security Discussion: 允許閱讀"))]' "$W/defaults.json")
echo "  defaults 內 REQ 案例規則：environment「**Organization**: None configured…」=$ORG；allow「Security Discussion: 允許閱讀…」=$SEC"
for lb in organization "**organization" ORGANIZATION; do
  lbl_check "$lb" "{\"environment\":$ORG,\"allow\":[],\"soft_deny\":[],\"hard_deny\":[]}" || a3a=0
done
[ "$ORG" = "[]" ] && a3a=0
# REQ-067 AC-067-03（732684d96）：前綴改中文；對照「禁止」四類皆空
lbl_check "security discussion: 允許閱讀" "{\"environment\":[],\"allow\":$SEC,\"soft_deny\":[],\"hard_deny\":[]}" || a3a=0
[ "$(jq length <<<"$SEC")" = 1 ] || a3a=0
lbl_check "security discussion: 禁止" '{"environment":[],"allow":[],"soft_deny":[],"hard_deny":[]}' || a3a=0
lbl_check zzz-none '{"environment":[],"allow":[],"soft_deny":[],"hard_deny":[]}' || a3a=0
# 3b 語意：每類第一條規則的前 3 個字元（原樣、全大寫）＋中段詞 git（前綴比對應為 []，子字串比對會誤命中）
for cat in environment allow soft_deny hard_deny; do
  pre=$(jq -r --arg c "$cat" '.[$c][0] // empty | gsub("\\*\\*";"") | .[0:3]' "$W/defaults.json")
  [ -n "$pre" ] || continue
  lbl_check "$pre" || a3b=0
  lbl_check "$(tr '[:lower:]' '[:upper:]' <<<"$pre")" || a3b=0
done
MID=git; [ "$(lbl_want "$MID" | jq '[.[]|length]|add')" = 0 ] || MID=zzz-none
lbl_check "$MID" || a3b=0
echo "  AC-067-03 明細：$res3"
if [ $a3a = 1 ] && [ $a3b = 1 ]; then
  ok AC-067-03 "REQ 原文案例（organization／**organization／ORGANIZATION／security discussion: 允許閱讀／對照禁止／zzz-none）與前綴語意（取自 defaults 的前綴、大寫、中段詞 $MID）皆符合"
else
  ng AC-067-03 "REQ 原文案例=$a3a（defaults 含 Organization 規則=$([ "$ORG" = "[]" ] && echo 否 || echo 是)、Security Discussion 規則=$(jq length <<<"$SEC") 條）、前綴語意=$a3b；待 D-099（前綴比對、去掉所有 **）部署後重驗"
fi

# AC-067-04 reset（無 -y）在非互動環境必須拒絕並提示需要確認，不得靜默刪除
cat >"$SF" <<'EOF'
{ "qaKeep": "sa067", "autoMode": { "allow": [ { "label": "bash:qa-custom", "tool": "bash", "pattern": "echo qa*" } ] } }
EOF
before=$(sha256sum "$SF" | cut -d' ' -f1)
om auto-mode reset; rc=$?; msg=$(cat "$W/out" "$W/err")
after=$(sha256sum "$SF" | cut -d' ' -f1)
# 另驗：stdin 為 pipe 餵 y（仍非 TTY）也不得刪除
HOME="$W/home" timeout 30 "$BIN" auto-mode reset < <(printf 'y\n') >"$W/out" 2>"$W/err"; rc2=$?
after2=$(sha256sum "$SF" | cut -d' ' -f1)
if [ $rc -ne 0 ] && [ "$before" = "$after" ] && [ "$before" = "$after2" ] && [ $rc2 -ne 0 ] && grep -Eq -- '-y|--yes|確認' <<<"$msg"; then
  ok AC-067-04 "無 -y 非互動 rc=$rc（pipe 餵 y rc=$rc2）、設定檔未變、訊息：$(head -1 <<<"$msg")"
else ng AC-067-04 "rc=$rc rc2=$rc2 檔案未變=$([ "$before" = "$after" ] && [ "$before" = "$after2" ] && echo y || echo n)；訊息：$msg"; fi

# AC-067-05 設定檔無 autoMode 區段時 reset -y 退出碼 0 且內容不變
printf '{\n  "qaKeep": "sa067",\n  "permissions": { "allow": ["Read"] }\n}\n' >"$SF"
before=$(sha256sum "$SF" | cut -d' ' -f1)
om auto-mode reset -y; rc=$?; msg=$(cat "$W/out" "$W/err")
after=$(sha256sum "$SF" | cut -d' ' -f1)
# 另驗：設定檔不存在時 reset -y 亦為 no-op（rc 0、不建檔）
rm -f "$SF"; om auto-mode reset -y; rc2=$?
if [ $rc -eq 0 ] && [ "$before" = "$after" ] && [ $rc2 -eq 0 ] && [ ! -e "$SF" ] && [ -z "$(find "$W/home" -type f)" ]; then
  ok AC-067-05 "無 autoMode 區段 reset -y rc=0、sha256 不變；無設定檔 rc=0 未建檔；訊息：$(head -1 <<<"$msg")"
else ng AC-067-05 "rc=$rc 內容不變=$([ "$before" = "$after" ] && echo y || echo n) 無檔 rc=$rc2；訊息：$msg"; ls -A "$W/home"; fi

exit $fail
