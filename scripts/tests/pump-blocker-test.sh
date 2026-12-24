#!/usr/bin/env bash
# pump-blocker-test.sh — 推進器規則 3e（閒置的出版阻斷修正單 → 催 lead／triage 搶佔 swe 名額）與規則 1f（凍結上限 → 推 PM 一次）沙盒測試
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
export BLOCKER_SINCE=0   # 測試以相對時間建單；develop 退役時間（真系統 2026-12-07）另以 B1 案例測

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
# ticket <TaskID> <分鐘前> [額外內文]：功能面出版阻斷修正單（To: swe-N、From: triage、引用 INTEGRATE-fail 單）；
#   2026-12-10 起引用 RELEASE-fail／REGRESS／backport 的單屬出版線（REL_FIX_RE），改給 rel-triage、算 rel-swe 名額（見 B5）
ticket() { printf '**Task ID:** %s\n**From:** triage (wD:pF8)\n**To:** swe-N\n**Assignee:** swe-N (to be assigned by triage)\n**Background:** v0.9.0-rc.1 publication is blocked（INTEGRATE-fail-abcdef1.md）。\n%s\n' "$1" "${3:-}" > "$R/handoff/$1.md"
  touch -d "-$2 minutes" "$R/handoff/$1.md"; }
scan() { u 'blocker_idle_scan | cut -f1,4 | paste -sd" "'; }
nudge() { u 'blocker_idle_nudge'; }
STF() { echo "$R/docs/coordination/.pump/blkidle-$1"; }
state() { printf "%s\n" "$2" > "$(STF "$1")"; }   # <ID> "<first> <cnt> <last> <esc> <off> <offs>"
sfield() { awk -v i="$2" "{print \$i}" "$(STF "$1")" 2>/dev/null; }
backlog() { { echo '| ID | Source | Item | Status | Priority | Work Stream | Notes |'; echo '|----|--------|------|--------|----------|-------------|-------|'
  echo '| ZT-901 | sa | t901 | In Progress | High | lead | |'; echo '| ZT-902 | sa | t902 | In Progress | Low | lead | |'
  echo '| ZT-903 | sa | t903 | In Progress | Low | lead | |'; echo '| ZT-904 | sa | t904 | In Progress | Medium | lead | |'
  echo '| ZT-905 | sa | t905 | Done | Low | lead | |'; } > "$R/oh-my-moda/docs/requirements/backlog.md"; }
base() { fresh "$1"; backlog; g add -A; g commit -q -m backlog; agent_st wD:pT idle; agent_st wD:pF8 idle; agent_st wD:p12 idle; tabs; }

########################################################################
echo "== B0 靜態：語法與 pump.sh 接線"
for s in pump.sh lib-roles.sh; do OUT=$(bash -n "$SRC/scripts/$s" 2>&1); chk "B0 bash -n $s" eq "$OUT" ""; done
P0=$SRC/scripts/pump.sh; OUT=$(grep -n 'blocker_idle_nudge\|push "lead-spawn"\|BLOCKER_POLL\|SWE_FACTS\[\|BLOCKER_WINDOW_S\|BLOCKER_ROOT_GLOBS' "$P0")
chk "B0 pump.sh 呼叫 blocker_idle_nudge，且在規則 3 lead-spawn 之前"  bash -c 'a=$(grep -n "blocker_idle_nudge" "$1" | head -1 | cut -d: -f1); b=$(grep -n "push \"lead-spawn\"" "$1" | head -1 | cut -d: -f1); [ -n "$a" ] && [ -n "$b" ] && [ "$a" -lt "$b" ]' _ "$P0"
chk "B0 pump.sh 把規則 3e 送出的 pane 記入 PUSHED"                     bash -c 'grep -qF "PUSHED[\$p]=1; done < <(BLK_TABS_JSON=" "$1" && grep -qF "blocker_idle_nudge \"\${!PUSHED[*]}\" | grep" "$1"' _ "$P0"
chk "B0 pump.sh 以 BLOCKER_POLL 節流、規則 2 的 swe_facts 存入 SWE_FACTS"  bash -c 'grep -qF "\${BLOCKER_POLL:-120}" "$1" && grep -qF "SWE_FACTS[\$label]=" "$1"' _ "$P0"
chk "B0 規則 3d 與 3e 共用 BLOCKER_WINDOW_S、BLOCKER_LATEST_GLOBS／BLOCKER_WINDOW_GLOBS（3d 不再寫死 72 小時與檔名）"  bash -c 'grep -qF "\${BLOCKER_LATEST_GLOBS[@]}" "$1" && grep -qF "\${BLOCKER_WINDOW_GLOBS[@]}" "$1" && grep -qF "BLOCKER_WINDOW_S ))" "$1" && ! grep -qF -- "-72 hours" <(grep -n "^BLOCKERS=" -A2 "$1") && ! grep -qF "test-fail-triage.md" <(grep -n "^BLOCKERS=" -A2 "$1")' _ "$P0"
chk "B0 規則 2：pane 的 cwd／foreground_cwd 傳給 swe_facts（label 推不出任務時的退路，2026-12-12 swe-1352）"  bash -c 'grep -qF ".cwd // \"\", .foreground_cwd // \"\"" "$1" && grep -qF "swe_facts \"\$label\" \"\$pcwd\" \"\$pfcwd\"" "$1"' _ "$P0"
chk "B0 規則 2：swe unknown 改推 coordinator（【上報使用者】資源問題），不推 triage"  bash -c 'l=$(grep -F "push \"swe-\$label-unknown\"" "$1"); grep -qF "\"\$COORD_PANE\" \"【上報使用者】" <<<"$l" && ! grep -qF "\$TRIAGE" <<<"$l"' _ "$P0"
chk "B0 規則 10c：review 判定已成立且 PR-<n>-review.md 寫入滿 REVIEW_CLOSE_GRACE（預設 300 秒）→ 不等閒置也關 tab（2026-12-14 wD:p0G）"  bash -c 'l=$(grep -F "log pump \"review PR #\$rvn 已判定" "$1"); grep -qF "is_idle \"\$rvp\" ||" <<<"$l" && grep -qF "\${REVIEW_CLOSE_GRACE:-300}" <<<"$l" && grep -qF "PR-\$rvn-review.md" <<<"$l"' _ "$P0"
chk "N1 swe 看結果時自己寫筆記（2026-12-13）：修正單／Redo 單步驟 2b 讀寫 docs/notes/swe/<TaskID>.md 並一起 commit；lead 派工範本要 swe 先讀"  bash -c 'for f in swe-fix-start.sh swe-redo-start.sh; do grep -qF "2b. 寫筆記" "$1/scripts/$f" && grep -qE -- "-- <檔案…> \\\$(wt|WT)/docs/notes/swe/\\\$id\.md" "$1/scripts/$f" || exit 1; done; grep -qF "docs/notes/swe/<TaskID>.md" "$1/scripts/lib-roles.sh"' _ "$SRC"
chk "B0 規則 2：swe unknown 先觀察 SWE_UNKNOWN_GRACE（預設 900 秒）再上報，離開 unknown 清觀察檔（2026-12-13 swe-20261289）"  bash -c 'l=$(grep -F "push \"swe-\$label-unknown\"" "$1"); grep -qF "\${SWE_UNKNOWN_GRACE:-900}" <<<"$l" && grep -qF "[ \"\$stage\" = unknown ] || rm -f \"\$CD/swe-unk-\$label\"" "$1"' _ "$P0"
OUT=$(jq -r --arg p wD:x9 "$(grep -oP "jq -r --arg p \"\\\$pane\" '\\K[^']*cwd[^']*" "$P0")" <<<'{"result":{"panes":[{"pane_id":"wD:x9","cwd":"/a b","foreground_cwd":"/c"}]}}' 2>&1)
chk "B0 規則 2 的 jq 取出 cwd<TAB>foreground_cwd"  eq "$OUT" "/a b	/c"
chk "B0 規則 2：decide 推 lead（lead_nudge.py，SWE_DECIDE_EVERY）不推 swe；逾 SWE_DECIDE_ESC 升級 coordinator；離開 decide 清計時檔（2026-12-14）"  bash -c 'l=$(grep -F "decide) d=" "$1"); grep -qF "push \"lead-swedecide-\$label\"" <<<"$l" && grep -qF "\"\$LEAD\" \"\$(python3 -I \"\$ROOT/scripts/py/lead_nudge.py\"" <<<"$l" && grep -qF "push \"swe-\$label-decide-esc\" 3600 \"\$COORD_PANE\" \"【回覆 coordinator】" "$1" && grep -qF "\${SWE_DECIDE_ESC:-7200}" "$1" && grep -qF "[ \"\$stage\" = decide ] || rm -f \"\$CD/swe-dec-\$label\"" "$1"' _ "$P0"
chk "B0b 規則 2：decide 逾 SWE_DECIDE_ESC → 經 swe_close.py（背景 shell／改派核對）關 tab 釋放名額再通知 coordinator（2026-12-16 名額被佔 16 小時；2026-12-24 TLA+ 缺陷 4）"  bash -c 'l=$(grep -F "SWE_DECIDE_ESC:-7200}\" ] && python3 -I \"\$ROOT/scripts/py/swe_close.py\" --root \"\$ROOT\" \"\$label\" \"\$tab\" \"\$pane\" decide " "$1"); [ -n "$l" ] && grep -qF "TABS_CHANGED=1" <<<"$l" && grep -qF "push \"swe-\$label-decide-esc\"" <<<"$l" && ! grep -qF "herdr tab close" <<<"$l"' _ "$P0"
chk "Q9 lib-roles.sh source 時不 fork date -d；pump.sh 規則 7b 用同一常數"  bash -c '! grep -qF "date -d" "$1/scripts/lib-roles.sh" && grep -qF "\$DEVELOP_RETIRED_EPOCH" "$1/scripts/pump.sh" && ! grep -qF "2026-12-07 06:50\x27" "$1/scripts/pump.sh"' _ "$SRC"
L3C=$(grep -F 't=$RTRIAGE ;;' "$P0"); for x in X-rel-triage.md:rel-triage X-triage.md:wD:pF8 RELEASE-fail-v0.9.0-rc.1-triage.md:rel-triage REGRESS-v0.9.0-triage.md:rel-triage; do   # 規則 3c 分派（2026-12-23 PUMP-rel-triage-misroute）
  OUT=$(f=/h/${x%%:*} RTRIAGE=rel-triage TRIAGE=wD:pF8 bash -c "$L3C"$'\n''echo "$t"' 2>&1); chk "B0 規則 3c：${x%%:*} → ${x#*:}" eq "$OUT" "${x#*:}"; done
chk "B0 規則 3c：*-rel-triage.md 訊息依單上 Steps 執行、不叫寫裁決；triage 巡檢提示排除 *-rel-triage.md"  bash -c 'grep -qF "[[ \$f == *-rel-triage.md ]] && m=\"請依 \$f 的 Steps 執行" "$1/scripts/pump.sh" && grep -qF "| grep -v -- -rel-triage.md | head" "$1/scripts/lib-roles.sh"' _ "$SRC"
chk "Q10 規則 7d／8 派單名稱與收件人一致：triage-maindirect／triage-maintree → \$TRIAGE，不再有 lead-main*（2026-12-14）"  bash -c 'grep -qF "push \"triage-maindirect-\$k\" 86400 \"\$TRIAGE\"" "$1/scripts/pump.sh" && grep -qF "push \"triage-maintree-" "$1/scripts/pump.sh" && ! grep -qE "push \"lead-main(tree|direct)" "$1/scripts/pump.sh"' _ "$SRC"

########################################################################
echo "== B1 閒置判斷（建立時間、已有 swe、已結）"
base b1
u 'echo "${BLOCKER_ROOT_GLOBS[*]}|$DEVELOP_RETIRED_EPOCH|$BLOCKER_SINCE"'
chk "Q9 BLOCKER_ROOT_GLOBS＝兩組串接；DEVELOP_RETIRED_EPOCH＝2026-12-07 06:50 +0800 常數"  eq "$OUT" "RELEASE-fail-*-triage.md INTEGRATE-fail-*.md DEVELOP-TEST-fail-*-triage.md BATCH-*-test-fail-triage.md *-deploy-fail.md|$(TZ=Asia/Taipei date -d '2026-12-07 06:50' +%s)|0"
ticket FIX-ZT-A 5
scan; chk "B1 建立 5 分鐘（< BLOCKER_IDLE_MIN 10）→ 不算閒置"  eq "$OUT" ""
touch -d '-12 minutes' "$R/handoff/FIX-ZT-A.md"
scan; chk "B1 建立 12 分鐘、沒有 swe → 閒置（triage 相關＝1）"  eq "$OUT" "FIX-ZT-A	1"
printf '**Task ID:** ZT-950\n**From:** lead\n**To:** swe-N\n一般任務\n' > "$R/handoff/ZT-950.md"; touch -d '-60 minutes' "$R/handoff/ZT-950.md"
scan; chk "B1 一般派工單（無出版阻斷引用）不列入"        eq "$OUT" "FIX-ZT-A	1"
printf '**Task ID:** RELEASE-fail-v0.9.0-rc.1\n**To:** triage\n出版阻斷\n## Reply\n' > "$R/handoff/RELEASE-fail-v0.9.0-rc.1-triage.md"; touch -d '-60 minutes' "$R/handoff/RELEASE-fail-v0.9.0-rc.1-triage.md"
scan; chk "B1 RELEASE-fail-*-triage.md 本身不列入"        eq "$OUT" "FIX-ZT-A	1"
# 出版阻斷單 Reply 區列出的派工單：沒有出版阻斷字樣也列入；From／To／Assignee 都沒有 triage → triage 相關＝0
printf '**Task ID:** ZT-960x\n**From:** lead\n**To:** swe-N\n修 loop\n' > "$R/handoff/ZT-960-fix.md"; touch -d '-30 minutes' "$R/handoff/ZT-960-fix.md"
printf '\n**派工：** %s\n' "$R/handoff/ZT-960-fix.md" >> "$R/handoff/RELEASE-fail-v0.9.0-rc.1-triage.md"
scan; chk "B1 出版阻斷單 Reply 列出的派工單列入（無字樣；triage 相關只看 From／To／Assignee＝0）"  eq "$OUT" "FIX-ZT-A	1 ZT-960x	0"
rm -f "$R/handoff/ZT-960-fix.md"
# 7 天視窗：建立 8 天前的單不列入、6 天前的列入
ticket FIX-ZT-OLD 11520; ticket FIX-ZT-6D 8640
scan; chk "B1 視窗 7 天：8 天前不列入、6 天前列入"        eq "$OUT" "FIX-ZT-6D	1 FIX-ZT-A	1"
rm -f "$R/handoff/FIX-ZT-OLD.md" "$R/handoff/FIX-ZT-6D.md"
# develop 流程退役前建立的修正單不列入（BLOCKER_SINCE）
ticket FIX-ZT-DEV 120
u 'BLOCKER_SINCE=$(( $(date +%s) - 3600 )); blocker_idle_scan | cut -f1 | paste -sd" "'
chk "B1 建立早於 BLOCKER_SINCE（develop 退役）→ 不列入"   eq "$OUT" "FIX-ZT-A"
rm -f "$R/handoff/FIX-ZT-DEV.md"
cp "$R/handoff/FIX-ZT-A.md" "$R/handoff/FIX-ZT-A-swe-ommd.md"; tabs swe-ommd
scan; chk "B1 swe-ommd 試跑（*-swe-ommd.md＋swe-ommd tab）不算有人在做"  eq "$OUT" "FIX-ZT-A	1"
swe swe-21 FIX-ZT-A 0; tabs swe-ommd swe-21
scan; chk "B1 swe-21 派工單 Task ID＝FIX-ZT-A → 不閒置"   eq "$OUT" ""
tabs swe-ommd
scan; chk "B1 swe-21 tab 關掉（有派工單但沒有 tab）→ 又算閒置"  eq "$OUT" "FIX-ZT-A	1"
# 單的 To 直接改成 swe-<數字>，且該 tab 存在（該 swe 的派工單是別的任務）→ 不閒置；tab 不在 → 閒置
ticket FIX-ZT-B 30; sed -i 's/^\*\*To:\*\* swe-N/**To:** swe-22/; /^\*\*Assignee/d' "$R/handoff/FIX-ZT-B.md"; touch -d "-30 minutes" "$R/handoff/FIX-ZT-B.md"
printf '**Task ID:** ZT-904\n**To:** swe-22\n' > "$R/handoff/ZT-904-swe-22.md"; tabs swe-22
scan; chk "B1 單的 To: swe-22 且 swe-22 tab 存在 → FIX-ZT-B 不閒置"  bash -c '! grep -q FIX-ZT-B <<<"$1" && grep -q FIX-ZT-A <<<"$1"' _ "$OUT"
tabs
scan; chk "B1 To: swe-22 但 swe-22 tab 不在 → FIX-ZT-B 閒置"  bash -c 'grep -q FIX-ZT-B <<<"$1"' _ "$OUT"
rm -f "$R/handoff/FIX-ZT-B.md" "$R/handoff/ZT-904-swe-22.md"
# herdr tab list 失敗 → 不判定（return 1、無輸出），不得當成沒有 swe
mv "$FH/tabs.json" "$FH/tabs.json.off"
u 'blocker_idle_scan; echo "rc=$?"'
chk "B1 herdr tab list 失敗 → blocker_idle_scan 不輸出、rc≠0"  eq "$OUT" "rc=1"
mv "$FH/tabs.json.off" "$FH/tabs.json"
# 已結：合併單、Reply 作廢、main 已有程式碼 commit（整詞）、候選版已出版、原出版阻斷單判不需修
for c in merge reply landed rctag root; do
  ticket FIX-ZT-C 30
  case $c in
    merge)  echo x > "$R/handoff/FIX-ZT-C-merge-platform.md" ;;
    reply)  printf '## Reply\n**作廢：** 已由其他修正涵蓋\n' >> "$R/handoff/FIX-ZT-C.md" ;;
    landed) echo 1 > "$R/oh-my-moda/crates/oh-my-moda-cli/src/zt_c.rs"; g add -A; g commit -q -m "FIX-ZT-C: fix" ;;
    rctag)  sed -i 's/v0.9.0-rc.1/v0.1.3-rc.9/g' "$R/handoff/FIX-ZT-C.md"; g tag v0.1.3-rc.9 ;;
    root)   sed -i 's/INTEGRATE-fail-abcdef1.md/RELEASE-fail-v0.8.0-rc.2-triage.md/; s/v0.9.0-rc.1 publication/publication/' "$R/handoff/FIX-ZT-C.md"
            printf '**To:** triage\n## Reply\n**不需修：** 已在 main 通過\n' > "$R/handoff/RELEASE-fail-v0.8.0-rc.2-triage.md" ;;
  esac
  scan; chk "B1 已結（$c）→ 不列入"  bash -c '! grep -q "FIX-ZT-C" <<<"$1"' _ "$OUT"
  rm -f "$R/handoff/FIX-ZT-C"*.md "$R/handoff/RELEASE-fail-v0.8.0-rc.2-triage.md"
done
# 只用修正單自己的 ID：Task ID＝既有已 Done 任務（ZT-905，且有其合併單與 commit）→ 不借用，以檔名 FIX-ZT-G 判斷 → 仍閒置
ticket FIX-ZT-G 30; sed -i 's/^\*\*Task ID:\*\* FIX-ZT-G/**Task ID:** ZT-905/' "$R/handoff/FIX-ZT-G.md"; touch -d "-30 minutes" "$R/handoff/FIX-ZT-G.md"
echo x > "$R/handoff/ZT-905-merge-platform.md"; echo 1 > "$R/oh-my-moda/crates/oh-my-moda-cli/src/zt_905.rs"; g add -A; g commit -q -m "ZT-905: done"
scan; chk "B1 Task ID＝已 Done 任務 ZT-905（有合併單、commit）→ 不借用，以 FIX-ZT-G 判斷仍閒置"  bash -c 'grep -q "^FIX-ZT-G	" <<<"$(tr " " "\n" <<<"$1")"' _ "$OUT"
rm -f "$R/handoff/FIX-ZT-G.md" "$R/handoff/ZT-905-merge-platform.md"
# 整詞比對：ID FIX-ZT-1 是 FIX-ZT-10 的前綴 → FIX-ZT-10 的 commit／合併單不算
ticket FIX-ZT-1 30; echo x > "$R/handoff/FIX-ZT-10-merge-platform.md"
echo 1 > "$R/oh-my-moda/crates/oh-my-moda-cli/src/zt_10.rs"; g add -A; g commit -q -m "FIX-ZT-10: other fix"
scan; chk "B1 ID 為其他 ID 前綴（FIX-ZT-1 vs FIX-ZT-10 的 commit／合併單）→ 仍閒置"  bash -c 'grep -q "FIX-ZT-1	" <<<"$1"' _ "$OUT"
echo 2 > "$R/oh-my-moda/crates/oh-my-moda-cli/src/zt_1.rs"; g add -A; g commit -q -m "fix loop (FIX-ZT-1)"
scan; chk "B1 commit 訊息含整詞 FIX-ZT-1 → 已結"         bash -c '! grep -q "FIX-ZT-1	" <<<"$1"' _ "$OUT"
rm -f "$R/handoff/FIX-ZT-1.md" "$R/handoff/FIX-ZT-10-merge-platform.md"
# 2026-12-20 D-056：PR 紀錄以 Task ID 命名（task_pr.py：<TaskID>-merge-platform.md），單自己的 ID 是檔名主幹 → 以紀錄的分支／worktree 認領（blocker_taskpr.py）
ticket ZT-901-swe-7 30 '**Worktree:** /x/ZT-901-swe-7（分支 ZT-901-swe-7）'; sed -i 's/^\*\*Task ID:\*\* .*/**Task ID:** ZT-901/' "$R/handoff/ZT-901-swe-7.md"; touch -d "-30 minutes" "$R/handoff/ZT-901-swe-7.md"
printf '**Task ID:** ZT-901\n**分支：** ZT-901-swe-1\n**Worktree:** /x/ZT-901-swe-1\n' > "$R/handoff/ZT-901-merge-platform.md"
scan; chk "B1 Task ID 的 PR 紀錄屬他分支 → 仍閒置"  bash -c 'grep -q "^ZT-901-swe-7	" <<<"$(tr " " "\n" <<<"$1")"' _ "$OUT"
printf '**Task ID:** ZT-901\n**分支：** ZT-901-swe-7\n**Worktree:** /x/ZT-901-swe-7\n' > "$R/handoff/ZT-901-merge-platform.md"
scan; chk "B1 Task ID 的 PR 紀錄屬本單分支（D-056）→ 已結"  bash -c '! grep -q "ZT-901-swe-7" <<<"$1"' _ "$OUT"
rm -f "$R/handoff/ZT-901-swe-7.md" "$R/handoff/ZT-901-merge-platform.md"
ticket FIX-ZT-D 30 '也提到 v0.1.3-rc.9（已出版）'
scan; chk "B1 提到的候選版只有部分已出版 → 仍閒置"       bash -c 'grep -q FIX-ZT-D <<<"$1"' _ "$OUT"
rm -f "$R/handoff/FIX-ZT-D.md"
ticket FIX-ZT-E 1; g add handoff/FIX-ZT-E.md; GIT_COMMITTER_DATE="$(date -d '-40 minutes' -R)" g commit -q -m "handoff" -- handoff/FIX-ZT-E.md; touch "$R/handoff/FIX-ZT-E.md"
u 'blocker_idle_scan | grep "^FIX-ZT-E" | cut -f3'
chk "B1 git 首次 commit 40 分鐘前、mtime 剛改 → 建立時間以 git 為準（≥ 2300 秒）"  bash -c '[[ $1 =~ ^[0-9]+$ ]] && [ "$1" -ge 2300 ]' _ "$OUT"
rm -f "$R/handoff/FIX-ZT-E.md"
# backport 出版阻斷單（2026-12-18 SA-070：分支已 --seal、同分支已有新派工單仍被催、最後上報使用者）：scripts/py/blocker_backport.py
rm -f "$R/handoff/FIX-ZT-A.md"; BB=ZT-901-backport-v0.9.0; BPF=$HOME/.local/state/oh-my-moda/release/backports; mkdir -p "${BPF%/*}"; : > "$BPF"; g branch -f "$BB" main
ticket "$BB-swe-77" 30 "**Worktree:** $R-wt/$BB"
scan; chk "BP1 backport 單：分支未登記 → 閒置（出版線＝2）"  eq "$OUT" "$BB-swe-77	2"
echo "$BB ZT-901 0.9.0 - $(g rev-parse main) -" >> "$BPF"
scan; chk "BP2 已登記但未封存（head＝-）→ 仍閒置"  eq "$OUT" "$BB-swe-77	2"
echo "$BB ZT-901 0.9.0 $(g rev-parse "$BB") $(g rev-parse main) -" >> "$BPF"
scan; chk "BP3 已封存且 head＝分支 tip → 已結、不閒置"  eq "$OUT" ""
g update-ref "refs/heads/$BB" "$(g commit-tree -p main -m bp-more "main^{tree}")"
scan; chk "BP4 封存後分支又有新 commit（head≠tip）→ 恢復閒置"  eq "$OUT" "$BB-swe-77	2"
ticket "$BB-swe-78" 20 "**Worktree:** $R-wt/$BB"
scan; chk "BP5 同分支有較新的派工單 → 舊單已結，只剩新單閒置"  eq "$OUT" "$BB-swe-78	2"
rm -f "$R/handoff/$BB-swe-77.md" "$R/handoff/$BB-swe-78.md" "$BPF"

########################################################################
echo "== B2 名額與建議搶佔對象"
base b2
ticket FIX-ZT-A 20
swe swe-11 ZT-901 1; swe swe-12 ZT-902 3; swe swe-13 ZT-903 1; tabs swe-11 swe-12 swe-13
u 'swe_slots "" | cut -f1-7 | paste -sd";"'
chk "B2 swe_slots：label／stage／Task ID／優先序／rank／commits／blocker"  eq "$OUT" "swe-11	handoff	ZT-901	High	3	1	0;swe-12	handoff	ZT-902	Low	1	3	0;swe-13	handoff	ZT-903	Low	1	1	0"
u 'declare -A SWE_FACTS=([swe-12]=$'"'"'wait\tZT-902\tx'"'"'); swe_slots "" | cut -f1-3 | paste -sd";"'
chk "B2 SWE_FACTS（規則 2 已算的 swe_facts）沿用，不重算"  eq "$OUT" "swe-11	handoff	ZT-901;swe-12	wait	ZT-902;swe-13	handoff	ZT-903"
u 'swe_slots "" | preempt_pick | cut -f1'
chk "B2 同為 Low：取 commit 最少的 swe-13（不選 High 的 swe-11）"  eq "$OUT" swe-13
h0=$(hlog_n); nudge; P=$(prompts_since "$h0")
chk "B2 送出 lead（wD:pT）與 triage（wD:pF8）"            bash -c 'grep -q "^herdr agent prompt wD:pT 推進器【出版阻斷單閒置】" <<<"$1" && grep -q "^herdr agent prompt wD:pF8 推進器【出版阻斷單閒置】" <<<"$1"' _ "$P"
OUT=$P
chk "B2 訊息含單路徑、建立分鐘、名額 3/2（超過 CAP 2 仍視為已滿）"  bash -c 'grep -qF "$2/handoff/FIX-ZT-A.md（Task ID FIX-ZT-A）建立已 20 分鐘" <<<"$1" && grep -qF "swe 名額 3/2" <<<"$1"' _ "$P" "$R"
chk "B2 訊息列出各 swe 的 Task ID 與優先序"               bash -c 'grep -qF "swe-11 ZT-901（handoff，優先序 High，1 commits）" <<<"$1" && grep -qF "swe-12 ZT-902（handoff，優先序 Low，3 commits）" <<<"$1"' _ "$P"
chk "B2 訊息建議搶佔 swe-13 並引用 roles.md 規則與步驟"   bash -c 'grep -qF "建議對象（" <<<"$1" && grep -qF "：swe-13（ZT-903，優先序 Low，1 commits）" <<<"$1" && grep -qF "「出版阻斷單搶佔 swe 名額」" <<<"$1" && grep -qF "backup/ZT-903/" <<<"$1" && grep -qF "被出版阻斷 FIX-ZT-A 搶佔" <<<"$1"' _ "$P"
chk "B2 不自動搶佔：沒有 tab close、backlog 未改"          bash -c '! grep -q "^herdr tab close" "$1/herdr.log" && [ -z "$(git -C "$2" status --porcelain -- oh-my-moda/docs/requirements/backlog.md)" ]' _ "$E_LOG" "$R"
chk "B2 狀態檔記已催 1 次"                                eq "$(sfield FIX-ZT-A 2)" 1
printf '**Task ID:** ZT-903\n**To:** swe-13\n修 RELEASE-fail-v0.9.0-rc.1-triage.md 的測試（出版阻斷）\n' > "$R/handoff/ZT-903-swe-13.md"
u 'swe_slots "" | preempt_pick | cut -f1'
chk "B2 出版阻斷 swe（swe-13）不被選 → swe-12"           eq "$OUT" swe-12
echo "x" > "$R/handoff/ZT-902-merge-platform.md"; touch -d '+1 minute' "$R/handoff/ZT-902-merge-platform.md"
u 'swe_slots "" | preempt_pick | cut -f1'
chk "B2 已交合併單的 swe（wait）不被選 → swe-11"          eq "$OUT" swe-11
# 優先序未知（backlog 無此項）視為 Medium：High 的 swe-11 與未知的 swe-14 → 選 swe-14；Low 存在時先選 Low
swe swe-14 ZT-999 0; tabs swe-11 swe-12 swe-13 swe-14
u 'swe_slots "" | awk -F"\t" "\$1==\"swe-14\"{print \$4, \$5}"'
chk "B2 優先序未知 → 顯示 ?、rank 2（視為 Medium）"        eq "$OUT" "? 2"
u 'swe_slots "" | preempt_pick | cut -f1'
chk "B2 未知（Medium）比 High 先被選"                     eq "$OUT" swe-14
u 'printf "a\tdev\tX\t?\t2\t0\t0\t-\nb\tdev\tY\tLow\t1\t5\t0\t-\n" | preempt_pick | cut -f1'
chk "B2 未知（Medium）不比 Low 先被選"                    eq "$OUT" b
tabs swe-11 swe-12 swe-13
printf '**Task ID:** ZT-901\n**To:** swe-11\n出版阻斷\n' > "$R/handoff/ZT-901-swe-11.md"
u 'blocker_idle_msg FIX-ZT-A x 1200 "$(swe_slots "")"'
chk "B2 無可搶佔對象 → 訊息說明（不給建議對象）"          bash -c 'grep -qF "沒有可搶佔的一般任務 swe" <<<"$1" && ! grep -qF "建議對象" <<<"$1"' _ "$OUT"
g worktree add -q -b ZT-904-swe-99 "$R-wt/ZT-904-swe-99" main; echo 1 > "$R-wt/ZT-904-swe-99/oh-my-moda/crates/oh-my-moda-cli/src/zt_904.rs"
git -C "$R-wt/ZT-904-swe-99" add -A; git -C "$R-wt/ZT-904-swe-99" commit -q -m "ZT-904: fix"
u 'echo "$(backlog_prio ZT-904-swe-99)|$(backlog_prio ZT-904)|$(backlog_prio ZT-999)|$(swe_wt swe-14 ZT-904-swe-99)"'
chk "B2 修正單 ID：backlog_prio 退回原任務（Medium）、worktree 名＝ID 找得到"  eq "$OUT" "Medium|Medium||$R-wt/ZT-904-swe-99"
tabs swe-11
u 'blocker_idle_msg FIX-ZT-A x 1200 "$(swe_slots "")"'
chk "B2 名額 1/2（未達 CAP 2）→ 「名額有空，請立即派工」、不給建議對象"  bash -c 'grep -qF "swe 名額 1/2" <<<"$1" && grep -qF "名額有空，請立即派工" <<<"$1" && ! grep -qF "建議對象" <<<"$1"' _ "$OUT"

########################################################################
echo "== B2n 否定寫法不算出版阻斷、開放線正式版條件不被搶佔（2026-12-23 PUMP-3e-negated-blocker：D-193「不擋出版」被當成阻斷單、建議搶佔 D-151）"
base b2n
nt() { printf '**Task ID:** %s\n**From:** lead\n**To:** swe-N\n**Background:** %s\n' "$1" "$2" > "$R/handoff/$1.md"; touch -d "-20 minutes" "$R/handoff/$1.md"; }
nt FIX-NEG-A "D-193 修輸入列（不擋出版）"; nt FIX-NEG-B "非出版阻斷；不阻擋出版、不卡出版、不阻斷出版、非擋出版"; nt FIX-NEG-C "This is not blocking; non-blocking. It does not block the release."
nt FIX-POS-A "修測試，擋出版"; nt FIX-POS-B "本單不擋出版，但 rc.2 仍擋出版"; nt FIX-POS-C "Publication is blocked by this."
scan
chk "B2n 「不擋出版」等否定寫法不觸發 3e；「擋出版」、肯定否定並存、英文肯定仍觸發"  eq "$OUT" "$(printf 'FIX-POS-A\t0 FIX-POS-B\t0 FIX-POS-C\t0')"
rm -f "$R"/handoff/FIX-NEG-*.md "$R"/handoff/FIX-POS-*.md
{ echo '| ZT-906 | defect | t906 | In Progress | Low | lead | 已合入 main，v0.11.0 正式版條件，等 rc.1 部署後驗收 |'
  echo '| ZT-907 | defect | t907 | In Progress | Low | lead | 不列入 v0.11.0 正式版條件 |'
  echo '| ZT-908 | defect | t908 | In Progress | Low | lead | v0.9.0 正式版條件（已出版） |'; } >> "$R/oh-my-moda/docs/requirements/backlog.md"
g tag v0.9.0 main
swe swe-21 ZT-906 0; swe swe-22 ZT-907 2; swe swe-23 ZT-908 3; tabs swe-21 swe-22 swe-23
u 'swe_slots "" | cut -f1,7 | paste -sd" "'
chk "B2n swe_slots 第 7 欄：正式版條件 2、否定寫法 0、已出正式版的條件 0"  eq "$OUT" "$(printf 'swe-21\t2 swe-22\t0 swe-23\t0')"
u 'swe_slots "" | preempt_pick | cut -f1'
chk "B2n commit 最少的 swe-21 是開放線正式版條件 → 不選，改選 swe-22"  eq "$OUT" swe-22
ticket FIX-ZT-A 20
u 'blocker_idle_msg FIX-ZT-A x 1200 "$(swe_slots "")"'
chk "B2n 訊息在 swe 清單附註記、建議對象不是 swe-21"  bash -c 'grep -qF "swe-21 ZT-906（dev，優先序 Low，0 commits，開放線正式版條件（backlog 註記，不搶佔））" <<<"$1" && grep -qF "：swe-22（ZT-907" <<<"$1"' _ "$OUT"
printf '**Task ID:** ZT-907\n**To:** swe-22\n不擋出版\n' > "$R/handoff/ZT-907-swe-22.md"
u 'swe_slots "" | preempt_pick | cut -f1'
chk "B2n 派工單寫「不擋出版」不算出版阻斷 → 仍可選 swe-22"  eq "$OUT" swe-22

########################################################################
echo "== B3 節流、忙碌、herdr 失敗、上報、計時、清除"
base b3
ticket FIX-ZT-A 20
NOW() { date +%s; }
h0=$(hlog_n); nudge; n1=$(prompts_since "$h0" | grep -c 'wD:pT')
chk "B3 第 1 次：催 lead；狀態記第一次判定閒置時間（≈現在，非建立時間）"  bash -c '[ "$1" = 1 ] && [ $(( $3 - $2 )) -lt 120 ]' _ "$n1" "$(sfield FIX-ZT-A 1)" "$(NOW)"
h0=$(hlog_n); nudge
chk "B3 30 分鐘內再跑 → 不再催"                           eq "$(prompts_since "$h0" | wc -l)" 0
F=$(sfield FIX-ZT-A 1); state FIX-ZT-A "$F 1 $(( $(NOW) - 1860 )) 0 0 0"; h0=$(hlog_n); nudge
chk "B3 超過 30 分鐘 → 再催，次數 2"                      bash -c '[ "$(grep -c "wD:pT" <<<"$1")" = 1 ] && [ "$2" = 2 ]' _ "$(prompts_since "$h0")" "$(sfield FIX-ZT-A 2)"
agent_st wD:pT working; agent_st wD:pF8 working; state FIX-ZT-A "$F 2 $(( $(NOW) - 1860 )) 0 0 0"; h0=$(hlog_n); nudge
chk "B3 lead／triage 忙碌 → 不送、次數不變"               bash -c '[ -z "$1" ] && [ "$2" = 2 ]' _ "$(prompts_since "$h0")" "$(sfield FIX-ZT-A 2)"
agent_st wD:pT idle; agent_st wD:pF8 idle
h0=$(hlog_n); u 'blocker_idle_nudge "wD:pT wD:pF8"'
chk "B3 參數列出的 pane（同輪已推）略過"                  eq "$(prompts_since "$h0" | wc -l)" 0
# herdr tab list 失敗 → 整輪略過：不送、狀態不變
S0=$(cat "$(STF FIX-ZT-A)"); mv "$FH/tabs.json" "$FH/tabs.json.off"; h0=$(hlog_n); u 'blocker_idle_nudge; echo "rc=$?"'
chk "B3 herdr tab list 失敗 → rc≠0、不送、狀態不變"        bash -c '[ "$1" = "rc=1" ] && [ -z "$2" ] && [ "$3" = "$4" ]' _ "$OUT" "$(prompts_since "$h0")" "$S0" "$(cat "$(STF FIX-ZT-A)")"
mv "$FH/tabs.json.off" "$FH/tabs.json"
# 連續 3 次後 → 上報 coordinator（只一次）；重設建立時間為 20 分鐘前（機器負載高時 B3 前段可能已跑超過 1 分鐘，訊息會變「建立已 21 分鐘」）
touch -d '-20 minutes' "$R/handoff/FIX-ZT-A.md"
state FIX-ZT-A "$(NOW) 3 $(( $(NOW) - 1860 )) 0 0 0"; h0=$(hlog_n); nudge; P=$(prompts_since "$h0"); OUT=$P
chk "B3 已催 3 次仍閒置 → 【上報使用者】送 coordinator（wD:p12），附閒置時間與次數"  bash -c 'grep -qP "^herdr agent prompt wD:p12 【上報使用者】.*FIX-ZT-A.*自判定閒置起已 0 分鐘（建立已 20 分鐘），已催 lead／triage 3 次" <<<"$1"' _ "$P"
state FIX-ZT-A "$(sfield FIX-ZT-A 1) 4 $(( $(NOW) - 1860 )) 1 0 0"; h0=$(hlog_n); nudge
chk "B3 上報只送一次"                                     bash -c '! grep -q "wD:p12" <<<"$1"' _ "$(prompts_since "$h0")"
# C3（2026-12-09 審查）：連續催 3 次後再等 BLOCKER_RECHECK（預設 600 秒＝10 分鐘）仍閒置才上報（不是再等 30 分鐘）；邊界 590／610 秒
state FIX-ZT-A "$(NOW) 3 $(( $(NOW) - 590 )) 0 0 0"; h0=$(hlog_n); nudge
chk "C3 已催 3 次、距上次催 590 秒（<10 分鐘）→ 不上報"    bash -c '! grep -q "wD:p12" <<<"$1"' _ "$(prompts_since "$h0")"
state FIX-ZT-A "$(NOW) 3 $(( $(NOW) - 610 )) 0 0 0"; h0=$(hlog_n); nudge
chk "C3 已催 3 次、距上次催 610 秒（≥10 分鐘）→ 上報"      bash -c 'grep -qP "^herdr agent prompt wD:p12 【上報使用者】.*FIX-ZT-A.*已催 lead／triage 3 次" <<<"$1"' _ "$(prompts_since "$h0")"
state FIX-ZT-A "$(NOW) 2 $(( $(NOW) - 1700 )) 0 0 0"; h0=$(hlog_n); nudge
chk "C3 只催 2 次、距上次催 1700 秒 → 不上報（未達 3 次）"  bash -c '! grep -q "wD:p12" <<<"$1"' _ "$(prompts_since "$h0")"
state FIX-ZT-A "$(NOW) 3 $(( $(NOW) - 100 )) 0 0 0"; h0=$(hlog_n); BLOCKER_RECHECK=60 nudge
chk "C3 BLOCKER_RECHECK 可調（60 秒、距上次 100 秒 → 上報）"  bash -c 'grep -q "wD:p12" <<<"$1"' _ "$(prompts_since "$h0")"
state FIX-ZT-A "$(sfield FIX-ZT-A 1) 4 $(( $(NOW) - 1860 )) 1 0 0"
# 時間型上報：須已催 ≥1 次；計時從第一次判定閒置起算（不是建立時間）
ticket FIX-ZT-F 200; agent_st wD:pT working; agent_st wD:pF8 working; h0=$(hlog_n); nudge
chk "B3 建立 200 分鐘、首次判定、0 次（lead 忙）→ 不上報"   bash -c '! grep -q "wD:p12" <<<"$1"' _ "$(prompts_since "$h0")"
state FIX-ZT-F "$(( $(NOW) - 6000 )) 0 0 0 0 0"; h0=$(hlog_n); nudge
chk "B3 判定閒置 100 分鐘但 0 次 → 不上報（不得出現「已催 0 次」）"  bash -c '! grep -q "wD:p12" <<<"$1" && ! grep -q "已催 lead／triage 0 次" "$2/herdr.log"' _ "$(prompts_since "$h0")" "$E_LOG"
state FIX-ZT-F "$(( $(NOW) - 600 )) 1 $(NOW) 0 0 0"; h0=$(hlog_n); nudge
chk "B3 建立 200 分鐘、判定閒置 10 分鐘、1 次 → 不上報（計時從判定閒置起算）"  bash -c '! grep -q "wD:p12" <<<"$1"' _ "$(prompts_since "$h0")"
state FIX-ZT-F "$(( $(NOW) - 5500 )) 1 $(NOW) 0 0 0"; h0=$(hlog_n); nudge
chk "B3 判定閒置 ≥90 分鐘、已催 1 次（lead 忙）→ 依時間上報"  bash -c 'grep -qP "^herdr agent prompt wD:p12 【上報使用者】.*FIX-ZT-F.*自判定閒置起已 91 分鐘.*已催 lead／triage 1 次" <<<"$1"' _ "$(prompts_since "$h0")"
# 強制上報（e2e E05）：lead／triage 一直忙、次數停在 0 → 判定閒置滿 180 分鐘一律上報，訊息附連續送不出輪數
state FIX-ZT-F "$(( $(NOW) - 600 )) 0 0 0 0 0 4"; h0=$(hlog_n); nudge
chk "B3 lead／triage 忙碌、送不出 → 狀態檔記連續送不出輪數（4→5）"  eq "$(sfield FIX-ZT-F 7)" 5
state FIX-ZT-F "$(( $(NOW) - 179 * 60 )) 0 0 0 0 0 7"; h0=$(hlog_n); nudge
chk "B3 計次 0、判定閒置 179 分鐘 → 不上報"               bash -c '! grep -q "wD:p12" <<<"$1"' _ "$(prompts_since "$h0")"
state FIX-ZT-F "$(( $(NOW) - 181 * 60 )) 0 0 0 0 0 7"; h0=$(hlog_n); nudge; P=$(prompts_since "$h0"); OUT=$P
chk "B3 計次 0、判定閒置 181 分鐘 → 上報，附「連續 N 輪送不出」"  bash -c 'grep -qP "^herdr agent prompt wD:p12 【上報使用者】.*FIX-ZT-F.*自判定閒置起已 181 分鐘.*已催 lead／triage 0 次（催促連續 7 輪送不出" <<<"$1"' _ "$P"
h0=$(hlog_n); nudge; nudge
chk "B3 強制上報只送一次"                                 bash -c '! grep -q "wD:p12" <<<"$1"' _ "$(prompts_since "$h0")"
agent_st wD:pT idle; agent_st wD:pF8 idle; rm -f "$R/handoff/FIX-ZT-F.md" "$(STF FIX-ZT-F)"
# 清除：不閒置要連續 2 輪且 ≥30 分鐘；swe tab 短暫出現不重置計時
F=$(( $(NOW) - 3000 )); state FIX-ZT-A "$F 2 $(( $(NOW) - 100 )) 0 0 0"
swe swe-31 FIX-ZT-A 0; tabs swe-31; nudge
chk "B3 swe 短暫接手（第 1 輪不閒置）→ 狀態保留（off=1）"  bash -c '[ "$1" = "$2" ] && [ "$3" = 1 ]' _ "$(sfield FIX-ZT-A 1)" "$F" "$(sfield FIX-ZT-A 5)"
tabs; nudge
chk "B3 tab 又不見 → 恢復閒置，第一次判定時間與次數沿用、off 歸 0"  bash -c '[ "$1" = "$2" ] && [ "$3" = 2 ] && [ "$4" = 0 ]' _ "$(sfield FIX-ZT-A 1)" "$F" "$(sfield FIX-ZT-A 2)" "$(sfield FIX-ZT-A 5)"
tabs swe-31; nudge; nudge
chk "B3 不閒置連續 2 輪但未滿 30 分鐘 → 仍保留"            bash -c '[ -f "$1" ] && [ "$2" -ge 2 ]' _ "$(STF FIX-ZT-A)" "$(sfield FIX-ZT-A 5)"
state FIX-ZT-A "$F 2 $(( $(NOW) - 100 )) 0 1 $(( $(NOW) - 1900 ))"; nudge
chk "B3 不閒置第 2 輪且已 ≥30 分鐘 → 清除"                bash -c '[ ! -e "$1" ]' _ "$(STF FIX-ZT-A)"

########################################################################
echo "== B4 注入防護（控制字元、非標準 ID）"
base b4
BAD=$R/handoff/$'FIX-\e[31mZ\x07'.md
printf '**From:** triage\n**To:** swe-N\npublication is blocked\n' > "$BAD"; touch -d '-30 minutes' "$BAD"
ticket FIX-ZT-L 30; sed -i "s/^\*\*Task ID:\*\* FIX-ZT-L/**Task ID:** $(printf 'L%.0s' {1..70})/" "$R/handoff/FIX-ZT-L.md"; touch -d "-30 minutes" "$R/handoff/FIX-ZT-L.md"
scan
chk "B4 檔名含控制字元、Task ID 超過 64 字 → 兩張都以 (非標準ID)<sha256 前 8 碼> 列出"  bash -c '[ "$(grep -oP "\(非標準ID\)[0-9a-f]{8}\t1" <<<"$1" | sort -u | wc -l)" = 2 ]' _ "$OUT"
h0=$(hlog_n); nudge
chk "B4 送出的訊息與 log 不含控制字元"                    bash -c '! tail -n +"$(( $2 + 1 ))" "$1/herdr.log" | grep -qP "[\x00-\x08\x0b-\x1f\x7f]" && ! grep -qP "[\x00-\x08\x0b-\x1f\x7f]" "$3/docs/coordination/patrol.log"' _ "$E_LOG" "$h0" "$R"
chk "B4 訊息含淨化後的路徑（控制字元已去除）"            bash -c 'tail -n +"$(( $2 + 1 ))" "$1/herdr.log" | grep -qF "handoff/FIX-[31mZ.md（Task ID (非標準ID)"' _ "$E_LOG" "$h0"
chk "B4 狀態檔名只含 [A-Za-z0-9._-]"                       bash -c 'ls "$1" | grep "^blkidle-" | grep -qvP "^blkidle-[A-Za-z0-9._-]+$" && exit 1; [ "$(ls "$1" | grep -c "^blkidle-")" = 2 ]' _ "$R/docs/coordination/.pump"
nudge   # 同一輪同一 pane 只推一次：第二張單在這輪才送
h0=$(hlog_n); nudge
chk "B4 淨化後的 ID 用於狀態比對 → 兩張都送過後節流生效"          eq "$(prompts_since "$h0" | wc -l)" 0

########################################################################
echo "== B5 出版線修正單（2026-12-10 出版資源獨立）：給 rel-triage（rel_start.py）、名額算 rel-swe／REL_CAP、不搶佔功能 swe"
base b5
mkdir -p "$R/docs/coordination/.pump"; touch "$R/docs/coordination/.pump/rel-tabs-on"   # B5 測舊行為（rel-* 臨時 tab 開啟）；預設停用見 B5-off
printf '**Task ID:** FIX-ZT-R\n**From:** triage\n**To:** rel-swe-N\n**Background:** v0.9.0-rc.1 publication is blocked（RELEASE-fail-v0.9.0-rc.1-triage.md）。\n' > "$R/handoff/FIX-ZT-R.md"; touch -d '-20 minutes' "$R/handoff/FIX-ZT-R.md"
scan; chk "B5 引用 RELEASE-fail → triage 相關＝2（出版線）"  eq "$OUT" "FIX-ZT-R	2"
swe swe-11 ZT-901 1; swe swe-12 ZT-902 3; swe swe-13 ZT-903 1; tabs swe-11 swe-12 swe-13 rel-triage; agent_st wD:x8 idle
u 'blocker_idle_msg FIX-ZT-R "$PWD/handoff/FIX-ZT-R.md" 1200 "$(swe_slots "")"'
chk "B5 功能 swe 已滿（3/2）不影響：rel-swe 名額 0/2、請以 rel-swe-<n> 派工、不建議搶佔功能 swe"  bash -c 'grep -qF "rel-swe 名額 0/2" <<<"$1" && grep -qF "tab label rel-swe-<n>" <<<"$1" && ! grep -qF "建議對象" <<<"$1"' _ "$OUT"
h0=$(hlog_n); nudge; P=$(prompts_since "$h0")
chk "B5 送出 lead 與 rel-triage tab（wD:x8，經 rel_start.py；不送功能 triage wD:pF8）"  bash -c 'grep -q "^herdr agent prompt wD:pT 推進器【出版阻斷單閒置】" <<<"$1" && grep -q "^herdr agent prompt wD:x8 你是 rel-triage" <<<"$1" && ! grep -q "^herdr agent prompt wD:pF8" <<<"$1"' _ "$P"
swe rel-swe-14 FIX-ZT-R 0; tabs swe-11 swe-12 swe-13 rel-swe-14 rel-triage
scan; chk "B5 rel-swe-14 派工單 Task ID＝FIX-ZT-R → 不閒置（rel-swe 列入忙碌判斷）"  eq "$OUT" ""
u 'swe_slots "" | grep -v "^rel-" | preempt_pick | cut -f1; blocker_idle_msg FIX-ZT-A x 1200 "$(swe_slots "")" | grep -o "swe 名額 [0-9]*/[0-9]*" | head -1'
chk "B5 功能面阻斷單：名額只算功能 swe（3/2，rel-swe-14 不計入）"  bash -c 'grep -qx "swe 名額 3/2" <<<"$1"' _ "$OUT"
# B5-Q（2026-12-21 SA-111-backport-v0.8.0-rel-swe-20262150）：rel-swe 2/2 依設計排隊 → 不計閒置、不上報、不催 lead，只提醒 rel-triage
printf '**Task ID:** FIX-ZT-Q\n**From:** rel-triage\n**To:** rel-swe-77\n**Background:** RELEASE-fail-v0.9.0-rc.1-triage.md 卡出版。\n' > "$R/handoff/FIX-ZT-Q.md"; touch -d '-200 minutes' "$R/handoff/FIX-ZT-Q.md"
swe rel-swe-15 ZT-904 0; tabs swe-11 rel-swe-14 rel-swe-15 rel-triage; agent_st wD:x8 idle
scan; chk "B5-Q rel-swe 名額已滿（2/2）→ 排隊（triage 欄＝3）"  eq "$OUT" "FIX-ZT-Q	3"
state FIX-ZT-Q "$(( $(NOW) - 200 * 60 )) 3 $(( $(NOW) - 1900 )) 0 0 0 0"; h0=$(hlog_n); nudge; P=$(prompts_since "$h0")
chk "B5-Q 排隊：不上報 coordinator、不催 lead，只提醒 rel-triage（排隊、不搶佔）"  bash -c '! grep -q "wD:p12" <<<"$1" && ! grep -q "^herdr agent prompt wD:pT" <<<"$1" && grep -q "^herdr agent prompt wD:x8 .*【出版線修正單排隊】.*rel-swe 名額 2/2.*不上報" <<<"$1"' _ "$P"
chk "B5-Q 排隊：閒置計時重設（第一次判定≈現在、上報旗標 0）"  bash -c '[ $(( $3 - $1 )) -lt 120 ] && [ "$2" = 0 ]' _ "$(sfield FIX-ZT-Q 1)" "$(sfield FIX-ZT-Q 4)" "$(NOW)"
tabs swe-11 rel-swe-14 rel-triage; agent_st wD:x7 idle; scan
chk "B5-Q rel-swe 有空位（1/2）→ 照常閒置（triage 欄＝2）"  eq "$OUT" "FIX-ZT-Q	2"
state FIX-ZT-Q "$(( $(NOW) - 200 * 60 )) 3 $(( $(NOW) - 1900 )) 0 0 0 0"; h0=$(hlog_n); nudge
chk "B5-Q 有空位、已催 3 次仍閒置 → 照常【上報使用者】"  bash -c 'grep -qP "^herdr agent prompt wD:p12 【上報使用者】.*FIX-ZT-Q" <<<"$1"' _ "$(prompts_since "$h0")"
rm -f "$R/handoff/FIX-ZT-Q.md" "$(STF FIX-ZT-Q)"; tabs swe-11 swe-12 swe-13 rel-swe-14 rel-triage
rm -f "$R/handoff/FIX-ZT-R"*.md
rm -f "$R/docs/coordination/.pump/rel-tabs-on"; printf '**Task ID:** FIX-ZT-R\n**Background:** RELEASE-fail-v0.9.0-rc.1-triage.md\n' > "$R/handoff/FIX-ZT-R.md"
u 'blocker_idle_msg FIX-ZT-R "$PWD/handoff/FIX-ZT-R.md" 1200 "$(swe_slots "")" | grep -o "[a-z-]*swe 名額 [0-9]*/[0-9]*" | head -1'
chk "B5-off rel-* 臨時 tab 停用（預設，使用者 2026-12-14）：出版線修正單改算功能 swe 名額"  bash -c 'grep -qx "swe 名額 3/2" <<<"$1"' _ "$OUT"; rm -f "$R/handoff/FIX-ZT-R"*.md

########################################################################
echo "== F 規則 1f 凍結上限（lib-release.sh freeze_limit_pump；使用者 2026-12-09）：rc.1 凍結 >24h 或 backport ≥3 → 每線每條件推 PM 一次"
P1=$SRC/scripts/pump.sh
chk "F0 pump.sh 在 --lines（rl=）之後呼叫 freeze_limit_pump \"\$rl\" \"\$RPM\"（出版專用 rel-pm，2026-12-10）"  bash -c 'a=$(grep -n "^rl=\$(bash \"\$ROOT/scripts/release.sh\" --lines" "$1" | cut -d: -f1); b=$(grep -nx "freeze_limit_pump \"\$rl\" \"\$RPM\"" "$1" | cut -d: -f1); [ -n "$a" ] && [ -n "$b" ] && [ "$a" -lt "$b" ]' _ "$P1"
base f1; agent_st wD:pW idle
CUTF=$HOME/.local/state/oh-my-moda/release/cut; BPF=$HOME/.local/state/oh-my-moda/release/backports; mkdir -p "$CUTF"
cutrec() { printf '# cut v%s\n# main %s\n# time %s\n# source release.sh\n# tasks ZT-901\n' "$1" "$(g rev-parse main)" "$(date -d "-$2 hours" -Iseconds)" > "$CUTF/v$1.txt"; }   # <X.Y.Z> <幾小時前>
printf '#!/usr/bin/env bash\necho "$*" >> "%s/ci-args"; cat "%s/ci-out"\n' "$G" "$G" > "$R/scripts/ci-result.sh"
ciout() { printf '%s\n' "$1" > "$G/ci-out"; }
RL='LINES open=v0.10.0
LINE 0.9.0 mainline last=- slot=- deployed=no tasks=ZT-901 prior=0 deferred= base=- cut=abc1234 picks=0 reverts=0 rc1=pending
LINE 0.8.0 mainline last=v0.8.0-rc.2 slot=1 deployed=side tasks=ZT-902 prior=0 deferred= base=v0.8.0-rc.2 cut=abc1234 picks=0 reverts=0 rc1=ok'
fzr() { OUT=$(cd "$R" && bash -c '. scripts/lib-roles.sh; . scripts/lib-release.sh; push() { printf "PUSH %s|%s|%s|%s\n" "$1" "$2" "$3" "$4"; touch "$COORD/.pump/${1//[^A-Za-z0-9_-]/_}"; }; freeze_limit_pump "$1" wD:pW' _ "$RL" 2>&1); }
cutrec 0.9.0 25; cutrec 0.8.0 100; ciout "CI PASS 4242"
fzr
chk "F1 凍結 25h 仍 rc1=pending、main CI PASS → 推 PM（key freeze-rc1-v0_9_0），建議 --abandon 0.9.0 從 main 重切"  bash -c 'grep -q "^PUSH freeze-rc1-v0_9_0|315360000|wD:pW|.*待正式線 v0.9.0 凍結 2[45] 小時.*main 的 CI build-test 成功（CI PASS 4242）.*release-plan.sh --abandon 0.9.0" <<<"$1"' _ "$OUT"
chk "F1 只看 build-test：ci-result.sh --sha main --timeout 0 --require ''"  bash -c 'grep -qx -- "--sha main --timeout 0 --require " "$1"' _ "$G/ci-args"
chk "F1 rc1=ok 的線（v0.8.0）即使切點很舊也不推；條件不成立的 bp 不推"  bash -c '[ "$(grep -c "^PUSH" <<<"$1")" = 1 ]' _ "$OUT"
chk "F1 記 patrol.log [pump] 凍結上限"                       bash -c 'grep -q "\[pump\] 凍結上限 v0.9.0（rc1）→ PM" "$1"' _ "$R/docs/coordination/patrol.log"
chk "F1 狀態檔在 \$COORD/.pump/"                             test -e "$R/docs/coordination/.pump/freeze-rc1-v0_9_0"
: > "$G/ci-args"; fzr
chk "F2 同一線同一條件只推一次（也不再查 CI）"             bash -c '[ -z "$1" ] && [ ! -s "$2" ]' _ "$OUT" "$G/ci-args"
rm -f "$R/docs/coordination/.pump/freeze-"*; cutrec 0.9.0 23; fzr
chk "F3 凍結 23h（< 24h）→ 不推"                            eq "$OUT" ""
FREEZE_MAX_S=3600 fzr
chk "F3 FREEZE_MAX_S 可調（1h）→ 推"                        out_has "PUSH freeze-rc1-v0_9_0|"
rm -f "$R/docs/coordination/.pump/freeze-"*; cutrec 0.9.0 30; ciout "CI FAIL 4243 tests=a::b"; fzr
chk "F4 main CI 不是成功 → 訊息要先修 main，不直接建議 --abandon"  bash -c 'grep -q "^PUSH freeze-rc1-v0_9_0|.*main 的 CI build-test 目前不是成功（CI FAIL 4243 tests=a::b）.*先請 lead 修好 main" <<<"$1"' _ "$OUT"
rm -f "$R/docs/coordination/.pump/freeze-"*; ciout ""; fzr
chk "F4 ci-result 沒有輸出也算不是成功"                    out_has "（ci-result.sh 沒有輸出）"
rm -f "$R/docs/coordination/.pump/freeze-"* "$CUTF/v0.9.0.txt"; ciout "CI PASS 4244"
{ echo "# branch key ver head main flags"
  echo "ZT-901-backport-v0.9.0 ZT-901 0.9.0 - $(g rev-parse main) -"; echo "ZT-901-backport-v0.9.0 ZT-901 0.9.0 $(g rev-parse main) $(g rev-parse main) -"
  echo "ZT-902-backport-v0.9.0 ZT-902 0.9.0 - $(g rev-parse main) -"; echo "ZT-903-backport-v0.8.0 ZT-903 0.8.0 - $(g rev-parse main) -"; } > "$BPF"
fzr
chk "F5 backport 2 個（同分支重複登記算 1、別條線不算）→ 不推"  eq "$OUT" ""
echo "ZT-904-backport-v0.9.0 ZT-904 0.9.0 - $(g rev-parse main) -" >> "$BPF"; fzr
chk "F5 backport 3 個 → 推 PM（key freeze-bp-v0_9_0），列出分支、建議 --abandon"  bash -c 'grep -q "^PUSH freeze-bp-v0_9_0|.*已登記 3 個 backport 分支（ZT-901-backport-v0.9.0 ZT-902-backport-v0.9.0 ZT-904-backport-v0.9.0 ）.*--abandon 0.9.0" <<<"$1"' _ "$OUT"
rm -f "$R/docs/coordination/.pump/freeze-"*; agent_st wD:pW working; : > "$G/ci-args"; fzr
chk "F6 PM 忙碌 → 不推、不記狀態、不查 CI（下一輪再試）"   bash -c '[ -z "$1" ] && [ ! -e "$2" ] && [ ! -s "$3" ]' _ "$OUT" "$R/docs/coordination/.pump/freeze-bp-v0_9_0" "$G/ci-args"
agent_st wD:pW idle; fzr
chk "F6 PM 回到 idle → 推"                                 out_has "PUSH freeze-bp-v0_9_0|"

echo "== G 規則 2 pane cwd 退路（lib-roles.sh swe_facts <label> [cwd…]；2026-12-12 swe-1352）"
base g; swe swe-11 ZT-901 1; rm -f "$R/handoff/ZT-901-swe-11.md"
u 'swe_facts swe-77'; chk "G1 無派工單、無 cwd → unknown"          bash -c 'grep -q "^unknown	?	" <<<"$1"' _ "$OUT"
u "swe_facts swe-77 '' '$R-wt/ZT-901-swe-11/oh-my-moda'"; chk "G2 foreground_cwd 在 ZT-901-swe-11 worktree → handoff（提示 task_pr.py 開 PR）"  bash -c 'grep -q "^handoff	ZT-901	.*task_pr.py open ZT-901" <<<"$1"' _ "$OUT"
printf '**Task ID:** ZT-901\n**分支：** ZT-901-swe-11\n**Worktree:** %s\n' "$R-wt/ZT-901-swe-11" > "$R/handoff/ZT-901-merge-platform.md"; touch -d '-2 hours' "$R/handoff/ZT-901-merge-platform.md"
u "swe_facts swe-77 '$R-wt/ZT-901-swe-11'"; chk "G3 PR 紀錄指向該 worktree（即使比最新 commit 舊）→ wait（規則 2 關 tab）"  bash -c 'grep -q "^wait	ZT-901	" <<<"$1"' _ "$OUT"

swe swe-12 ZT-902 0 $'\n## Reply\n### 結論（請 Lead 裁決）\n已在 main 完整實作，本分支無額外變更。'
u 'swe_facts swe-12'; chk "G4 派工單 Reply 寫請 Lead 裁決、分支 0 commit → decide（不再以 dev 催 swe，2026-12-14 SA-216）"  bash -c 'grep -q "^decide	ZT-902	" <<<"$1"' _ "$OUT"
u "python3 -I scripts/py/lead_nudge.py --root \"\$ROOT\" decide swe-12 ZT-902 3"; chk "G5 decide 給 lead 的訊息：結案或重派、關 swe-12 tab、依 backlog 自行派工不請示"  bash -c 'grep -qF "swe-12 回報 ZT-902 無變更" <<<"$1" && grep -qF "herdr tab close 關 swe-12" <<<"$1" && grep -qF "不要請示" <<<"$1" && grep -qF "backlog Pending=3" <<<"$1"' _ "$OUT"
echo "== L 規則 1／1b 出版鎖競爭（PUMP-release-lock-race 2026-12-22）：規則 1 本輪背景啟動出版 → 1b 本輪不跑 --promote"
# pump.sh 沒有 dry 模式：抽出「# 1 出版」到「# 1e」之間的規則本體，以假 release.sh（記呼叫、--promote 時試搶鎖）與函式替身執行
LD=$E/lk; mkdir -p "$LD/scripts/py" "$LD/coord/.pump"
awk '/^# 1 出版/{f=1} /^# 1e /{f=0} f' "$SRC/scripts/pump.sh" > "$LD/rule1.sh"
cat > "$LD/scripts/release.sh" <<'EOF'
#!/usr/bin/env bash
c=$(dirname "$0")/../calls; lk=$(dirname "$0")/../coord/.release.lock
case "${1:-}" in
  --dry-check) echo "RELEASE ${LK_DRY:-WOULD-RUN v0.9.0-rc.1 main abc1234}" ;;
  --promote) exec 9>"$lk"; flock -n 9 || { echo promote-skip >> "$c"; echo "PROMOTE SKIP 出版進行中"; exit 0; }
             echo promote >> "$c"; sleep 1; echo "PROMOTE WAIT v0.8.0 尚未驗收判定：ZT-901" ;;
  "") exec 9>"$lk"; flock -n 9 || { echo publish-skip >> "$c"; exit 0; }; echo publish >> "$c" ;;
esac
EOF
lrun() { rm -f "$LD/calls" "$LD/plog"; LK_DRY=$1 bash -c '
  ROOT=$1; COORD=$1/coord; HANDOFF_DIR=$1/handoff; RS=oh-my-moda; FINISHING=""
  log() { echo "[$1] ${*:2}" >> "$ROOT/plog"; }; release_cut() { echo abc1234; }; plan_all() { :; }; batch_open() { :; }
  git() { case "$*" in *"diff --quiet"*) return 1 ;; esac; }
  . "$ROOT/rule1.sh"; wait' _ "$LD"; sleep 2; }
OUT=$(cat "$LD/rule1.sh"); chk "L0 抽出規則 1／1b 本體（含 --promote 與背景出版）"  bash -c 'grep -qF -- "--promote" <<<"$1" && grep -qF "setsid nohup bash" <<<"$1"' _ "$OUT"
echo "keep" > "$LD/coord/.pump/promote-wait-ids"
mkdir -p "$LD/handoff"; cp "$SRC/scripts/py/rc_consent.py" "$LD/scripts/py/"; printf 'RC CONSENT 0.9.0-rc.1\n' > "$LD/handoff/RC-consent-0.9.0-rc.1.md"   # 書面同意閘門（rc_consent.py）：有同意才啟動
lrun "WOULD-RUN v0.9.0-rc.1 main abc1234"; OUT=$(cat "$LD/calls" "$LD/plog" 2>/dev/null)
chk "L1 規則 1 本輪已啟動出版 → 出版取得鎖並執行（不是 publish-skip）"  bash -c 'grep -qx publish "$1" && ! grep -qx publish-skip "$1"' _ "$LD/calls"
chk "L1 1b 本輪不呼叫 --promote"                                       bash -c '! grep -q "^promote" "$1"' _ "$LD/calls"
chk "L1 patrol.log 記 release 啟動且註明本輪略過 1b"                     grep -qF "本輪略過 1b" "$LD/plog"
chk "L1 略過 1b 時不動 promote-wait-ids（規則 6 正式版阻斷項排序不中斷）"  bash -c '[ "$(cat "$1")" = keep ]' _ "$LD/coord/.pump/promote-wait-ids"
rm -f "$LD/handoff/RC-consent-0.9.0-rc.1.md"; lrun "WOULD-RUN v0.9.0-rc.1 main abc1234"; OUT=$(cat "$LD/calls" "$LD/plog" 2>/dev/null)
chk "L1c 無同意 → 不啟動出版（calls 無 publish）"                      bash -c '! grep -q "^publish" "$1"' _ "$LD/calls"
chk "L1c 無同意 → 推進器紀錄寫待同意，並記下判定（.pump/rc-consent-pending）"  bash -c 'grep -qF "待同意" "$1" && grep -qF "RC CONSENT NONE" "$2"' _ "$LD/plog" "$LD/coord/.pump/rc-consent-pending"
printf 'RC CONSENT 0.9.0-rc.1\n' > "$LD/handoff/RC-consent-0.9.0-rc.1.md"; lrun "WOULD-RUN v0.9.0-rc.1 main abc1234"
chk "L1d 同意檔齊備後下一輪啟動，並清除待同意記錄"                     bash -c 'grep -qx publish "$1" && [ ! -e "$2" ]' _ "$LD/calls" "$LD/coord/.pump/rc-consent-pending"
lrun "SKIP 沒有新的相關變動"; OUT=$(cat "$LD/calls" "$LD/plog" 2>/dev/null)
chk "L2 規則 1 本輪沒有啟動出版 → 1b 照常 --promote、不啟動出版"      bash -c 'grep -qx promote "$1" && ! grep -q "^publish" "$1"' _ "$LD/calls"
chk "L2 1b 的 PROMOTE WAIT 照常寫 promote-wait-ids"                    bash -c '[ "$(cat "$1")" = ZT-901 ]' _ "$LD/coord/.pump/promote-wait-ids"
########################################################################
e2e_safe_end
e2e_finish
