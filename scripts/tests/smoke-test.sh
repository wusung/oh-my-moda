#!/usr/bin/env bash
# smoke-test.sh — 流程腳本煙霧測試：dashboard-data.sh（假 repo 實跑、驗 JSON）、patrol.sh／pump.sh（語法＋可 source 的函式單測）
#
# 用法：
#   bash scripts/tests/smoke-test.sh                 # 測本 repo 工作樹的 scripts/
#   SRC=<repo 根> bash scripts/tests/smoke-test.sh   # 測別的 checkout 的 scripts/（只讀）
#   E2E_KEEP=1 …                                     # 保留暫存目錄（路徑印到 stderr）
#   SMOKE_SRC_IGNORE=<PCRE> …                        # SAFE 的 SRC git status 比對再多排除的路徑（其他 agent 同時改檔時用）
# 隔離（共用框架 scripts/tests/lib-e2e.sh）：
#   - 假 repo＋假 HOME（fresh）；被測腳本複製進假 repo 並改指向假 repo；PATH 前置假 cargo／herdr／rg。
#   - 本檔另在暫存目錄放一支「可設定回應」的假 herdr（tab／pane list、agent get、pane read、agent read 由 $FH 目錄的檔案決定），
#     其餘子指令交給 fake-bin/herdr；全部呼叫都記到 $E_LOG/herdr.log。不連任何真 herdr。
#   - patrol.sh／pump.sh 沒有 dry-run／唯讀旗標，主流程會 prompt herdr、改 main ref、關 tab → 不跑主流程，
#     只做 bash -n、靜態檢查，並 source lib-roles.sh／lib-batch.sh／lib-release.sh 對兩支共用的純函式與 herdr 包裝做單測。
#   - SAFE：SRC git status（排除其他 agent 會同時新增的 scripts/tests/ 與 oh-my-moda/deny.toml）、真 HOME 出版狀態、
#     真 repo /home/ubuntu/Workspace/oh-my-moda 的 e2e 痕跡（存在時）前後比對。
# 相依：bash、git、jq、coreutils、GNU grep（-P）、sed、awk、flock。不需要 rg、python、herdr、cargo。
# 契約：最後一行 `E2E PASS <n>` 或 `E2E FAIL <失敗數>/<總數>`；exit 0／1；ABORT exit 2。
set -u
export OMMD_RELEASE_ENABLE_TEST=1   # release.sh 已停用（2026-12-25）；本測試在沙盒驗既有邏輯
SCRIPT_DIR=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=scripts/tests/lib-e2e.sh
. "$SCRIPT_DIR/lib-e2e.sh"
[ $# -eq 0 ] || { echo "用法：bash scripts/tests/smoke-test.sh（不接受參數；環境變數見檔頭）" >&2; exit 2; }
# SRC 工作樹比對排除其他 agent 同時新增／修改的路徑（覆寫 lib-e2e.sh 的版本；e2e_init／e2e_safe_end 都呼叫它）
SMOKE_SRC_IGNORE=${SMOKE_SRC_IGNORE:-}   # 額外排除的路徑（PCRE，相對 repo 根），例：'scripts/ci-[^/]*\.sh'
e2e_src_status() { GIT_OPTIONAL_LOCKS=0 git -C "$SRC" status --porcelain 2>&1 | grep -vP "^.. \"?(scripts/tests/|oh-my-moda/deny\.toml${SMOKE_SRC_IGNORE:+|$SMOKE_SRC_IGNORE})"; }
e2e_init ommd-smoke-e2e

# ── 可設定回應的假 herdr ────────────────────────────────────────────────
FH=$E/fh; mkdir -p "$FH/agent" "$FH/screen" "$FH/aread"
mv "$E/bin/herdr" "$E/bin/herdr.base"
cat > "$E/bin/herdr" <<'EOF'
#!/usr/bin/env bash
# 假 herdr（smoke-test 用）：讀 $FH 下的檔案回應；沒有對應檔案就交給 herdr.base（只記錄、回空結果）。
log=${E_LOG:?}; d=${FH:?}
k() { printf '%s' "${1//[^A-Za-z0-9]/_}"; }
case "${1:-} ${2:-}" in
  "tab list")   [ -f "$d/tabs.json" ]  && { printf '%s\n' "herdr $*" >> "$log/herdr.log"; cat "$d/tabs.json"; exit 0; } ;;
  "pane process-info") cat "$d/procinfo.json" 2>/dev/null; exit 0 ;;
  "pane list")  [ -f "$d/panes.json" ] && { printf '%s\n' "herdr $*" >> "$log/herdr.log"; cat "$d/panes.json"; exit 0; } ;;
  "agent get")  f=$d/agent/$(k "${3:-}");  [ -f "$f" ] && { printf '%s\n' "herdr $*" >> "$log/herdr.log"; cat "$f"; exit 0; } ;;
  "pane read")  f=$d/screen/$(k "${3:-}"); printf '%s\n' "herdr $*" >> "$log/herdr.log"; [ -f "$f" ] && { cat "$f"; exit 0; }; exit 1 ;;
  "agent read") f=$d/aread/$(k "${3:-}");  printf '%s\n' "herdr $*" >> "$log/herdr.log"; [ -f "$f" ] && cat "$f"; exit 0 ;;
esac
exec "$(dirname "$0")/herdr.base" "$@"
EOF
chmod +x "$E/bin/herdr"; export FH
fk() { printf '%s' "${1//[^A-Za-z0-9]/_}"; }
agent_st() { printf '{"result":{"agent":{"agent":"%s","agent_status":"%s"}}}\n' "$2" "$3" > "$FH/agent/$(fk "$1")"; }   # <pane> <agent> <status>
hlog_n() { wc -l < "$E_LOG/herdr.log" 2>/dev/null || echo 0; }
hlog_since() { tail -n +"$(( $1 + 1 ))" "$E_LOG/herdr.log" 2>/dev/null; }

# u '<snippet>'：在假 repo 內新開 bash，source lib-roles.sh＋lib-release.sh 後執行 snippet；輸出存 OUT，回傳 snippet 的結束碼
u() { local rc; OUT=$(cd "$R" && bash -c '. scripts/lib-roles.sh && . scripts/lib-release.sh || exit 99; '"$1" 2>&1); rc=$?; return $rc; }
fexists() { [ -e "$1" ]; }
jqf() { jq -e "$2" "$1" >/dev/null 2>&1; }   # <檔案> <jq 條件>
pf()  { jq -r --arg k "$1" '.[] | select(.key==$k) | .value' "$D/pipeline.json"; }
vf()  { jq -r --arg v "$1" ".[] | select(.version==\$v) | .$2" "$D/versions.json"; }

########################################################################
echo "== S0 靜態：被測腳本語法與 dry-run 旗標"
for s in dashboard-data.sh patrol.sh pump.sh lib-roles.sh lib-batch.sh lib-release.sh; do
  OUT=$(bash -n "$SRC/scripts/$s" 2>&1)
  chk "S0 bash -n $s"  eq "$OUT" ""
done
for s in patrol.sh pump.sh; do
  OUT=$(grep -nP -- '--dry|DRY_RUN|--read-only|getopts' "$SRC/scripts/$s")
  chk "S0 $s 沒有 dry-run／唯讀旗標（因此只做語法與函式單測，不跑主流程）"  bash -c '! grep -qP -- "(^|[^-])--dry-run|DRY_RUN|--read-only|getopts" "$1"' _ "$SRC/scripts/$s"
  OUT=$(grep -n 'lib-roles.sh' "$SRC/scripts/$s")
  chk "S0 $s 以 \$(dirname \"\$0\")/lib-roles.sh 載入共用設定（複製到假 repo 後不會回指真 repo）"  out_has '. "$(dirname "$0")/lib-roles.sh"'
done

########################################################################
echo "== S1 dashboard-data.sh：假 repo 出版 rc.1 後產出 JSON"
fresh s1
task ZT-901 swe-1 a.rs "A v1"; rel
chk "S1 前置：release.sh 出 v0.2.0-rc.1"                 last_re '^RELEASE PASS v0\.2\.0-rc\.1$'
task ZT-902 swe-1 b.rs "B v1"                    # 開放線 v0.3.0 的未出版任務
setst ZT-903 Pending; setst ZT-904 Redo
printf '%s [release] PASS v0.2.0-rc.1\n%s [batch] e2e 批次紀錄\n%s [patrol] e2e 巡邏\n' "$(date '+%F %T')" "$(date '+%F %T')" "$(date '+%F %T')" >> "$R/docs/coordination/patrol.log"
cat > "$FH/tabs.json" <<'EOF'
{"result":{"tabs":[{"tab_id":"t1","label":"1"},{"tab_id":"t2","label":"lead"},{"tab_id":"t3","label":"pm"},{"tab_id":"t4","label":"platform"}]}}
EOF
cat > "$FH/panes.json" <<'EOF'
{"result":{"panes":[{"pane_id":"wD:p1","tab_id":"t1","agent":null},{"pane_id":"wD:pT","tab_id":"t2","agent":"claude","agent_status":"idle"},
{"pane_id":"wD:pW","tab_id":"t3","agent":"claude","agent_status":"working"},{"pane_id":"wD:pZ","tab_id":"t4","agent":"claude","agent_status":"done"}]}}
EOF
agent_st wD:pT claude idle; agent_st wD:pW claude working; agent_st wD:pZ claude "done"
D=$G/dash; mkdir -p "$D"; s0=$(snap); h0=$(hlog_n)
OUT=$(cd "$R" && bash scripts/dashboard-data.sh "$D" 2>&1); rc=$?
s1=$(snap); hcalls=$(hlog_since "$h0")
chk "S1 dashboard-data 結束碼 0"                          eq "$rc" 0
chk "S1 最後一行 DASHBOARD-DATA <輸出目錄>"               last_re "^DASHBOARD-DATA \Q$D\E \d{4}-\d\d-\d\d \d\d:\d\d:\d\d$"
chk "S1 唯讀：假 repo 的 ref／HEAD／status／handoff 不變"  eq "$s0" "$s1"
OUT=$hcalls
chk "S1 只查詢 herdr（沒有 agent prompt／pane run／send-text／tab close）"  bash -c '! grep -qP "^herdr (agent prompt|pane run|pane send-|tab close|tab create)" <<<"$1"' _ "$hcalls"
chk "S1 有呼叫 herdr tab list／pane list"                 bash -c 'grep -q "^herdr tab list" <<<"$1" && grep -q "^herdr pane list" <<<"$1"' _ "$hcalls"
for n in roles merges pipeline backlog events integrations backlog_items dev_commits batch_tasks versions workaudit; do
  OUT=$(jq -c 'type' "$D/$n.json" 2>&1)
  chk "S1 $n.json 可被 jq 解析且為陣列"                  jqf "$D/$n.json" 'type=="array"'
  OUT=$(head -1 "$D/$n.csv" 2>&1)
  chk "S1 $n.csv 存在"                                   fexists "$D/$n.csv"
done
OUT=$(cat "$D/pipeline.json")
chk "S1 pipeline 六個 key 齊全且都是字串"                 jqf "$D/pipeline.json" '([.[].key]|sort)==(["main","上次出版","已部署版本","待出版 commit","最近出版","進行中批次"]|sort) and all(.[]; (.value|type)=="string" and (.detail|type)=="string")'
chk "S1 pipeline 已部署版本＝v0.2.0-rc.1"                 eq "$(pf 已部署版本)" v0.2.0-rc.1
chk "S1 pipeline main＝main 的短 hash"                    eq "$(pf main)" "$(g log -1 --format=%h main)"
chk "S1 pipeline 上次出版＝v0.2.0-rc.1"                   eq "$(pf 上次出版)" v0.2.0-rc.1
chk "S1 pipeline 待出版 commit 為非負整數且 ≥1"           bash -c '[[ $1 =~ ^[0-9]+$ ]] && [ "$1" -ge 1 ]' _ "$(pf '待出版 commit')"
chk "S1 pipeline 進行中批次＝無"                          eq "$(pf 進行中批次)" 無
OUT=$(cat "$D/versions.json")
chk "S1 versions 每列欄位型別（version 版號字串、rc_count 數字、其餘字串）"  jqf "$D/versions.json" 'length>=2 and all(.[]; (.version|test("^v[0-9]+\\.[0-9]+\\.[0-9]+$")) and (.rc_count|type)=="number" and (.state|type)=="string" and (.latest_rc|type)=="string" and (.tasks|type)=="string" and (.deployed|type)=="string")'
chk "S1 versions v0.2.0：待正式（功能凍結）、latest_rc＝0.2.0-rc.1、rc_count＝1"  bash -c '[ "$1|$2|$3" = "待正式（功能凍結）|0.2.0-rc.1|1" ]' _ "$(vf v0.2.0 state)" "$(vf v0.2.0 latest_rc)" "$(vf v0.2.0 rc_count)"
chk "S1 versions v0.2.0 deployed＝主執行檔 0.2.0-rc.1、tasks 含 ZT-901"  bash -c '[ "$1" = "主執行檔 0.2.0-rc.1" ] && grep -qw ZT-901 <<<"$2"' _ "$(vf v0.2.0 deployed)" "$(vf v0.2.0 tasks)"
chk "S1 versions 開放線 v0.3.0：開發中、tasks＝ZT-902、有 plan 欄"  bash -c '[ "$1" = "開發中（下一版，尚未出 rc）" ] && [ "$2" = ZT-902 ] && [ -n "$3" ]' _ "$(vf v0.3.0 state)" "$(vf v0.3.0 tasks)" "$(vf v0.3.0 plan)"
OUT=$(cat "$D/backlog.json")
chk "S1 backlog 各狀態 count 為數字、總和＝15"            jqf "$D/backlog.json" 'all(.[]; (.count|type)=="number" and (.status|type)=="string") and (map(.count)|add)==15'
chk "S1 backlog Pending＝1、Redo＝1、Deployed＝13"        jqf "$D/backlog.json" '(map({(.status):.count})|add) == {"Deployed":13,"Pending":1,"Redo":1}'
chk "S1 backlog_items 15 項，第一項 ZT-901、欄位齊全"     jqf "$D/backlog_items.json" 'length==15 and .[0].id=="ZT-901" and all(.[]; has("id") and has("source") and has("item") and has("status") and has("priority"))'
OUT=$(cat "$D/dev_commits.json")
chk "S1 dev_commits 含 ZT-902（hash 為 7+ 位 hex）"       jqf "$D/dev_commits.json" 'length>=1 and any(.[]; .subject|test("ZT-902")) and all(.[]; .hash|test("^[0-9a-f]{7,}$"))'
OUT=$(cat "$D/roles.json")
chk "S1 roles：略過 tab「1」，lead／pm／platform 三列（常駐、moda、狀態取自 herdr）"  jqf "$D/roles.json" 'length==3 and (map(.role)==["lead","pm","platform"]) and all(.[]; .kind=="常駐" and .runner=="moda") and (map(.status)==["idle","working","done"])'
chk "S1 roles.csv 第一列為欄名"                           bash -c '[ "$(head -1 "$1")" = "\"role\",\"kind\",\"pane\",\"runner\",\"status\",\"task\",\"stage\",\"detail\"" ]' _ "$D/roles.csv"
OUT=$(cat "$D/events.json")
chk "S1 events 取自 patrol.log（最新在前、有 time／tag／message）"  jqf "$D/events.json" 'length>=3 and .[0].tag=="patrol" and all(.[]; has("time") and has("tag") and has("message"))'
chk "S1 integrations 只收 [integrate]／[batch]"           jqf "$D/integrations.json" 'length>=1 and all(.[]; .tag=="batch" or .tag=="integrate")'
chk "S1 merges／batch_tasks 無合併單時為空陣列"           bash -c 'jq -e "length==0" "$1" >/dev/null && jq -e "length==0" "$2" >/dev/null' _ "$D/merges.json" "$D/batch_tasks.json"

########################################################################
echo "== S2 lib-batch.sh 純函式（batch-merge／batch-done／pump 共用）"
chk "S2 batch_branch_ok 合法分支"                         u 'batch_branch_ok batch-20261208-1653'
chk "S2 batch_branch_ok 擋選項、空字串、..、空白"         u '! batch_branch_ok -x && ! batch_branch_ok "" && ! batch_branch_ok "a..b" && ! batch_branch_ok "a b"'
chk "S2 batch_msg_ok 標準合併訊息"                        u "batch_msg_ok \"Merge branch 'ZT-1-swe-1' into batch-1\" batch-1 && batch_msg_ok 'Merge main into batch-1（同步）' batch-1"
chk "S2 batch_msg_ok 拒絕非標準訊息與別的批次"            u "! batch_msg_ok 'fix stuff' batch-1 && ! batch_msg_ok \"Merge branch 'ZT-1-swe-1' into batch-2\" batch-1"
chk "S2 batch_lock_file"                                  u '[ "$(batch_lock_file /c 7)" = /c/.batch-7.lock ]'
chk "S2 batch_branch_of：<TaskID>、<TaskID>-…、任何 Task ID 配 RELEASE-v<X.Y.Z>-<slug>（2026-12-09）"  u 'batch_branch_of ZT-1 ZT-1 && batch_branch_of ZT-1 ZT-1-swe-2 && batch_branch_of FIX-LOOP-TEST-FAILURES-001 RELEASE-v0.2.0-fix-loop-tests && batch_branch_of ZT-1 RELEASE-v10.20.3-a.b_c'
chk "S2 batch_branch_of 擋：別的 Task ID、RELEASE-v 沒有 slug／版號不完整／前導零、前綴相同的 ID"  u '! batch_branch_of ZT-1 ZT-2-x && ! batch_branch_of ZT-1 RELEASE-v0.2.0 && ! batch_branch_of ZT-1 RELEASE-v0.2-x && ! batch_branch_of ZT-1 RELEASE-v0.02.0-x && ! batch_branch_of ZT-1 ZT-10-x && ! batch_branch_of ZT-1 xRELEASE-v0.2.0-a'
chk "S2 batch-merge.sh 以 batch_branch_of 判斷分支歸屬（不再寫死 <TaskID>-*）"  bash -c 'grep -q "^  batch_branch_of \"\$tid\" \"\$br\" ||" "$1" && ! grep -qF "\$br == \"\$tid\"-*" "$1"' _ "$SRC/scripts/batch-merge.sh"
chk "S2 quote_text 去反引號與控制字元並加 > 前綴"         u '[ "$(printf "a\`b\x01c\nd\n" | quote_text)" = "$(printf "> abc\n> d")" ]'

echo "== S3 lib-roles.sh：source 無副作用、訊息與歸屬"
h0=$(hlog_n); l0=$(wc -l < "$R/docs/coordination/patrol.log")
chk "S3 source 成功、ROOT 指向假 repo、WS＝wD"            u '[ "$ROOT" = "$PWD" ] && [ "$WS" = wD ] && [ "${RESIDENT[lead]}" = wD:pT ] && [ "$CAP" -ge 1 ]'
chk "S3 source 時不呼叫 herdr、不寫 patrol.log"           bash -c '[ "$(wc -l < "$1/herdr.log")" = "$2" ] && [ "$(wc -l < "$3")" = "$4" ]' _ "$E_LOG" "$h0" "$R/docs/coordination/patrol.log" "$l0"
chk "S3 msg_for pm／sa／triage 含路徑與 NS 附註"          u 'msg_for pm | grep -qF "$BACKLOG" && msg_for sa | grep -qF "$SA_DIR/README.md" && msg_for triage | grep -qF "$HANDOFF_DIR" && msg_for pm | grep -qF "不要載入任何 skill"'
chk "S3 msg_for triage：RELEASE-fail 預設以出版線為基底修（backport-register.sh＋RELEASE-v<X.Y.Z>-<slug> forward-merge）"  u 'msg_for triage | grep -qF "backport-register.sh <TaskID> <X.Y.Z>" && msg_for triage | grep -qF "RELEASE-v<X.Y.Z>-<slug>"'
chk "S3 msg_for sa 無 stderr（反引號不得觸發指令替換，2026-12-12 b701d9f3 迴歸）且含 README 標記行全文"  u 'm=$(msg_for sa 2>"$PWD/.msgfor.err"); e=$(cat "$PWD/.msgfor.err"); rm -f "$PWD/.msgfor.err"; [ -z "$e" ] && grep -qF "標記行一律寫成 \`**已比對到 Claude Code：** vX.Y.Z\`，SA NO-GAP 也用這個 v 版號）" <<<"$m" && grep -qF "SA DONE REQ-xxx" <<<"$m"'
chk "S3 msg_for 未知角色回 1"                             u '! msg_for swe-1'
chk "S3 owner_for swe-*/test-*/qa-* → wD:pT；常駐角色回 1"  u '[ "$(owner_for swe-3)" = wD:pT ] && [ "$(owner_for qa-1)" = wD:pT ] && ! owner_for lead'
chk "S3 出版專用（2026-12-10）：REL_CAP＝2 獨立於 CAP（＝2，2026-12-12 改 1（NIM 限流）、同日改 2、改回 1，2026-12-13 再改 2（使用者：「把 swe 改為2個。以免遇到類似問題」：單一 swe 卡住占滿名額））、rel-* 不在 RESIDENT（用完即關）、owner_for rel-swe-3 → wD:pT"  u '[ "$REL_CAP" = 2 ] && [ "$CAP" = 2 ] && [[ " ${!RESIDENT[*]} " != *rel* ]] && [ "$(owner_for rel-swe-3)" = wD:pT ]'
chk "S3 log 寫入 patrol.log（時間＋[tag]）"               u 'log smoke "hello e2e" && tail -1 "$LOG" | grep -qP "^\d{4}-\d\d-\d\d \d\d:\d\d:\d\d \[smoke\] hello e2e$"'

echo "== S4 lib-roles.sh：驗收檔／交接單解析"
A=$G/acc.md; printf '# 驗收\n**分類：** 實作缺陷\nACCEPTANCE FAIL\n## 重驗（部署 abc）\n**分類：** 需求待釐清\n' > "$A"
chk "S4 acc_latest 只取最後一個「## 重驗」之後"           u "acc_latest < '$A' | head -1 | grep -q '^## 重驗' && ! acc_latest < '$A' | grep -q 實作缺陷"
chk "S4 needs_clarify：最新一輪待釐清 → 真"               u "needs_clarify '$A'"
printf '**釐清完成：** 不需重派，PM 已回覆\n' >> "$A"
chk "S4 釐清完成後 needs_clarify 假、clarify_note／no_redispatch"  u "! needs_clarify '$A' && [ \"\$(clarify_note '$A')\" = '不需重派，PM 已回覆' ] && no_redispatch '$A'"
chk "S4 needs_clarify 檔案不存在 → 假"                    u "! needs_clarify '$G/none.md'"
H=$G/h.md; printf '# 單\n## Reply\nold\n## Reply\nnew1\nnew2\n' > "$H"
chk "S4 reply_section 取最後一個 ## Reply 之後"           u "[ \"\$(reply_section '$H')\" = \"\$(printf 'new1\nnew2')\" ]"

echo "== S5 lib-roles.sh：backlog 查詢（經假 rg）"
chk "S5 pending_count＝1"                                 u '[ "$(pending_count)" = 1 ]'
chk "S5 redo_ids＝ZT-904"                                 u '[ "$(redo_ids)" = "ZT-904 " ]'
chk "S5 redo_next：已派（.redo 開工紀錄）→ 不重派；之後 PR 紀錄歸檔（lead 作廢 task PR，2026-12-17 SA-180）→ 重派 ZT-904"  u 'm=$COORD/.redo-ZT-904; a=$HANDOFF_DIR/archive/ZT-904-merge-platform-pr9.md; mkdir -p "${a%/*}"; [ "$(redo_next)" = ZT-904 ] || exit 1; echo $(( $(date +%s) - 100 )) > "$m"; r1=$(redo_next); echo x > "$a"; r2=$(redo_next); touch -d @$(( $(date +%s) - 200 )) "$a"; r3=$(redo_next); rm -f "$m" "$a"; [ -z "$r1" ] && [ "$r2" = ZT-904 ] && [ -z "$r3" ]'
chk "S5 redo_next：PR 紀錄未合入且晚於改 Redo → 不重派；有「已合入」行（2026-12-20 SA-096）或早於改 Redo → 重派（merge_record.py）"  u 'w=$ROOT-wt/ZT-904-swe-9 mr=$HANDOFF_DIR/ZT-904-merge-platform.md; git -C $ROOT worktree add -q -b ZT-904-swe-9 "$w" main && git -C "$w" commit -q --allow-empty -m wip || exit 1; printf "**Worktree:** %s\n**Head：** %040d\n" "$w" 0 > "$mr"; r1=$(redo_next); s1=$(merge_facts "$mr" | cut -f1)
  printf "**已合入：** PR #9 abc（pr_merge.py）\n" >> "$mr"; r2=$(redo_next); s2=$(merge_facts "$mr" | cut -f1); sed -i "/已合入/d" "$mr"; touch -d @1 "$mr"; r3=$(redo_next); rm -f "$mr"; git -C $ROOT worktree remove --force "$w"; echo "$s1/$r1 $s2/$r2 $r3"; [ "$s1" = pending ] && [ -z "$r1" ] && [ "$s2" = done ] && [ "$r2" = ZT-904 ] && [ "$r3" = ZT-904 ]'
chk "S5 merge_facts：退回後才寫入／移除「**暫緩合併：**」行（紀錄比 verify-fail 新）、退回 head＝紀錄 Head → 仍 fail（派修）；Head 已換 → pending（merge_record.py refail，2026-12-23 PR-HOLD 審查）"  u 'w=$ROOT-wt/ZT-905-swe-9 mr=$HANDOFF_DIR/ZT-905-merge-platform.md vf=$HANDOFF_DIR/ZT-905-verify-fail.md; git -C $ROOT worktree add -q -b ZT-905-swe-9 "$w" main && git -C "$w" commit -q --allow-empty -m wip || exit 1; h=$(git -C "$w" rev-parse HEAD); printf "**Worktree:** %s\n**Head：** %s\n" "$w" "$h" > "$mr"; printf "**來源：** PR #9 CI FAIL（head %s）\n" "$h" > "$vf"; touch -d @$(( $(date +%s) - 100 )) "$vf"
  s1=$(merge_facts "$mr" | cut -f1); printf "**暫緩合併：** 等 backport\n" >> "$mr"; s2=$(merge_facts "$mr" | cut -f1); printf "**Worktree:** %s\n**Head：** %040d\n" "$w" 1 > "$mr"; s3=$(merge_facts "$mr" | cut -f1); rm -f "$mr" "$vf"; git -C $ROOT worktree remove --force "$w"; git -C $ROOT branch -qD ZT-905-swe-9; echo "$s1 $s2 $s3"; [ "$s1" = fail ] && [ "$s2" = fail ] && [ "$s3" = pending ]'
chk "S5 redo_next：backlog 列含 [no-redo-dispatch] → 維持 Redo 但不派、規則 3 的 PM 推播也略過；移除標記 → 派 ZT-904（redo_hold.py，2026-12-20 REDO-hold-SA-058）"  u 'b=$BACKLOG; cp "$b" "$b.bak"; sed -i "s/^| ZT-904 | task 904 /| ZT-904 | task 904 [no-redo-dispatch] /" "$b"; i1=$(redo_ids); r1=$(redo_next); h=$(python3 -I "$ROOT/scripts/py/redo_hold.py" --backlog "$b" filter ZT-903 ZT-904); mv "$b.bak" "$b"; r2=$(redo_next); echo "$i1/$r1/$h/$r2"; [ "$i1" = "ZT-904 " ] && [ -z "$r1" ] && [ "$h" = ZT-903 ] && [ "$r2" = ZT-904 ]'
chk "S5 lead_msg：swe=3/CAP=4＋待派 Redo → 不出現「有空位」、寫明保留 1／可派 0（lead_slots.py，2026-12-22 LEAD-MSG-redo-reserve）"  u 'CAP=4; role_count() { echo 3; }; redo_active() { :; }; redo_next() { echo ZT-904; }; m=$(lead_msg); echo "${m:0:80}"; [[ "$m" != *有空位* ]] && [[ "$m" == *"swe=3/4（保留 Redo 1，Pending 可派 0）"* ]]'
chk "S5 lead_msg：swe=3/CAP=4、沒有待派 Redo → 照常「有空位」、可派 1"  u 'CAP=4; role_count() { echo 3; }; redo_active() { :; }; redo_next() { return 1; }; m=$(lead_msg); echo "${m:0:80}"; [[ "$m" == *"swe=3/4（保留 Redo 0，Pending 可派 1）"*"swe 有空位"* ]]'
chk "S5 lead_msg：swe=2/CAP=4＋Redo（含已在做的 redo_active）→ 照常「有空位」、可派 1"  u 'CAP=4; role_count() { echo 2; }; redo_next() { echo ZT-904; }; redo_active() { :; }; m1=$(lead_msg); redo_next() { return 1; }; redo_active() { echo swe-9:ZT-904; }; m2=$(lead_msg); [[ "$m1" == *"swe=2/4（保留 Redo 1，Pending 可派 1）"*"swe 有空位"* ]] && [[ "$m2" == *"Pending 可派 1）"*"swe 有空位"* ]]'
chk "S5 backlog_status ZT-901＝Deployed、ZT-903＝Pending"  u '[ "$(backlog_status ZT-901)" = Deployed ] && [ "$(backlog_status ZT-903)" = Pending ]'

echo "== S6 lib-roles.sh：herdr 狀態判讀（假 herdr）"
cat > "$FH/tabs.json" <<'EOF'
{"result":{"tabs":[{"tab_id":"t2","label":"lead"},{"tab_id":"t5","label":"swe-1"},{"tab_id":"t6","label":"swe-foo"},{"tab_id":"t7","label":"swe-ommd"},{"tab_id":"t8","label":"qa-1"},{"tab_id":"t9","label":"rel-swe-9"},{"tab_id":"t10","label":"rel-triage"}]}}
EOF
cat > "$FH/panes.json" <<'EOF'
{"result":{"panes":[{"pane_id":"wD:pT","tab_id":"t2"},{"pane_id":"wD:p5","tab_id":"t5"},{"pane_id":"wD:p6","tab_id":"t6"},{"pane_id":"wD:p7","tab_id":"t7"},{"pane_id":"wD:p8","tab_id":"t8"}]}}
EOF
chk "S6 role_count swe＝2（swe-ommd 除外、非數字命名也算）"  u '[ "$(role_count swe)" = 2 ]'
chk "S6 role_count qa＝1、test＝0"                        u '[ "$(role_count qa)" = 1 ] && [ "$(role_count test)" = 0 ]'
chk "S6 role_count rel-swe＝1（rel-triage 不算）；swe 名額不含 rel-swe（仍 2），兩者互不計入"  u '[ "$(role_count rel-swe)" = 1 ] && [ "$(role_count swe)" = 2 ] && [ "$(role_count rel-swe)" -lt "$REL_CAP" ]'
scr() { printf '%b' "$2" > "$FH/screen/$(fk "$1")"; }
scr wD:p7 'ommd 輸出\n\n> '
chk "S6 ommd_status 提示「> 」→ idle"                     u '[ "$(ommd_status wD:p7)" = idle ]'
# 2026-12-26 wD:pDM：ommd 已結束、停在 zsh，畫面判斷認不得提示而回 working，保活與重載都不動作
scr wD:p7 'xx\nborealis ➜  oh-my-moda git:(SA-181-9R-swe-ommd)'
echo '{"result":{"process_info":{"shell_pid":7,"foreground_process_group_id":7}}}' > "$FH/procinfo.json"
chk "S6 前景只剩 shell（zsh ➜ 提示）→ none"             u '[ "$(ommd_status wD:p7)" = none ]'
echo '{"result":{"process_info":{"shell_pid":7,"foreground_process_group_id":8}}}' > "$FH/procinfo.json"
scr wD:p7 'ommd 輸出\n\n> '
chk "S6 前景是其他程式 → 照畫面判斷（idle）"             u '[ "$(ommd_status wD:p7)" = idle ]'
rm -f "$FH/procinfo.json"
scr wD:p7 'xx\n[swe-ommd] > '
chk "S6 ommd_status「[名稱] > 」→ idle"                   u '[ "$(ommd_status wD:p7)" = idle ]'
scr wD:p7 'Suggestions:\n  2. /exit\n[SA-206-swe-ommd] > ⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents'; chk "S6 ommd 0.6.0 提示同行底部列 → idle（2026-12-14 reload 迴圈）"  u '[ "$(ommd_status wD:p7)" = idle ]'
scr wD:p7 '[x] > ⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents 修 bug'; chk "S6 底部列後還有字 → working"  u '[ "$(ommd_status wD:p7)" = working ]'
# v0.10.0-rc.1（PR #590）提示改「❯」（SA-210 追加，2026-12-22 OMMD-WATCH：swe-ommd 停在提示列 17 分鐘仍判 working）
scr wD:p7 'xx\n[D-119-swe-ommd] > '; chk "S6 SA-210 表 1「[名稱] > 」→ idle"  u '[ "$(ommd_status wD:p7)" = idle ]'
scr wD:p7 'xx\n[D-119-swe-ommd] ❯ '; chk "S6 SA-210 表 2「[名稱] ❯ 」→ idle"  u '[ "$(ommd_status wD:p7)" = idle ]'
scr wD:p7 'xx\n[D-119-swe-ommd] ❯ ⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents'; chk "S6 SA-210 表 3「[名稱] ❯ 」＋底部列 → idle"  u '[ "$(ommd_status wD:p7)" = idle ]'
scr wD:p7 'xx\n[x] ❯ ⏵⏵ bypass permissions on · (shift+tab to cycle) esc to interrupt 2 agents'; chk "S6 SA-210 底部列帶模式標籤 → idle"  u '[ "$(ommd_status wD:p7)" = idle ]'
scr wD:p7 'xx\n❯ ⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents'; chk "S6 SA-210 表 4 未命名「❯ 」＋底部列 → idle"  u '[ "$(ommd_status wD:p7)" = idle ]'
scr wD:p7 'xx\n❯ '; chk "S6 SA-210 表 4 單獨「❯ 」→ none（與 fish tide 提示無法區分；swe-ommd 一律 --name 啟動）"  u '[ "$(ommd_status wD:p7)" = none ]'
scr wD:p7 'xx\n⠧ Thinking (7s)'; chk "S6 SA-210 表 5「⠧ Thinking (7s)」→ working"  u '[ "$(ommd_status wD:p7)" = working ]'
scr wD:p7 '[x] ❯ ⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents 修 bug'; chk "S6 SA-210「[名稱] ❯ 」底部列後還有字 → working"  u '[ "$(ommd_status wD:p7)" = working ]'
scr wD:p7 '[x] ❯ 修 bug\nEdit foo?\nAllow this action? [y/n]'; chk "S6 SA-210 ❯ 版權限詢問 → blocked"  u '[ "$(ommd_status wD:p7)" = blocked ]'
IRE=$(sed -n "s/^IDLE_RE='\(.*\)'   #.*$/\1/p" "$SRC/scripts/ommd-agent-report.sh")
chk "S6 SA-210 ommd-agent-report.sh IDLE_RE 同時符合「>」與「❯」提示（含底部列），不符合工作中與提示後有字"  bash -c 'm() { printf "out\n%s\n" "$2" | grep -qP -- "$1"; }; [ -n "$1" ] && m "$1" "[x] > " && m "$1" "[x] ❯ " && m "$1" "> " && m "$1" "❯" && m "$1" "[x] ❯ ⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents" && ! m "$1" "⠧ Thinking (7s)" && ! m "$1" "[x] ❯ 修 bug"' _ "$IRE"
# 固定底部區（v0.10.0-rc.3 實際擷取，fixtures/ommd-screen；SA-210-ommd-status-fixedbar）：經 ommd_status 一行呼叫 scripts/py/ommd_screen.py
OS=$SRC/scripts/tests/fixtures/ommd-screen
for c in swe-ommd-idle:idle idle:idle idle-draft:idle idle-plan:idle idle-multiline:idle working:working working-draft:working working-plan:working working-multiline:working blocked:blocked shell:none; do
  cp "$OS/rc3-${c%%:*}.txt" "$FH/screen/$(fk wD:p7)"; chk "S6 fixedbar rc3-${c%%:*} → ${c#*:}"  u "[ \"\$(ommd_status wD:p7)\" = ${c#*:} ]"; done
# 2026-12-23 SA-210-ommd-screen-narrow（窄畫面模式列以 … 截斷；rc6＝wD:pDM 55 欄實際畫面）、D-195（名稱在上分隔線）、D-198（排隊區）：實際擷取
for c in rc6-swe-ommd-idle-55col:idle d198-idle:idle d198-working-queued:working d198-blocked-queued-58:blocked d198-idle-58:idle d198-idle-20:idle d198-working-20:working d198-idle-40-longname:idle d198-working-40-longname:working; do
  cp "$OS/${c%%:*}.txt" "$FH/screen/$(fk wD:p7)"; chk "S6 fixedbar ${c%%:*} → ${c#*:}"  u "[ \"\$(ommd_status wD:p7)\" = ${c#*:} ]"; done
# SA-355（REQ-316 B 階段）新版核准選單：規格範例畫面（test_ommd_screen_menu.py 產生，非實際擷取）；舊 [y/n] 並存；18x8 沒有底部區、詢問列折行；回覆引用選單文字、逐字重現選單（其下空白進度列）不算
for c in req316-spec-bash-100:blocked req316-spec-overflow-40x10:blocked req316-spec-draft-queued-58:blocked req316-spec-narrow-18x8:blocked req316-spec-reply-quotes-menu:idle req316-spec-reply-verbatim-menu:idle; do
  cp "$OS/${c%%:*}.txt" "$FH/screen/$(fk wD:p7)"; chk "S6 SA-355 ${c%%:*} → ${c#*:}"  u "[ \"\$(ommd_status wD:p7)\" = ${c#*:} ]"; done
# D-216（REQ-315 FR-315-10）新模式列：閒置沒有 esc to interrupt、工作中有；截斷的對話文字不是模式列（走舊版判斷，不判 idle）
D40=$(printf '─%.0s' $(seq 40))
scr wD:p7 "out\n\n$D40\n❯\n$D40\n~/w\n  ⏸ manual mode on (shift+tab to cycle)"; chk "S6 D-216 新格式閒置 → idle"  u '[ "$(ommd_status wD:p7)" = idle ]'
scr wD:p7 "out\n\n$D40\n❯\n$D40\n~/w\n  ⏵⏵ bypass permissions on (shift+tab to cycle) · esc to interrupt · 1 agent"; chk "S6 D-216 新格式工作中（進度列暫時空白）→ working"  u '[ "$(ommd_status wD:p7)" = working ]'
scr wD:p7 "out\n\n$D40\n❯\n$D40\n~/w\n我們接下來要看的是這段很長的對話…"; chk "S6 SA-210 以 … 結尾的對話文字 → 不判 idle"  u '[ "$(ommd_status wD:p7)" != idle ]'
# ommd-agent-report.sh 工作中不連續重開 socat：假 socat 一啟動就回事件（最壞情況）；固定底部區工作中 11 秒 0 次、舊版畫面工作中 11 秒 ≤3 次（返回後至少隔 5 秒）
sed "s#/home/ubuntu/Workspace/oh-my-moda#$R#g" "$SRC/scripts/ommd-agent-report.sh" > "$R/scripts/oar.sh"; mkdir -p "$R.sb"; printf '#!/bin/sh\necho "$$" >> "%s/socat.log"\nread -r _\necho "{\\"event\\":{}}"\n' "$R.sb" > "$R.sb/socat"; chmod +x "$R.sb/socat"
oar() { : > "$R.sb/socat.log"; : > "$R/docs/coordination/.ommd-tab-swe-ommd"; (cd "$R" && PATH=$R.sb:$PATH timeout -k 2 11 bash scripts/oar.sh >/dev/null 2>&1); wc -l < "$R.sb/socat.log"; }
cp "$OS/rc3-working.txt" "$FH/screen/$(fk wD:p7)"; n=$(oar); chk "S6 report 固定底部區工作中 11 秒：socat 0 次（每 5 秒重讀，不訂閱；實際 $n）"  test "$n" -eq 0
cp "$OS/d198-working-20.txt" "$FH/screen/$(fk wD:p7)"; n=$(oar); chk "S6 report 20 欄截斷模式列工作中 11 秒：socat 0 次（SA-210-ommd-screen-narrow：不再退回訂閱舊版樣式；實際 $n）"  test "$n" -eq 0
scr wD:p7 'xx\n⠧ Thinking (7s)'; n=$(oar); chk "S6 report 舊版工作中、事件立即返回 11 秒：socat ≤3 次（實際 $n）"  bash -c '[ "$1" -ge 1 ] && [ "$1" -le 3 ]' _ "$n"; rm -rf "$R.sb" "$R/scripts/oar.sh" "$R/docs/coordination/.ommd-tab-swe-ommd"
RH=$R.rh; mkdir -p "$RH/.local/state/oh-my-moda"; echo '{"hash":"bbb"}' > "$RH/.local/state/oh-my-moda/deployed.json"; printf 'session=s\nbin=aaa\n' > "$R/docs/coordination/.swe-ommd-session"; echo "bbb 3" > "$R/docs/coordination/.swe-ommd-reload-fail"; sed "s#/home/ubuntu/Workspace/oh-my-moda#$R#g" "$SRC/scripts/swe-ommd-reload.sh" > "$R/scripts/rl.sh"
chk "S6 swe-ommd-reload 同一目標連續失敗 3 次 → SKIP（不再重啟，2026-12-14 迴圈 1645 次）"  bash -c '[[ $(HOME=$2 bash "$1/scripts/rl.sh" | tail -1) == "SWE-OMMD-RELOAD SKIP bbb 已連續失敗 3 次"* ]]' _ "$R" "$RH"; rm -f "$R/docs/coordination/.swe-ommd-reload-fail"
chk "S6 swe-ommd-reload 沒有失敗紀錄檔（set -u 不報 unbound）→ 照常往下（假 herdr 無 swe-ommd tab → SKIP）"  bash -c 'mkdir -p "$2/bin"; printf "#!/bin/sh\necho {}\n" > "$2/bin/herdr"; chmod +x "$2/bin/herdr"; o=$(PATH=$2/bin:$PATH HOME=$2 bash "$1/scripts/rl.sh" 2>&1); [[ $o != *unbound* && $(tail -1 <<<"$o") == "SWE-OMMD-RELOAD SKIP 沒有 swe-ommd tab" ]]' _ "$R" "$RH"; rm -f "$R/scripts/rl.sh" "$R/docs/coordination/.swe-ommd-session"
scr wD:p7 'Edit foo?\nAllow this action? [y/n]'
chk "S6 ommd_status 權限詢問 → blocked"                   u '[ "$(ommd_status wD:p7)" = blocked ]'
scr wD:p7 'bye\n❯ '
chk "S6 ommd_status 回到 shell（❯）→ none"               u '[ "$(ommd_status wD:p7)" = none ]'
scr wD:p7 'bye\nubuntu@borealis:~/x$ '
chk "S6 ommd_status 回到 shell（…\$ ，尾端空白已去）→ none" u '[ "$(ommd_status wD:p7)" = none ]'
scr wD:p7 'bye\n$ '
chk "S6 ommd_status 回到 shell（只有 \$ ）→ none"         u '[ "$(ommd_status wD:p7)" = none ]'
scr wD:p7 '$ 費用 3 元'
chk "S6 ommd_status \$ 開頭但不是提示 → working"           u '[ "$(ommd_status wD:p7)" = working ]'
scr wD:p7 'done\ncost is 3$'
chk "S6 ommd_status 輸出剛好以 \$ 結尾（cost is 3\$）→ working" u '[ "$(ommd_status wD:p7)" = working ]'
scr wD:p7 'done\nv12'
chk "S6 ommd_status 輸出 v12 → working"                    u '[ "$(ommd_status wD:p7)" = working ]'
scr wD:p7 'bye\nroot@borealis:/tmp#  '
chk "S6 ommd_status 回到 root shell（…#）→ none"           u '[ "$(ommd_status wD:p7)" = none ]'
scr wD:p7 '> 正在思考…'
chk "S6 ommd_status 其他輸出 → working"                   u '[ "$(ommd_status wD:p7)" = working ]'
chk "S6 ommd_status pane read 失敗 → none"                u '[ "$(ommd_status wD:p99)" = none ]'
chk "S6 is_ommd_pane：沒有標記檔 → 假"                    u '! is_ommd_pane wD:p7'
: > "$R/docs/coordination/.ommd-tab-swe-ommd"
scr wD:p7 'x\n> '
chk "S6 is_ommd_pane：標記檔＋herdr 認不出 → 真；status_of 走畫面判讀"  u 'is_ommd_pane wD:p7 && [ "$(status_of wD:p7)" = idle ]'
agent_st wD:p5 claude blocked
chk "S6 status_of 一般 pane 取 agent_status；未知 pane → none"  u '[ "$(status_of wD:p5)" = blocked ] && [ "$(status_of wD:p98)" = none ]'
chk "S6 label_of_pane wD:p6 → swe-foo"                    u '[ "$(label_of_pane wD:p6)" = swe-foo ]'

echo "== S7 lib-roles.sh：herdr 包裝（patrol／pump 的 prompt 都經過它）"
h0=$(hlog_n)
chk "S7 一般 pane：先 agent read 查額度，再 agent prompt"  u 'herdr agent prompt wD:p5 "hi e2e" >/dev/null'
OUT=$(hlog_since "$h0")
chk "S7 herdr.log：agent read wD:p5 → agent prompt wD:p5 hi e2e"  bash -c 'grep -q "^herdr agent read wD:p5 " <<<"$1" && grep -qx "herdr agent prompt wD:p5 hi e2e" <<<"$1"' _ "$OUT"
printf 'x\nInsufficientQuotaError: 402\n' > "$FH/aread/$(fk wD:p6)"
h0=$(hlog_n)
chk "S7 額度不足：第一次放行（試探）"                     u 'herdr agent prompt wD:p6 "q1" >/dev/null'
chk "S7 額度不足：一小時內第二次略過（回 1）"             u '! herdr agent prompt wD:p6 "q2" >/dev/null 2>&1'
OUT=$(hlog_since "$h0"); OUT2=$(tail -2 "$R/docs/coordination/patrol.log")
chk "S7 只送出 q1、沒送 q2；patrol.log 記 [quota]"        bash -c 'grep -qx "herdr agent prompt wD:p6 q1" <<<"$1" && ! grep -q "q2" <<<"$1" && grep -q "\[quota\] wD:p6 後端額度不足" <<<"$2"' _ "$OUT" "$OUT2"
h0=$(hlog_n)
chk "S7 ommd pane：agent prompt 改走 pane send-text＋Enter"  u 'herdr agent prompt wD:p7 "do it" | jq -e ".via" >/dev/null'
OUT=$(hlog_since "$h0")
chk "S7 herdr.log：send-text wD:p7 do it、send-keys wD:p7 enter，沒有 agent prompt"  bash -c 'grep -qx "herdr pane send-text wD:p7 do it" <<<"$1" && grep -qx "herdr pane send-keys wD:p7 enter" <<<"$1" && ! grep -q "^herdr agent prompt wD:p7" <<<"$1"' _ "$OUT"

echo "== S8 lib-release.sh 純函式（pump 規則 1／1e 用）"
chk "S8 vgt 版號比較（0.10.0 > 0.9.0；相等不大於）"       u 'vgt 0.10.0 0.9.0 && ! vgt 0.9.0 0.10.0 && ! vgt 1.2.3 1.2.3'
chk "S8 plan_field 解析 **排除：**（全形／半形冒號）"     u 'PLAN_TEXT=$(printf "**排除：** ZT-1 ZT-2\n- **納入:** ZT-3@0.2.0\n"); [ "$(plan_field 排除)" = "ZT-1 ZT-2" ] && [ "$(plan_field 納入)" = "ZT-3@0.2.0" ]'
chk "S8 task_status ZT-904＝Redo"                         u '[ "$(task_status ZT-904)" = Redo ]'
chk "S8 plan_review_file 指向假 repo handoff"             u '[ "$(plan_review_file 0.3.0)" = "$PWD/handoff/RELEASE-PLAN-v0.3.0-pm.md" ]'
chk "S8 batch_open 無批次單 → 空"                         u '[ -z "$(batch_open)" ]'

echo "== S9 推進器規則 5（lib-roles.sh sa_rule5）：cc-changelog.sh 三種結果分流（push 以假函式記錄，不送 herdr）"
OUT=$(grep -n 'sa_rule5\|sa-continue' "$SRC/scripts/pump.sh")
chk "S9 pump.sh 規則 5 呼叫 sa_rule5、不再無條件 push sa-continue"  bash -c 'grep -qx "sa_rule5 .*" "$1" && ! grep -q "sa-continue" "$1"' _ "$SRC/scripts/pump.sh"
S9=$G/s9; mkdir -p "$S9"
printf '# Changelog\n\n## 2.1.340\n\n- x\n\n## 2.1.339\n\n- y\n\n## 2.1.337\n\n- z\n' > "$S9/cl.md"
printf '# 總表\n\n**已比對到 Claude Code：** v2.1.337\n' > "$S9/readme-old.md"
printf '# 總表\n\n**已比對到 Claude Code：** v2.1.340\n' > "$S9/readme-new.md"
# r5 <README> <URL>：fresh 快取（CC_CACHE_TTL=0、CC_FAIL_TTL=0）下跑 sa_rule5，假 push 印「PUSH key|冷卻|pane|訊息」
r5() { u 'push() { printf "PUSH %s|%s|%s|%s\n" "$1" "$2" "$3" "$4"; }; export CC_SA_README='"$1"' CC_CHANGELOG_URL='"$2"' CC_CACHE_TTL=0 CC_FAIL_TTL=0; sa_rule5'; }
agent_st wD:p18 claude idle
h0=$(hlog_n)
r5 "$S9/readme-old.md" "file://$S9/cl.md"
chk "S9 NEW → key sa-changelog-2.1.340、冷卻 900、推 wD:p18"  out_has 'PUSH sa-changelog-2.1.340|900|wD:p18|SA 本輪工作'
chk "S9 NEW 訊息含 cc-changelog.sh 絕對路徑、快取路徑、SA DONE／SA NO-GAP 交付行與 NS"  bash -c 'grep -qF "bash $1/scripts/cc-changelog.sh" <<<"$2" && grep -qF "$1/docs/coordination/cc-changelog.md" <<<"$2" && grep -qF "SA DONE REQ-" <<<"$2" && grep -qF "SA NO-GAP v" <<<"$2" && grep -qF "不要載入任何 skill" <<<"$2"' _ "$R" "$OUT"
chk "S9 快取寫在假 repo 的 docs/coordination（gitignore 範圍），不在真 repo"  fexists "$R/docs/coordination/cc-changelog.md"
r5 "$S9/readme-new.md" "file://$S9/cl.md"
chk "S9 UPTODATE → key sa-research、冷卻 21600、訊息同 msg_for sa"  out_has 'PUSH sa-research|21600|wD:p18|SA 本輪工作'
n0=$(grep -c 'cc-changelog 失敗' "$R/docs/coordination/patrol.log" 2>/dev/null)
r5 "$S9/readme-new.md" "file://$S9/nope.md"
chk "S9 FAIL → key sa-fallback、冷卻 21600、推原訊息退路（msg_for sa-fallback）"  out_has 'PUSH sa-fallback|21600|wD:p18|巡檢：你已 idle。不用等指派'
n1=$(grep -c 'cc-changelog 失敗' "$R/docs/coordination/patrol.log" 2>/dev/null)
r5 "$S9/readme-new.md" "file://$S9/nope.md"
n2=$(grep -c 'cc-changelog 失敗' "$R/docs/coordination/patrol.log" 2>/dev/null)
OUT=$(tail -3 "$R/docs/coordination/patrol.log")
chk "S9 FAIL 記 patrol.log [pump] 一次；同一失敗結果再跑不重複記"  bash -c '[ $(( $2 - $1 )) = 1 ] && [ "$3" = "$2" ]' _ "${n0:-0}" "$n1" "$n2"
r5 "/nonexistent/README.md" "file://$S9/cl.md"
chk "S9 標記缺失（README 不存在）也走 FAIL 退路"           out_has 'PUSH sa-fallback|21600|wD:p18|'
mkfifo "$S9/hang"; t0=$(date +%s)   # file:// 指向沒有寫端的 FIFO：curl 卡在 open，模擬網路卡住
u 'push() { echo "PUSH $1|$2"; }; export CC_SA_README='"$S9/readme-old.md"' CC_CHANGELOG_URL=file://'"$S9/hang"' CC_CACHE_TTL=0 CC_FAIL_TTL=0 CC_TIMEOUT=2; sa_rule5'
dt=$(( $(date +%s) - t0 )); timeout 5 sh -c 'echo x > "$1"' _ "$S9/hang" 2>/dev/null   # 放掉殘留的 curl
chk "S9 cc-changelog 卡住 → CC_TIMEOUT 秒後放棄、走 FAIL 退路（sa-fallback）"  bash -c 'grep -qF "PUSH sa-fallback|21600" <<<"$1" && [ "$2" -le 8 ]' _ "$OUT" "$dt"
OUT=$(hlog_since "$h0")
chk "S9 全程沒有 herdr agent prompt（push 為假函式）"     bash -c '! grep -q "^herdr agent prompt" <<<"$1"' _ "$OUT"
chk "S9 msg_for sa-fallback 保留舊訊息（挑尚未有 REQ 檔）且附 NS"  u 'msg_for sa-fallback | grep -qF "挑尚未有 REQ 檔" && msg_for sa-fallback | grep -qF "不要載入任何 skill"'
# Q10（2026-12-09 審查）：sa 忙碌 → sa_rule5 整段略過（不跑 cc-changelog、不推）
agent_st wD:p18 claude working; touch -d '-1 hour' "$R/docs/coordination/.cc-changelog-last"; m0=$(stat -c %Y "$R/docs/coordination/.cc-changelog-last")
r5 "$S9/readme-old.md" "file://$S9/cl.md"
chk "Q10 sa working → 不推、不跑 cc-changelog（.cc-changelog-last 未更新）"  bash -c '[ -z "$1" ] && [ "$2" = "$(stat -c %Y "$3")" ]' _ "$OUT" "$m0" "$R/docs/coordination/.cc-changelog-last"
agent_st wD:p18 claude idle
# C10（2026-12-09 審查）：推給 sa 後，sa 回 idle 時讀 pane；最近輸出沒有 SA DONE／SA NO-GAP 交付行 → 記 log、下一則訊息開頭要求補交
r5c() { u 'declare -A PUSHED=(); push() { PUSHED[$3]=1; printf "PUSH %s|%s\n" "$1" "$4"; }; export CC_SA_README='"$S9/readme-old.md"' CC_CHANGELOG_URL=file://'"$S9/cl.md"' CC_CACHE_TTL=0 CC_FAIL_TTL=0; sa_rule5'; }
PD=$R/docs/coordination/.pump; SCR=$FH/screen/$(fk wD:p18); rm -f "$PD/sa-await" "$PD/sa-missing"
r5c
chk "C10 首輪推送 → 記 sa-await、訊息沒有補交前綴"          bash -c '[ -e "$1/sa-await" ] && grep -q "^PUSH sa-changelog-2.1.340|SA 本輪工作" <<<"$2"' _ "$PD" "$OUT"
printf '● 已寫 REQ-300\n  巡檢完成\n> \n' > "$SCR"; touch -d '-2 minutes' "$PD/sa-await"; n0=$(grep -c 'SA DONE／SA NO-GAP 交付行' "$R/docs/coordination/patrol.log")
r5c
chk "C10 上一輪最近輸出沒有交付行 → 記 log、本則訊息開頭「上一輪沒有交 SA DONE／SA NO-GAP，本輪必須交」"  bash -c 'grep -q "^PUSH sa-changelog-2.1.340|上一輪沒有交 SA DONE／SA NO-GAP，本輪必須交。SA 本輪工作" <<<"$1" && [ "$(grep -c "SA DONE／SA NO-GAP 交付行" "$2")" = $(( $3 + 1 )) ]' _ "$OUT" "$R/docs/coordination/patrol.log" "$n0"
chk "C10 補交要求送出後清除 sa-missing、重新等待（sa-await）"  bash -c '[ ! -e "$1/sa-missing" ] && [ -e "$1/sa-await" ]' _ "$PD"
printf '● REQ-301 完成\n  SA DONE REQ-301\n> \n' > "$SCR"; touch -d '-2 minutes' "$PD/sa-await"
r5c
chk "C10 最近輸出有「SA DONE REQ-301」→ 不加前綴"           bash -c 'grep -q "^PUSH sa-changelog-2.1.340|SA 本輪工作" <<<"$1"' _ "$OUT"
printf '│ SA NO-GAP v2.1.340\n> \n' > "$SCR"; touch -d '-2 minutes' "$PD/sa-await"; r5c
chk "C10 「SA NO-GAP v…」（含框線前綴）也算交付"           bash -c 'grep -q "^PUSH sa-changelog-2.1.340|SA 本輪工作" <<<"$1"' _ "$OUT"
printf 'nothing\n' > "$SCR"; touch "$PD/sa-await"; r5c
chk "C10 推送後未滿 60 秒（SA_AWAIT_MIN）→ 不判定、不加前綴"  bash -c 'grep -q "^PUSH sa-changelog-2.1.340|SA 本輪工作" <<<"$1" && [ ! -e "$2/sa-missing" ]' _ "$OUT" "$PD"
rm -f "$SCR"; touch -d '-2 minutes' "$PD/sa-await"; u 'push() { :; }; export CC_SA_README='"$S9/readme-old.md"' CC_CHANGELOG_URL=file://'"$S9/cl.md"'; sa_rule5'
chk "C10 pane read 失敗 → 不判定、保留 sa-await 下輪再讀"   bash -c '[ -e "$1/sa-await" ] && [ ! -e "$1/sa-missing" ]' _ "$PD"
printf 'x\n' > "$SCR"; u 'push() { :; }; export CC_SA_README='"$S9/readme-old.md"' CC_CHANGELOG_URL=file://'"$S9/cl.md"'; sa_rule5'
chk "C10 推送沒送出（push 未記 PUSHED）→ 留 sa-missing，下一輪再要求"  bash -c '[ -e "$1/sa-missing" ] && [ ! -e "$1/sa-await" ]' _ "$PD"
rm -f "$PD/sa-await" "$PD/sa-missing" "$SCR"
sed "s#/home/ubuntu/Workspace/oh-my-moda#$R#g" "$SRC/scripts/watch-idle.sh" > "$R/scripts/watch-idle.sh"
agent_st wD:p18 claude idle; h0=$(hlog_n)
OUT=$(cd "$R" && timeout 10 bash scripts/watch-idle.sh sa 2>&1); rc=$?
chk "S9 watch-idle.sh sa：sa idle 時立即結束（exit 0、WATCH-IDLE SKIP sa），節流只留規則 5"  bash -c '[ "$1" = 0 ] && tail -1 <<<"$2" | grep -q "^WATCH-IDLE SKIP sa"' _ "$rc" "$OUT"
OUT=$(hlog_since "$h0")
chk "S9 watch-idle.sh sa 沒有對 sa 送 agent prompt／agent wait"  bash -c '! grep -qP "^herdr agent (prompt|wait) wD:p18" <<<"$1"' _ "$OUT"

echo "== S10 ci.yml：scripts-e2e 的測試步驟一律執行（2026-12-09 審查 C12：不因測試檔不存在而 SKIP）"
for t in pump-blocker-test cargo-limit-test wt-cleanup-test coordinator-watch-test; do
  chk "C12 ci.yml 直接執行 $t.sh（沒有「不存在就 SKIP」）"  bash -c 'grep -qE "^        run: bash scripts/tests/$2\.sh 2>&1 \| tee" "$1" && ! grep -qE "SKIP.*$2|\[ -f scripts/tests/$2\.sh \]|! -f scripts/tests/$2\.sh" "$1"' _ "$SRC/.github/workflows/ci.yml" "$t"
done
CIY=$SRC/.github/workflows/ci.yml
echo "== S11 ci.yml 代管 runner（使用者 2026-12-09）：ci.yml 沒有自架 runner、所有 uses 釘 SHA、只改文件的略過步驟"
QTY=$SRC/.github/workflows/quick-test.yml   # 使用者 2026-12-28：開 PR 前的快速檢查在 mxl 自架 runner 跑，是唯一例外
chk "S11 .github 只有 quick-test.yml（與 actionlint 標籤設定）可出現 self-hosted"  bash -c '[ -z "$(grep -rl "self-hosted" "$1/.github" | grep -vxF -e "$1/.github/workflows/quick-test.yml" -e "$1/.github/actionlint.yaml")" ]' _ "$SRC"
chk "S11 quick-test.yml 只收 workflow_dispatch（fork／PR／push 觸發不到自架 runner）、權限只有 contents: read"  python3 -I "$SRC/scripts/tests/quick_test_workflow_check.py" "$QTY"
chk "S11 quick-test.yml 的 uses 都釘 40 位 commit SHA"  bash -c '[ -z "$(grep -E "^ +(- )?uses:" "$1" | grep -vE "@[0-9a-f]{40} +# v[0-9]")" ]' _ "$QTY"
chk "S11 runs-on 只有 ubuntu-latest／windows-latest"  bash -c '[ -z "$(grep -E "^ +runs-on:" "$1" | grep -vE "^ +runs-on: (ubuntu-latest|windows-latest)$")" ]' _ "$CIY"
chk "S11 每個 uses 都釘 40 位 commit SHA 並在註解寫 tag"  bash -c 'n=$(grep -cE "^ +(- )?uses:" "$1"); [ "$n" -ge 10 ] && [ "$(grep -cE "^ +(- )?uses: [A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+@[0-9a-f]{40} +# v[0-9]" "$1")" = "$n" ]' _ "$CIY"
chk "S11 build-test 有「略過：只改文件」步驟（ci-result.sh 的判讀依據，名稱一致）"  bash -c 'grep -qF "SK=\"略過：只改文件\"" "$2" && awk "/^  build-test:\$/ {f=1; next} f && /^  [A-Za-z0-9_-]+:\$/ {exit} f" "$1" | grep -qx "      - name: 略過：只改文件"' _ "$CIY" "$SRC/scripts/ci-result.sh"
chk "S11 Rust job 與 scripts-e2e 都 needs changes，沒有 workflow 層 paths-ignore"  bash -c 'for j in build-test lint fmt deps windows-build scripts-e2e; do awk -v j="$j" "\$0 == \"  \" j \":\" {f=1; next} f && /^  [A-Za-z0-9_-]+:\$/ {exit} f" "$1" | grep -qx "    needs: changes" || exit 1; done; ! grep -vE "^ *#" "$1" | grep -qE "paths-ignore|^ +paths:"' _ "$CIY"
chk "S11 fmt job 暫不阻擋（continue-on-error），有交接單 handoff/CI-FMT-BULK-lead.md"  bash -c 'awk "/^  fmt:\$/ {f=1; next} f && /^  [A-Za-z0-9_-]+:\$/ {exit} f" "$1" | grep -qx "        continue-on-error: true" && [ -f "$2/handoff/CI-FMT-BULK-lead.md" ]' _ "$CIY" "$SRC"

########################################################################
e2e_safe_end
e2e_finish
