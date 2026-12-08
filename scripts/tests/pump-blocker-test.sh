#!/usr/bin/env bash
# pump-blocker-test.sh — 推進器規則 3e（閒置的出版阻斷修正單 → 催 lead／triage 搶佔 swe 名額）沙盒測試
#
# 用法：
#   bash scripts/tests/pump-blocker-test.sh                 # 測本 repo 工作樹的 scripts/
#   SRC=<repo 根> bash scripts/tests/pump-blocker-test.sh   # 測別的 checkout 的 scripts/（只讀；變異測試用）
#   E2E_KEEP=1 …                                            # 保留暫存目錄
# 隔離（共用框架 scripts/tests/lib-e2e.sh）：假 repo＋假 HOME；lib-roles.sh 複製進假 repo 並改指向假 repo；
#   可設定回應的假 herdr（tab／pane list、agent get 讀 $FH 檔案），agent prompt 只記到 $E_LOG/herdr.log，不連真 herdr。
#   pump.sh 沒有 dry 模式（smoke-test S0 規定）→ 規則本體在 lib-roles.sh blocker_idle_nudge，這裡直接呼叫它；pump.sh 只驗接線。
# 契約：最後一行 `E2E PASS <n>` 或 `E2E FAIL <失敗數>/<總數>`；exit 0／1；ABORT exit 2。
set -u
SCRIPT_DIR=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=scripts/tests/lib-e2e.sh
. "$SCRIPT_DIR/lib-e2e.sh"
[ $# -eq 0 ] || { echo "用法：bash scripts/tests/pump-blocker-test.sh（不接受參數）" >&2; exit 2; }
e2e_init ommd-pumpblk-e2e

# ── 可設定回應的假 herdr（同 smoke-test.sh）─────────────────────────────
FH=$E/fh; mkdir -p "$FH/agent"
mv "$E/bin/herdr" "$E/bin/herdr.base"
cat > "$E/bin/herdr" <<'EOF'
#!/usr/bin/env bash
log=${E_LOG:?}; d=${FH:?}
k() { printf '%s' "${1//[^A-Za-z0-9]/_}"; }
case "${1:-} ${2:-}" in
  "tab list")   [ -f "$d/tabs.json" ]  && { printf '%s\n' "herdr $*" >> "$log/herdr.log"; cat "$d/tabs.json"; exit 0; } ;;
  "pane list")  [ -f "$d/panes.json" ] && { printf '%s\n' "herdr $*" >> "$log/herdr.log"; cat "$d/panes.json"; exit 0; } ;;
  "agent get")  f=$d/agent/$(k "${3:-}");  [ -f "$f" ] && { printf '%s\n' "herdr $*" >> "$log/herdr.log"; cat "$f"; exit 0; } ;;
  "agent read") printf '%s\n' "herdr $*" >> "$log/herdr.log"; exit 0 ;;
esac
exec "$(dirname "$0")/herdr.base" "$@"
EOF
chmod +x "$E/bin/herdr"; export FH
fk() { printf '%s' "${1//[^A-Za-z0-9]/_}"; }
agent_st() { printf '{"result":{"agent":{"agent":"claude","agent_status":"%s"}}}\n' "$2" > "$FH/agent/$(fk "$1")"; }   # <pane> <status>
tabs() {   # <label…>：寫 tabs.json／panes.json（常駐角色＋給定的 swe tab）
  local l i=0 t="" p=""
  for l in lead triage pm platform "$@"; do i=$((i+1)); t+="{\"tab_id\":\"t$i\",\"label\":\"$l\"},"; p+="{\"pane_id\":\"wD:x$i\",\"tab_id\":\"t$i\"},"; done
  printf '{"result":{"tabs":[%s]}}\n' "${t%,}" > "$FH/tabs.json"; printf '{"result":{"panes":[%s]}}\n' "${p%,}" > "$FH/panes.json"; }
hlog_n() { wc -l < "$E_LOG/herdr.log" 2>/dev/null || echo 0; }
prompts_since() { tail -n +"$(( $1 + 1 ))" "$E_LOG/herdr.log" 2>/dev/null | grep '^herdr agent prompt '; }
u() { local rc; OUT=$(cd "$R" && bash -c '. scripts/lib-roles.sh || exit 99; '"$1" 2>&1); rc=$?; return $rc; }
# swe <label> <TaskID> <commits> [handoff 額外內文]：派工單＋worktree（commits 個 commit；0＝dev 階段）
swe() { local l=$1 id=$2 n=$3 wt=$R-wt/$2-$1 i
  printf '**Task ID:** %s\n**From:** lead\n**To:** %s\n%s\n' "$id" "$l" "${4:-}" > "$R/handoff/$id-$l.md"
  g worktree add -q -b "$id-$l" "$wt" main
  for ((i=1; i<=n; i++)); do echo "$i" > "$wt/oh-my-moda/crates/oh-my-moda-cli/src/$(echo "$id" | tr 'A-Z-' 'a-z_')_$i.rs"; git -C "$wt" add -A; git -C "$wt" commit -q -m "$id: c$i"; done; }
# ticket <TaskID> <分鐘前> [額外內文]：出版阻斷修正單（To: swe-N、From: triage、引用 RELEASE-fail 單）
ticket() { printf '**Task ID:** %s\n**From:** triage (wD:pF8)\n**To:** swe-N\n**Assignee:** swe-N (to be assigned by triage)\n**Background:** v0.9.0-rc.1 publication is blocked（RELEASE-fail-v0.9.0-rc.1-triage.md）。\n%s\n' "$1" "${3:-}" > "$R/handoff/$1.md"
  touch -d "-$2 minutes" "$R/handoff/$1.md"; }
scan() { u 'blocker_idle_scan | cut -f1,4 | paste -sd" "'; }
nudge() { u 'blocker_idle_nudge'; }
STF() { echo "$R/docs/coordination/.pump/blkidle-$1"; }
backlog() { { echo '| ID | Source | Item | Status | Priority | Work Stream | Notes |'; echo '|----|--------|------|--------|----------|-------------|-------|'
  echo '| ZT-901 | sa | t901 | In Progress | High | lead | |'; echo '| ZT-902 | sa | t902 | In Progress | Low | lead | |'
  echo '| ZT-903 | sa | t903 | In Progress | Low | lead | |'; echo '| ZT-904 | sa | t904 | In Progress | Medium | lead | |'
  echo '| ZT-905 | sa | t905 | Done | Low | lead | |'; } > "$R/oh-my-moda/docs/requirements/backlog.md"; }
base() { fresh "$1"; backlog; g add -A; g commit -q -m backlog; agent_st wD:pT idle; agent_st wD:pF8 idle; agent_st wD:p12 idle; tabs; }

########################################################################
echo "== B0 靜態：語法與 pump.sh 接線"
for s in pump.sh lib-roles.sh; do OUT=$(bash -n "$SRC/scripts/$s" 2>&1); chk "B0 bash -n $s" eq "$OUT" ""; done
OUT=$(grep -n 'blocker_idle_nudge\|push "lead-spawn"' "$SRC/scripts/pump.sh")
chk "B0 pump.sh 呼叫 blocker_idle_nudge，且在規則 3 lead-spawn 之前"  bash -c 'a=$(grep -n "blocker_idle_nudge" "$1" | head -1 | cut -d: -f1); b=$(grep -n "push \"lead-spawn\"" "$1" | head -1 | cut -d: -f1); [ -n "$a" ] && [ -n "$b" ] && [ "$a" -lt "$b" ]' _ "$SRC/scripts/pump.sh"
chk "B0 pump.sh 把規則 3e 送出的 pane 記入 PUSHED"  out_has 'PUSHED[$p]=1; done < <(blocker_idle_nudge'

########################################################################
echo "== B1 閒置判斷（建立時間、已有 swe、已結）"
base b1
ticket FIX-ZT-A 10
scan; chk "B1 建立 10 分鐘（< 15）→ 不算閒置"  eq "$OUT" ""
touch -d '-20 minutes' "$R/handoff/FIX-ZT-A.md"
scan; chk "B1 建立 20 分鐘、沒有 swe → 閒置（triage 相關＝1）"  eq "$OUT" "FIX-ZT-A	1"
# 一般派工單（沒有出版阻斷字樣）不算
printf '**Task ID:** ZT-950\n**From:** lead\n**To:** swe-N\n一般任務\n' > "$R/handoff/ZT-950.md"; touch -d '-60 minutes' "$R/handoff/ZT-950.md"
scan; chk "B1 一般派工單（無出版阻斷引用）不列入"        eq "$OUT" "FIX-ZT-A	1"
# 派給 triage 的出版阻斷單本身（*-triage.md）不列入（由規則 3d 處理）
printf '**Task ID:** RELEASE-fail-v0.9.0-rc.1\n**To:** triage\n出版阻斷\n## Reply\n' > "$R/handoff/RELEASE-fail-v0.9.0-rc.1-triage.md"; touch -d '-60 minutes' "$R/handoff/RELEASE-fail-v0.9.0-rc.1-triage.md"
scan; chk "B1 RELEASE-fail-*-triage.md 本身不列入"        eq "$OUT" "FIX-ZT-A	1"
# 出版阻斷單 Reply 區列出的派工單：沒有出版阻斷字樣也列入
printf '**Task ID:** ZT-960\n**From:** lead\n**To:** swe-N\n修 loop\n' > "$R/handoff/ZT-960-fix.md"; touch -d '-30 minutes' "$R/handoff/ZT-960-fix.md"
printf '\n**派工：** %s\n' "$R/handoff/ZT-960-fix.md" >> "$R/handoff/RELEASE-fail-v0.9.0-rc.1-triage.md"
scan; chk "B1 出版阻斷單 Reply 列出的派工單列入（無字樣）"  eq "$OUT" "FIX-ZT-A	1 ZT-960	1"
rm -f "$R/handoff/ZT-960-fix.md"
# swe-ommd 試跑單與 swe-ommd tab 不算「有 swe 在做」
cp "$R/handoff/FIX-ZT-A.md" "$R/handoff/FIX-ZT-A-swe-ommd.md"; tabs swe-ommd
scan; chk "B1 swe-ommd 試跑（*-swe-ommd.md＋swe-ommd tab）不算有人在做"  eq "$OUT" "FIX-ZT-A	1"
# 有 swe-N 的派工單指向該 Task ID → 不閒置
swe swe-21 FIX-ZT-A 0; tabs swe-ommd swe-21
scan; chk "B1 swe-21 派工單 Task ID＝FIX-ZT-A → 不閒置"   eq "$OUT" ""
tabs swe-ommd
scan; chk "B1 swe-21 tab 關掉（有派工單但沒有 tab）→ 又算閒置"  eq "$OUT" "FIX-ZT-A	1"
# 單的 To 直接改成 swe-<數字>，且該 tab 存在 → 不閒置
ticket FIX-ZT-B 30; sed -i 's/^\*\*To:\*\* swe-N/**To:** swe-22/' "$R/handoff/FIX-ZT-B.md"; tabs swe-22
printf '**Task ID:** ZT-904\n**To:** swe-22\n' > "$R/handoff/ZT-904-swe-22.md"
scan; chk "B1 單的 To: swe-22 且 swe-22 tab 存在 → FIX-ZT-B 不閒置"  bash -c '! grep -q FIX-ZT-B <<<"$1"' _ "$OUT"
rm -f "$R/handoff/FIX-ZT-B.md" "$R/handoff/ZT-904-swe-22.md"; tabs
# 已結：合併單、Reply 作廢、main 已有程式碼 commit、候選版已出版、原出版阻斷單判不需修、backlog Done
for c in merge reply landed rctag root bdone; do
  ticket FIX-ZT-C 30
  case $c in
    merge)  echo x > "$R/handoff/FIX-ZT-C-merge-platform.md" ;;
    reply)  printf '## Reply\n**作廢：** 已由其他修正涵蓋\n' >> "$R/handoff/FIX-ZT-C.md" ;;
    landed) echo 1 > "$R/oh-my-moda/crates/oh-my-moda-cli/src/zt_c.rs"; g add -A; g commit -q -m "FIX-ZT-C: fix" ;;
    rctag)  sed -i 's/v0.9.0-rc.1/v0.1.3-rc.9/g' "$R/handoff/FIX-ZT-C.md"; g tag v0.1.3-rc.9 ;;
    root)   sed -i 's/RELEASE-fail-v0.9.0-rc.1-triage.md/RELEASE-fail-v0.8.0-rc.2-triage.md/; s/v0.9.0-rc.1 publication/publication/' "$R/handoff/FIX-ZT-C.md"
            printf '**To:** triage\n## Reply\n**不需修：** 已在 main 通過\n' > "$R/handoff/RELEASE-fail-v0.8.0-rc.2-triage.md" ;;
    bdone)  sed -i 's/^\*\*Task ID:\*\* FIX-ZT-C/**Task ID:** ZT-905/' "$R/handoff/FIX-ZT-C.md" ;;
  esac
  scan; chk "B1 已結（$c）→ 不列入"  bash -c '! grep -qP "FIX-ZT-C|ZT-905" <<<"$1"' _ "$OUT"
  rm -f "$R/handoff/FIX-ZT-C"*.md "$R/handoff/RELEASE-fail-v0.8.0-rc.2-triage.md"
done
ticket FIX-ZT-D 30 '也提到 v0.1.3-rc.9（已出版）'
scan; chk "B1 提到的候選版只有部分已出版 → 仍閒置"       bash -c 'grep -q FIX-ZT-D <<<"$1"' _ "$OUT"
rm -f "$R/handoff/FIX-ZT-D.md"
# 建立時間：git 首次 commit 時間比 mtime 早 → 以 git 為準（改單不重置閒置時間）
ticket FIX-ZT-E 1; g add handoff/FIX-ZT-E.md; GIT_COMMITTER_DATE="$(date -d '-40 minutes' -R)" g commit -q -m "handoff" -- handoff/FIX-ZT-E.md; touch "$R/handoff/FIX-ZT-E.md"
u 'blocker_idle_scan | grep "^FIX-ZT-E" | cut -f3'
chk "B1 git 首次 commit 40 分鐘前、mtime 剛改 → 閒置秒數以 git 為準（≥ 2300）"  bash -c '[[ $1 =~ ^[0-9]+$ ]] && [ "$1" -ge 2300 ]' _ "$OUT"

########################################################################
echo "== B2 名額與建議搶佔對象"
base b2
ticket FIX-ZT-A 20
swe swe-11 ZT-901 1; swe swe-12 ZT-902 3; swe swe-13 ZT-903 1; tabs swe-11 swe-12 swe-13
u 'swe_slots "" | cut -f1-7 | paste -sd";"'
chk "B2 swe_slots：label／stage／Task ID／優先序／rank／commits／blocker"  eq "$OUT" "swe-11	handoff	ZT-901	High	3	1	0;swe-12	handoff	ZT-902	Low	1	3	0;swe-13	handoff	ZT-903	Low	1	1	0"
u 'swe_slots "" | preempt_pick | cut -f1'
chk "B2 同為 Low：取 commit 最少的 swe-13（不選 High 的 swe-11）"  eq "$OUT" swe-13
h0=$(hlog_n); nudge; P=$(prompts_since "$h0")
chk "B2 送出 lead（wD:pT）與 triage（wD:pF8）"            bash -c 'grep -q "^herdr agent prompt wD:pT 推進器【出版阻斷單閒置】" <<<"$1" && grep -q "^herdr agent prompt wD:pF8 推進器【出版阻斷單閒置】" <<<"$1"' _ "$P"
OUT=$P
chk "B2 訊息含單路徑、閒置分鐘、名額 3/3"                 bash -c 'grep -qF "$2/handoff/FIX-ZT-A.md（Task ID FIX-ZT-A）建立已 20 分鐘" <<<"$1" && grep -qF "swe 名額 3/3" <<<"$1"' _ "$P" "$R"
chk "B2 訊息列出各 swe 的 Task ID 與優先序"               bash -c 'grep -qF "swe-11 ZT-901（handoff，優先序 High，1 commits）" <<<"$1" && grep -qF "swe-12 ZT-902（handoff，優先序 Low，3 commits）" <<<"$1"' _ "$P"
chk "B2 訊息建議搶佔 swe-13 並引用 roles.md 規則與步驟"   bash -c 'grep -qF "建議對象（" <<<"$1" && grep -qF "：swe-13（ZT-903，優先序 Low，1 commits）" <<<"$1" && grep -qF "「出版阻斷單搶佔 swe 名額」" <<<"$1" && grep -qF "backup/ZT-903/" <<<"$1" && grep -qF "被出版阻斷 FIX-ZT-A 搶佔" <<<"$1"' _ "$P"
chk "B2 不自動搶佔：沒有 tab close、backlog 未改"          bash -c '! grep -q "^herdr tab close" "$1/herdr.log" && [ -z "$(git -C "$2" status --porcelain -- oh-my-moda/docs/requirements/backlog.md)" ]' _ "$E_LOG" "$R"
chk "B2 狀態檔記 1 次"                                    eq "$(cat "$(STF FIX-ZT-A)" 2>/dev/null)" 1
# swe-13 改做出版阻斷單 → 不可被搶佔，改選 swe-12
printf '**Task ID:** ZT-903\n**To:** swe-13\n修 RELEASE-fail-v0.9.0-rc.1-triage.md 的測試（出版阻斷）\n' > "$R/handoff/ZT-903-swe-13.md"
u 'swe_slots "" | preempt_pick | cut -f1'
chk "B2 出版阻斷 swe（swe-13）不被選 → swe-12"           eq "$OUT" swe-12
# swe-12 已交合併單（wait）→ 不可搶佔 → 只剩 High 的 swe-11
echo "x" > "$R/handoff/ZT-902-merge-platform.md"; touch -d '+1 minute' "$R/handoff/ZT-902-merge-platform.md"
u 'swe_slots "" | preempt_pick | cut -f1'
chk "B2 已交合併單的 swe（wait）不被選 → swe-11"          eq "$OUT" swe-11
# 全部不可搶佔 → 訊息說明無可搶佔對象
printf '**Task ID:** ZT-901\n**To:** swe-11\n出版阻斷\n' > "$R/handoff/ZT-901-swe-11.md"
u 'blocker_idle_msg FIX-ZT-A x 1200 "$(swe_slots "")"'
chk "B2 無可搶佔對象 → 訊息說明（不給建議對象）"          bash -c 'grep -qF "沒有可搶佔的一般任務 swe" <<<"$1" && ! grep -qF "建議對象" <<<"$1"' _ "$OUT"
# swe-fix-start.sh 的修正單（ID＝分支名 ZT-904-swe-99，worktree 名＝ID）：優先序取原任務、commit 數取該 worktree
g worktree add -q -b ZT-904-swe-99 "$R-wt/ZT-904-swe-99" main; echo 1 > "$R-wt/ZT-904-swe-99/oh-my-moda/crates/oh-my-moda-cli/src/zt_904.rs"
git -C "$R-wt/ZT-904-swe-99" add -A; git -C "$R-wt/ZT-904-swe-99" commit -q -m "ZT-904: fix"
u 'echo "$(backlog_prio ZT-904-swe-99)|$(backlog_prio ZT-904)|$(backlog_prio ZT-999)|$(swe_wt swe-14 ZT-904-swe-99)"'
chk "B2 修正單 ID：backlog_prio 退回原任務（Medium）、worktree 名＝ID 找得到"  eq "$OUT" "Medium|Medium||$R-wt/ZT-904-swe-99"
# 名額未滿
tabs swe-11 swe-12
u 'blocker_idle_msg FIX-ZT-A x 1200 "$(swe_slots "")"'
chk "B2 名額 2/3 → 「名額有空，請立即派工」、不給建議對象"  bash -c 'grep -qF "swe 名額 2/3" <<<"$1" && grep -qF "名額有空，請立即派工" <<<"$1" && ! grep -qF "建議對象" <<<"$1"' _ "$OUT"

########################################################################
echo "== B3 節流、忙碌、升級、清除"
base b3
ticket FIX-ZT-A 20
h0=$(hlog_n); nudge; n1=$(prompts_since "$h0" | grep -c 'wD:pT')
chk "B3 第 1 次：催 lead"                                 eq "$n1" 1
h0=$(hlog_n); nudge
chk "B3 30 分鐘內再跑 → 不再催"                           eq "$(prompts_since "$h0" | wc -l)" 0
touch -d '-31 minutes' "$(STF FIX-ZT-A)"; h0=$(hlog_n); nudge
chk "B3 超過 30 分鐘 → 再催，次數 2"                      bash -c '[ "$(grep -c "wD:pT" <<<"$1")" = 1 ] && [ "$2" = 2 ]' _ "$(prompts_since "$h0")" "$(cat "$(STF FIX-ZT-A)")"
# lead／triage 忙碌 → 不送、不計次
agent_st wD:pT working; agent_st wD:pF8 working; touch -d '-31 minutes' "$(STF FIX-ZT-A)"; h0=$(hlog_n); nudge
chk "B3 lead／triage 忙碌 → 不送、次數不變"               bash -c '[ -z "$1" ] && [ "$2" = 2 ]' _ "$(prompts_since "$h0")" "$(cat "$(STF FIX-ZT-A)")"
agent_st wD:pT idle; agent_st wD:pF8 idle
# 已推過的 pane（本輪其他規則已推）不重複推
h0=$(hlog_n); u 'blocker_idle_nudge "wD:pT wD:pF8"'
chk "B3 參數列出的 pane（同輪已推）略過"                  eq "$(prompts_since "$h0" | wc -l)" 0
# 連續 3 次後 → 升級 coordinator
echo 3 > "$(STF FIX-ZT-A)"; touch -d '-31 minutes' "$(STF FIX-ZT-A)"; h0=$(hlog_n); nudge; P=$(prompts_since "$h0")
OUT=$P
chk "B3 已催 3 次仍閒置 → 【上報使用者】送 coordinator（wD:p12），附閒置時間"  bash -c 'grep -qP "^herdr agent prompt wD:p12 【上報使用者】.*已閒置 20 分鐘，已催 lead／triage 3 次" <<<"$1"' _ "$P"
touch -d '-31 minutes' "$(STF FIX-ZT-A)"; h0=$(hlog_n); nudge
chk "B3 升級只送一次"                                     bash -c '! grep -q "wD:p12" <<<"$1"' _ "$(prompts_since "$h0")"
# 次數未滿 3 但閒置超過 BLOCKER_ESCALATE_AFTER（lead 一直忙）→ 也升級
ticket FIX-ZT-F 120; agent_st wD:pT working; agent_st wD:pF8 working; h0=$(hlog_n); nudge
chk "B3 閒置 120 分鐘、0 次（lead 忙）→ 依時間升級"       bash -c 'grep -qP "^herdr agent prompt wD:p12 【上報使用者】.*FIX-ZT-F.*已閒置 120 分鐘" <<<"$1"' _ "$(prompts_since "$h0")"
agent_st wD:pT idle; agent_st wD:pF8 idle
# 單不再閒置（交了合併單）→ 狀態清除
echo x > "$R/handoff/FIX-ZT-A-merge-platform.md"; nudge
chk "B3 單已結 → 狀態檔（含 .esc）清除"                   bash -c '[ ! -e "$1" ] && [ ! -e "$1.esc" ]' _ "$(STF FIX-ZT-A)"

########################################################################
e2e_safe_end
e2e_finish
