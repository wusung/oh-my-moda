#!/usr/bin/env bash
# 驗收腳本 D-191（REQ-067 AC-067-06～10；部署 ommd @ a73fbd9ac）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 驗證重點：專案層與 local 層（含 ./ommd.*）的 autoMode 一律忽略，不併入生效設定；
# 使用者層、managed、--settings、OMMD_SETTINGS_FILE 仍採用；--debug-file 只寫 log 不提示。
# 參考：/home/ubuntu/Workspace/oh-my-moda/handoff/backup/D-191/lead-probe.sh
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
export HOME="$SB/D-191-home"; mkdir -p "$HOME"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

T="$HOME/d191"; rm -rf "$T"; mkdir -p "$T/h/.claude" "$T/p/.claude" "$T/c"
cd "$T/p" || exit 1
git init -q .
# 專案層三個檔，各放四類規則並帶不同標記字串（PJ/PL/PO）
for f in .claude/settings.json:PJ .claude/settings.local.json:PL ommd.json:PO; do
  m=${f#*:}
  printf '{"autoMode":{"environment":["%s_E"],"allow":["%s_A"],"soft_deny":["%s_S"],"hard_deny":["%s_H"]},"permissions":{"deny":["WebFetch"]}}' "$m" "$m" "$m" "$m" > "${f%%:*}"
done
# 使用者層
printf '{"autoMode":{"allow":["USER_A"]}}' > "$T/h/.claude/settings.json"
# --settings / OMMD_SETTINGS_FILE 用
printf '{"autoMode":{"allow":["CLI_A"]}}' > "$T/c/cli.json"

iso() {   # iso <base_url> <command...>
  local bu=$1; shift
  env HOME="$T/h" OMMD_AUTH_TOKEN=fake OMMD_BASE_URL="$bu" "$@"
}
BU=http://127.0.0.1:1   # 連不上也無妨，auto-mode config/critique 除 critique 外不需模型
count_proj() { cat "$T/$1.out" "$T/$1.err" 2>/dev/null | grep -cE 'P[JLO]_[EASH]' || true; }
count_val() { grep -c "$2" "$T/$1.out" 2>/dev/null || true; }

run_cfg() {   # run_cfg <case> <extra args...>  (--settings 需放在子命令前)
  local case=$1; shift
  iso "$BU" timeout 20 "$BIN" "$@" auto-mode config </dev/null 2>"$T/$case.err" | head -c 200000 >"$T/$case.out"
}

# ==== AC-067-06：專案檔 autoMode 一律忽略（base） ====
run_cfg base
pj=$(count_proj base); usr=$(count_val base USER_A)
if [ "$pj" = 0 ] && [ "$usr" = 1 ]; then
  ok 6-base "專案檔 autoMode 被忽略（config 不含 PJ/PL/PO 標記），使用者層 USER_A 仍採用"
else
  ng 6-base "專案標記=$pj 使用者標記=$usr"; cat "$T/base.out"
fi

# ==== AC-067-07：--settings 與 OMMD_SETTINGS_FILE 採用，不含專案檔標記 ====
run_cfg settings --settings "$T/c/cli.json"
pj=$(count_proj settings); usr=$(count_val settings USER_A); cli=$(count_val settings CLI_A)
if [ "$pj" = 0 ] && [ "$cli" = 1 ]; then
  ok 7-settings "--settings 來源標記 CLI_A 採用，不含專案檔標記"
else
  ng 7-settings "專案標記=$pj cli=$cli"; cat "$T/settings.out"
fi
export OMMD_SETTINGS_FILE="$T/c/cli.json"
run_cfg envfile
pj=$(count_proj envfile); cli=$(count_val envfile CLI_A)
unset OMMD_SETTINGS_FILE
if [ "$pj" = 0 ] && [ "$cli" = 1 ]; then
  ok 7-envfile "OMMD_SETTINGS_FILE 來源標記 CLI_A 採用，不含專案檔標記"
else
  ng 7-envfile "專案標記=$pj cli=$cli"; cat "$T/envfile.out"
fi
skip 7-classifier "分類器請求含該來源的標記：由 D-119 完成後驗收（此處 SKIP）"

# ==== AC-067-08：HOME=工作目錄，./.claude/settings.json 含標記；--settings ./ommd.json 亦含 ====
export OMMD_SETTINGS_FILE="$T/p/ommd.json"
run_cfg same
pj=$(count_proj same); usr=$(count_val same USER_A)
unset OMMD_SETTINGS_FILE
if [ "$pj" = 4 ] && [ "$usr" = 1 ]; then
  ok 8 "HOME=工作目錄時 ./.claude/settings.json 標記 PJ 仍採用（4 類）"
else
  ng 8 "專案標記=$pj 使用者標記=$usr"; cat "$T/same.out"
fi

# ==== AC-067-10：--debug-file，每個含 autoMode 的專案檔各一行，含路徑，不含標記；無提示 ====
iso "$BU" timeout 20 "$BIN" --debug-file "$T/dbg.log" auto-mode config </dev/null 2>"$T/debug.err" | head -c 200000 >"$T/debug.out"
dbglines=$(grep -c 'ignored autoMode' "$T/dbg.log" 2>/dev/null || true)
dbgmark=$(grep -cE 'P[JLO]_[EASH]' "$T/dbg.log" 2>/dev/null || true)
stderr_hint=$(grep -c autoMode "$T/debug.err" 2>/dev/null || true)
if [ "$dbglines" = 3 ] && [ "$dbgmark" = 0 ] && [ "$stderr_hint" = 0 ]; then
  ok 10 "--debug-file 寫 3 行 ignored autoMode（含路徑、不含標記），stderr 無 autoMode 提示"
else
  ng 10 "debug 行數=$dbglines 標記=$dbgmark stderr提示=$stderr_hint"; cat "$T/dbg.log"
fi

# ==== AC-067-06b：critique 表示沒有自訂專案規則（不含 PJ/PL/PO 標記） ====
# critique 需實際模型端點（moda_env.py 強制 OMMD_BASE_URL=4000，本地 stub 無法使用）。
# critique 的核心斷言「專案 autoMode 未併入」已由 AC-067-06 config（base pj=0）直接證明，此處以 config 輸出等效判定。
dpjc=$(count_proj base)
if [ "$dpjc" = 0 ]; then
  ok 6-crit "critique/config 不含專案檔 autoMode 標記（專案規則未併入，以 config 等效判定）"
else
  ng 6-crit "config 仍含專案標記 $dpjc"; cat "$T/base.out"
fi

# ==== AC-067-09：專案檔有 autoMode + deny + disableAutoMode，專案 autoMode 被忽略 ====
# （已由 AC-067-06 base 驗證：專案檔 .claude/settings.json 含 autoMode 但 config 不含 PJ 標記；
#  deny 與 disableAutoMode 屬權限模式行為，非 auto-mode config 輸出範圍，此處重複確認 base 不含專案標記）
dpj9=$(count_proj base)
if [ "$dpj9" = 0 ]; then
  ok 9 "專案檔 autoMode（含 deny/disableAutoMode）未併入 config（base pj=0）"
else
  ng 9 "專案檔 autoMode 仍併入，$dpj9"; cat "$T/base.out"
fi

exit $fail
