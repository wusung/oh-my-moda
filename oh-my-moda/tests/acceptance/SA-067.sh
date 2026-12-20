#!/usr/bin/env bash
# 驗收腳本 SA-067（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-067-auto-mode-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 隔離：所有 ommd 呼叫在 $SB/.qa-sa067/proj 執行，HOME 指向 $SB/.qa-sa067/home（空），
# 使用者設定檔＝proj/.claude/settings.json（ommd 的 writable_settings_path 第 2 順位，cwd 無 ommd.json 時即此檔）。
# 不碰真實 ~/.claude/、~/.ommd/；不讀不印金鑰。結束時刪除 .qa-sa067。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }

W="$SB/.qa-sa067"; rm -rf "$W"; mkdir -p "$W/home" "$W/proj/.claude"
trap 'rm -rf "$W"' EXIT
cd "$W/proj" || exit 2
unset OMMD_SETTINGS_FILE OMD_SETTINGS_FILE OMMD_MANAGED_SETTINGS_FILE
SF="$W/proj/.claude/settings.json"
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

# AC-067-02 自訂 allow 後 config 該欄為自訂值、其餘為預設；reset -y 後 config 完全等同 defaults
cat >"$SF" <<'EOF'
{
  "qaKeep": "sa067",
  "autoMode": {
    "allow": [ { "label": "bash:qa-custom", "description": "QA 自訂", "tool": "bash", "pattern": "echo qa*" } ]
  }
}
EOF
om auto-mode config; rc=$?; cp "$W/out" "$W/cfg-custom.json"
a2a=0
if [ $rc -eq 0 ] \
 && jq -e '.allow == [{"label":"bash:qa-custom","description":"QA 自訂","tool":"bash","pattern":"echo qa*"}]' "$W/cfg-custom.json" >/dev/null 2>&1 \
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
  ok AC-067-02 "自訂 allow 生效、其餘三類為預設；reset -y（rc=0）後 config == defaults，設定檔移除 autoMode、保留 qaKeep"
else ng AC-067-02 "自訂階段=$a2a reset 階段=$a2b"; fi

# AC-067-03 defaults --label "bash" 僅輸出規則字串以 bash 開頭（去掉 **、不分大小寫）的規則
# D-044 起四類皆為規則字串陣列（無 label 欄位）；前綴語意依 REQ-067 AC-067-03（D-099）
want=$(jq -c '[.[]?[]?|strings|select(gsub("\\*\\*";"")|ascii_downcase|startswith("bash"))]|sort' "$W/defaults.json")
res=""
for lb in bash BASH Bash; do
  om auto-mode defaults --label "$lb"; rc=$?
  got=$(jq -c '[.[]?[]?]|sort' "$W/out" 2>/dev/null)
  bad=$(jq -c '[.[]?[]?|select((type!="string") or (gsub("\\*\\*";"")|ascii_downcase|startswith("bash")|not))]' "$W/out" 2>/dev/null)
  res="$res $lb:rc=$rc,got=$got,bad=$bad"
  if [ $rc -ne 0 ] || [ "$got" != "$want" ] || [ "$bad" != "[]" ] || [ "$want" = "[]" ]; then a3=0; break; else a3=1; fi
done
[ "${a3:-0}" = 1 ] && ok AC-067-03 "--label bash/BASH/Bash 皆僅輸出 $want，無其他前綴規則" \
  || { ng AC-067-03 "預期 $want；實際$res"; head -20 "$W/out" "$W/err"; }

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
if [ $rc -eq 0 ] && [ "$before" = "$after" ] && [ $rc2 -eq 0 ] && [ ! -e "$SF" ] && [ -z "$(ls -A "$W/home")" ]; then
  ok AC-067-05 "無 autoMode 區段 reset -y rc=0、sha256 不變；無設定檔 rc=0 未建檔；訊息：$(head -1 <<<"$msg")"
else ng AC-067-05 "rc=$rc 內容不變=$([ "$before" = "$after" ] && echo y || echo n) 無檔 rc=$rc2；訊息：$msg"; ls -A "$W/home"; fi

exit $fail
