#!/usr/bin/env bash
# release-e2e.sh — e2e：release 分支切一次＋cherry-pick（release.sh／release-plan.sh／deploy-ommd.sh／regress-acceptance.sh／backport-register.sh）
#
# 用法：
#   bash scripts/tests/release-e2e.sh                 # 測本 repo 工作樹的 scripts/
#   SRC=<repo 根> bash scripts/tests/release-e2e.sh   # 測別的 checkout 的 scripts/（只讀）
#   E2E_KEEP=1 …                                      # 保留暫存目錄以便除錯（路徑印到 stderr）
# 隔離（共用框架 scripts/tests/lib-e2e.sh）：
#   - 工作目錄 mktemp -d 於 ${RUNNER_TEMP:-${TMPDIR:-/tmp}} 下；結束時刪除（E2E_KEEP=1 例外）。不寫 SRC、不寫真 HOME。
#   - 每個案例一個拋棄式假 repo＋假 HOME（GIT_CONFIG_GLOBAL 跟著指向假 HOME）；PATH 前置假 cargo／herdr／rg（scripts/tests/fake-bin/ 複製到暫存目錄；假 cargo 只用來證明沒被呼叫）。
#   - 每個案例都有假 CI（lib-e2e.sh fresh：假 push-remote.sh／ci-result.sh／gh、假 origin、deploy-ommd.sh 的 ci_fetch 換成 e2e_ci_fetch）；
#     CI 段（CI1～CI10）另換 ci.yml 樣態與 ci-mode，CI2d／CI2e／CI2g 跑真 ci-result.sh＋假 gh；不連 GitHub。
#   - 被測腳本複製到假 repo 後，把內含的 /home/ubuntu/Workspace/oh-my-moda 全部改指向假 repo。
#   - SAFE：SRC 所在 repo（ZT-9* ref 數、含暫存目錄的 worktree 數、git status --porcelain 整份）、真 HOME 出版狀態、
#     真 repo /home/ubuntu/Workspace/oh-my-moda 的 e2e 特有痕跡（存在時）前後比對。
# 相依：bash、git、jq、coreutils、GNU grep（-P）、sed、awk、util-linux（flock）。
#       不需要 cargo、herdr、rg、python、~/.config；rg 由假工具以 grep -P 模擬（只涵蓋被測腳本用到的子集）。
# 契約：最後一行 `E2E PASS <n>` 或 `E2E FAIL <失敗數>/<總數>`；exit 0（全過）／1（有失敗）；2＝前置中止（ABORT）。
set -u
export OMMD_RELEASE_ENABLE_TEST=1   # release.sh 已停用（2026-12-25）；本測試在沙盒驗既有邏輯
SCRIPT_DIR=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=scripts/tests/lib-e2e.sh
. "$SCRIPT_DIR/lib-e2e.sh"
[ $# -eq 0 ] || { echo "用法：bash scripts/tests/release-e2e.sh（不接受參數；環境變數見檔頭）" >&2; exit 2; }
e2e_init ommd-release-e2e

# ── 本 e2e 專用 helper ──────────────────────────────────────────────────
no_tag()    { ! has_tag "$1"; }
has_ref()   { g rev-parse -q --verify "$1" >/dev/null; }
side_is()   { [ "$(semver_of "$HOME/.local/state/oh-my-moda/lines/v$1/deployed.json")" = "$2" ]; }
lastrc()    { g tag -l "v$1-rc.*" | sort -V | tail -1; }
fexists()   { [ -e "$1" ]; }
fmissing()  { [ ! -e "$1" ]; }
grepf()     { grep -qF -- "$2" "$1" 2>/dev/null; }
ancestor()  { g merge-base --is-ancestor "$1" "$2"; }
br()        { g rev-parse -q --verify "refs/heads/$1"; }
tagc()      { g rev-parse -q --verify "refs/tags/$1^{commit}"; }
br_is_tag() { [ "$(br "$1")" = "$(tagc "$2")" ]; }
picked_n()  { g log --format=%B "$1" | grep -c "cherry picked from commit $2"; }   # <ref> <main 合併> → 次數
direct()    { printf '%s\n' "$2" > "$R/oh-my-moda/crates/oh-my-moda-cli/src/$1"; g add -A oh-my-moda/crates; g commit -q -m "chore: $2（無 Task ID）"; }


########################################################################
echo "== ARG 參數檢查（RELEASE-unknown-arg：--help／未知參數不取鎖、不合併、不推送）"
fresh arg
task ZT-901 swe-1 zt901.rs "A v1"   # 有可出版的任務：未檢查參數時會真的出 rc.1
argrun() { local e="$G/arg.err"; OUT=$(cd "$R" && RELEASE_MIN_INTERVAL=0 bash "$R/scripts/release.sh" "$@" 2>"$e"); ARC=$?; ERR=$(cat "$e"); echo "    \$ release.sh $* → exit $ARC"; }
nolock()  { [ ! -e "$R/docs/coordination/.release.lock" ]; }
nopush()  { [ ! -s "$G/push.log" ] && [ ! -s "$G/ci.log" ] && [ ! -s "$G/deploy-ci.log" ]; }
for a in --help -h; do
  s0=$(snap); argrun "$a"; s1=$(snap)
  chk "ARG $a exit 0"                                       eq "$ARC" 0
  chk "ARG $a 印用法"                                       out_has "用法：release.sh"
  chk "ARG $a 不取出版鎖"                                   nolock
  chk "ARG $a 不合併／不打 tag／不寫檔（snap 不變）"        eq "$s0" "$s1"
  chk "ARG $a 不推送、不跑 CI、不部署"                      nopush
  chk "ARG $a 沒有 rc tag"                                  no_tag v0.2.0-rc.1
done
for a in --xyz "--plan-picks foo" "--promote --xyz" "--lines extra"; do
  s0=$(snap); argrun $a; s1=$(snap)
  chk "ARG $a exit 2（非 0）"                               eq "$ARC" 2
  chk "ARG $a stderr 報錯"                                  grep -qF "RELEASE ERROR 不認得的參數：$a" <<<"$ERR"
  chk "ARG $a stdout 無輸出"                                eq "$OUT" ""
  chk "ARG $a 不取出版鎖"                                   nolock
  chk "ARG $a 不合併／不打 tag／不寫檔（snap 不變）"        eq "$s0" "$s1"
  chk "ARG $a 不推送、不跑 CI、不部署"                      nopush
  chk "ARG $a 沒有 rc tag"                                  no_tag v0.2.0-rc.1
done
s0=$(snap); argrun --plan-picks 0.2.0; s1=$(snap)
chk "ARG --plan-picks 0.2.0 照常（exit 0、唯讀、不取鎖）" bash -c '[ "$1" = 0 ] && [ "$2" = "$3" ] && [ ! -e "$4" ]' _ "$ARC" "$s0" "$s1" "$R/docs/coordination/.release.lock"
chk "ARG --plan-picks 0.2.0 有 PLAN-PICKS 輸出"           out_has "PLAN-PICKS"
argrun
chk "ARG 無參數照常出版 rc.1"                             last_re '^RELEASE PASS v0\.2\.0-rc\.1$'

########################################################################
echo "== C1 開放線 rc.1＝切 release 分支（計畫排除 → 切分支時 revert）"
fresh c1
task ZT-901 swe-1 zt901.rs "A v1"; task ZT-902 swe-1 zt902.rs "B v1"
setplan '**排除：** ZT-902'
rel
chk "C1 RELEASE PASS v0.2.0-rc.1"                         last_re '^RELEASE PASS v0\.2\.0-rc\.1$'
chk "C1 rc.1 含 A"                                        in_tree v0.2.0-rc.1 zt901.rs
chk "C1 rc.1 不含排除的 B（切分支時 revert）"            not_in_tree v0.2.0-rc.1 zt902.rs
chk "C1 分支 release/v0.2.0 tip＝rc.1"                    br_is_tag release/v0.2.0 v0.2.0-rc.1
chk "C1 報告有切點"                                       grepf "$R/docs/releases/v0.2.0-rc.1.md" "- 切點：main "
cut1=$(g merge-base v0.2.0-rc.1 main)

echo "== C2 rc.2＝rc.1＋只挑本線任務的修正（新任務、無 Task ID 的 commit 不挑）"
task ZT-903 swe-1 shared.rs "line=C"            # 新任務 C（未歸屬 → 下一條開放線 v0.3.0）
direct misc.rs "misc v1"                        # 無 Task ID
task ZT-901 swe-2 zt901.rs "A v2 fix"           # A（0.2.0）的修正
s0=$(snap); rel --plan-picks 0.2.0; s1=$(snap)
chk "C2 --plan-picks 唯讀"                                eq "$s0" "$s1"
chk "C2 --plan-picks 基底＝v0.2.0-rc.1"                   out_has "基底=v0.2.0-rc.1@"
chk "C2 --plan-picks 挑 A 修正"                           out_has "PICK   $(mergeof ZT-901 swe-2 | cut -c1-7) ZT-901"
chk "C2 --plan-picks 不挑 C（開放線）"                    out_has "SKIP   $(mergeof ZT-903 swe-1 | cut -c1-7) ZT-903｜不屬本線（開放線）"
rel
chk "C2 PASS v0.2.0-rc.2 與 v0.3.0-rc.1"                  last_re '^RELEASE PASS v0\.2\.0-rc\.2 v0\.3\.0-rc\.1$'
chk "C2 rc.1 是 rc.2 的祖先（不重切）"                   ancestor v0.2.0-rc.1 v0.2.0-rc.2
chk "C2 rc.2 與 rc.1 同切點"                              eq "$(g merge-base v0.2.0-rc.2 main)" "$cut1"
chk "C2 rc.2 含 A 修正"                                   tree_has v0.2.0-rc.2 zt901.rs "A v2 fix"
chk "C2 rc.2 不含新任務 C"                                tree_has v0.2.0-rc.2 shared.rs "line=0"
chk "C2 rc.2 不含無 Task ID 的 commit"                    not_in_tree v0.2.0-rc.2 misc.rs
chk "C2 rc.2 仍不含排除的 B"                              not_in_tree v0.2.0-rc.2 zt902.rs
chk "C2 cherry-pick -x 紀錄 1 次"                         eq "$(picked_n v0.2.0-rc.2 "$(mergeof ZT-901 swe-2)")" 1
chk "C2 分支 tip＝rc.2"                                   br_is_tag release/v0.2.0 v0.2.0-rc.2
chk "C2 v0.3.0-rc.1 含 C 與 A 修正（從 main 切）"         bash -c 'git -C "$1" show v0.3.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/shared.rs | grep -q line=C && git -C "$1" show v0.3.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/zt901.rs | grep -q "A v2 fix"' _ "$R"
chk "C2 primary=v0.3.0-rc.1、0.2.0 在並行槽"              bash -c '[ "$(jq -r .semver "$1")" = 0.3.0-rc.1 ] && [ "$(jq -r .semver "$2")" = 0.2.0-rc.2 ]' _ "$(ST)/deployed.json" "$(ST)/lines/v0.2.0/deployed.json"

echo "== C3 **納入：** ZT-904@0.2.0（新 Task ID 指定進舊線）"
task ZT-904 swe-1 zt904.rs "D v1"
setplan '**排除：** ZT-902' '**納入：** ZT-904@0.2.0'
rel
chk "C3 PASS v0.2.0-rc.3"                                 out_has "RELEASE PASS v0.2.0-rc.3"
chk "C3 v0.2.0-rc.3 含 D"                                 in_tree v0.2.0-rc.3 zt904.rs
chk "C3 較新的線 v0.3.0 也挑 D（舊線任務流向新線）"       in_tree "$(lastrc 0.3.0)" zt904.rs
chk "C3 v0.3.0 新 rc 是 rc.1 的後代"                      ancestor v0.3.0-rc.1 "$(lastrc 0.3.0)"
chk "C3 D 已歸屬 → 不開 v0.4.0"                           no_tag v0.4.0-rc.1
chk "C3 v0.2.0-rc.3 報告任務列含 ZT-904"                  bash -c 'grep -P "^- 任務：.*ZT-904" "$1" >/dev/null' _ "$R/docs/releases/v0.2.0-rc.3.md"

echo "== C4 切分支後才排除 → 在分支上 revert；取消排除 → 重新 cherry-pick"
setplan '**排除：** ZT-902 ZT-901' '**納入：** ZT-904@0.2.0'
rel --promote-check
chk "C4 promote-check：v0.2.0 含計畫排除的任務 → WAIT"    out_has "WAIT v0.2.0-rc.3 含計畫排除的任務（ZT-901）"
b20=$(lastrc 0.2.0); rel
n20=$(lastrc 0.2.0); n30=$(lastrc 0.3.0)
chk "C4 v0.2.0 出新 rc"                                   ne "$b20" "$n20"
chk "C4 v0.2.0 新 rc 不含 A（revert 原合併＋cherry-pick 的修正）"  not_in_tree "$n20" zt901.rs
chk "C4 v0.2.0 新 rc 是前一 rc 的後代"                    ancestor "$b20" "$n20"
chk "C4 v0.3.0 也 revert A（排除套用所有線）"             not_in_tree "$n30" zt901.rs
chk "C4 報告記 revert"                                    grepf "$R/docs/releases/$n20.md" "- revert："
setplan '**排除：** ZT-902' '**納入：** ZT-904@0.2.0'
rel
m20=$(lastrc 0.2.0); m30=$(lastrc 0.3.0)
chk "C4 取消排除：v0.2.0 再出 rc 且含 A v2"               tree_has "$m20" zt901.rs "A v2 fix"
chk "C4 取消排除：v0.3.0 再出 rc 且含 A v2"               tree_has "$m30" zt901.rs "A v2 fix"
chk "C4 B 仍排除"                                         not_in_tree "$m20" zt902.rs
rel
chk "C4 重跑：沒有新的相關變動（不重複 cherry-pick）"     bash -c 'grep -q "RELEASE SKIP v0.2.0 沒有新的相關變動" <<<"$1" && grep -q "RELEASE SKIP v0.3.0 沒有新的相關變動" <<<"$1"' _ "$OUT"

echo "== C5 cherry-pick 衝突 → triage 單（backport）→ backport 分支下一輪合併"
task ZT-901 swe-3 shared.rs "line=A-fix"        # 以 C 的內容為基礎修改 → 0.2.0（沒有 C）衝突、0.3.0 乾淨
b20=$(lastrc 0.2.0); b30=$(lastrc 0.3.0); nx=${b20#v}; nx=${nx%.*}.$(( ${b20##*.} + 1 ))
rel
chk "C5 v$nx FAIL（cherry-pick 衝突）"                    out_has "RELEASE FAIL v$nx"
chk "C5 v0.3.0 照常 PASS"                                 ne "$b30" "$(lastrc 0.3.0)"
chk "C5 最後一行 PASS 附 FAIL"                            last_re "^RELEASE PASS v0\.3\.0-rc\.[0-9]+（FAIL：v${nx//./\\.}）$"
chk "C5 triage 單存在"                                    fexists "$R/handoff/RELEASE-fail-v$nx-triage.md"
chk "C5 triage 單寫明 backport 分支（從最新 rc 開）"      bash -c 'grep -qF "backport-register.sh <TaskID> 0.2.0\`（從 $2 建分支 <TaskID>-backport-v0.2.0" "$1" && grep -qF "backport-register.sh --seal <TaskID>-backport-v0.2.0" "$1"' _ "$R/handoff/RELEASE-fail-v$nx-triage.md" "$b20"
chk "C5 triage 單交 rel-triage（出版專用臨時 tab，2026-12-10）"  grepf "$R/handoff/RELEASE-fail-v$nx-triage.md" "**To:** rel-triage"
for _ in $(seq 1 40); do grep -qF "tab create --workspace wD --label rel-triage" "$E_LOG/herdr.log" && break; sleep 0.25; done   # rel_start.py 在背景執行
chk "C5 通知 rel-triage（背景 rel_start.py；rel-* 臨時 tab 預設停用 2026-12-14：改找常駐 triage、不開 tab）"  bash -c 'grep -q "^herdr tab list" "$1" && ! grep -q "tab create --workspace wD --label rel-triage" "$1"' _ "$E_LOG/herdr.log"
chk "C5 沒有 v$nx tag"                                    no_tag "v$nx"
chk "C5 失敗後分支重設回最新 rc"                          br_is_tag release/v0.2.0 "$b20"
rel
chk "C5 重跑：同一狀態不重試"                             out_has "RELEASE SKIP v0.2.0 同一狀態"
# lead 以 backport-register.sh 從最新 rc 開 backport 分支，swe 做 backport 並 commit，lead 封存
bp=$(cd "$R" && bash "$R/scripts/backport-register.sh" ZT-901 0.2.0 2>&1); OUT=$bp
chk "C5 backport-register 建分支（從最新 rc）"            bash -c '[ "$(tail -1 <<<"$1")" = "BACKPORT OK ZT-901-backport-v0.2.0 $2" ] && [ "$(git -C "$3" rev-parse ZT-901-backport-v0.2.0)" = "$(git -C "$3" rev-parse "$2^{commit}")" ]' _ "$bp" "$b20" "$R"
printf 'line=A-fix-backport\n' > "$R-wt/ZT-901-backport-v0.2.0/oh-my-moda/crates/oh-my-moda-cli/src/shared.rs"; git -C "$R-wt/ZT-901-backport-v0.2.0" commit -q -am "ZT-901: backport A-fix 到 v0.2.0"
rel --plan-picks 0.2.0
chk "C5 未封存的 backport 不採用"                         out_lacks "MERGE  ZT-901-backport-v0.2.0@"
OUT=$(cd "$R" && bash "$R/scripts/backport-register.sh" --seal ZT-901-backport-v0.2.0 2>&1)
chk "C5 --seal OK"                                        last_re '^BACKPORT OK ZT-901-backport-v0\.2\.0 [0-9a-f]{12}$'
g worktree remove --force "$R-wt/ZT-901-backport-v0.2.0"
rel --plan-picks 0.2.0
chk "C5 --plan-picks 改用 backport 分支"                  out_has "MERGE  ZT-901-backport-v0.2.0@"
rel
chk "C5 下一輪 PASS v$nx"                                 out_has "RELEASE PASS v$nx"
chk "C5 v$nx 含 backport 內容"                            tree_has "v$nx" shared.rs "line=A-fix-backport"
chk "C5 backport 合併訊息記下涵蓋的 main 合併"            bash -c 'git -C "$1" log -1 --merges --format=%B "$2" | grep -q "cherry picked from commit $3"' _ "$R" "v$nx" "$(mergeof ZT-901 swe-3)"
chk "C5 RELEASE-fail 單已歸檔"                            fmissing "$R/handoff/RELEASE-fail-v$nx-triage.md"
chk "C5 歸檔搬移已提交（handoff/ 無 RELEASE-fail 殘留）"  bash -c '[ -z "$(git -C "$1" status --porcelain -uall -- handoff/RELEASE-fail-v0.2.0-rc.\* handoff/archive/RELEASE-fail-v0.2.0-rc.\*)" ] && git -C "$1" log -1 --format=%s -- handoff/archive | grep -qF "RELEASE-fail 單歸檔"' _ "$R"

echo "== C6 冪等：重跑不出新 rc、沒有重複套用"
s0=$(g tag -l 'v*' | md5sum); rel; s1=$(g tag -l 'v*' | md5sum)
chk "C6 沒有新 tag"                                       eq "$s0" "$s1"
chk "C6 兩條線都 SKIP 沒有新的相關變動"                   bash -c 'grep -q "RELEASE SKIP v0.2.0 沒有新的相關變動" <<<"$1" && grep -q "RELEASE SKIP v0.3.0 沒有新的相關變動" <<<"$1"' _ "$OUT"
chk "C6 A 修正（swe-2）在 v0.2.0 分支上 cherry-pick 紀錄不重複（取消排除後重挑算 1 次＋原 1 次）"  bash -c '[ "$(git -C "$1" log --format=%B release/v0.2.0 | grep -c "cherry picked from commit $2")" -eq 2 ]' _ "$R" "$(mergeof ZT-901 swe-2)"
rel --dry-check
chk "C6 dry-check：沒有 WOULD-RUN"                        out_lacks "WOULD-RUN"

echo "== C7 舊線打正式版 → 較新的線不重切；之後已出版任務的修正照常 cherry-pick 到新線"
for i in 901 902 903 904; do setst ZT-$i Done; done
regress_ok "$(ST)/lines/v0.2.0/deployed.json"
h20=$(jq -r .hash "$(ST)/lines/v0.2.0/deployed.json"); l20=$(lastrc 0.2.0); b30=$(lastrc 0.3.0)
rel --promote --now
chk "C7 PROMOTE PASS v0.2.0"                              last_re "^PROMOTE PASS v0\.2\.0 $h20$"
chk "C7 v0.2.0 tag＝最新 rc commit"                       eq "$(tagc v0.2.0)" "$(tagc "$l20")"
chk "C7 不寫 rebase 旗標"                                 fmissing "$(ST)/release/rebase"
chk "C7 release/v0.2.0 分支保留"                          has_ref refs/heads/release/v0.2.0
rel
chk "C7 v0.3.0 不重出（沒有新的相關變動）"                bash -c 'grep -q "RELEASE SKIP v0.3.0 沒有新的相關變動" <<<"$1"' _ "$OUT"
chk "C7 沒有新的 v0.3.0 rc"                               eq "$(lastrc 0.3.0)" "$b30"
task ZT-901 swe-4 zt901.rs "A v4 fix"           # 已出版任務 A 的修正
rel
chk "C7 v0.3.0 出新 rc 且含 A v4（已出版任務的修正）"     tree_has "$(lastrc 0.3.0)" zt901.rs "A v4 fix"
chk "C7 v0.3.0 新 rc 是前一 rc 的後代"                    ancestor "$b30" "$(lastrc 0.3.0)"
chk "C7 不再出 v0.2.0 rc"                                 eq "$(lastrc 0.2.0)" "$l20"

echo "== C8 hotfix 路徑不變：從 v0.2.0 切 hotfix/v0.2.1，cherry-pick A v4"
plan --hotfix v0.2.0 ZT-901
chk "C8 release-plan --hotfix → PLAN OK"                  last_re '^PLAN OK '
rel
chk "C8 PASS v0.2.1-rc.1"                                 out_has "RELEASE PASS v0.2.1-rc.1"
chk "C8 v0.2.0 是 v0.2.1-rc.1 的祖先"                     ancestor v0.2.0 v0.2.1-rc.1
chk "C8 含 A v4"                                          tree_has v0.2.1-rc.1 zt901.rs "A v4 fix"
chk "C8 不含 C（基於 v0.2.0）"                            tree_has v0.2.1-rc.1 shared.rs "line=A-fix-backport"
chk "C8 部署到並行槽"                                     side_is 0.2.1 0.2.1-rc.1
rel
chk "C8 重跑：hotfix 不重出"                              no_tag v0.2.1-rc.2
chk "C8 重跑：沒有 FAIL（已套用的不重挑）"                  out_lacks "RELEASE FAIL"
for _ in 1 2 3; do rel; done
chk "C8 再重跑 3 次：仍沒有 v0.2.1-rc.2、沒有 FAIL"         bash -c '! git -C "$1" rev-parse -q --verify refs/tags/v0.2.1-rc.2 >/dev/null && ! grep -q "RELEASE FAIL v0.2.1" "$2"' _ "$R" "$G/release.out"

########################################################################
echo "== C9 遷移：舊模式的 rc 直接打在 main commit、release 分支是重切產物 → 基底＝最新 rc tag"
fresh c9
task ZT-901 swe-1 zt901.rs "A v1"; task ZT-902 swe-1 zt902.rs "B v1"
oldrc() { # <n>：模擬舊單線模式（rc tag 打在 main commit 上）
  g tag -a "v0.1.4-rc.$1" -m "ommd v0.1.4-rc.$1" main
  { echo "# 出版 v0.1.4-rc.$1（候選版）"; echo; echo "- 任務：ZT-901 ZT-902"; echo "- 排除：無"; } > "$R/docs/releases/v0.1.4-rc.$1.md"
  g add "docs/releases/v0.1.4-rc.$1.md"; g commit -q -m "release: v0.1.4-rc.$1" -- "docs/releases/v0.1.4-rc.$1.md"; }
oldrc 1
task ZT-902 swe-2 zt902.rs "B v2"; oldrc 2
rc2c=$(tagc v0.1.4-rc.2)
mkdir -p "$(ST)"; printf '{"hash":"%s","bin":"ommd","semver":"0.1.4-rc.2"}\n' "$(g rev-parse --short v0.1.4-rc.2)" > "$(ST)/deployed.json"
task ZT-905 swe-1 zt905.rs "N v1"               # 新任務（不屬 0.1.4）
task ZT-901 swe-2 zt901.rs "A v2 fix"           # 0.1.4 任務的修正
# 舊模式的重切產物：release/v0.1.4＝main＋revert N
g worktree add -q -b release/v0.1.4 "$R-wt/release-v0.1.4" main; git -C "$R-wt/release-v0.1.4" revert --no-edit -m 1 "$(mergeof ZT-905 swe-1)" >/dev/null
s0=$(snap); rel --plan-picks 0.1.4; s1=$(snap)
chk "C9 --plan-picks 唯讀（refs／worktree／status 不變）"  eq "$s0" "$s1"
chk "C9 基底＝v0.1.4-rc.2"                                out_has "基底=v0.1.4-rc.2@$(g rev-parse --short "v0.1.4-rc.2^{commit}")"
chk "C9 切點＝rc.2 的 main commit"                        out_has "切點=main@$(g rev-parse --short "$rc2c")"
chk "C9 指出分支≠基底"                                    out_has "≠ 基底：出版時重設為 v0.1.4-rc.2"
chk "C9 只挑 A 修正"                                      bash -c 'grep -c "^  PICK " <<<"$1" | grep -qx 1 && grep -q "^  PICK   .* ZT-901" <<<"$1"' _ "$OUT"
chk "C9 N 列為不挑"                                       out_has "ZT-905｜不屬本線（開放線）"
rel
chk "C9 PASS v0.1.4-rc.3 與開放線 v0.2.0-rc.1"            last_re '^RELEASE PASS v0\.1\.4-rc\.3 v0\.2\.0-rc\.1$'
chk "C9 rc.2 是 rc.3 的祖先"                              ancestor v0.1.4-rc.2 v0.1.4-rc.3
chk "C9 rc.3 含 A 修正"                                   tree_has v0.1.4-rc.3 zt901.rs "A v2 fix"
chk "C9 rc.3 不含 N"                                      not_in_tree v0.1.4-rc.3 zt905.rs
chk "C9 重切產物被取代：分支 tip＝rc.3"                  br_is_tag release/v0.1.4 v0.1.4-rc.3
chk "C9 rc.3 沒有 N 的 revert（不是從 main 重切）"        bash -c '! git -C "$1" log --format=%s v0.1.4-rc.2..v0.1.4-rc.3 | grep -q "^Revert"' _ "$R"

echo "== C9b 遷移：舊多線模式的 rc（main＋revert）→ 切點＝revert 的基底 main commit"
fresh c9b
task ZT-901 swe-1 zt901.rs "A v1"
g tag -a v0.1.4-rc.1 -m x main
{ echo "# 出版 v0.1.4-rc.1"; echo; echo "- 任務：ZT-901"; echo "- 排除：無"; } > "$R/docs/releases/v0.1.4-rc.1.md"; g add docs/releases; g commit -q -m "release: v0.1.4-rc.1" -- docs/releases
task ZT-905 swe-1 zt905.rs "N v1"
cutm=$(g rev-parse main)
g worktree add -q -b release/v0.1.4 "$R-wt/r" main; git -C "$R-wt/r" revert --no-edit -m 1 "$(mergeof ZT-905 swe-1)" >/dev/null
g tag -a v0.1.4-rc.2 -m x release/v0.1.4; g worktree remove --force "$R-wt/r"
{ echo "# 出版 v0.1.4-rc.2"; echo; echo "- 任務：ZT-901"; echo "- 排除：無"; echo "- 凍結排除：ZT-905（屬於更新的版號線，本線 revert）"; } > "$R/docs/releases/v0.1.4-rc.2.md"; g add docs/releases; g commit -q -m "release: v0.1.4-rc.2" -- docs/releases
task ZT-901 swe-2 zt901.rs "A v2 fix"
rel --plan-picks 0.1.4
chk "C9b 切點＝revert 前的 main commit"                   out_has "切點=main@$(g rev-parse --short "$cutm")"
chk "C9b 只挑 A 修正、N 不挑"                             bash -c 'grep -c "^  PICK " <<<"$1" | grep -qx 1 && ! grep -q "^  PICK .*ZT-905" <<<"$1"' _ "$OUT"
rel
chk "C9b rc.3 含 A 修正、不含 N"                          bash -c 'git -C "$1" show v0.1.4-rc.3:oh-my-moda/crates/oh-my-moda-cli/src/zt901.rs | grep -q "A v2 fix" && ! git -C "$1" cat-file -e v0.1.4-rc.3:oh-my-moda/crates/oh-my-moda-cli/src/zt905.rs 2>/dev/null' _ "$R"
chk "C9b rc.3 報告任務列不含 ZT-905（屬開放線，不在此 rc）"  bash -c '! grep -q "^- 任務：.*ZT-905" "$1"' _ "$R/docs/releases/v0.1.4-rc.3.md"

########################################################################
echo "== C10 **略過：**（release-plan.sh --skip）：主線與 hotfix 都不挑；移除後恢復可挑；驗證拒絕非合併 sha"
fresh c10
task ZT-901 swe-1 zt901.rs "A v1"
rel
chk "C10 前置 v0.2.0-rc.1"                                has_tag v0.2.0-rc.1
task ZT-901 swe-2 zt901a.rs "A fix1"
task ZT-901 swe-3 zt901b.rs "A fix2"
f1=$(mergeof ZT-901 swe-2); f2=$(mergeof ZT-901 swe-3)
plan --skip "$(g rev-parse --short "$f1^1")"
chk "C10 驗證：非合併 commit → PLAN FAIL"                 last_re '^PLAN FAIL .*不是合併 commit'
plan --skip zzzzzzz
chk "C10 驗證：非 hex → PLAN FAIL"                        last_re '^PLAN FAIL --skip 需要'
plan --skip "${f1:0:7}"
chk "C10 --skip 合併 → PLAN OK"                           last_re '^PLAN OK '
chk "C10 計畫檔有略過欄"                                  grepf "$R/docs/releases/next.md" "**略過：** ${f1:0:12}"
rel --plan-picks 0.2.0
chk "C10 --plan-picks 列出計畫略過"                       out_has "SKIP   ${f1:0:7} ZT-901｜計畫略過"
chk "C10 --plan-picks 仍挑 fix2"                          out_has "PICK   ${f2:0:7} ZT-901"
rel
chk "C10 rc.2 PASS"                                       has_tag v0.2.0-rc.2
chk "C10 rc.2 不含略過的 fix1"                            not_in_tree v0.2.0-rc.2 zt901a.rs
chk "C10 rc.2 含 fix2"                                    in_tree v0.2.0-rc.2 zt901b.rs
chk "C10 rc 報告記計畫略過"                               grepf "$R/docs/releases/v0.2.0-rc.2.md" "- 計畫略過（不 cherry-pick）：${f1:0:7}"
plan --skip "$(g rev-parse "v0.2.0-rc.2^{commit}")"
chk "C10 驗證：不在 main 上（release 分支上的 commit）→ PLAN FAIL"  last_re "^PLAN FAIL .*不在 main 上"
rel
chk "C10 重跑：略過的合併不視為待挑 → SKIP 沒有新的相關變動"  out_has "RELEASE SKIP v0.2.0 沒有新的相關變動"
plan 0.3.0
chk "C10 其他選項保留略過欄（release-plan.sh 0.3.0）"     grepf "$R/docs/releases/next.md" "**略過：** ${f1:0:12}"
plan --skip
chk "C10 --skip 不給 sha＝清除"                           bash -c '! grep -q "略過" "$1"' _ "$R/docs/releases/next.md"
rel
chk "C10 取消略過：rc.3 挑回 fix1"                        in_tree v0.2.0-rc.3 zt901a.rs
chk "C10 fix1 cherry-pick 只 1 次"                        eq "$(picked_n v0.2.0-rc.3 "$f1")" 1
# hotfix 也遵守略過
setst ZT-901 Done
regress_ok "$(ST)/deployed.json"; rel --promote --now
chk "C10 前置 正式版 v0.2.0"                              has_tag v0.2.0
task ZT-901 swe-4 zt901c.rs "A fix3"; f3=$(mergeof ZT-901 swe-4)
plan --hotfix v0.2.0 ZT-901; plan --skip "$f3"
chk "C10 --skip 後 Hotfix 行保留"                         grepf "$R/docs/releases/next.md" "**Hotfix：** v0.2.0 ZT-901"
rel
chk "C10 hotfix：唯一待挑被略過 → 不出 v0.2.1"            no_tag v0.2.1-rc.1
chk "C10 hotfix SKIP 訊息"                                out_has "RELEASE SKIP v0.2.1 hotfix 任務已在 v0.2.0 裡"
plan --skip
rel
chk "C10 hotfix 取消略過 → v0.2.1-rc.1 含 fix3"           in_tree v0.2.1-rc.1 zt901c.rs
########################################################################
# 修正輪（審查 A1～E）追加案例
lib()  { (cd "$R" && . scripts/lib-roles.sh >/dev/null 2>&1; . scripts/lib-release.sh; "$@"); }   # 在假 repo 環境呼叫共用函式
evid_ok() { awk '/^\*\*Evidence/ {e=1; next} /^\*\*Notes/ {e=0} e && !/^> / {bad=1} e && /`/ {bad=1} END {exit bad}' "$1"; }

echo "== F1 合併清單（manifest）：rc 記錄含哪些 main 合併；排除後 contains／is_deployed／回歸 contained 都以它判斷"
fresh f1
task ZT-901 swe-1 a.rs "A v1"; task ZT-902 swe-1 b.rs "B v1"; rel
mA=$(mergeof ZT-901 swe-1); mB=$(mergeof ZT-902 swe-1)
chk "F1 rc.1 合併清單存在且含 A、B"                       bash -c 'grep -q "^$2 " "$1" && grep -q "^$3 " "$1"' _ "$(MANIF v0.2.0-rc.1)" "$mA" "$mB"
chk "F1 release_cut＝rc.1 與 main 的 merge-base"           eq "$(lib release_cut)" "$(g merge-base v0.2.0-rc.1 main)"
setplan '**排除：** ZT-902'; rel
chk "F1 rc.2 合併清單不含 B（分支上已 revert）、含 A"       bash -c '! grep -q "^$3 " "$1" && grep -q "^$2 " "$1"' _ "$(MANIF v0.2.0-rc.2)" "$mA" "$mB"
f1c() { ! lib contains "$mB" v0.2.0-rc.2 && lib contains "$mB" v0.2.0-rc.1; }
chk "F1 contains：B 不在 rc.2、在 rc.1"                    f1c
chk "F1 tag_merges rc.2 含 A"                              bash -c 'grep -qx "$1" <<<"$2"' _ "$mA" "$(lib tag_merges v0.2.0-rc.2)"
chk "F1 B 的合併仍是 rc.2 commit 的祖先（舊判斷會誤判已部署）"  ancestor "$mB" v0.2.0-rc.2
chk "F1 is_deployed：主執行檔＝rc.2 → B 未部署、A 已部署"  bash -c '[ "$(cd "$1" && . scripts/lib-roles.sh >/dev/null 2>&1; is_deployed ZT-902 && echo y || echo n)$(cd "$1" && . scripts/lib-roles.sh >/dev/null 2>&1; is_deployed ZT-901 && echo y || echo n)" = ny ]' _ "$R"
mkdir -p "$G/acc"; for t in ZT-901 ZT-902; do printf '#!/usr/bin/env bash\n[ "$SHELL" = /bin/bash ] && echo "PASS 1 ok" || { echo "FAIL 1 SHELL=$SHELL"; exit 1; }\n' > "$G/acc/$t.sh"; done
OUT=$(cd "$R" && SHELL=/usr/bin/fish REGRESS_DIR=$G/acc REGRESS_DRY=$G/regress.md bash scripts/regress-acceptance.sh --force 2>&1)   # REGRESS-shell-fish：推進器 SHELL=fish，驗收腳本須看到 bash
chk "F1 回歸：排除的 B → 不在此版、A 照跑（SHELL=fish 啟動，腳本見 SHELL=/bin/bash）"                 bash -c 'grep -q "^| ZT-902 | 不在此版" "$1" && grep -q "^| ZT-901 | PASS" "$1"' _ "$G/regress.md"
chk "F1 回歸：報告首行記固定副本的來源與版本（regress_pin.py）"   bash -c 'head -1 "$1" | grep -qF "（$2 oh-my-moda-cli $3（固定副本 sha256 "' _ "$G/regress.md" "$HOME/.cargo/bin/ommd" "$(jq -r .semver "$(ST)/deployed.json")"
echo "ZT-901 e2e 略過" > "$G/acc/.regress-skip"; OUT=$(cd "$R" && REGRESS_DIR=$G/acc REGRESS_DRY=$G/regress.md bash scripts/regress-acceptance.sh --force 2>&1); rm "$G/acc/.regress-skip"
chk "F1 回歸：.regress-skip 列的 A → SKIP、印 SKIP、不算失敗"   bash -c 'grep -q "^| ZT-901 | SKIP（.regress-skip：e2e 略過）" "$1" && grep -q "^SKIP ZT-901 e2e 略過" <<<"$2" && grep -q "^REGRESS PASS" "$1"' _ "$G/regress.md" "$OUT"
cp "$G/acc/ZT-901.sh" "$G/acc/ZT-901.bak"; printf '#!/usr/bin/env bash\necho x >> "%s/.claude/settings.json"; echo "PASS 1 ok"\n' "$HOME" > "$G/acc/ZT-901.sh"; printf '#!/usr/bin/env bash\necho "PASS 1 ok"\n' > "$G/acc/ZT-999.sh"
printf '#!/usr/bin/env bash\nmkdir -p "$HOME/.claude"; echo y >> "$HOME/.claude/settings.json"; echo "PASS 1 HOME=$HOME"\n' > "$G/acc/ZT-900.sh"   # 隔離 HOME：寫自己的 $HOME 不影響真 HOME
mkdir -p "$HOME/.claude"; echo '{}' > "$HOME/.claude/settings.json"; OUT=$(cd "$R" && REGRESS_DIR=$G/acc REGRESS_DRY=$G/regress.md bash scripts/regress-acceptance.sh --force 2>&1)
chk "F1 回歸：假 HOME 下 ZT-901 以絕對路徑改 ~/.claude/settings.json → 無法歸因，只列「## HOME 改動（未歸因）」、不中止不判失敗、不還原（REGRESS-c840e208b）"   bash -c 'grep -q "^| ZT-900 | PASS" "$1" && grep -q "^| ZT-901 | PASS" "$1" && grep -q "^| ZT-999 | PASS" "$1" && grep -qx "## HOME 改動（未歸因）" "$1" && grep -q "^- ZT-901：改動使用者 HOME 設定 ~/.claude/settings.json（內容改變；無法歸因（假 HOME 下發生，可能是使用者操作），mtime " "$1" && [ "$(tail -1 <<<"$2")" = "REGRESS PASS $3" ] && [ "$(cat "$4")" = "{}
x" ]' _ "$G/regress.md" "$OUT" "$(jq -r .hash "$(ST)/deployed.json")" "$HOME/.claude/settings.json"
echo "ZT-901 e2e 真 HOME" > "$G/acc/.regress-realhome"
mkdir -p "$HOME/.claude"; echo '{}' > "$HOME/.claude/settings.json"; OUT=$(cd "$R" && REGRESS_DIR=$G/acc REGRESS_DRY=$G/regress.md bash scripts/regress-acceptance.sh --force 2>&1)
chk "F1 回歸：ZT-900 寫 \$HOME 落在假 HOME（PASS）；ZT-901（.regress-realhome，真 HOME）改 ~/.claude/settings.json → HOME-GUARD FAIL、不還原、中止本輪（ZT-999 未跑）"   bash -c 'grep -q "^| ZT-900 | PASS" "$1" && grep -q "^| ZT-901 | FAIL" "$1" && ! grep -q "^| ZT-999 " "$1" && grep -q "HOME-GUARD 中止於 ZT-901，其餘腳本未跑" "$1" && ! grep -q "新出現：無）$" "$1" && [ "$(tail -1 <<<"$2")" = "REGRESS FAIL $3 1 HOME-GUARD 中止於 ZT-901" ] && [ "$(cat "$4")" = "{}
x" ]' _ "$G/regress.md" "$OUT" "$(jq -r .hash "$(ST)/deployed.json")" "$HOME/.claude/settings.json"
mv "$G/acc/ZT-901.bak" "$G/acc/ZT-901.sh"; rm -f "$G/acc/ZT-900.sh" "$G/acc/ZT-999.sh" "$G/acc/.regress-realhome" "$HOME/.claude/settings.json"
rel --plan-picks 0.2.0
chk "F1 唯讀模式不寫合併清單快取（舊 tag v0.1.3）"         fmissing "$(MANIF v0.1.3)"

echo "== F2 非任務分支的修正：RELEASE-v<版號> 自動歸線、REGRESS-<hash> 歸部署該 hash 的線、其他名稱要 **納入：** <sha>@<版號>；任務內部合併不算"
fresh f2
task ZT-901 swe-1 a.rs "A v1"; rel
h1=$(g rev-parse --short "v0.2.0-rc.1^{commit}")
task "RELEASE-v0.2.0" swe-2 rl.rs "release fix"
task "REGRESS-$h1" swe-3 rg.rs "regress fix"
task "DEVELOP-REGRESS-37237a7" swe-4 dr.rs "develop regress fix"
mD=$(g log --merges --format=%H --grep "^Merge branch 'DEVELOP-REGRESS-37237a7-swe-4'" main | head -1)
# 任務分支內部的合併：ZT-901-swe-5 先合併另一個任務分支 ZT-903-x 與 main，再進批次
tw=$R-wt/t5; g worktree add -q -b ZT-903-x "$R-wt/t3" main; printf 'c\n' > "$R-wt/t3/oh-my-moda/crates/oh-my-moda-cli/src/c.rs"; git -C "$R-wt/t3" add -A; git -C "$R-wt/t3" commit -q -m "ZT-903: c"
g worktree add -q -b ZT-901-swe-5 "$tw" main; printf 'A v5\n' > "$tw/oh-my-moda/crates/oh-my-moda-cli/src/a5.rs"; git -C "$tw" add -A; git -C "$tw" commit -q -m "ZT-901: A v5"
git -C "$tw" merge -q --no-ff ZT-903-x -m "Merge branch 'ZT-903-x' into ZT-901-swe-5"
g worktree add -q -b batch-x "$R-wt/bx" main; git -C "$R-wt/bx" merge -q --no-ff ZT-901-swe-5 -m "Merge branch 'ZT-901-swe-5' into batch-x"; g merge -q --ff-only batch-x
g worktree remove --force "$tw"; g worktree remove --force "$R-wt/t3"; g worktree remove --force "$R-wt/bx"; g branch -q -D ZT-901-swe-5 ZT-903-x batch-x
mI=$(g log --merges --format=%H --grep "^Merge branch 'ZT-903-x'" main | head -1)
rel --plan-picks 0.2.0
chk "F2 RELEASE-v0.2.0 修正自動挑"                         bash -c 'grep -q "^  PICK .* RELEASE-v0\.2\.0｜" <<<"$1"' _ "$OUT"
chk "F2 REGRESS-<rc.1 hash> 修正自動挑"                    bash -c 'grep -q "^  PICK .* REGRESS-'"$h1"'｜" <<<"$1"' _ "$OUT"
chk "F2 DEVELOP-REGRESS 不挑，提示 **納入：** <sha>@0.2.0"  out_has "SKIP   ${mD:0:7} DEVELOP-REGRESS-37237a7-swe-4｜不屬本線（非任務分支（要進本線：**納入：** ${mD:0:12}@0.2.0））"
chk "F2 任務內部合併（ZT-903-x into ZT-901-swe-5）不算任務合併"  bash -c '! grep -q "'"${mI:0:7}"'\|ZT-903" <<<"$1"' _ "$OUT"
plan --include "$(g rev-parse --short=9 "$(mergeof ZT-901 swe-1)^2")@0.2.0"
chk "F2 --include 非合併 sha → PLAN FAIL"                  last_re '^PLAN FAIL .*不是合併 commit'
plan --include "${mD:0:9}@0.2.0" ZT-904@0.2.0
chk "F2 --include sha@版號 → PLAN OK 並寫入計畫"           bash -c 'grep -q "^PLAN OK" <<<"$1" && grep -qF "**納入：** '"${mD:0:12}"'@0.2.0 ZT-904@0.2.0" "$2"' _ "$OUT" "$R/docs/releases/next.md"
# 工作樹未提交的計畫不生效（release.sh 讀 main 上的版本）；PLAN=<檔> 只在唯讀模式預覽
printf '**排除：** ZT-901\n' >> "$R/docs/releases/next.md"
rel --plan-picks 0.2.0
chk "F2 未提交的計畫改動不生效"                            bash -c 'grep -q "^PLAN-SOURCE main:docs/releases/next.md" <<<"$1" && ! grep -q "^  REVERT" <<<"$1"' _ "$OUT"
OUT=$(cd "$R" && PLAN=$R/docs/releases/next.md bash scripts/release.sh --plan-picks 0.2.0 2>&1)
chk "F2 PLAN=<檔> 唯讀預覽採用該檔"                        bash -c 'grep -q "^PLAN-SOURCE '"$R"'/docs/releases/next.md" <<<"$1" && grep -q "^  REVERT .* ZT-901｜計畫排除" <<<"$1"' _ "$OUT"
g checkout -q -- docs/releases/next.md
rel
chk "F2 rc.2 含 RELEASE／REGRESS／納入的 DEVELOP-REGRESS 修正與 A v5"  bash -c 'for f in rl.rs rg.rs dr.rs a5.rs; do git -C "$1" cat-file -e "v0.2.0-rc.2:oh-my-moda/crates/oh-my-moda-cli/src/$f" || exit 1; done' _ "$R"
chk "F2 rc.2 含 A v5 批次合併帶進的 c.rs（同一個任務合併的內容）"  in_tree v0.2.0-rc.2 c.rs
chk "F2 DEVELOP-REGRESS cherry-pick 恰 1 次"               eq "$(picked_n v0.2.0-rc.2 "$mD")" 1
setplan '**略過：** 1234567'
rel --plan-picks 0.2.0
chk "F2 計畫 sha 重新驗證：不合格的列出、不生效"           out_has "⚠ 計畫 sha 不合格（須為 main 上的合併，不生效）：略過 1234567"

echo "== F3 backport 登記：未封存／head 不符／改受保護路徑／合併過 main 都不採用；登記後才合入 main 的同任務修正照常挑"
fresh f3
task ZT-901 swe-1 a.rs "A v1"; rel
task ZT-903 swe-1 shared.rs "line=C"; task ZT-901 swe-2 shared.rs "line=A1"
rel
chk "F3 前置 rc.2 衝突 FAIL"                               out_has "RELEASE FAIL v0.2.0-rc.2"
chk "F3 triage 單 Evidence 每行「> 」開頭、無反引號"       evid_ok "$R/handoff/RELEASE-fail-v0.2.0-rc.2-triage.md"
chk "F3 triage 單標明不可信輸出"                           grepf "$R/handoff/RELEASE-fail-v0.2.0-rc.2-triage.md" "不可信輸出"
OUT=$(cd "$R" && bash scripts/backport-register.sh ZT-901 0.2.0 2>&1)
chk "F3 backport-register 建分支"                          last_re '^BACKPORT OK ZT-901-backport-v0\.2\.0 v0\.2\.0-rc\.1$'
BW=$R-wt/ZT-901-backport-v0.2.0
printf 'line=A1-bp\n' > "$BW/oh-my-moda/crates/oh-my-moda-cli/src/shared.rs"; printf 'x\n' > "$BW/scripts/evil.sh"; git -C "$BW" add -A; git -C "$BW" commit -q -m "ZT-901: backport + scripts"
OUT=$(cd "$R" && bash scripts/backport-register.sh --seal ZT-901-backport-v0.2.0 2>&1)
chk "F3 --seal 改到 scripts/ → FAIL"                       last_re '^BACKPORT FAIL .*受保護路徑：scripts/evil\.sh'
git -C "$BW" rm -q scripts/evil.sh; mkdir -p "$BW/.github/workflows"; printf 'x\n' > "$BW/.github/workflows/evil.yml"; git -C "$BW" add -A; git -C "$BW" commit -q -m "ZT-901: 拿掉 scripts、改 workflow"
OUT=$(cd "$R" && bash scripts/backport-register.sh --seal ZT-901-backport-v0.2.0 2>&1)
chk "F3 --seal 改到 .github/ → FAIL（審查 A4）"             last_re '^BACKPORT FAIL .*受保護路徑：\.github/workflows/evil\.yml'
git -C "$BW" rm -q .github/workflows/evil.yml; git -C "$BW" commit -q -m "ZT-901: 拿掉 workflow"
sf=$(git -C "$BW" ls-files scripts | grep -m1 '\.sh$'); git -C "$BW" mv "$sf" moved-out.txt; git -C "$BW" commit -q -m "ZT-901: 把 scripts 檔改名移出"
OUT=$(cd "$R" && bash scripts/backport-register.sh --seal ZT-901-backport-v0.2.0 2>&1)
chk "F3 --seal 把 scripts/ 檔改名移出（rename）→ FAIL（diff --no-renames 列出舊路徑，審查 C1）"  last_re "^BACKPORT FAIL .*受保護路徑：.*${sf//./\\.}"
git -C "$BW" mv moved-out.txt "$sf"; git -C "$BW" commit -q -m "ZT-901: 改回"
OUT=$(cd "$R" && bash scripts/backport-register.sh --seal ZT-901-backport-v0.2.0 2>&1)
chk "F3 --seal OK"                                         last_re '^BACKPORT OK ZT-901-backport-v0\.2\.0 '
task ZT-901 swe-3 a3.rs "A3 after backport"               # 登記之後才合入 main 的同任務修正
m2=$(mergeof ZT-901 swe-2); m3=$(mergeof ZT-901 swe-3)
printf 'more\n' > "$BW/oh-my-moda/crates/oh-my-moda-cli/src/bp2.rs"; git -C "$BW" add -A; git -C "$BW" commit -q -m "ZT-901: 封存後又改"
rel --plan-picks 0.2.0
chk "F3 封存後又改 → BACKPORT-REJECT（head 不符）"         out_has "與登記的"
rel
chk "F3 head 不符 → 出版 FAIL 交 triage（不合併）"         bash -c 'grep -q "RELEASE FAIL v0.2.0-rc.2 backport 分支不合規" <<<"$1"' _ "$OUT"
OUT=$(cd "$R" && bash scripts/backport-register.sh --seal ZT-901-backport-v0.2.0 2>&1); rel
chk "F3 重新封存 → PASS rc.2"                              out_has "RELEASE PASS v0.2.0-rc.2"
chk "F3 rc.2 含 backport 與之後的 A3"                      bash -c 'git -C "$1" show v0.2.0-rc.2:oh-my-moda/crates/oh-my-moda-cli/src/shared.rs | grep -qx line=A1-bp && git -C "$1" cat-file -e v0.2.0-rc.2:oh-my-moda/crates/oh-my-moda-cli/src/a3.rs' _ "$R"
chk "F3 backport 合併只涵蓋 swe-2；swe-3 另外 cherry-pick 1 次"  bash -c 'b=$(git -C "$1" log --merges --format=%B --grep "backport ZT-901" v0.2.0-rc.2); grep -q "$2" <<<"$b" && ! grep -q "$3" <<<"$b" && [ "$(git -C "$1" log --format=%B v0.2.0-rc.2 | grep -c "cherry picked from commit $3")" = 1 ]' _ "$R" "$m2" "$m3"
chk "F3 合併清單：swe-2 的承載＝backport 合併、swe-3＝cherry-pick 提交"  bash -c 'grep -q "^$2 " "$1" && grep -q "^$3 " "$1"' _ "$(MANIF v0.2.0-rc.2)" "$m2" "$m3"
rel
chk "F3 再跑不重挑"                                        out_has "RELEASE SKIP v0.2.0 沒有新的相關變動"
# 合併過 main 的 backport：--seal 擋；登記檔被竄改成 head 相符也一樣在 release.sh 擋（merge-base ≠ 切點）
task ZT-901 swe-4 shared.rs "line=A4"; rel
chk "F3 前置 rc.3 衝突 FAIL"                               out_has "RELEASE FAIL v0.2.0-rc.3"
g worktree remove --force "$BW"; g branch -q -D ZT-901-backport-v0.2.0
OUT=$(cd "$R" && bash scripts/backport-register.sh ZT-901 0.2.0 2>&1)
chk "F3 重開 backport 從 rc.2"                             last_re '^BACKPORT OK ZT-901-backport-v0\.2\.0 v0\.2\.0-rc\.2$'
git -C "$BW" merge -q --no-edit main >/dev/null 2>&1; printf 'line=A4-bp\n' > "$BW/oh-my-moda/crates/oh-my-moda-cli/src/shared.rs"; git -C "$BW" commit -q -am "ZT-901: bp4"
OUT=$(cd "$R" && bash scripts/backport-register.sh --seal ZT-901-backport-v0.2.0 2>&1)
chk "F3 --seal 合併過 main → FAIL"                         last_re '^BACKPORT FAIL .*合併過 main'
echo "ZT-901-backport-v0.2.0 ZT-901 0.2.0 $(g rev-parse ZT-901-backport-v0.2.0) $(g rev-parse main) -" >> "$HOME/.local/state/oh-my-moda/release/backports"
rel
chk "F3 竄改登記 → release.sh 擋（merge-base ≠ 切點）、不出 rc.3"  bash -c 'grep -q "backport 分支不合規：.*merge-base" <<<"$1" && ! git -C "$2" rev-parse -q --verify refs/tags/v0.2.0-rc.3' _ "$OUT" "$R"
chk "F3 rc.3 未混入較新線任務 C"                           bash -c '! git -C "$1" show "$(git -C "$1" tag -l "v0.2.0-rc.*" | sort -V | tail -1):oh-my-moda/crates/oh-my-moda-cli/src/shared.rs" | grep -q line=C' _ "$R"

echo "== F3b 封存的 backport 未被採用、基底換新 rc → BACKPORT-REJECT；--unseal 撤銷封存（分支／worktree 保留）→ 不再 REJECT"
fresh f3b
task ZT-901 swe-1 a.rs "A v1"; rel
OUT=$(cd "$R" && bash scripts/backport-register.sh ZT-901 0.2.0 2>&1)
chk "F3b backport-register 建分支（rc.1）"                 last_re '^BACKPORT OK ZT-901-backport-v0\.2\.0 v0\.2\.0-rc\.1$'
BW=$R-wt/ZT-901-backport-v0.2.0
printf 'A v1 bp\n' > "$BW/oh-my-moda/crates/oh-my-moda-cli/src/a.rs"; git -C "$BW" commit -q -am "ZT-901: 本線修正"
OUT=$(cd "$R" && bash scripts/backport-register.sh --seal ZT-901-backport-v0.2.0 2>&1)
chk "F3b --seal OK"                                         last_re '^BACKPORT OK ZT-901-backport-v0\.2\.0 [0-9a-f]{12}$'
bph=$(g rev-parse ZT-901-backport-v0.2.0)
task ZT-901 swe-2 a2.rs "A v2"; rel                         # 任務合併已在基底 → 不採用該分支；rc.2 照常出
chk "F3b rc.2 PASS（未採用該 backport）"                    out_has "RELEASE PASS v0.2.0-rc.2"
rel --plan-picks 0.2.0
chk "F3b 基底換 rc.2 → BACKPORT-REJECT 並提示 --unseal"     out_has "BACKPORT-REJECT ZT-901-backport-v0.2.0 不是從目前基底 v0.2.0-rc.2"
chk "F3b REJECT 訊息附撤銷指令"                             out_has "backport-register.sh --unseal ZT-901-backport-v0.2.0"
OUT=$(cd "$R" && bash scripts/backport-register.sh --unseal ZT-901-backport-v0.2.0 --reason "本線不再需要" 2>&1)
chk "F3b --unseal OK"                                       last_re '^BACKPORT OK ZT-901-backport-v0\.2\.0 unsealed$'
chk "F3b 登記檔追加 head「-」、鍵／版號／登記時 main 沿用"  bash -c '[ "$(tail -1 "$1")" = "ZT-901-backport-v0.2.0 ZT-901 0.2.0 - $2 -" ]' _ "$HOME/.local/state/oh-my-moda/release/backports" "$(awk '$1=="ZT-901-backport-v0.2.0" {t=$5} END {print t}' "$HOME/.local/state/oh-my-moda/release/backports")"
chk "F3b 分支與 worktree 保留"                              bash -c '[ "$(git -C "$1" rev-parse ZT-901-backport-v0.2.0)" = "$2" ] && [ -d "$3" ]' _ "$R" "$bph" "$BW"
rel --plan-picks 0.2.0
chk "F3b --unseal 後 --plan-picks 不再 REJECT"              out_lacks "BACKPORT-REJECT"
OUT=$(cd "$R" && bash scripts/backport-register.sh --unseal ZT-901-backport-v0.2.0 2>&1)
chk "F3b 重複 --unseal → FAIL"                              last_re '^BACKPORT FAIL .*尚未封存或已撤銷封存'
OUT=$(cd "$R" && bash scripts/backport-register.sh --unseal ZT-999-backport-v0.2.0 2>&1)
chk "F3b 沒有登記的分支 --unseal → FAIL"                    last_re '^BACKPORT FAIL 登記檔沒有 ZT-999-backport-v0\.2\.0$'

echo "== F4 main 上 revert 任務合併 → 同步 revert 到待正式線；promote-check 等新 rc"
fresh f4
task ZT-901 swe-1 a.rs "A v1"; task ZT-902 swe-1 b.rs "B bad"; rel
g revert --no-edit -m 1 "$(mergeof ZT-902 swe-1)" >/dev/null
regress_ok "$(ST)/deployed.json"; setst ZT-901 Done; setst ZT-902 Redo
rel --promote-check
chk "F4 promote-check WAIT（含 main 已 revert 的合併）"     out_has "WAIT v0.2.0-rc.1 含 main 已 revert 的合併（ZT-902）"
rel --plan-picks 0.2.0
chk "F4 plan-picks REVERT 原因＝main已revert"              bash -c 'grep -q "^  REVERT .* ZT-902｜main已revert" <<<"$1"' _ "$OUT"
rel
chk "F4 rc.2 不含 B"                                       not_in_tree v0.2.0-rc.2 b.rs
rel --promote-check
chk "F4 rc.2 後不再因 B 等待"                              out_lacks "main 已 revert"

echo "== F4b 任務合併已在切點內＋封存的 backport → 不採用但不靜默（BPSKIP：--seal 預警、--plan-picks、出版輸出）"
fresh f4b
task ZT-901 swe-1 a.rs "A v1"; rel
chk "F4b 前置 rc.1 PASS（ZT-901 在切點內）"                 out_has "RELEASE PASS v0.2.0-rc.1"
OUT=$(cd "$R" && bash scripts/backport-register.sh ZT-901 0.2.0 2>&1)
chk "F4b backport-register 建分支"                          last_re '^BACKPORT OK ZT-901-backport-v0\.2\.0 v0\.2\.0-rc\.1$'
BW=$R-wt/ZT-901-backport-v0.2.0
printf 'A v1 fix\n' > "$BW/oh-my-moda/crates/oh-my-moda-cli/src/a.rs"; git -C "$BW" commit -q -am "ZT-901: 本線修正"
OUT=$(cd "$R" && bash scripts/backport-register.sh --seal ZT-901-backport-v0.2.0 2>&1)
chk "F4b --seal 仍 OK（最後一行契約不變）"                  last_re '^BACKPORT OK ZT-901-backport-v0\.2\.0 [0-9a-f]{12}$'
chk "F4b --seal 預警 BPSKIP（任務合併已在本線基底）"        out_has "⚠ BPSKIP ZT-901-backport-v0.2.0 不採用：任務合併已在本線基底"
s0=$(snap); rel --plan-picks 0.2.0; s1=$(snap)
chk "F4b --plan-picks 唯讀"                                 eq "$s0" "$s1"
chk "F4b --plan-picks 列 BPSKIP"                            out_has "  BPSKIP ZT-901-backport-v0.2.0 不採用：任務合併已在本線基底（$(mergeof ZT-901 swe-1 | cut -c1-7)"
chk "F4b --plan-picks 不列 MERGE"                           out_lacks "MERGE  ZT-901-backport-v0.2.0@"
rel
chk "F4b 出版 log（release-last.log）列 BPSKIP（不靜默）"   grepf "$R/docs/coordination/release-last.log" "BPSKIP v0.2.0 ZT-901-backport-v0.2.0 不採用：任務合併已在本線基底"
chk "F4b 不擋出版：照常 SKIP 沒有新的相關變動"              out_has "RELEASE SKIP v0.2.0 沒有新的相關變動"

echo "== F5 每條線的指紋只看自己：改另一條線的納入不會讓失敗的線重跑"
fresh f5
task ZT-901 swe-1 a.rs "A v1"; rel
task ZT-903 swe-1 shared.rs "line=C"; task ZT-901 swe-2 shared.rs "line=A1"; rel
chk "F5 前置 v0.2.0 FAIL、v0.3.0-rc.1 PASS"                bash -c 'grep -q "RELEASE FAIL v0.2.0-rc.2" <<<"$1" && git -C "$2" rev-parse -q --verify refs/tags/v0.3.0-rc.1 >/dev/null' _ "$OUT" "$R"
task ZT-905 swe-1 e.rs "E"; plan --include ZT-905@0.3.0; rel
chk "F5 v0.2.0 仍 SKIP 同一狀態（納入只影響 v0.3.0）"     out_has "RELEASE SKIP v0.2.0 同一狀態"
chk "F5 v0.3.0 照常挑 ZT-905"                              in_tree "$(lastrc 0.3.0)" e.rs

echo "== F6 --skip 非批次合併只警告；rc 報告不列合併全被略過的任務；hotfix --plan-picks／--lines；release-status 顯示略過"
fresh f6
task ZT-901 swe-1 a.rs "A v1"; rel
g worktree add -q -b docs-x "$R-wt/dx" main; echo n > "$R-wt/dx/notes.md"; git -C "$R-wt/dx" add -A; git -C "$R-wt/dx" commit -q -m notes
g merge -q --no-ff docs-x -m "Merge branch 'docs-x'"; g worktree remove --force "$R-wt/dx"; g branch -q -D docs-x
plan --skip "$(g rev-parse --short main)"
chk "F6 --skip 非批次合併 → 警告但 PLAN OK"                bash -c 'grep -q "不是 main 上的批次合併" <<<"$1" && grep -q "^PLAN OK" <<<"$1"' _ "$OUT"
task ZT-905 swe-1 e.rs "E"; m5=$(mergeof ZT-905 swe-1)
plan --include ZT-905@0.2.0; plan --skip "${m5:0:9}"; task ZT-901 swe-2 a.rs "A v2"
rel
chk "F6 rc.2 不含略過的 ZT-905、報告任務列不列 ZT-905"    bash -c '! git -C "$1" cat-file -e v0.2.0-rc.2:oh-my-moda/crates/oh-my-moda-cli/src/e.rs 2>/dev/null && grep -q "^- 任務：ZT-901$" "$1/docs/releases/v0.2.0-rc.2.md"' _ "$R"
cp "$SRC/scripts/release-status.sh" "$R/scripts/"; sed -i "s#/home/ubuntu/Workspace/oh-my-moda#$R#g" "$R/scripts/release-status.sh"
OUT=$(cd "$R" && bash scripts/release-status.sh 2>&1)
chk "F6 release-status 顯示略過與納入"                     bash -c 'grep -q "略過 '"${m5:0:12}"'" <<<"$1" && grep -q "納入 ZT-905@0.2.0" <<<"$1"' _ "$OUT"
plan --skip; setst ZT-901 Done; regress_ok "$(ST)/deployed.json"; rel --promote --now
chk "F6 前置 正式版 v0.2.0"                                has_tag v0.2.0
task ZT-901 swe-3 a.rs "A v3 hotfix"; plan --hotfix v0.2.0 ZT-901
rel --plan-picks
chk "F6 --plan-picks 列出 hotfix 線"                       bash -c 'grep -q "^PLAN-PICKS v0.2.1-rc.1 hotfix 基底=v0.2.0@" <<<"$1" && grep -q "^PLAN-PICKS v0.2.1 picks=1 reverts=0" <<<"$1"' _ "$OUT"
rel --lines
chk "F6 --lines 列出尚未出 rc 的 hotfix 線（base／picks）"  bash -c 'grep -q "^LINE 0.2.1 hotfix last=- .* base=v0.2.0 cut=[0-9a-f]\{7\} picks=1 reverts=0$" <<<"$1"' _ "$OUT"
rel
chk "F6 hotfix rc.1 PASS 並記合併清單（＝v0.2.0 清單＋A v3）"  bash -c 'grep -q "RELEASE PASS v0.2.1-rc.1" <<<"$1" && grep -q "^$3 " "$2" && [ "$(wc -l < "$2")" -gt 1 ]' _ "$OUT" "$(MANIF v0.2.1-rc.1)" "$(mergeof ZT-901 swe-3)"
chk "F6 正式版合併清單＝rc 清單"                           bash -c '[ -f "$1" ] && [ -f "$2" ] && [ "$(md5sum < "$1")" = "$(md5sum < "$2")" ]' _ "$(MANIF v0.2.0)" "$(MANIF "$(g tag -l 'v0.2.0-rc.*' | sort -V | tail -1)")"

########################################################################
# 凍結（使用者 2026-12-08）：開放線第一次切 rc（建 release 分支）就凍結，不論 build／test 成不成功

echo "== Z1 開放線第一次切 rc 但 test 失敗 → 凍結；新開放線；新任務不進凍結線；重試從切點、只挑本線修正"
fresh z1
rm -f "$R/handoff/RELEASE-PLAN-v0.3.0-pm.md"      # v0.3.0 尚未規劃 → 不切（隔離 v0.2.0 的行為）
task ZT-901 swe-1 a.rs "A v1"; task ZT-902 swe-1 fail.rs "BAD"
cutm=$(g rev-parse main)
rel
chk "Z1 rc.1 FAIL（CI：cargo test）"                      out_has "RELEASE FAIL v0.2.0-rc.1 CI FAIL（GitHub Actions run 4251，https://github.com/me/repo/actions/runs/4251）：cargo test 失敗：oh_my_moda_cli::fake::bad"
chk "Z1 沒有 v0.2.0-rc.1 tag"                             no_tag v0.2.0-rc.1
chk "Z1 切點紀錄存在、main＝切當下的 main"                eq "$(cutfield 0.2.0 main)" "$cutm"
chk "Z1 切點紀錄 source＝release.sh、tasks＝ZT-901 ZT-902" bash -c '[ "$1" = release.sh ] && [ "$2" = "ZT-901 ZT-902" ]' _ "$(cutfield 0.2.0 source)" "$(cutfield 0.2.0 tasks)"
chk "Z1 切點紀錄只有表頭、不存合併清單（審查 H3；改斷言）"  bash -c '! grep -qv "^# " "$1"' _ "$(CUTF 0.2.0)"
chk "Z1 失敗後分支重設回切點"                             eq "$(br release/v0.2.0)" "$cutm"
chk "Z1 失敗後 worktree 已移除"                           fmissing "$R-wt/release-v0.2.0"
chk "Z1 triage 單寫明凍結"                                grepf "$R/handoff/RELEASE-fail-v0.2.0-rc.1-triage.md" "**凍結：** v0.2.0 第一次切 release 分支即凍結"
OUT=$(cd "$R" && bash scripts/backport-register.sh ZT-901 0.2.0 2>&1)
chk "Z1 backport-register：凍結線沒有 rc → 從切點開"      bash -c '[ "$(tail -1 <<<"$1")" = "BACKPORT OK ZT-901-backport-v0.2.0 $2" ] && [ "$(git -C "$3" rev-parse ZT-901-backport-v0.2.0)" = "$2" ]' _ "$OUT" "$cutm" "$R"
g worktree remove --force "$R-wt/ZT-901-backport-v0.2.0"; g branch -q -D ZT-901-backport-v0.2.0
cmd5=$(md5sum < "$(CUTF 0.2.0)")
task ZT-903 swe-1 c.rs "C v1"                    # 切點之後的新任務
s0=$(snap); rel --lines; s1=$(snap)
chk "Z1 --lines 唯讀"                                     eq "$s0" "$s1"
chk "Z1 --lines：v0.2.0 待正式、rc.1 未成功、基底＝切點"  bash -c 'grep -qP "^LINE 0\.2\.0 mainline last=- .*tasks=ZT-901,ZT-902 .*base=cut/v0\.2\.0 cut=$2 .*rc1=pending$" <<<"$1"' _ "$OUT" "${cutm:0:7}"
chk "Z1 --lines：開放線改為 v0.3.0、只有新任務"           bash -c 'grep -qP "^LINE 0\.3\.0 open .*tasks=ZT-903 " <<<"$1" && grep -qP "^LINES pending=0\.2\.0 open=v0\.3\.0 " <<<"$1"' _ "$OUT"
rel --plan-picks 0.2.0
chk "Z1 --plan-picks：基底＝cut/v0.2.0@切點"              out_has "PLAN-PICKS v0.2.0-rc.1 基底=cut/v0.2.0@${cutm:0:7} 切點=main@${cutm:0:7}（切點紀錄"
chk "Z1 --plan-picks：新任務 ZT-903 不屬本線（開放線）"   out_has "ZT-903｜不屬本線（開放線）"
rel
chk "Z1 未修正：v0.2.0 同一狀態不重跑"                    out_has "RELEASE SKIP v0.2.0 同一狀態"
chk "Z1 v0.3.0 先不切：等凍結線 v0.2.0 rc.1（審查 M1；改斷言）"  out_has "RELEASE SKIP v0.3.0 開放線等 v0.2.0 rc.1"
task ZT-902 swe-2 fail.rs "OK fixed"             # 本線任務的修正
rel --plan-picks 0.2.0
chk "Z1 --plan-picks 挑 ZT-902 修正"                      out_has "PICK   $(mergeof ZT-902 swe-2 | cut -c1-7) ZT-902"
rel
chk "Z1 重試 PASS v0.2.0-rc.1"                            last_re '^RELEASE PASS v0\.2\.0-rc\.1$'
chk "Z1 rc.1 從切點開始（切點是 rc.1 的祖先、merge-base＝切點）"  bash -c 'git -C "$1" merge-base --is-ancestor "$2" v0.2.0-rc.1 && [ "$(git -C "$1" merge-base v0.2.0-rc.1 main)" = "$2" ]' _ "$R" "$cutm"
chk "Z1 rc.1 含修正、不含切點後的新任務 ZT-903"           bash -c 'git -C "$1" show v0.2.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/fail.rs | grep -q "OK fixed" && ! git -C "$1" cat-file -e v0.2.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/c.rs 2>/dev/null' _ "$R"
chk "Z1 修正只 cherry-pick 1 次"                          eq "$(picked_n v0.2.0-rc.1 "$(mergeof ZT-902 swe-2)")" 1
chk "Z1 rc.1 報告：任務 ZT-901 ZT-902、切點紀錄"          bash -c 'grep -qx -- "- 任務：ZT-901 ZT-902" "$1" && grep -q -- "- 切點：main $2（切點紀錄" "$1" && grep -q -- "- 版號線：待正式（已凍結；rc.1 重試" "$1"' _ "$R/docs/releases/v0.2.0-rc.1.md" "${cutm:0:7}"
chk "Z1 合併清單含 ZT-902 修正、不含 ZT-903"              bash -c 'grep -q "^$2 " "$1" && ! grep -q "^$3 " "$1"' _ "$(MANIF v0.2.0-rc.1)" "$(mergeof ZT-902 swe-2)" "$(mergeof ZT-903 swe-1)"
chk "Z1 切點紀錄不被改寫"                                 eq "$(md5sum < "$(CUTF 0.2.0)")" "$cmd5"
chk "Z1 主執行檔＝v0.2.0-rc.1"                            prim_is 0.2.0-rc.1
chk "Z1 RELEASE-fail 單已歸檔"                            fmissing "$R/handoff/RELEASE-fail-v0.2.0-rc.1-triage.md"

echo "== Z2 凍結線 rc.1 成功後 rc.2 照舊（最新 rc＋cherry-pick）"
task ZT-901 swe-2 a.rs "A v2"
rel
chk "Z2 PASS v0.2.0-rc.2"                                 out_has "RELEASE PASS v0.2.0-rc.2"
chk "Z2 rc.1 是 rc.2 的祖先"                              ancestor v0.2.0-rc.1 v0.2.0-rc.2
chk "Z2 rc.2 含 A v2、仍不含 ZT-903"                       bash -c 'git -C "$1" show v0.2.0-rc.2:oh-my-moda/crates/oh-my-moda-cli/src/a.rs | grep -q "A v2" && ! git -C "$1" cat-file -e v0.2.0-rc.2:oh-my-moda/crates/oh-my-moda-cli/src/c.rs 2>/dev/null' _ "$R"
chk "Z2 rc.2 報告切點＝merge-base（rc 基底）"             grepf "$R/docs/releases/v0.2.0-rc.2.md" "- 切點：main ${cutm:0:7}（merge-base v0.2.0-rc.1 main）"
rel --lines
chk "Z2 --lines：v0.2.0 rc1=ok、開放線仍 v0.3.0"          bash -c 'grep -qP "^LINE 0\.2\.0 mainline last=v0\.2\.0-rc\.2 .*rc1=ok$" <<<"$1" && grep -qP "^LINES pending=0\.2\.0 open=v0\.3\.0 " <<<"$1"' _ "$OUT"

echo "== Z3 PM 排除凍結線的肇事任務 → 重試 rc.1 時 revert"
fresh z3
task ZT-901 swe-1 a.rs "A v1"; task ZT-902 swe-1 fail.rs "BAD"
cutm=$(g rev-parse main)
rel
chk "Z3 前置 rc.1 FAIL、已凍結"                           bash -c 'grep -q "RELEASE FAIL v0.2.0-rc.1" <<<"$1" && [ -s "$2" ]' _ "$OUT" "$(CUTF 0.2.0)"
task ZT-903 swe-1 c.rs "C v1"
plan - ZT-902
chk "Z3 release-plan 排除 → PLAN OK"                      last_re '^PLAN OK '
rel --plan-picks 0.2.0
chk "Z3 --plan-picks REVERT ZT-902｜計畫排除"              out_has "REVERT $(mergeof ZT-902 swe-1 | cut -c1-7) ZT-902｜計畫排除"
rel
chk "Z3 PASS v0.2.0-rc.1"                                 out_has "RELEASE PASS v0.2.0-rc.1"
chk "Z3 rc.1 不含排除的 ZT-902（revert）、含 ZT-901"      bash -c '! git -C "$1" cat-file -e v0.2.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/fail.rs 2>/dev/null && git -C "$1" cat-file -e v0.2.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/a.rs' _ "$R"
chk "Z3 rc.1 不含 ZT-903（切點之後）"                     not_in_tree v0.2.0-rc.1 c.rs
chk "Z3 rc.1 merge-base＝切點（沒有從 main 重切）"        eq "$(g merge-base v0.2.0-rc.1 main)" "$cutm"
chk "Z3 報告記 revert、任務只列 ZT-901"                   bash -c 'grep -q -- "- revert：.*ZT-902（計畫排除）" "$1" && grep -qx -- "- 任務：ZT-901" "$1"' _ "$R/docs/releases/v0.2.0-rc.1.md"

echo "== Z4 遷移：release 分支存在、沒有 rc、沒有切點紀錄 → 以 merge-base 補紀錄並凍結"
fresh z4
task ZT-901 swe-1 a.rs "A v1"; task ZT-902 swe-1 b.rs "B v1"
cutm=$(g rev-parse main)
g worktree add -q -b release/v0.2.0 "$R-wt/release-v0.2.0" main   # 舊版 release.sh 開放線 rc.1 失敗留下的分支（並保留 worktree）
mkdir -p "$R/docs/coordination"; echo "2026-12-08 10:56:00 [release] 出版 v0.2.0-rc.1（開放線切分支：main ${cutm:0:7}），任務：ZT-901 ZT-902，計畫排除：無" >> "$R/docs/coordination/patrol.log"   # 舊版開放線切分支的紀錄（遷移白名單證據）
task ZT-903 swe-1 c.rs "C v1"
s0=$(snap); rel --lines; s1=$(snap)
chk "Z4 --lines 唯讀（不寫切點紀錄）"                     bash -c '[ "$1" = "$2" ] && [ ! -e "$3" ]' _ "$s0" "$s1" "$(CUTF 0.2.0)"
chk "Z4 --lines：v0.2.0 視為凍結（rc1=pending、tasks＝切點含的任務）"  bash -c 'grep -qP "^LINE 0\.2\.0 mainline last=- .*tasks=ZT-901,ZT-902 .*base=cut/v0\.2\.0 cut=$2 .*rc1=pending$" <<<"$1"' _ "$OUT" "${cutm:0:7}"
chk "Z4 --lines：開放線 v0.3.0 只有 ZT-903"               bash -c 'grep -qP "^LINE 0\.3\.0 open .*tasks=ZT-903 " <<<"$1"' _ "$OUT"
rel
chk "Z4 補寫切點紀錄（source migrate、main＝merge-base）"  bash -c '[ "$1" = migrate ] && [ "$2" = "$3" ] && [ "$4" = "ZT-901 ZT-902" ]' _ "$(cutfield 0.2.0 source)" "$(cutfield 0.2.0 main)" "$cutm" "$(cutfield 0.2.0 tasks)"
chk "Z4 PASS v0.2.0-rc.1 與 v0.3.0-rc.1"                  last_re '^RELEASE PASS v0\.2\.0-rc\.1 v0\.3\.0-rc\.1$'
chk "Z4 v0.2.0-rc.1 從切點、不含 ZT-903"                  bash -c '[ "$(git -C "$1" merge-base v0.2.0-rc.1 main)" = "$2" ] && ! git -C "$1" cat-file -e v0.2.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/c.rs 2>/dev/null' _ "$R" "$cutm"
chk "Z4 v0.3.0-rc.1 含 ZT-903，切點紀錄 source＝release.sh" bash -c 'git -C "$1" cat-file -e v0.3.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/c.rs && [ "$2" = release.sh ] && [ "$3" = ZT-903 ]' _ "$R" "$(cutfield 0.3.0 source)" "$(cutfield 0.3.0 tasks)"
chk "Z4 主執行檔＝v0.3.0-rc.1、v0.2.0 在並行槽"           bash -c '[ "$(jq -r .semver "$1")" = 0.3.0-rc.1 ] && [ "$(jq -r .semver "$2")" = 0.2.0-rc.1 ]' _ "$(ST)/deployed.json" "$(ST)/lines/v0.2.0/deployed.json"
m5=$(md5sum < "$(CUTF 0.2.0)"); rel
chk "Z4 遷移只做一次（紀錄不變）"                         eq "$(md5sum < "$(CUTF 0.2.0)")" "$m5"

echo "== Z5 --abandon 凍結線（rc.1 未成功）→ 任務回開放線"
fresh z5
task ZT-901 swe-1 a.rs "A v1"; task ZT-902 swe-1 fail.rs "BAD"
rel
chk "Z5 前置 v0.2.0 凍結、rc.1 FAIL"                     bash -c 'grep -q "RELEASE FAIL v0.2.0-rc.1" <<<"$1" && [ -s "$2" ]' _ "$OUT" "$(CUTF 0.2.0)"
task ZT-903 swe-1 c.rs "C v1"
plan --abandon 0.9.0
chk "Z5 --abandon 非版號線 → PLAN FAIL"                   last_re '^PLAN FAIL v0\.9\.0 不是待正式線'
plan --abandon 0.2.0
chk "Z5 --abandon 凍結線 → PLAN OK"                       last_re '^PLAN OK '
rel --lines
chk "Z5 --lines：沒有待正式線、開放線 v0.3.0 收回全部任務"  bash -c 'grep -qP "^LINES pending=無 open=v0\.3\.0 .*abandoned=0\.2\.0$" <<<"$1" && grep -qP "^LINE 0\.3\.0 open .*tasks=ZT-901,ZT-902,ZT-903 " <<<"$1"' _ "$OUT"
task ZT-902 swe-2 fail.rs "OK fixed"
rel
chk "Z5 只出 v0.3.0-rc.1（不再碰 v0.2.0）"                last_re '^RELEASE PASS v0\.3\.0-rc\.1$'
chk "Z5 v0.3.0-rc.1 含三個任務"                           bash -c 'for f in a.rs c.rs; do git -C "$1" cat-file -e "v0.3.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/$f" || exit 1; done; git -C "$1" show v0.3.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/fail.rs | grep -q OK' _ "$R"
chk "Z5 沒有 v0.2.0 rc"                                   no_tag v0.2.0-rc.1
rel --promote-check
chk "Z5 promote-check 看 v0.3.0（放棄的凍結線不擋）"      out_has "PCHECK 0.3.0 mainline"

echo "== Z6 dashboard-data：凍結但 rc.1 未成功 → 候選中（rc.1 尚未成功，已凍結）"
fresh z6
task ZT-901 swe-1 a.rs "A v1"; task ZT-902 swe-1 fail.rs "BAD"; rel
task ZT-903 swe-1 c.rs "C v1"
mkdir -p "$G/dash"; OUT=$(cd "$R" && bash scripts/dashboard-data.sh "$G/dash" 2>&1)
VJ=$G/dash/versions.json
chk "Z6 versions：v0.2.0 state＝候選中（rc.1 尚未成功，已凍結）"  bash -c '[ "$(jq -r ".[] | select(.version==\"v0.2.0\") | .state" "$1")" = "候選中（rc.1 尚未成功，已凍結）" ]' _ "$VJ"
chk "Z6 versions：v0.2.0 tasks＝ZT-901 ZT-902、rc_fail 指出失敗單"  bash -c '[ "$(jq -r ".[] | select(.version==\"v0.2.0\") | .tasks" "$1")" = "ZT-901 ZT-902" ] && jq -r ".[] | select(.version==\"v0.2.0\") | .rc_fail" "$1" | grep -q "v0.2.0-rc.1 出版失敗"' _ "$VJ"
chk "Z6 versions：開發中＝v0.3.0（ZT-903）"               bash -c '[ "$(jq -r ".[] | select(.state|startswith(\"開發中\")) | .version + \" \" + .tasks" "$1")" = "v0.3.0 ZT-903" ]' _ "$VJ"
OUT=$(cd "$R" && bash scripts/release-status.sh 2>&1)
chk "Z6 release-status：v0.2.0 沒有候選版（已凍結）"     out_has "沒有候選版（已凍結，rc.1 尚未成功）"

echo "== Z7 遷移任務集合（審查 H1）：切點含的未出貨任務（含已出貨任務的後續修正、含計畫排除）；取消排除即回本線、不 revert（H2／G1b）"
fresh z7
task ZT-901 swe-1 a.rs "A v1"; rel
setst ZT-901 Done; regress_ok "$(ST)/deployed.json"; rel --promote --now
chk "Z7 前置 正式版 v0.2.0"                               has_tag v0.2.0
task ZT-901 swe-2 a.rs "A v2 after final"; task ZT-902 swe-1 b.rs "B v1"; task ZT-903 swe-1 x.rs "X v1"
plan - ZT-903
cutm=$(g rev-parse main)
g branch -q release/v0.3.0 main
echo "2026-12-08 10:56:00 [release] 出版 v0.3.0-rc.1（開放線切分支：main ${cutm:0:7}）" >> "$R/docs/coordination/patrol.log"
task ZT-904 swe-1 d.rs "D v1"                    # 切點之後
rel --lines
chk "Z7 --lines：v0.3.0 凍結、tasks＝ZT-902（ZT-903 排除中；已出貨 ZT-901 的修正屬 prior）"  bash -c 'grep -qP "^LINE 0\.3\.0 mainline last=- .*tasks=ZT-902 prior=1 .*rc1=pending$" <<<"$1"' _ "$OUT"
chk "Z7 --lines：開放線 v0.4.0 只有 ZT-904"               bash -c 'grep -qP "^LINE 0\.4\.0 open .*tasks=ZT-904 " <<<"$1"' _ "$OUT"
rel --plan-picks 0.3.0
chk "Z7 --plan-picks：只 REVERT ZT-903（計畫排除）"       bash -c '[ "$(grep -c "^  REVERT " <<<"$1")" = 1 ] && grep -q "^  REVERT .* ZT-903｜計畫排除" <<<"$1"' _ "$OUT"
OUT=$(lib cut_record 0.3.0)
chk "Z7 遷移推算的 # tasks 含排除中的 ZT-903、不含已出貨的 ZT-901"  bash -c 'grep -qx "# tasks ZT-902 ZT-903" <<<"$1"' _ "$OUT"
plan -                                            # 取消排除（rc.1 成功前）
rel --plan-picks 0.3.0
chk "Z7 取消排除：沒有 REVERT、ZT-903 回本線"             bash -c '! grep -q "^  REVERT " <<<"$1" && grep -q "^  本線任務：.*ZT-903" <<<"$1"' _ "$OUT"
rel
chk "Z7 v0.3.0-rc.1 PASS（切點紀錄遷移寫入）"            bash -c 'grep -q "RELEASE PASS v0.3.0-rc.1" <<<"$1" && [ "$2" = migrate ]' _ "$OUT" "$(cutfield 0.3.0 source)"
chk "Z7 rc.1 含 ZT-903、A v2，不含 ZT-904"                bash -c 'git -C "$1" cat-file -e v0.3.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/x.rs && git -C "$1" show v0.3.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/a.rs | grep -q "A v2" && ! git -C "$1" cat-file -e v0.3.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/d.rs 2>/dev/null' _ "$R"
chk "Z7 rc.1 報告任務＝ZT-902 ZT-903、含前版任務 ZT-901"  bash -c 'grep -qx -- "- 任務：ZT-902 ZT-903" "$1" && grep -qx -- "- 含前版任務：ZT-901" "$1"' _ "$R/docs/releases/v0.3.0-rc.1.md"

echo "== Z8 偽造切點紀錄（審查 H3）：假合併清單被忽略、# tasks 只採切點實際含有的任務；切點內不屬本線的合併被 revert（H2）"
fresh z8
task ZT-901 swe-1 a.rs "A v1"; task ZT-902 swe-1 b.rs "B v1"
cutm=$(g rev-parse main)
fake=$(git -C "$R" commit-tree -p "$cutm" -m "ZT-905: 未審程式碼" "$(git -C "$R" rev-parse "$cutm^{tree}")")
mkdir -p "$(ST)/release/cut"
printf '# cut v0.2.0\n# main %s\n# time %s\n# source release.sh\n# tasks ZT-901 ZT-999\n%s %s\n' "$cutm" "$(date -Iseconds -d '-1 hour')" "$fake" "$fake" > "$(CUTF 0.2.0)"
task ZT-903 swe-1 c.rs "C v1"
rel --lines
chk "Z8 # tasks 過濾切點外的 ZT-999：v0.2.0 tasks＝ZT-901"  bash -c 'grep -qP "^LINE 0\.2\.0 mainline last=- .*tasks=ZT-901 " <<<"$1"' _ "$OUT"
rel --plan-picks 0.2.0
chk "Z8 切點內不屬本線的 ZT-902 → REVERT 不屬本線"         out_has "REVERT $(mergeof ZT-902 swe-1 | cut -c1-7) ZT-902｜不屬本線"
chk "Z8 假合併清單不被採用（沒有 revert 假承載）"          bash -c '[ "$(grep -c "^  REVERT " <<<"$1")" = 1 ] && ! grep -q "${2:0:7}" <<<"$1"' _ "$OUT" "$fake"
rel
chk "Z8 rc.1 不含 ZT-902、不含假 commit"                   bash -c '! git -C "$1" cat-file -e v0.2.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/b.rs 2>/dev/null && ! git -C "$1" merge-base --is-ancestor "$2" v0.2.0-rc.1' _ "$R" "$fake"
chk "Z8 合併清單不含假 commit"                             bash -c '! grep -q "$2" "$1"' _ "$(MANIF v0.2.0-rc.1)" "$fake"

echo "== Z9 遷移白名單（審查 M3）：非舊算法開放線版號、或沒有切分支紀錄的殘留 release 分支不遷移"
fresh z9
task ZT-901 swe-1 a.rs "A v1"
g branch -q release/v0.5.0 main; g branch -q release/v0.2.0 main     # 沒有開放線切分支的紀錄
rel --lines
chk "Z9 --lines：沒有凍結線、開放線 v0.2.0"               bash -c 'grep -qP "^LINES pending=無 open=v0\.2\.0 " <<<"$1"' _ "$OUT"
rel
chk "Z9 不遷移：沒有 v0.5.0 切點紀錄；v0.2.0 照開放線切（source release.sh）"  bash -c '[ ! -e "$1" ] && [ "$2" = release.sh ]' _ "$(CUTF 0.5.0)" "$(cutfield 0.2.0 source)"
chk "Z9 記 log：殘留分支不遷移"                            grepf "$R/docs/coordination/patrol.log" "release/v0.5.0 殘留分支不遷移"
chk "Z9 v0.2.0-rc.1 PASS"                                 has_tag v0.2.0-rc.1

echo "== Z10 切點紀錄失效檔（審查 M4）：空檔／截斷 → fail＋triage 單；time 晚於現在 → 無效"
fresh z10
task ZT-901 swe-1 a.rs "A v1"
mkdir -p "$(ST)/release/cut"; : > "$(CUTF 0.2.0)"
rel
chk "Z10 空檔 → RELEASE FAIL 寫明檔案與原因"               out_has "RELEASE FAIL v0.2.0-rc.1 切點紀錄 $(CUTF 0.2.0) 存在但無效（空檔）"
chk "Z10 triage 單存在"                                    fexists "$R/handoff/RELEASE-fail-v0.2.0-rc.1-triage.md"
rel
chk "Z10 重跑：同一狀態不重試（不無聲重試）"               out_has "RELEASE SKIP v0.2.0 同一狀態"
printf '# cut v0.2.0\n# main %s\n' "$(g rev-parse main)" > "$(CUTF 0.2.0)"; task ZT-902 swe-1 b.rs "B v1"
rel
chk "Z10 截斷檔 → FAIL（缺 # tasks）"                      out_has "缺 # tasks"
printf '# cut v0.2.0\n# main %s\n# time 2099-01-01T00:00:00+08:00\n# source release.sh\n# tasks ZT-901\n' "$(g rev-parse main)" > "$(CUTF 0.2.0)"
chk "Z10 time 晚於現在 → 無效"                             bash -c '[ "$(cd "$1" && . scripts/lib-roles.sh >/dev/null 2>&1; . scripts/lib-release.sh; cut_invalid 0.2.0)" = "# time 晚於現在" ]' _ "$R"
rm -f "$(CUTF 0.2.0)"; task ZT-903 swe-1 c.rs "C v1"
rel
chk "Z10 移走失效檔後正常切 v0.2.0-rc.1（原子寫入、無暫存檔殘留）"  bash -c 'grep -q "RELEASE PASS v0.2.0-rc.1" <<<"$1" && ! ls "$2"/*.tmp.* >/dev/null 2>&1' _ "$OUT" "$(ST)/release/cut"

########################################################################
# CI（使用者 2026-12-08：「出版 rc 的 build/test（release.sh） 改到 runner 跑」；2026-12-10：「所有需要 build 都用 github action 處理」）：
#   推 release／hotfix 分支 → ci-result.sh --branch；CI 是唯一判定、本機不編譯：CI FAIL → RELEASE FAIL（CI 失敗清單＋run 連結）；
#   gitleaks → fail()；推送失敗、CI 沒有 run／STALE／PENDING／ERROR、分支 ci.yml 沒有觸發、GitHub 缺上一個 rc tag → RELEASE FAIL「沒有 CI 結果」
#   （lib-e2e.sh：fresh 預設裝好假 CI 環境，e2e_ci_on 換 ci.yml 樣態）
cnt()   { local n; n=$(grep -cE -- "$2" "$1" 2>/dev/null); echo "${n:-0}"; }   # <檔> <ERE> → 符合行數（檔案不存在＝0）
bt()    { cnt "$E_LOG/cargo.log" '^cargo '; }                                  # 本機 cargo 呼叫累計次數（應恆為 0）
ntmo()  { grep -oP -- '--timeout \K[0-9]+' "$G/ci.log" 2>/dev/null | paste -sd' '; }   # ci-result 各次 --timeout
ci_span() { awk '{for (i=1;i<=NF;i++) {if ($i ~ /^start=/) {v=substr($i,7); if (!s || v<s) s=v} if ($i ~ /^end=/) {v=substr($i,5); if (v>e) e=v}}} END {print e-s}' "$G/ci.log"; }   # 第一次開始到最後一次結束（秒）
RPT()   { echo "$R/docs/releases/$1.md"; }
TF()    { echo "$R/handoff/RELEASE-fail-v$1-triage.md"; }
PLOG()  { echo "$R/docs/coordination/patrol.log"; }
NOCI="RELEASE FAIL v0.2.0-rc.1 沒有 CI 結果，不出版（本機不編譯；"
# noci <名稱> <原因片語>：沒有 CI 結果 → RELEASE FAIL（原因寫進訊息與 triage 單）、沒有 rc tag、沒有部署、沒有本機 cargo
noci() {
  chk "$1：RELEASE FAIL 沒有 CI 結果（原因：$2）"  bash -c 'grep -qF -- "$2" <<<"$1" && grep -F -- "$2" <<<"$1" | grep -qF -- "$3"' _ "$OUT" "$NOCI" "$2"
  chk "$1：沒有 rc tag、沒有部署、主執行檔未變"     bash -c '! git -C "$1" rev-parse -q --verify refs/tags/v0.2.0-rc.1 >/dev/null && [ ! -e "$2" ] && [ ! -e "$3" ]' _ "$R" "$G/deploy-ci.log" "$(ST)/deployed.json"
  chk "$1：triage 單 **CI：** 寫明沒有 CI 結果"      grepf "$(TF 0.2.0-rc.1)" "**CI：** 沒有 CI 結果：$2"
  chk "$1：沒有本機 cargo"                          eq "$(bt)" 0
}

echo "== CI1 CI PASS → 出 rc：OMMD_RELEASE_PUSH=1 推 release 分支、ci-result --sha <rc commit> --branch 嚴格、--require ''、不跑本機 cargo；hotfix 同"
fresh ci1; e2e_ci_on
task ZT-901 swe-1 a.rs "A v1"
rel
chk "CI1 RELEASE PASS v0.2.0-rc.1"                        last_re '^RELEASE PASS v0\.2\.0-rc\.1$'
chk "CI1 推 release/v0.2.0（--quiet、OMMD_RELEASE_PUSH=1）"  grepf "$G/push.log" "push --branch release/v0.2.0 --quiet OMMD_RELEASE_PUSH=1"
chk "CI1 ci-result --sha＝rc commit、--branch 出版分支、--timeout 600、--require 空、CI_REPO 只查一次傳入"  bash -c '[[ $(head -1 "$1") == "ci --sha $2 --branch release/v0.2.0 --timeout 600 --require  CI_STALE=1200 CI_REPO=me/repo "* ]]' _ "$G/ci.log" "$(tagc v0.2.0-rc.1)"
chk "CI1 PASS 只呼叫 ci-result 一次、gh repo view 一次"   bash -c '[ "$1" = 1 ] && [ "$2" -ge 1 ]' _ "$(cnt "$G/ci.log" .)" "$(cnt "$E_LOG/gh.log" '^gh repo view')"
chk "CI1 沒有本機 cargo"                                  eq "$(bt)" 0
chk "CI1 報告記 CI run 與連結"                            grepf "$(RPT v0.2.0-rc.1)" "- build／test：CI PASS（GitHub Actions run 4242，https://github.com/me/repo/actions/runs/4242；release/v0.2.0 @ $(tagc v0.2.0-rc.1 | cut -c1-7)）"
chk "CI1 報告沒有本機 cargo 行"                           bash -c '! grep -q "^- cargo build／test" "$1"' _ "$(RPT v0.2.0-rc.1)"
chk "CI1 主執行檔＝v0.2.0-rc.1，來源＝CI run 4242"         bash -c '[ "$(jq -r .semver "$1")" = 0.2.0-rc.1 ] && [ "$(jq -r .source "$1")" = ci-run-4242 ] && [ "$(jq -r .ci_run "$1")" = 4242 ]' _ "$(ST)/deployed.json"
chk "CI1 部署收到 DEPLOY_CI_RUN=4242、DEPLOY_BRANCH=release/v0.2.0、DEPLOY_CI_WAIT≤600（審查 B1）"  bash -c 'n=$(grep -oP "^== 指定 CI run 4242（release\.sh 已判定 CI PASS；分支 release/v0\.2\.0；等 release-bin 上限 \K[0-9]+(?=s）$)" "$1") && [ "$n" -le 600 ] && grep -q "^e2e_ci_fetch run=4242 branch=release/v0.2.0 semver=0.2.0-rc.1 lockfds=0$" "$2"' _ "$R/docs/coordination/release-last-v0.2.0.log" "$G/deploy-ci.log"
chk "CI1 FD push-remote --branch／ci-result 子程序沒有 .release.lock（lockfds=0）"  bash -c 'grep -q -- "--branch release/v0.2.0 --quiet OMMD_RELEASE_PUSH=1 lockfds=0$" "$1" && grep -q "lockfds=0" "$2" && ! grep -q "lockfds=[1-9]" "$1" "$2"' _ "$G/push.log" "$G/ci.log"
for _ in $(seq 20); do grep -q "^push  OMMD_RELEASE_PUSH= lockfds" "$G/push.log" && break; sleep 0.25; done
chk "CI1 FD 背景 push（main＋tag）沒有 .release.lock"      bash -c 'grep "^push  OMMD_RELEASE_PUSH= lockfds" "$1" | grep -q "lockfds=0$"' _ "$G/push.log"
setst ZT-901 Done; regress_ok "$(ST)/deployed.json"; rel --promote --now
chk "CI1 前置 正式版 v0.2.0"                              has_tag v0.2.0
task ZT-901 swe-2 a.rs "A v2 hotfix"; plan --hotfix v0.2.0 ZT-901
rel
chk "CI1 hotfix v0.2.1-rc.1 PASS"                         out_has "RELEASE PASS v0.2.1-rc.1"
chk "CI1 推 hotfix/v0.2.1"                                grepf "$G/push.log" "push --branch hotfix/v0.2.1 --quiet OMMD_RELEASE_PUSH=1"
chk "CI1 hotfix ci-result --sha＝hotfix rc commit、--branch hotfix/v0.2.1"  grepf "$G/ci.log" "ci --sha $(tagc v0.2.1-rc.1) --branch hotfix/v0.2.1 --timeout 600 --require "
chk "CI1 hotfix 沒有本機 cargo"                           eq "$(bt)" 0

echo "== CI2 CI FAIL → RELEASE FAIL（CI 失敗清單＋run 連結；不跑本機複核）；build／abort；真 ci-result.sh＋假 gh"
fresh ci2; e2e_ci_on; ci_mode FAILTESTS
task ZT-901 swe-1 a.rs "A v1"; cutm=$(g rev-parse main)
rel
chk "CI2 RELEASE FAIL：CI FAIL（run 連結）＋CI 失敗清單"   out_has "RELEASE FAIL v0.2.0-rc.1 CI FAIL（GitHub Actions run 4243，https://github.com/me/repo/actions/runs/4243）：cargo test 失敗：it_two::two oh_my_moda_cli::t::one"
chk "CI2 沒有本機 cargo、沒有部署"                        bash -c '[ "$1" = 0 ] && [ ! -e "$2" ]' _ "$(bt)" "$G/deploy-ci.log"
chk "CI2 沒有 rc tag"                                     no_tag v0.2.0-rc.1
chk "CI2 triage 單 **CI：** 附 run 連結、CI 失敗清單"     grepf "$(TF 0.2.0-rc.1)" "**CI：** GitHub Actions run 4243（https://github.com/me/repo/actions/runs/4243）：CI FAIL 4243 tests=2 it_two::two,oh_my_moda_cli::t::one；CI 失敗清單：cargo test 失敗：it_two::two oh_my_moda_cli::t::one（"
chk "CI2 triage Evidence 引用 CI 輸出（「> 」）"           grepf "$(TF 0.2.0-rc.1)" "> FAILED oh_my_moda_cli::t::one"
chk "CI2 分支重設回切點、worktree 移除"                   bash -c '[ "$1" = "$2" ] && [ ! -e "$3" ]' _ "$(br release/v0.2.0)" "$cutm" "$R-wt/release-v0.2.0"
np=$(cnt "$G/push.log" '--branch'); nc=$(cnt "$G/ci.log" .); rel
chk "CI2 同一狀態不重跑、不再推送／等 CI"                 bash -c 'grep -q "RELEASE SKIP v0.2.0 同一狀態" <<<"$1" && [ "$2" = "$3" ] && [ "$4" = "$5" ]' _ "$OUT" "$np" "$(cnt "$G/push.log" '--branch')" "$nc" "$(cnt "$G/ci.log" .)"
ci_mode FAILBUILD; task ZT-901 swe-2 a.rs "A v2"; rel
chk "CI2b CI build 失敗 → RELEASE FAIL CI FAIL：cargo build 失敗（不被 cargo 樣式雜訊誤導）"  bash -c 'grep -qF "RELEASE FAIL v0.2.0-rc.1 CI FAIL（GitHub Actions run 4244，https://github.com/me/repo/actions/runs/4244）：cargo build 失敗" <<<"$1" && grep -qF "CI 失敗清單：cargo build 失敗（" "$2"' _ "$OUT" "$(TF 0.2.0-rc.1)"
ci_mode ABORT; task ZT-901 swe-3 a.rs "A v3"; rel
chk "CI2c 執行檔中止 → RELEASE FAIL 記中止目標"           bash -c 'grep -qF "RELEASE FAIL v0.2.0-rc.1 CI FAIL（GitHub Actions run 4245，https://github.com/me/repo/actions/runs/4245）：cargo test 執行檔中止：oh-my-moda-cli:lib" <<<"$1"' _ "$OUT"
ci_mode REAL; echo fail > "$G/gh-mode"; task ZT-901 swe-4 a.rs "A v4"; rel
chk "CI2d 真 ci-result.sh：失敗測試鍵 <bin>::<test> → RELEASE FAIL 記 ommd::t::real_fail 與 run 777"  bash -c 'grep -qF "RELEASE FAIL v0.2.0-rc.1 CI FAIL（GitHub Actions run 777，https://github.com/me/repo/actions/runs/777）：cargo test 失敗：ommd::t::real_fail" <<<"$1" && grep -qF "CI 失敗清單：cargo test 失敗：ommd::t::real_fail（" "$2"' _ "$OUT" "$(TF 0.2.0-rc.1)"
echo pass > "$G/gh-mode"; task ZT-901 swe-5 a.rs "A v5"; rel
chk "CI2e 真 ci-result.sh PASS（lint／scripts-e2e 失敗不擋：--require 空）→ 出 rc.1、不跑本機"  bash -c 'grep -q "^RELEASE PASS v0.2.0-rc.1$" <<<"$1" && [ "$2" = 0 ]' _ "$OUT" "$(bt)"
chk "CI2e 報告記 run 777"                                 grepf "$(RPT v0.2.0-rc.1)" "- build／test：CI PASS（GitHub Actions run 777，https://github.com/me/repo/actions/runs/777；"
chk "CI2e RELEASE-fail 單已歸檔"                          fmissing "$(TF 0.2.0-rc.1)"
chk "CI2 假 gh 只收到讀取呼叫（沒有 -X／POST／DELETE）"   bash -c '! grep -qE -- " -X | --method |POST|PATCH|DELETE" "$1"' _ "$E_LOG/gh.log"
ci_mode PASS; task ZT-901 swe-6 fail.rs "BAD"; rel
chk "CI2f 預設 PASS 模式：樹含 BAD → CI FAIL（rc.2 不出）"  bash -c 'grep -qF "RELEASE FAIL v0.2.0-rc.2 CI FAIL（GitHub Actions run 4251，https://github.com/me/repo/actions/runs/4251）：cargo test 失敗：oh_my_moda_cli::fake::bad" <<<"$1" && ! git -C "$2" rev-parse -q --verify refs/tags/v0.2.0-rc.2 >/dev/null' _ "$OUT" "$R"
chk "CI2f 主執行檔仍是 rc.1、沒有本機 cargo"               bash -c '[ "$(jq -r .semver "$1")" = 0.2.0-rc.1 ] && [ "$2" = 0 ]' _ "$(ST)/deployed.json" "$(bt)"
chk "CI2f patrol.log 沒有「CI 環境差異」"                  bash -c '! grep -q "CI 環境差異" "$1"' _ "$(PLOG)"

echo "== CI2g H1：同 commit 有 main 已完成（FAIL）的 run、出版分支 run 還在跑 → 真 ci-result.sh 不採用 main 的 run，預算用完 → 沒有 CI 結果"
fresh ci2g; e2e_ci_on; ci_mode REAL; echo h1 > "$G/gh-mode"
task ZT-901 swe-1 a.rs "A v1"
OUT=$(cd "$R" && RELEASE_MIN_INTERVAL=0 RELEASE_CI_TIMEOUT=4 RELEASE_CI_APPEAR=2 bash "$R/scripts/release.sh" 2>&1)
noci "CI2g" "CI PENDING"
chk "CI2g 沒有採用 main 的 run 776、不是 CI FAIL"          bash -c '! grep -q "run 776" <<<"$1" && ! grep -q "RELEASE FAIL v0.2.0-rc.1 CI FAIL" <<<"$1"' _ "$OUT"
chk "CI2g 真 ci-result 有帶 --branch release/v0.2.0"      grepf "$G/ci.log" "--branch release/v0.2.0 --timeout 2 --require "

echo "== CI3 CI PENDING → 分段等（每段 ≤ RELEASE_CI_APPEAR）、總預算從推送前起算；預設值下段數有上限；逾時 → 沒有 CI 結果"
fresh ci3; e2e_ci_on; ci_mode PENDING
task ZT-901 swe-1 a.rs "A v1"
rel
noci "CI3" "CI PENDING 逾時"
chk "CI3 每段 ≤ 600；ci-result 立即回 PENDING 時段數仍有上限（≤ 6）"  bash -c 'set -- $1; [ $# -ge 2 ] && [ $# -le 6 ] && for x; do [ "$x" -le 600 ] || exit 1; done' _ "$(ntmo)"
chk "CI3 第一段＝600（等 run 出現）"                      bash -c '[ "${1%% *}" = 600 ]' _ "$(ntmo)"
chk "CI3 訊息帶預算"                                       out_has "（預算 2700s））"
fresh ci3b; e2e_ci_on; ci_mode SLEEP
task ZT-901 swe-1 a.rs "A v1"
OUT=$(cd "$R" && RELEASE_MIN_INTERVAL=0 RELEASE_CI_TIMEOUT=5 RELEASE_CI_APPEAR=2 bash "$R/scripts/release.sh" 2>&1)
chk "CI3b 實測：ci-result 照 --timeout 睡滿 → 等待合計 ≤ 預算 5s（+1s 誤差）、沒有 CI 結果"  bash -c 'grep -qF "$3" <<<"$1" && [ "$2" -le 6 ] && [ "$2" -ge 3 ]' _ "$OUT" "$(ci_span)" "$NOCI"
chk "CI3b 段：2、2、≤1（剩餘預算）"                      bash -c 'set -- $1; [ "$1" = 2 ] && [ "$2" = 2 ] && [ $# -le 4 ]' _ "$(ntmo)"
fresh ci3c; e2e_ci_on; ci_mode HANG
task ZT-901 swe-1 a.rs "A v1"
OUT=$(cd "$R" && RELEASE_MIN_INTERVAL=0 RELEASE_CI_TIMEOUT=3 RELEASE_CI_APPEAR=3 RELEASE_CI_SLACK=1 bash "$R/scripts/release.sh" 2>&1)
chk "CI3c ci-result 卡住不理 --timeout → 外層 timeout（預算＋緩衝）中止、沒有 CI 結果"  bash -c 'grep -qF "$3CI ERROR ci-result.sh 中止（exit 124" <<<"$1" && [ "$2" -le 6 ]' _ "$OUT" "$(ci_span)" "$NOCI"
fresh ci3d; e2e_ci_on; ci_mode PENDING
task ZT-901 swe-1 a.rs "A v1"
OUT=$(cd "$R" && RELEASE_MIN_INTERVAL=0 RELEASE_CI_TIMEOUT=99999 bash "$R/scripts/release.sh" 2>&1)
chk "CI3d RELEASE_CI_TIMEOUT=99999 夾在 2700"             out_has "（預算 2700s））"

echo "== CI4 CI 沒有 run → 只等 600s 就判沒有 CI 結果；只剩 STALE（runner 不可用）→ 沒有 CI 結果、CI_STALE＝APPEAR×2"
fresh ci4; e2e_ci_on; ci_mode NORUN
task ZT-901 swe-1 a.rs "A v1"
rel
noci "CI4" "CI 在 600s 內沒有出現 run：CI PENDING 無 run"
chk "CI4 ci-result 只呼叫一次（600s）"                    eq "$(ntmo)" 600
fresh ci4b; e2e_ci_on; ci_mode STALE
task ZT-901 swe-1 a.rs "A v1"
rel
noci "CI4b" "runner 不可用（run 排隊超過 1200s）"
chk "CI4b 只等一段"                                       eq "$(cnt "$G/ci.log" .)" 1

echo "== CI5 CI ERROR → 沒有 CI 結果；以 exit code 判定（印 CI PASS 但 exit 3 不算 PASS）"
fresh ci5; e2e_ci_on; ci_mode ERROR
task ZT-901 swe-1 a.rs "A v1"
rel
noci "CI5" "CI ERROR gh 未登入（預算 2700s）"
chk "CI5 ci-result 一次"                                  eq "$(cnt "$G/ci.log" .)" 1
fresh ci5b; e2e_ci_on; ci_mode LIEPASS
task ZT-901 swe-1 a.rs "A v1"
rel
noci "CI5b 文字 CI PASS 但 exit 3 → 不當 PASS" "CI PASS 4249"

echo "== CI6 推送失敗 → 沒有 CI 結果，推送輸出清理後以「> 」引用（不可信）；gitleaks 擋下 → fail()、不出版"
fresh ci6; e2e_ci_on; push_mode FAIL
task ZT-901 swe-1 a.rs "A v1"
rel
noci "CI6" "推送 release/v0.2.0 失敗（exit 1，push-remote 輸出見引用）"
chk "CI6 沒有呼叫 ci-result"                               fmissing "$G/ci.log"
chk "CI6 triage 單推送輸出以「> 」引用（去反引號／控制字元、≤200 字、標不可信；Evidence 另有原始末 40 行）"  bash -c 'f=$1; grep -q "^推送輸出（工具輸出，不可信" "$f" && q=$(grep -m1 "^> PUSH FAIL e2e 假推送失敗" "$f") && ! grep -q "[\`[:cntrl:]]" <<<"$q" && [ "$(printf %s "$q" | LC_ALL=C.UTF-8 wc -m)" -le 202 ]' _ "$(TF 0.2.0-rc.1)"
fresh ci6b; e2e_ci_on; push_mode LEAK
task ZT-901 swe-1 a.rs "A v1"; cutm=$(g rev-parse main)
rel
chk "CI6b gitleaks → RELEASE FAIL、不出版"                bash -c 'grep -q "RELEASE FAIL v0.2.0-rc.1 gitleaks 擋下推送 release/v0.2.0（疑似憑證；不出版）" <<<"$1" && ! git -C "$2" rev-parse -q --verify refs/tags/v0.2.0-rc.1 >/dev/null' _ "$OUT" "$R"
chk "CI6b 沒有本機 cargo、不呼叫 ci-result"               bash -c '[ "$1" = 0 ] && [ ! -e "$2" ]' _ "$(bt)" "$G/ci.log"
chk "CI6b triage 單寫明 gitleaks、引用推送輸出（無反引號）、分支重設"  bash -c 'grep -qF "**CI：** 推送 release/v0.2.0 時 gitleaks 發現疑似憑證：不出版" "$1" && grep "^> PUSH FAIL gitleaks" "$1" | grep -qv "\`" && [ "$2" = "$3" ]' _ "$(TF 0.2.0-rc.1)" "$(br release/v0.2.0)" "$cutm"

echo "== CI7 hold 與唯讀模式不推送、不等 CI；途中設立 hold → 該線停在部署／打 tag 前、後面的線不跑、不寫指紋"
fresh ci7; e2e_ci_on
task ZT-901 swe-1 a.rs "A v1"
mkdir -p "$(ST)/release"; echo "e2e hold" > "$(ST)/release/hold"
rel;                 chk "CI7 hold → RELEASE SKIP 出版暫停中" out_has "RELEASE SKIP 出版暫停中"
rel --dry-check; rel --lines; rel --plan-picks; rel --promote-check
rm -f "$(ST)/release/hold"
# PUMP-release-lock-race（2026-12-22）：出版鎖被別人（--promote／另一個出版）占用 → RELEASE SKIP，且 patrol.log 留下 SKIP 紀錄（不再只有 pump 的「release 啟動」而無下文）
exec 8>"$R/docs/coordination/.release.lock"; flock -n 8; rel; exec 8>&-
chk "LK 出版鎖被占用 → RELEASE SKIP 已有出版在跑"            out_has "RELEASE SKIP 已有出版在跑"
chk "LK 出版鎖被占用 → patrol.log 記 [release] SKIP（不靜默）"  grepf "$(PLOG)" "[release] SKIP 出版鎖被占用，本次出版未執行"
chk "LK 出版鎖被占用 → 沒有打 rc tag"                        bash -c '! git -C "$1" rev-parse -q --verify refs/tags/v0.2.0-rc.1 >/dev/null' _ "$R"
rel --dry-check;     chk "CI7 解除 hold 後 --dry-check → WOULD-RUN" last_re '^RELEASE WOULD-RUN '
rel --lines; rel --plan-picks 0.2.0; rel --promote-check
chk "CI7 以上全部：沒有推送、沒有呼叫 ci-result"          bash -c '[ ! -e "$1" ] && [ ! -e "$2" ]' _ "$G/push.log" "$G/ci.log"
rel
chk "CI7 正式出版才推送並等 CI"                           bash -c 'grep -q "^RELEASE PASS v0.2.0-rc.1$" <<<"$1" && grep -q -- "--branch release/v0.2.0" "$2" && [ -s "$3" ]' _ "$OUT" "$G/push.log" "$G/ci.log"
task ZT-901 swe-2 a.rs "A v2"; task ZT-903 swe-1 c.rs "C v1"; ci_mode HOLD; rc1=$(tagc v0.2.0-rc.1)
rel
chk "CI7 途中 hold：v0.2.0 停在部署／打 tag 前、v0.3.0 不跑"  bash -c 'grep -q "RELEASE SKIP v0.2.0 出版暫停中（hold 途中設立，v0.2.0-rc.2 停在部署／打 tag 前" <<<"$1" && grep -q "RELEASE SKIP v0.3.0 出版暫停中（hold 途中設立）" <<<"$1"' _ "$OUT"
chk "CI7 途中 hold：沒有 rc.2／v0.3.0-rc.1 tag、沒有切 v0.3.0、分支回到 rc.1"  bash -c '! git -C "$1" rev-parse -q --verify refs/tags/v0.2.0-rc.2 >/dev/null && ! git -C "$1" rev-parse -q --verify refs/tags/v0.3.0-rc.1 >/dev/null && [ ! -e "$2" ] && [ "$(git -C "$1" rev-parse release/v0.2.0)" = "$3" ]' _ "$R" "$(CUTF 0.3.0)" "$rc1"
chk "CI7 途中 hold：log 寫明"                             grepf "$(PLOG)" "hold 於出版途中設立"
rm -f "$(ST)/release/hold"; ci_mode PASS; rel
chk "CI7 解除 hold：兩條線照常出（沒有寫失敗指紋）"       bash -c 'grep -q "RELEASE PASS v0.2.0-rc.2" <<<"$1" && grep -q "RELEASE PASS v0.3.0-rc.1" <<<"$1"' _ "$OUT"

echo "== CI8 ci.yml 觸發偵測只看 on.push.branches：無觸發／xx-release/v*／只在 pull_request／沒有 ci.yml → 不推、沒有 CI 結果；多行清單＋註解 → 推；RELEASE_CI_TIMEOUT=0 → 沒有 CI 結果"
for m in notrigger xx pronly none; do
  fresh "ci8-$m"; e2e_ci_on "$m"
  task ZT-901 swe-1 a.rs "A v1"
  rel
  chk "CI8 $m：沒有推送、沒有呼叫 ci-result"              bash -c '! grep -q -- --branch "$1" 2>/dev/null && [ ! -e "$2" ]' _ "$G/push.log" "$G/ci.log"
  if [ "$m" = none ]; then noci "CI8 none" "release/v0.2.0 沒有 .github/workflows/ci.yml"
  else noci "CI8 $m" "release/v0.2.0 的 .github/workflows/ci.yml 的 on.push.branches 沒有 release/v*"; fi
done
fresh ci8-multi; e2e_ci_on multiline
task ZT-901 swe-1 a.rs "A v1"
rel
chk "CI8 multiline：多行清單＋行尾註解 → 推送並以 CI PASS"  bash -c 'grep -q "^RELEASE PASS v0.2.0-rc.1$" <<<"$1" && grep -q -- "--branch release/v0.2.0" "$2" && grep -q "^- build／test：CI PASS" "$3"' _ "$OUT" "$G/push.log" "$(RPT v0.2.0-rc.1)"
fresh ci8b; e2e_ci_on
task ZT-901 swe-1 a.rs "A v1"
RELEASE_CI_TIMEOUT=0 rel
noci "CI8b RELEASE_CI_TIMEOUT=0" "RELEASE_CI_TIMEOUT=0（不等 CI）"
chk "CI8b 不推不等"                                        bash -c '! grep -q -- --branch "$1" 2>/dev/null && [ ! -e "$2" ]' _ "$G/push.log" "$G/ci.log"

echo "== CI9 推出版分支前確認上一個 rc tag 已在 origin：在 → 不補推；不在 → push-remote.sh 補推；仍不在 → RELEASE FAIL 沒有 CI 結果（GitHub tag 落後，本機不編譯）"
fresh ci9; e2e_ci_on; export PLG; PLG=$(PLOG)
task ZT-901 swe-1 a.rs "A v1"; rel
chk "CI9 前置 rc.1 PASS（沒有上一個 rc，不檢查）"           bash -c 'grep -q "^RELEASE PASS v0.2.0-rc.1$" <<<"$1" && ! grep -q "GitHub 缺 tag" "$PLG"' _ "$OUT"
g push -q origin v0.2.0-rc.1; task ZT-901 swe-2 a.rs "A v2"; rel   # 同任務修正 → 同一條凍結線出下一個 rc
chk "CI9 rc.1 已在 origin → 不補推、部署收到 DEPLOY_CI_RUN"  bash -c 'grep -q "^RELEASE PASS v0.2.0-rc.2$" <<<"$1" && ! grep -q "GitHub 缺 tag" "$PLG" && grep -q "^== 指定 CI run 4242" "$2"' _ "$OUT" "$R/docs/coordination/release-last-v0.2.0.log"
for _ in $(seq 40); do git -C "$G/origin.git" rev-parse -q --verify refs/tags/v0.2.0-rc.2 >/dev/null && break; sleep 0.25; done   # 等背景 push 把 rc.2 推上去，再刪掉遠端 rc.2
push_mode SKIP; git -C "$G/origin.git" tag -d v0.2.0-rc.2 >/dev/null; task ZT-901 swe-3 a.rs "A v3"; np=$(cnt "$G/push.log" '--branch'); rel
chk "CI9 rc.2 不在 origin、補推回 PUSH SKIP（exit 0，例：pr-land 同步中）→ RELEASE FAIL 沒有 CI 結果（GitHub tag 落後）、不推分支、不部署"  bash -c 'grep -qF "RELEASE FAIL v0.2.0-rc.3 沒有 CI 結果，不出版（本機不編譯；GitHub tag 落後（v0.2.0-rc.2 補推略過：PUSH SKIP" <<<"$1" && grep -q "GitHub 缺 tag v0.2.0-rc.2" "$PLG" && [ "$2" = "$3" ] && [ "$(jq -r .semver "$4")" = 0.2.0-rc.2 ]' _ "$OUT" "$np" "$(cnt "$G/push.log" '--branch')" "$(ST)/deployed.json"
chk "CI9 triage 單 **CI：** GitHub tag 落後"               grepf "$(TF 0.2.0-rc.3)" "**CI：** GitHub tag 落後：v0.2.0-rc.2 補推略過"
push_mode ""; task ZT-901 swe-4 a.rs "A v4"; rel
chk "CI9 rc.2 不在 origin、補推成功 → 出 rc.3、部署收到 DEPLOY_CI_RUN"  bash -c 'grep -q "^RELEASE PASS v0.2.0-rc.3$" <<<"$1" && grep -q "^== 指定 CI run 4242" "$2" && git -C "$3" rev-parse -q --verify refs/tags/v0.2.0-rc.2 >/dev/null' _ "$OUT" "$R/docs/coordination/release-last-v0.2.0.log" "$G/origin.git"

echo "== CI10 CI PASS 但 run 沒有可用的 CI 執行檔 → deploy-ommd.sh FAIL（本機不編譯）、不 --rollback（主執行檔沒動，回滾會換成更舊的 .prev）、RELEASE FAIL"
fresh ci10; e2e_ci_on
task ZT-901 swe-1 a.rs "A v1"; rel; task ZT-901 swe-2 a.rs "A v2"; rel
chk "CI10 前置 rc.2 PASS（.prev＝rc.1）"                   bash -c 'grep -q "^RELEASE PASS v0.2.0-rc.2$" <<<"$1" && [ -f "$2.prev" ]' _ "$OUT" "$HOME/.cargo/bin/ommd"
m0=$(md5sum < "$HOME/.cargo/bin/ommd"); j0=$(md5sum < "$(ST)/deployed.json"); p0=$(md5sum < "$HOME/.cargo/bin/ommd.prev")
echo NONE > "$G/deploy-ci-mode"; task ZT-901 swe-3 a.rs "A v3"; rel
chk "CI10 RELEASE FAIL 部署失敗：沒有可用的 CI 執行檔，本機不編譯（沒有自動 --rollback）"  bash -c 'grep -qF "RELEASE FAIL v0.2.0-rc.3 部署失敗：DEPLOY FAIL 沒有可用的 CI 執行檔（e2e：run 4242 沒有 release-bin artifact），本機不編譯" <<<"$1" && ! grep -q "已自動 --rollback" <<<"$1"' _ "$OUT"
chk "CI10 主執行檔（rc.2）、.prev、部署紀錄都不變；沒有 rc.3 tag；沒有本機 cargo"  bash -c '[ "$(md5sum < "$1")" = "$2" ] && [ "$(md5sum < "$3")" = "$4" ] && [ "$(md5sum < "$1.prev")" = "$7" ] && ! git -C "$5" rev-parse -q --verify refs/tags/v0.2.0-rc.3 >/dev/null && [ "$6" = 0 ]' _ "$HOME/.cargo/bin/ommd" "$m0" "$(ST)/deployed.json" "$j0" "$R" "$(bt)" "$p0"

echo "== RF 出版阻斷修正以本線為基底（使用者 2026-12-09）：先 backport（main 尚無該任務合併）→ 下一個 rc；再以 RELEASE-v<X.Y.Z>-<slug> forward-merge 到 main → cherry-pick 回本線不衝突"
fresh rf
task ZT-901 swe-1 a.rs "A v1"; rel
chk "RF 前置 rc.1 PASS"                                    last_re '^RELEASE PASS v0\.2\.0-rc\.1$'
OUT=$(cd "$R" && bash scripts/backport-register.sh ZT-905 0.2.0 2>&1)
chk "RF main 上沒有該任務合併也可登記（從最新 rc 開）"     last_re '^BACKPORT OK ZT-905-backport-v0\.2\.0 v0\.2\.0-rc\.1$'
chk "RF 登記輸出提示 forward-merge 分支 RELEASE-v0.2.0-<slug>"  out_has "RELEASE-v0.2.0-<slug>"
BW=$R-wt/ZT-905-backport-v0.2.0
printf 'line=fix\n' > "$BW/oh-my-moda/crates/oh-my-moda-cli/src/zt905.rs"; git -C "$BW" add -A; git -C "$BW" commit -q -m "ZT-905: 修本線"
OUT=$(cd "$R" && bash scripts/backport-register.sh --seal ZT-905-backport-v0.2.0 2>&1)
chk "RF --seal OK"                                         last_re '^BACKPORT OK ZT-905-backport-v0\.2\.0 [0-9a-f]{12}$'
g worktree remove --force "$BW"
rel --plan-picks 0.2.0
chk "RF --plan-picks 採用先修本線的 backport"              out_has "MERGE  ZT-905-backport-v0.2.0@"
rel
chk "RF rc.2 PASS 且含修正（main 尚無該修正）"             bash -c 'grep -q "^RELEASE PASS v0.2.0-rc.2$" <<<"$1" && git -C "$2" show v0.2.0-rc.2:oh-my-moda/crates/oh-my-moda-cli/src/zt905.rs | grep -qx line=fix && ! git -C "$2" cat-file -e main:oh-my-moda/crates/oh-my-moda-cli/src/zt905.rs' _ "$OUT" "$R"
chk "RF rc.2 報告：只由回移帶入的 ZT-905 列「回移任務」、不進「任務」（歸線用）"  bash -c 'grep -q -- "^- 回移任務：ZT-905（" "$1" && ! grep -q -- "^- 任務：.*ZT-905" "$1"' _ "$R/docs/releases/v0.2.0-rc.2.md"
rel
chk "RF 重跑：backport 已在本線，不重複合併"               out_has "RELEASE SKIP v0.2.0 沒有新的相關變動"
# forward-merge：從 main 開 RELEASE-v0.2.0-zt905，cherry-pick -x backport commit，一般批次合入 main
FW=$R-wt/fw; g worktree add -q -b RELEASE-v0.2.0-zt905 "$FW" main; git -C "$FW" cherry-pick -x ZT-905-backport-v0.2.0 >/dev/null
chk "RF batch_branch_of：任何 Task ID 配 RELEASE-v<X.Y.Z>-<slug>"  bash -c '. "$1/scripts/lib-batch.sh"; batch_branch_of ZT-905 RELEASE-v0.2.0-zt905 && batch_branch_of FIX-LOOP-TEST-FAILURES-001 RELEASE-v0.2.0-fix-loop-tests && ! batch_branch_of ZT-905 RELEASE-v0.2-x && ! batch_branch_of ZT-905 RELEASE-v0.2.0 && ! batch_branch_of ZT-905 ZT-906-x' _ "$R"
OUT=$(cd "$R" && bash scripts/merge-guard.sh RELEASE-v0.2.0-zt905 2>&1)
chk "RF merge-guard：forward-merge 分支 PASS"              last_re '^GUARD PASS RELEASE-v0\.2\.0-zt905'
BN=$((BN+1)); BWB=$R-wt/batch-$BN; g worktree add -q -b "batch-$BN" "$BWB" main
git -C "$BWB" merge -q --no-ff RELEASE-v0.2.0-zt905 -m "Merge branch 'RELEASE-v0.2.0-zt905' into batch-$BN"; g merge -q --ff-only "batch-$BN"
g worktree remove --force "$FW"; g worktree remove --force "$BWB"; g branch -q -D "batch-$BN"
rel --plan-picks 0.2.0
chk "RF release.sh 把 RELEASE-v0.2.0-zt905 的合併歸本線（與 batch_branch_of 一致）"  out_has "RELEASE-v0.2.0"
rel
chk "RF forward-merge 挑回本線：不衝突、內容與 rc.2 相同 → 不出 rc（RELEASE-empty-rc）"  bash -c 'grep -q "RELEASE SKIP v0.2.0 內容相同，不出 rc" <<<"$1" && ! git -C "$2" rev-parse -q --verify refs/tags/v0.2.0-rc.3 >/dev/null && git -C "$2" show v0.2.0-rc.2:oh-my-moda/crates/oh-my-moda-cli/src/zt905.rs | grep -qx line=fix' _ "$OUT" "$R"

echo "== RG merge-guard 第 4 項：RELEASE-v*／*-backport-v* 改 .github／scripts 或非新增檔單檔 >300 行 → FAIL 拆單（GUARD_FIX_MAX_LINES 可調）"
mkbr() { # <分支> <基底> <動作…>：從基底開分支、執行動作（在 worktree 內）、commit
  local b=$1 base=$2 w=$R-wt/mg-$1; shift 2
  g worktree add -q -b "$b" "$w" "$base"; ( cd "$w" && eval "$*" ); git -C "$w" add -A; git -C "$w" commit -q -m "$b"; g worktree remove --force "$w"; }
SRCF=oh-my-moda/crates/oh-my-moda-cli/src
mg() { OUT=$(cd "$R" && env "$@" 2>&1); }
mkbr RELEASE-v0.2.0-scripts main "printf 'x\n' > scripts/evil.sh; printf 'y\n' > $SRCF/rg.rs"
mg bash scripts/merge-guard.sh RELEASE-v0.2.0-scripts
chk "RG 改 scripts/ → GUARD FAIL 拆單"                     bash -c 'tail -1 <<<"$1" | grep -q "^GUARD FAIL RELEASE-v0.2.0-scripts 出版線修正分支範圍過大：改到 .github/ 或 scripts/：scripts/evil.sh——請拆單"' _ "$OUT"
mkbr RELEASE-v0.2.0-gh main "mkdir -p .github/workflows; printf 'x\n' > .github/workflows/x.yml; printf 'y\n' > $SRCF/rg.rs"
mg bash scripts/merge-guard.sh RELEASE-v0.2.0-gh
chk "RG 改 .github/ → GUARD FAIL"                          last_re '^GUARD FAIL RELEASE-v0\.2\.0-gh 出版線修正分支範圍過大：改到 \.github/'
mkbr RELEASE-v0.2.0-fmt main "seq 301 | sed 's/^/line=/' > $SRCF/shared.rs"
mg bash scripts/merge-guard.sh RELEASE-v0.2.0-fmt
chk "RG 既有檔 +301 −1（>300）→ GUARD FAIL 疑似 rustfmt"   bash -c 'tail -1 <<<"$1" | grep -q "^GUARD FAIL RELEASE-v0.2.0-fmt 出版線修正分支範圍過大：非新增檔單檔變動超過 300 行（疑似 rustfmt 式整檔格式化）：oh-my-moda/crates/oh-my-moda-cli/src/shared.rs(+301 −1)"' _ "$OUT"
mg GUARD_FIX_MAX_LINES=400 bash scripts/merge-guard.sh RELEASE-v0.2.0-fmt
chk "RG GUARD_FIX_MAX_LINES=400 → PASS（上限可調）"       last_re '^GUARD PASS RELEASE-v0\.2\.0-fmt'
mkbr RELEASE-v0.2.0-edge main "seq 299 | sed 's/^/line=/' > $SRCF/shared.rs"
mg bash scripts/merge-guard.sh RELEASE-v0.2.0-edge
chk "RG 既有檔 +299 −1（＝300，不超過）→ PASS"            last_re '^GUARD PASS RELEASE-v0\.2\.0-edge'
mkbr RELEASE-v0.2.0-new main "seq 500 > $SRCF/zt906.rs"
mg bash scripts/merge-guard.sh RELEASE-v0.2.0-new
chk "RG 新增檔 500 行不算整檔變動 → PASS"                  last_re '^GUARD PASS RELEASE-v0\.2\.0-new'
mkbr ZT-906-swe-1 main "printf 'x\n' > scripts/ok.py; seq 400 > $SRCF/shared.rs"
mg bash scripts/merge-guard.sh ZT-906-swe-1
chk "RG 一般任務分支不受第 4 項限制"                       last_re '^GUARD PASS ZT-906-swe-1'
mkbr ZT-907-backport-v0.2.0 release/v0.2.0 "printf 'z\n' > scripts/bp.sh; printf 'q\n' > $SRCF/zt907.rs"
mg bash scripts/merge-guard.sh ZT-907-backport-v0.2.0
chk "RG backport 分支改 scripts/ → GUARD FAIL（基準＝release/v0.2.0，不算本線既有 cherry-pick）"  bash -c 'tail -1 <<<"$1" | grep -q "^GUARD FAIL ZT-907-backport-v0.2.0 出版線修正分支範圍過大：改到 .github/ 或 scripts/：scripts/bp.sh——"' _ "$OUT"
g branch -q -D ZT-907-backport-v0.2.0
# backport-register --seal 也擋整檔變動（backport 分支不經 merge-guard）
OUT=$(cd "$R" && bash scripts/backport-register.sh ZT-901 0.2.0 2>&1); BW=$R-wt/ZT-901-backport-v0.2.0
seq 400 > "$BW/$SRCF/shared.rs"; git -C "$BW" commit -q -am "ZT-901: 整檔"
OUT=$(cd "$R" && bash scripts/backport-register.sh --seal ZT-901-backport-v0.2.0 2>&1)
chk "RG --seal：非新增檔 >300 行 → BACKPORT FAIL 拆單"     bash -c 'tail -1 <<<"$1" | grep -q "^BACKPORT FAIL ZT-901-backport-v0.2.0 非新增檔單檔變動超過 300 行.*請拆單"' _ "$OUT"
OUT=$(cd "$R" && bash scripts/backport-register.sh --seal ZT-901-backport-v0.2.0 --allow-sensitive 2>&1)
chk "RG --seal --allow-sensitive 放行（lead 判斷）"         last_re '^BACKPORT OK ZT-901-backport-v0\.2\.0 '
g worktree remove --force "$BW"

echo "== RH merge-guard 第 5 項：任務分支新增 bash 函式 → GUARD FAIL（bash_lint.py；生效時間以 BASH_LINT_EFFECTIVE 固定）"
mkbr ZT-908-swe-1 main "printf 'newfn() {\n  echo hi\n}\n' >> scripts/lib-batch.sh; printf 'y\n' > $SRCF/zt908.rs"
mg BASH_LINT_EFFECTIVE=2000-01-01T00:00:00+00:00 bash scripts/merge-guard.sh ZT-908-swe-1
chk "RH 新增 bash 函式 → GUARD FAIL 列違規"                bash -c 'tail -1 <<<"$1" | grep -q "^GUARD FAIL ZT-908-swe-1 新增 bash 邏輯.*BASH-LINT FAIL 1 [0-9a-f]\{7\} scripts/lib-batch.sh:[0-9]* function newfn() {"' _ "$OUT"
mkbr ZT-909-swe-1 main "printf 'x=\$(python3 -I \"\$ROOT/scripts/py/foo.py\" a)\n' >> scripts/lib-batch.sh; printf 'y\n' > $SRCF/zt909.rs"
mg BASH_LINT_EFFECTIVE=2000-01-01T00:00:00+00:00 bash scripts/merge-guard.sh ZT-909-swe-1
chk "RH 只加一行 python3 -I scripts/py 呼叫 → GUARD PASS"   last_re '^GUARD PASS ZT-909-swe-1'
mg BASH_LINT_EFFECTIVE=2999-01-01T00:00:00+00:00 bash scripts/merge-guard.sh ZT-908-swe-1
chk "RH 生效時間之後才算：commit 早於生效時間 → GUARD PASS"  last_re '^GUARD PASS ZT-908-swe-1'
g branch -q -D ZT-908-swe-1 ZT-909-swe-1

echo "== RX 計畫排除任務的 revert 衝突 → backport（分支上已解衝突的 revert）取代原 revert；封存後分支被刪仍以登記的 head 合併（2026-12-18 v0.7.0-rc.1 SA-070）"
fresh rx
task ZT-901 swe-1 a.rs "A v1"; task ZT-902 swe-1 b.rs "B v1"
task ZT-901 swe-2 b.rs "B v1 + A edit"          # 之後的合併改了 ZT-902 新增的檔 → revert ZT-902（-m 1）modify/delete 衝突
plan - ZT-902
m902=$(mergeof ZT-902 swe-1); k902=${m902:0:12}
rel
chk "RX rc.1 FAIL：revert ZT-902（計畫排除）衝突"          out_has "RELEASE FAIL v0.2.0-rc.1 revert ZT-902（計畫排除）的 ${m902:0:7} 在 release/v0.2.0 衝突"
chk "RX 衝突原因不是缺 -m（merge commit 以 -m 1 revert）"   grepf "$R/docs/coordination/release-last-v0.2.0.log" "CONFLICT (modify/delete)"
chk "RX triage 單提示以 main 合併 sha 登記 backport 取代 revert"  grepf "$R/handoff/RELEASE-fail-v0.2.0-rc.1-triage.md" "backport-register.sh $k902 0.2.0，swe 在分支上 git revert -m 1 $k902"
OUT=$(cd "$R" && bash scripts/backport-register.sh "$k902" 0.2.0 2>&1)
chk "RX backport-register 以 main 合併 sha 為鍵（從切點開）"  last_re "^BACKPORT OK $k902-backport-v0\\.2\\.0 "
BW=$R-wt/$k902-backport-v0.2.0
git -C "$BW" revert --no-edit -m 1 "$m902" >/dev/null 2>&1
printf 'line=bp-resolved\n' > "$BW/oh-my-moda/crates/oh-my-moda-cli/src/b.rs"; git -C "$BW" add -A
git -C "$BW" commit -q -m "ZT-902: 在 v0.2.0 拿掉 B（已解衝突）"   # 訊息刻意不含 This reverts commit（同 cc9ec744）
OUT=$(cd "$R" && bash scripts/backport-register.sh --seal "$k902-backport-v0.2.0" 2>&1)
chk "RX --seal OK"                                         last_re "^BACKPORT OK $k902-backport-v0\\.2\\.0 "
bph=$(br "$k902-backport-v0.2.0")
g worktree remove --force "$BW"; g branch -q -D "$k902-backport-v0.2.0"   # 封存後被當成收尾清理刪掉（2026-12-17 事件）
rel --plan-picks 0.2.0
chk "RX --plan-picks：不再 REVERT ZT-902，改 MERGE backport（含 revert）"  bash -c '! grep -q "^  REVERT " <<<"$1" && grep -qF "  MERGE  $2-backport-v0.2.0@${3:0:7} $2｜backport，取代 ${4:0:7}（含 revert）" <<<"$1"' _ "$OUT" "$k902" "$bph" "$m902"
rel
chk "RX 分支已刪仍以登記 head 合併 → PASS v0.2.0-rc.1"      last_re '^RELEASE PASS v0\.2\.0-rc\.1$'
chk "RX rc.1 是 backport 解衝突的結果"                      tree_has v0.2.0-rc.1 b.rs "line=bp-resolved"
chk "RX rc.1 含 backport head"                              ancestor "$bph" v0.2.0-rc.1
chk "RX 合併訊息記 This reverts commit <ZT-902 合併>"        bash -c 'git -C "$1" log --merges --format=%B --grep "backport $2" v0.2.0-rc.1 | grep -qx "This reverts commit $3."' _ "$R" "$k902" "$m902"
chk "RX 合併清單不含 ZT-902 合併、含 ZT-901"                 bash -c '! grep -q "^$2 " "$1" && grep -q "^$3 " "$1"' _ "$(MANIF v0.2.0-rc.1)" "$m902" "$(mergeof ZT-901 swe-2)"
chk "RX 報告：任務只列 ZT-901、cherry-pick 欄記 backport"    bash -c 'grep -qx -- "- 任務：ZT-901" "$1" && grep -q -- "- cherry-pick：$2-backport-v0.2.0（backport）" "$1" && ! grep -q -- "- revert：" "$1"' _ "$R/docs/releases/v0.2.0-rc.1.md" "$k902"
rel --promote-check
chk "RX promote-check 不因排除任務 WAIT（合併清單）"         out_lacks "含計畫排除的任務"
mv "$(MANIF v0.2.0-rc.1)" "$G/mani-rx.bak"; rel --promote-check; mv "$G/mani-rx.bak" "$(MANIF v0.2.0-rc.1)"
chk "RX 合併清單由歷史推算（This reverts commit）也不含 ZT-902"  out_lacks "含計畫排除的任務"
task ZT-901 swe-3 c.rs "A v3"
rel
chk "RX rc.2 PASS、不再 revert ZT-902、保留 backport 結果"   bash -c 'grep -q "^RELEASE PASS v0.2.0-rc.2" <<<"$1" && ! grep -q -- "- revert：" "$2"' _ "$OUT" "$R/docs/releases/v0.2.0-rc.2.md"
chk "RX rc.2 b.rs 仍是 backport 結果"                       tree_has v0.2.0-rc.2 b.rs "line=bp-resolved"

echo "== PV 正式版判定須晚於本線最新 rc 的部署（handoff/PROMOTE-STALE-VERDICT-lead.md：v0.4.0 以兩天前的 Redo 放行）"
fresh pv
task ZT-901 swe-1 zt901.rs "A v1"
setst ZT-901 Redo; sleep 1                      # 舊判定（對舊程式碼），早於 rc
rel
chk "PV 前置 RELEASE PASS v0.2.0-rc.1（任務 ZT-901）"     bash -c 'grep -q "^RELEASE PASS v0\.2\.0-rc\.1$" <<<"$1" && grep -q "^- 任務：ZT-901" "$2"' _ "$OUT" "$R/docs/releases/v0.2.0-rc.1.md"
regress_ok "$(ST)/deployed.json"
rel --promote-check
chk "PV 舊 Redo＋新 rc → promote-check WAIT 判定早於 rc"  out_has "PCHECK 0.2.0 mainline WAIT ZT-901 判定早於 rc（判定 "
rel --promote --now
chk "PV 舊 Redo＋新 rc → PROMOTE WAIT、不打 v0.2.0"        bash -c 'tail -1 <<<"$1" | grep -q "^PROMOTE WAIT ZT-901 判定早於 rc（.*v0\.2\.0-rc\.1 部署 " && ! git -C "$2" rev-parse -q --verify refs/tags/v0.2.0' _ "$OUT" "$R"
sed -i -E 's/^\| ZT-901 \| task 901 \|/| ZT-901 | task 901 備註修正 |/' "$R/oh-my-moda/docs/requirements/backlog.md"
g commit -q -m "backlog: ZT-901 備註（不改狀態）" -- oh-my-moda/docs/requirements/backlog.md
rel --promote --now
chk "PV rc 之後只改備註、狀態仍是舊 Redo → 仍 WAIT"         bash -c 'tail -1 <<<"$1" | grep -q "^PROMOTE WAIT ZT-901 判定早於 rc（" && ! git -C "$2" rev-parse -q --verify refs/tags/v0.2.0' _ "$OUT" "$R"
setst ZT-901 Deployed; setst ZT-901 Redo        # rc 部署後 lead 標 Deployed、PM 對這個 rc 判定 Redo
PROMOTE_AFTER=0 rel --promote-check              # 不受執行當下時刻影響（預設 18:00 前會被時間窗改成 WAIT）
chk "PV rc 之後才判定 → promote-check OK"                   out_has "PCHECK 0.2.0 mainline OK 0.2.0-rc.1 "
# WV 非產品回歸登錄（REGRESS-verdict-gate 第 1 點）：回歸新失敗 ZT-905 → WAIT；登錄別的 rc 不算；登錄本 rc＋ZT-905 → OK
h=$(jq -r .hash "$(ST)/deployed.json"); printf '# 驗收回歸 %s\n\n| ZT-905 | FAIL |\n\nREGRESS FAIL 1（新出現：ZT-905 ）\n' "$h" > "$R/oh-my-moda/docs/bootstrap/regress-$h.md"
g commit -q -m "驗收回歸 $h: FAIL 1" -- "oh-my-moda/docs/bootstrap/regress-$h.md"; echo x > "$R/handoff/REGRESS-$h-triage.md"; g add handoff; g commit -q -m triage -- handoff
PROMOTE_AFTER=0 rel --promote-check
chk "WV 回歸新失敗 ZT-905、未登錄 → promote-check WAIT"         out_has "WAIT v0.2.0-rc.1 回歸有新失敗（REGRESS FAIL 1（新出現：ZT-905 ））"
WOUT=$(python3 -I "$R/scripts/py/regress_waive.py" --root "$R" add v0.2.0-rc.1 ZT-904 "e2e #1" "handoff/REGRESS-$h-triage.md" --by rel-triage)
chk "WV 不是該 rc 新失敗的項目 → WAIVE FAIL"                    bash -c 'grep -q "^WAIVE FAIL ZT-904 不在" <<<"$1"' _ "$WOUT"
WOUT=$(python3 -I "$R/scripts/py/regress_waive.py" --root "$R" add v0.2.0-rc.1 ZT-905 "e2e：#2 依賴真實模型" "handoff/REGRESS-$h-triage.md" --by rel-triage)
chk "WV 登錄 → WAIVE OK 並 commit 到 main"                      bash -c '[ "$1" = "WAIVE OK v0.2.0-rc.1 ZT-905 非產品回歸" ] && git -C "$2" show main:oh-my-moda/docs/bootstrap/regress-waivers.md | grep -q "^| v0.2.0-rc.1 | ZT-905 |"' _ "$WOUT" "$R"
PROMOTE_AFTER=0 rel --promote-check
chk "WV 已登錄 → promote-check OK"                              out_has "PCHECK 0.2.0 mainline OK 0.2.0-rc.1 "
rel --promote --now
chk "PV rc 之後才判定 → PROMOTE PASS v0.2.0"                last_re '^PROMOTE PASS v0\.2\.0 '
chk "WV 正式版紀錄與 lead 通知列登錄扣除項與類別，不寫「沒有新失敗」"  bash -c 'grep -q "^- 正式版 v0.2.0（.*新失敗 1 項皆已登錄扣除（非產品回歸：ZT-905（#2））" "$1" && ! grep -q "^- 正式版 v0.2.0（.*沒有新失敗" "$1" && grep -q "候選版 v0.2.0-rc.1 回歸新失敗 1 項皆已登錄扣除（非產品回歸：ZT-905（#2））、" "$2"' _ "$R/docs/releases/v0.2.0-rc.1.md" "$E_LOG/herdr.log"

echo "== PN 本版不交付（release-plan.sh --not-deliver；2026-12-23 PROMOTE-GATE-not-delivered）：Deployed 拒絕；標記後門檻視同已判定；正式版報告另列理由"
fresh pn
task ZT-901 swe-1 zt901.rs "A v1"
task ZT-902 swe-1 zt902.rs "B v1"
rel
chk "PN 前置 RELEASE PASS v0.2.0-rc.1"                     last_re '^RELEASE PASS v0\.2\.0-rc\.1$'
regress_ok "$(ST)/deployed.json"
setst ZT-901 Done
plan --not-deliver ZT-902@0.2.0 驗收 FAIL 等重做
chk "PN Deployed（等驗收）→ PLAN FAIL、計畫不變"           bash -c 'tail -1 <<<"$1" | grep -q "^PLAN FAIL ZT-902 狀態為 Deployed" && ! grep -q "本版不交付" "$2" 2>/dev/null' _ "$OUT" "$R/docs/releases/next.md"
setst ZT-902 'In Progress'
PROMOTE_AFTER=0 rel --promote-check
chk "PN 未標記 → WAIT 尚未驗收判定 ZT-902"                 out_has "PCHECK 0.2.0 mainline WAIT v0.2.0 任務尚未驗收判定：ZT-902"
plan --not-deliver ZT-902@0.2.0 驗收 FAIL 等重做
chk "PN 標記 → PLAN OK＋計畫檔一行"                        bash -c 'tail -1 <<<"$1" | grep -q "^PLAN OK " && grep -qF "**本版不交付：** ZT-902@0.2.0 驗收 FAIL 等重做" "$2"' _ "$OUT" "$R/docs/releases/next.md"
plan --not-deliver ZT-902@0.3.0 他線
PROMOTE_AFTER=0 rel --promote-check
chk "PN 標記後 → promote-check OK（他線標記不影響）"       out_has "PCHECK 0.2.0 mainline OK 0.2.0-rc.1 "
rel --promote --now
chk "PN PROMOTE PASS v0.2.0"                               last_re '^PROMOTE PASS v0\.2\.0 '
chk "PN 正式版報告另列本版不交付與理由（只列本版號）"      bash -c 'grep -qxF -- "- 本版不交付：ZT-902（驗收 FAIL 等重做）" "$1" && ! grep -q "他線" "$1"' _ "$R/docs/releases/v0.2.0-rc.1.md"

echo "== OA 整合開始時間（cadence **整合開始時間（每天幾點後）：**，使用者 2026-12-10「改為 18:00 開始整合」）：新版號每天 N 點後、每天一次；RELEASE_NOW 略過；待正式線 rc.N 不受影響"
fresh oa
task ZT-901 swe-1 zt901.rs "A v1"
H=$(date +%-H); FUT=$(( H + 1 ))   # 未來的整點（23 點時為 24＝永遠未到）
mkdir -p "$R/docs/releases"; printf '**整合開始時間（每天幾點後）：** %s\n' "$FUT" > "$R/docs/releases/cadence.md"
rel --dry-check
chk "OA cadence 欄位（未來整點）→ --dry-check 也 SKIP（推進器不啟動）"  out_has "RELEASE SKIP 新版號 v0.2.0 每天 $FUT:00 後才開始整合"
rel
chk "OA 未到整合開始時間 → 不切新版號（沒有 rc.1、沒有切點紀錄）"  bash -c '! git -C "$1" rev-parse -q --verify refs/tags/v0.2.0-rc.1 >/dev/null && [ ! -e "$2/.local/state/oh-my-moda/release/cut/v0.2.0.txt" ]' _ "$R" "$HOME"
rm -f "$R/docs/releases/cadence.md"
OPEN_AFTER=$FUT rel --dry-check
chk "OA 環境變數 OPEN_AFTER 覆寫 → SKIP"                     out_has "RELEASE SKIP 新版號 v0.2.0 每天 $FUT:00 後才開始整合"
OPEN_AFTER=$FUT RELEASE_NOW=1 rel
chk "OA RELEASE_NOW=1 略過整合開始時間 → PASS v0.2.0-rc.1"   last_re '^RELEASE PASS v0\.2\.0-rc\.1$'
task ZT-901 swe-2 zt901.rs "A v2 fix"; task ZT-903 swe-1 zt903.rs "C v1"
OPEN_AFTER=$FUT rel
chk "OA 待正式線 rc.N 不受影響 → PASS v0.2.0-rc.2"          out_has "RELEASE PASS v0.2.0-rc.2"
chk "OA 同一輪開放線 v0.3.0 仍 SKIP（未到時間）"             bash -c 'grep -qF "RELEASE SKIP 新版號 v0.3.0 每天" <<<"$1" && ! git -C "$2" rev-parse -q --verify refs/tags/v0.3.0-rc.1 >/dev/null' _ "$OUT" "$R"
if [ "$H" -gt 0 ]; then
  OPEN_AFTER=$H rel --dry-check
  chk "OA 已過整合開始時間但今天已開過新版號（v0.2.0 切點）→ SKIP 每天一次"  out_has "RELEASE SKIP 新版號 v0.3.0 今天已開過新版號（v0.2.0 切點），每天一次"
  mv "$HOME/.local/state/oh-my-moda/release/cut/v0.2.0.txt" "$G/cut-v0.2.0.bak"
  OPEN_AFTER=$H rel --dry-check
  mv "$G/cut-v0.2.0.bak" "$HOME/.local/state/oh-my-moda/release/cut/v0.2.0.txt"
  chk "OA 沒有切點紀錄時以今天建立的 v*-rc.1 tag 判定 → SKIP 每天一次"  out_has "今天已開過新版號（v0.2.0-rc.1），每天一次"
  OPEN_AFTER=$H RELEASE_NOW=1 rel
  chk "OA RELEASE_NOW=1 略過每天一次 → PASS v0.3.0-rc.1"      out_has "RELEASE PASS v0.3.0-rc.1"
else
  chk "OA（00 點執行：整合開始時間＝0 即不限，略過「每天一次」案例）"  true
fi
OPEN_AFTER=0 rel --dry-check
chk "OA OPEN_AFTER=0（預設）不限時段也不限次數"              bash -c '! grep -qF "整合" <<<"$1" && ! grep -qF "每天一次" <<<"$1"' _ "$OUT"

echo "== ID Task ID 文法＝backlog 的 ID（非數字結尾）；sha 納入對 task 合併也生效、不生效 → PLAN FAIL；sha 鍵 backport 不靜默略過；載具 backport 帶進的合併不重挑（2026-12-20 RELEASE-sha-include-silent）"
fresh id
AUTO=ZT-AUTO-fail-abc123
echo "| $AUTO | 自動開單 | internal | Pending |" >> "$R/oh-my-moda/docs/requirements/backlog.md"; g commit -q -m "backlog: $AUTO" -- oh-my-moda/docs/requirements/backlog.md
task ZT-901 swe-1 a.rs "A v1"; rel
chk "ID 前置 rc.1 PASS"                                     last_re '^RELEASE PASS v0\.2\.0-rc\.1$'
task "$AUTO" swe-1 auto.rs "auto fix"; task ZT-902 swe-1 b.rs "B v1"
mA=$(mergeof "$AUTO" swe-1); m902=$(mergeof ZT-902 swe-1)
rel --plan-picks 0.2.0
chk "ID 非數字結尾的 backlog ID 認得（開放線，不是「不在 backlog」）"  out_has "SKIP   ${mA:0:7} $AUTO｜不屬本線（開放線）"
plan --include "$AUTO@0.2.0"
chk "ID --include <非數字結尾 ID>@0.2.0 → PLAN OK"          last_re '^PLAN OK '
rel --plan-picks 0.2.0
chk "ID 納入後挑該任務合併"                                 out_has "PICK   ${mA:0:7} $AUTO｜"
plan --include "${AUTO}-swe-1@0.2.0"
chk "ID 分支名整段不是 Task ID（不在 backlog）→ PLAN FAIL"  last_re "^PLAN FAIL ${AUTO}-swe-1 不在 backlog"
plan --include "${mA:0:9}@0.2.0"
chk "ID task 合併的 sha 納入 → PLAN OK 並附生效確認"        bash -c 'grep -q "^PLAN OK" <<<"$1" && grep -qF "（納入 $2@0.2.0：v0.2.0 下一個 rc 挑此合併）" <<<"$1"' _ "$OUT" "${mA:0:12}"
rel --plan-picks 0.2.0
chk "ID sha 納入優先於任務歸線（task 合併也挑）"            out_has "PICK   ${mA:0:7} $AUTO｜"
plan --skip "${mA:0:9}"; cp "$R/docs/releases/next.md" "$G/plan-before.md"
plan --include "${mA:0:9}@0.2.0"
chk "ID sha 同時在略過 → PLAN FAIL（不回靜默 PLAN OK）"      last_re "^PLAN FAIL 納入 ${mA:0:12}@0\\.2\\.0 不會生效：v0\\.2\\.0 仍不挑此合併（計畫略過）"
chk "ID PLAN FAIL 不改計畫檔"                               bash -c 'cmp -s "$1" "$2"' _ "$G/plan-before.md" "$R/docs/releases/next.md"
plan --skip
plan --include "${mA:0:9}@0.1.9"
chk "ID sha 納入到不是待正式線的舊版號 → PLAN FAIL"         last_re "^PLAN FAIL 納入 ${mA:0:12}@0\\.1\\.9 不會生效：v0\\.1\\.9 不是待正式線"
plan --include "${mA:0:9}@0.2.0" "${mA:0:9}@0.3.0"
chk "ID 同一 sha 兩個版號 → PLAN FAIL"                      last_re '^PLAN FAIL .*同一合併同時納入 v0\.2\.0 與 v0\.3\.0'
plan --include "${m902:0:9}@0.3.0"
chk "ID sha 納入到開放線 → PLAN OK（附註已含）"             bash -c 'grep -q "^PLAN OK" <<<"$1" && grep -qF "v0.3.0 是開放線" <<<"$1"' _ "$OUT"
# 載具 backport（ZT-910，main 上沒有其合併）以 cherry-pick -x 帶進 $AUTO 的合併；sha 納入 $AUTO 後由載具取代、不重挑
plan --include "${mA:0:9}@0.2.0"
OUT=$(cd "$R" && bash scripts/backport-register.sh ZT-910 0.2.0 2>&1)
chk "ID 載具 backport 登記"                                 last_re '^BACKPORT OK ZT-910-backport-v0\.2\.0 v0\.2\.0-rc\.1$'
BW=$R-wt/ZT-910-backport-v0.2.0; git -C "$BW" cherry-pick -x -m 1 "$mA" >/dev/null 2>&1
OUT=$(cd "$R" && bash scripts/backport-register.sh --seal ZT-910-backport-v0.2.0 2>&1)
chk "ID 載具 backport 封存"                                 last_re '^BACKPORT OK ZT-910-backport-v0\.2\.0 '
g worktree remove --force "$BW"
rel --plan-picks 0.2.0
chk "ID 載具 backport 取代帶進的合併、不再 PICK"            bash -c 'grep -qF "  MERGE  ZT-910-backport-v0.2.0@" <<<"$1" && grep -q "^  MERGE  ZT-910-backport-v0.2.0@.*取代 $2" <<<"$1" && ! grep -q "^  PICK   $2" <<<"$1"' _ "$OUT" "${mA:0:7}"
rel
chk "ID rc.2 PASS、含 auto.rs"                              bash -c 'grep -q "^RELEASE PASS v0.2.0-rc.2" <<<"$1" && git -C "$2" cat-file -e v0.2.0-rc.2:oh-my-moda/crates/oh-my-moda-cli/src/auto.rs' _ "$OUT" "$R"
chk "ID 合併清單：$AUTO 合併由載具承載（沒有另外 cherry-pick）"  bash -c 'grep -q "^$2 " "$1" && [ "$(git -C "$3" log --no-merges --format=%B v0.2.0-rc.1..v0.2.0-rc.2 | grep -c "cherry picked from commit $2")" = 1 ]' _ "$(MANIF v0.2.0-rc.2)" "$mA" "$R"
# sha 鍵 backport：該合併（ZT-902，開放線）不在本線待挑 → BACKPORT-REJECT（不靜默略過）
OUT=$(cd "$R" && bash scripts/backport-register.sh "$AUTO" 0.2.0 2>&1)
chk "ID backport-register 收非數字結尾的 TaskID"            last_re "^BACKPORT OK $AUTO-backport-v0\\.2\\.0 v0\\.2\\.0-rc\\.2$"
g worktree remove --force "$R-wt/$AUTO-backport-v0.2.0"; g branch -q -D "$AUTO-backport-v0.2.0"
k902=${m902:0:12}
OUT=$(cd "$R" && bash scripts/backport-register.sh "$k902" 0.2.0 2>&1)
BW=$R-wt/$k902-backport-v0.2.0; printf 'bp\n' > "$BW/oh-my-moda/crates/oh-my-moda-cli/src/b.rs"; git -C "$BW" add -A; git -C "$BW" commit -q -m "ZT-902: bp"
OUT=$(cd "$R" && bash scripts/backport-register.sh --seal "$k902-backport-v0.2.0" 2>&1)
chk "ID sha 鍵 backport 封存"                               last_re "^BACKPORT OK $k902-backport-v0\\.2\\.0 "
rel --plan-picks 0.2.0
chk "ID sha 鍵 backport 的合併不在本線待挑 → BACKPORT-REJECT"  out_has "$k902-backport-v0.2.0 的鍵 $k902 不是本線待挑的合併（不屬本線（"

echo "== IL 凍結線切點內、已被該線 revert 的任務，以合併 sha 納入改歸開放線：不列入舊線本線任務、不挑、開放線不 revert（2026-12-23 RELEASE-include-line）"
fresh il
task ZT-901 swe-1 a.rs "A v1"; task ZT-902 swe-1 b.rs "B v1"
setplan '**排除：** ZT-902'; rel
chk "IL 前置 rc.1 PASS、排除的 B 已 revert"                  bash -c 'grep -q "^RELEASE PASS v0.2.0-rc.1$" <<<"$(tail -1 <<<"$1")" && ! git -C "$2" cat-file -e v0.2.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/b.rs 2>/dev/null' _ "$OUT" "$R"
chk "IL 切點紀錄列了 ZT-902（切點內）"                      grepf "$HOME/.local/state/oh-my-moda/release/cut/v0.2.0.txt" "ZT-902"
m901=$(mergeof ZT-901 swe-1); m902=$(mergeof ZT-902 swe-1)
setplan "**納入：** ${m902:0:12}@0.3.0"
rel --plan-picks
chk "IL v0.2.0 本線任務不列 ZT-902"                         bash -c 'grep -qx "  本線任務：ZT-901" <<<"$1"' _ "$OUT"
chk "IL v0.2.0 不挑、不 revert ZT-902 的合併"                bash -c '! grep -qE "^  (PICK|REVERT) +$2 " <<<"$1" && grep -q "^PLAN-PICKS v0.2.0 picks=0 reverts=0 " <<<"$1"' _ "$OUT" "${m902:0:7}"
chk "IL 開放線 v0.3.0 任務含 ZT-902、reverts=0"              bash -c 'grep -q "^  任務：.*ZT-902" <<<"$1" && grep -q "^PLAN-PICKS v0.3.0 picks=0 reverts=0 " <<<"$1"' _ "$OUT"
setplan "**納入：** ${m902:0:12}@0.3.0 ${m901:0:12}@0.3.0"
rel --plan-picks 0.2.0
chk "IL 對照：本線 rc 已含的合併（ZT-901）納入較新的線，任務仍屬本線"  bash -c 'grep -qx "  本線任務：ZT-901" <<<"$1"' _ "$OUT"
setplan "**納入：** ${m902:0:12}@0.3.0"; rel
chk "IL 開放線切分支 PASS v0.3.0-rc.1、含 B"                 bash -c 'grep -q "v0.3.0-rc.1" <<<"$(tail -1 <<<"$1")" && git -C "$2" cat-file -e v0.3.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/b.rs' _ "$OUT" "$R"
rel --plan-picks
chk "IL 切分支後：ZT-902 改歸待正式線 v0.3.0，v0.2.0 仍不列"  bash -c 'grep -qx "  本線任務：ZT-901" <<<"$1" && grep -q "^  本線任務：.*ZT-902" <<<"$(sed -n "/^PLAN-PICKS v0.3.0-rc/,\$p" <<<"$1")"' _ "$OUT"

echo "== ER 內容相同不出 rc（RELEASE-empty-rc，2026-12-23：forward-merge 挑回 v0.8.0 與 rc.17 無差異卻出了 rc.18）；未結案且屬本線的 REGRESS 單才不等間隔；每條線開跑前重讀計畫"
fresh er
task ZT-901 swe-1 a.rs "A v1"; rel
chk "ER 前置 v0.2.0-rc.1"                                  last_re '^RELEASE PASS v0\.2\.0-rc\.1$'
for t in ZT-905 ZT-907; do   # 兩個先修本線的 backport（main 尚無該修正）→ rc.2
  OUT=$(cd "$R" && bash scripts/backport-register.sh "$t" 0.2.0 2>&1); BW=$R-wt/$t-backport-v0.2.0
  printf 'line=fix-%s\n' "$t" > "$BW/oh-my-moda/crates/oh-my-moda-cli/src/$t.rs"; git -C "$BW" add -A; git -C "$BW" commit -q -m "fix: 修本線（訊息不帶 Task ID：任務未歸線會一再開新版號）"
  OUT=$(cd "$R" && bash scripts/backport-register.sh --seal "$t-backport-v0.2.0" 2>&1); g worktree remove --force "$BW"; done
rel
chk "ER 前置 backport → v0.2.0-rc.2"                       last_re '^RELEASE PASS v0\.2\.0-rc\.2$'
task ZT-906 swe-1 b.rs "B v1"; rel
chk "ER 前置 開放線 v0.3.0-rc.1（從 main 切，沒有 backport 內容）"  bash -c 'grep -q "RELEASE PASS v0.3.0-rc.1" <<<"$1" && ! git -C "$2" cat-file -e v0.3.0-rc.1:oh-my-moda/crates/oh-my-moda-cli/src/ZT-905.rs 2>/dev/null' _ "$OUT" "$R"
fwd() { # <TaskID>：RELEASE-v0.2.0-<id> 從 main 開、cherry-pick -x backport commit、一般批次合入 main → 合併 sha
  local fw=$R-wt/fw-$1 bwb; g worktree add -q -b "RELEASE-v0.2.0-$1" "$fw" main; git -C "$fw" cherry-pick -x "$1-backport-v0.2.0" >/dev/null
  BN=$((BN+1)); bwb=$R-wt/batch-$BN; g worktree add -q -b "batch-$BN" "$bwb" main
  git -C "$bwb" merge -q --no-ff "RELEASE-v0.2.0-$1" -m "Merge branch 'RELEASE-v0.2.0-$1' into batch-$BN"; g merge -q --ff-only "batch-$BN"
  g worktree remove --force "$fw"; g worktree remove --force "$bwb"; g branch -q -D "batch-$BN"
  g log --merges --format=%H --grep "^Merge branch 'RELEASE-v0.2.0-$1'" main | head -1; }
m5=$(fwd ZT-905); rc2=$(tagc v0.2.0-rc.2); np=$(grep -c . "$G/push.log")
rel
chk "ER 無差異：v0.2.0 印內容相同、不出 rc"                out_has "RELEASE SKIP v0.2.0 內容相同，不出 rc（套用 1 項後 tree 與 v0.2.0-rc.2 相同"
chk "ER 無差異：沒有 v0.2.0-rc.3，最新 rc 仍是 rc.2"       bash -c '! git -C "$1" rev-parse -q --verify refs/tags/v0.2.0-rc.3 >/dev/null' _ "$R"
chk "ER 無差異：release/v0.2.0 留在 rc.2"                  br_is_tag release/v0.2.0 v0.2.0-rc.2
chk "ER 無差異：並行槽仍是 0.2.0-rc.2（回歸／驗收判定維持有效）"  side_is 0.2.0 0.2.0-rc.2
b5=$(g log --first-parent --format=%H --grep "^Merge branch 'ZT-905-backport-v0.2.0'" v0.2.0-rc.2 | head -1)
chk "ER 無差異：forward-merge 記為已含在 rc.2（承載＝真正帶入它的 ZT-905 backport 合併，不是 rc.2 頂端；PR #645 review）"  bash -c '[ -n "$3" ] && [ "$3" != "$4" ] && grep -qx "$2 $3" "$1"' _ "$(MANIF v0.2.0-rc.2)" "$m5" "$b5" "$rc2"
chk "ER 無差異：沒有推 release/v0.2.0"                     bash -c '! tail -n +$(( $2 + 1 )) "$1" | grep -q "^push --branch release/v0.2.0 "' _ "$G/push.log" "$np"
chk "ER 無差異：patrol.log 記內容相同"                      grepf "$R/docs/coordination/patrol.log" "v0.2.0 內容相同，不出 rc"
chk "ER 較新的線照挑（v0.3.0 有差異 → 新 rc 含 ZT-905 修正）"  bash -c 'grep -q "RELEASE PASS v0.3.0-rc.2" <<<"$1" && git -C "$2" show v0.3.0-rc.2:oh-my-moda/crates/oh-my-moda-cli/src/ZT-905.rs | grep -qx line=fix-ZT-905' _ "$OUT" "$R"
rel
chk "ER 重跑：v0.2.0 沒有新的相關變動（已記為含在 rc.2，不重試）"  out_has "RELEASE SKIP v0.2.0 沒有新的相關變動"
rel --dry-check
chk "ER --dry-check 不再 WOULD-RUN"                         bash -c '! grep -q "WOULD-RUN" <<<"$1"' _ "$OUT"
# 混合：無差異的 forward-merge（ZT-907）＋真修正（ZT-901 A v2）→ 照常出 rc
m7=$(fwd ZT-907); task ZT-901 swe-2 a.rs "A v2"
rel
chk "ER 混合：出 v0.2.0-rc.3 含 A v2"                      bash -c 'grep -q "RELEASE PASS v0.2.0-rc.3" <<<"$1" && git -C "$2" show v0.2.0-rc.3:oh-my-moda/crates/oh-my-moda-cli/src/a.rs | grep -qx "A v2"' _ "$OUT" "$R"
chk "ER 混合：rc.3 合併清單含 ZT-907 forward-merge"        grep -q "^$m7 " "$(MANIF v0.2.0-rc.3)"
# sha 鍵 backport、內容維持 rc 現狀（D-123 型：main 的修正與本線衝突，功能已在 rc）→ 待出版只有無差異的 backport → 不出 rc
task ZT-901 swe-3 a.rs "A v3"; m3=$(mergeof ZT-901 swe-3); k3=${m3:0:12}
OUT=$(cd "$R" && bash scripts/backport-register.sh "$k3" 0.2.0 2>&1); BW=$R-wt/$k3-backport-v0.2.0
git -C "$BW" commit -q --allow-empty -m "ZT-901: 維持 rc 現狀"; bh=$(git -C "$BW" rev-parse HEAD)
OUT=$(cd "$R" && bash scripts/backport-register.sh --seal "$k3-backport-v0.2.0" 2>&1); g worktree remove --force "$BW"
chk "ER sha 鍵無差異 backport 封存"                        last_re "^BACKPORT OK $k3-backport-v0\\.2\\.0 "
rc3=$(tagc v0.2.0-rc.3); rel
chk "ER sha 鍵無差異 backport：v0.2.0 不出 rc"              bash -c 'grep -q "RELEASE SKIP v0.2.0 內容相同，不出 rc" <<<"$1" && grep -qF "backport $2-backport-v0.2.0" <<<"$1" && ! git -C "$3" rev-parse -q --verify refs/tags/v0.2.0-rc.4 >/dev/null' _ "$OUT" "$k3" "$R"
chk "ER sha 鍵無差異 backport：合併記為含在 rc.3（承載不明 → same-tree:<rc.3>，不記 rc.3 commit）、登記 backport head"  bash -c 'grep -qx "$2 same-tree:$3" "$1" && grep -qx "$3 $4-backport-v0.2.0 $5" "$6"' _ "$(MANIF v0.2.0-rc.3)" "$m3" "$rc3" "$k3" "$bh" "$(ST)/release/same-tree-backports"
chk "ER sha 鍵：v0.3.0 照挑 A v3"                           bash -c 'git -C "$1" show "$(git -C "$1" tag -l "v0.3.0-rc.*" | sort -V | tail -1):oh-my-moda/crates/oh-my-moda-cli/src/a.rs" | grep -qx "A v3"' _ "$R"
rel --plan-picks 0.2.0
chk "ER sha 鍵：--plan-picks 不再列 backport／PICK（不擋、不重觸發）"  bash -c 'grep -q "PLAN-PICKS v0.2.0 picks=0 reverts=0" <<<"$1" && ! grep -q "BACKPORT-REJECT" <<<"$1"' _ "$OUT"
rel
chk "ER sha 鍵：重跑沒有新的相關變動"                       out_has "RELEASE SKIP v0.2.0 沒有新的相關變動"
# 間隔例外：已結案的 REGRESS 單不算；別條線的未結案單不算；本線未結案單才不等間隔
task ZT-901 swe-4 c4.rs "C v4"; h20=$(g rev-parse --short=9 "v0.2.0-rc.3^{commit}"); h30=$(g rev-parse --short=9 "$(lastrc 0.3.0)^{commit}")
relint() { OUT=$(cd "$R" && RELEASE_MIN_INTERVAL=7200 bash "$R/scripts/release.sh" 2>&1); echo "    \$ release.sh（間隔 120 分）→ $(tail -1 <<<"$OUT")"; }
regt() { printf '**Task ID:** REGRESS-%s\n\n## Reply\n%s\n' "$1" "$2" > "$R/handoff/REGRESS-$1-triage.md"; touch -d "@$(( $(date +%s) + 5 ))" "$R/handoff/REGRESS-$1-triage.md"; }
relint
chk "ER 間隔：沒有回歸單 → v0.2.0 等間隔"                   out_has "RELEASE SKIP v0.2.0 距 v0.2.0-rc.3 未滿 120 分鐘"
regt "$h20" '**結案：** rc.3 回歸重跑 PASS'
relint
chk "ER 間隔：已結案的本線 REGRESS 單（補寫結論）不算 → 仍等間隔"  out_has "RELEASE SKIP v0.2.0 距 v0.2.0-rc.3 未滿 120 分鐘"
rm -f "$R/handoff/REGRESS-$h20-triage.md"; regt "$h30" '調查中'
relint
chk "ER 間隔：別條線（v0.3.0）的未結案 REGRESS 單不算"       out_has "RELEASE SKIP v0.2.0 距 v0.2.0-rc.3 未滿 120 分鐘"
rm -f "$R/handoff/REGRESS-$h30-triage.md"; regt "$h20" '已派修正單'
relint
chk "ER 間隔：本線未結案 REGRESS 單 → 不等間隔出 rc.4"       out_has "RELEASE PASS v0.2.0-rc.4"
rm -f "$R/handoff/REGRESS-$h20-triage.md"
# 每條線開跑前重讀計畫：v0.2.0 推送途中 PM 納入 DEVELOP-REGRESS 修正到 v0.3.0 → v0.3.0 這一輪就採用
task "DEVELOP-REGRESS-37237a7" swe-4 dr.rs "develop regress fix"; mD=$(g log --merges --format=%H --grep "^Merge branch 'DEVELOP-REGRESS-37237a7-swe-4'" main | head -1)
task ZT-901 swe-5 c5.rs "C v5"
printf 'printf "# 出版計畫（e2e）\\n\\n**納入：** %s@0.3.0\\n" > "%s/docs/releases/next.md"; git -C "%s" add docs/releases/next.md; git -C "%s" commit -q -m "release plan: e2e 途中納入" -- docs/releases/next.md\n' "${mD:0:12}" "$R" "$R" "$R" > "$G/plan-hook.sh"
sed -i "2i [ \"\${2:-}\" = release/v0.2.0 ] && [ -f \"$G/plan-hook.sh\" ] && { bash \"$G/plan-hook.sh\"; rm -f \"$G/plan-hook.sh\"; }" "$R/scripts/push-remote.sh"
rel
chk "ER 重讀計畫：hook 已在 v0.2.0 推送時執行"              bash -c '[ ! -e "$1" ] && git -C "$2" show main:docs/releases/next.md | grep -qF "**納入：** $3@0.3.0"' _ "$G/plan-hook.sh" "$R" "${mD:0:12}"
chk "ER 重讀計畫：v0.2.0 出 rc.5（不含 DEVELOP-REGRESS）"    bash -c 'grep -q "RELEASE PASS v0.2.0-rc.5" <<<"$1" && ! git -C "$2" cat-file -e v0.2.0-rc.5:oh-my-moda/crates/oh-my-moda-cli/src/dr.rs 2>/dev/null' _ "$OUT" "$R"
chk "ER 重讀計畫：v0.3.0 同一輪採用途中納入的 DEVELOP-REGRESS"  bash -c 'git -C "$1" cat-file -e "$(git -C "$1" tag -l "v0.3.0-rc.*" | sort -V | tail -1):oh-my-moda/crates/oh-my-moda-cli/src/dr.rs"' _ "$R"
# 記入後要拿掉（PR #645 review）：main revert 記入的合併／計畫排除記入的任務 → 精確 revert 帶入它的 commit，其他修正保留；承載不明 → FAIL 交 triage
SRCF=oh-my-moda/crates/oh-my-moda-cli/src
er_keep() { [ "$1" != "$2" ] && not_in_tree "$1" "$3" && in_tree "$1" ZT-907.rs && in_tree "$1" c5.rs; }   # <新 rc> <前一 rc> <應被拿掉的檔>
er_pre()  { in_tree "$1" ZT-908.rs && ! grep -qP "^- 任務：.*ZT-908" "$(RPT "$1")"; }
plan0="**納入：** ${mD:0:12}@0.3.0"
g revert --no-edit -m 1 "$m5" >/dev/null; r0=$(lastrc 0.2.0); rel
r1=$(lastrc 0.2.0)
chk "ER main revert：新 rc 不含 ZT-905、ZT-907 與其他修正仍在（revert 的是 ZT-905 backport 合併，不是 rc.2 頂端）"  er_keep "$r1" "$r0" ZT-905.rs
chk "ER main revert：報告 revert 列是 ZT-905 backport 合併（main已revert）"  grep -qP "^- revert：.*${b5:0:7} \S+（main已revert）" "$(RPT "$r1")"
# 補記任務：先修本線的 backport（任務尚未歸線）→ rc；之後任務合入 main 並納入本線 → 內容相同不出 rc，任務補進該 rc 報告「- 任務：」
OUT=$(cd "$R" && bash scripts/backport-register.sh ZT-908 0.2.0 2>&1); BW=$R-wt/ZT-908-backport-v0.2.0
printf 'line=fix-ZT-908\n' > "$BW/$SRCF/ZT-908.rs"; git -C "$BW" add -A; git -C "$BW" commit -q -m "fix: 先修本線"
OUT=$(cd "$R" && bash scripts/backport-register.sh --seal ZT-908-backport-v0.2.0 2>&1); g worktree remove --force "$BW"
rel; r8=$(lastrc 0.2.0); b8=$(g log --first-parent --format=%H --grep "^Merge branch 'ZT-908-backport-v0.2.0'" "$r8" | head -1)
chk "ER 補記任務前置：ZT-908 backport 出 rc，報告任務欄沒有 ZT-908"  er_pre "$r8"
task ZT-908 swe-1 ZT-908.rs "line=fix-ZT-908"; m8=$(mergeof ZT-908 swe-1)
setplan "$plan0 ZT-908@0.2.0"; rel   # 納入欄只有一行（整欄）
chk "ER 補記任務：v0.2.0 內容相同不出 rc"                    bash -c 'grep -q "RELEASE SKIP v0.2.0 內容相同，不出 rc" <<<"$1" && [ "$(git -C "$2" tag -l "v0.2.0-rc.*" | sort -V | tail -1)" = "$3" ]' _ "$OUT" "$R" "$r8"
chk "ER 補記任務：$r8 報告「- 任務：」補上 ZT-908 並已 commit（promote_check 涵蓋）"  bash -c 'grep -qP "^- 任務：.*ZT-908" "$1" && git -C "$2" diff --quiet -- "$1" && git -C "$2" log -1 --format=%s -- "$1" | grep -q "內容相同記入"' _ "$(RPT "$r8")" "$R"
chk "ER 補記任務：承載＝$r8 的 ZT-908 backport 合併"           grep -qx "$m8 $b8" "$(MANIF "$r8")"
setplan "$plan0" '**排除：** ZT-908'; rel; r9=$(lastrc 0.2.0)
chk "ER 計畫排除記入的任務 → 新 rc 不含 ZT-908、ZT-907 與其他修正仍在"  er_keep "$r9" "$r8" ZT-908.rs
chk "ER 計畫排除：報告 revert 列是 ZT-908 backport 合併"      grepf "$(RPT "$r9")" "${b8:0:7} ZT-908（計畫排除）"
# 承載不明（sha 鍵維持 rc 現狀的 ZT-901 合併 m3）要 revert → 不拿基底 rc commit 去 revert，FAIL 交 triage（以 backport 取代）
setplan "$plan0" '**排除：** ZT-908 ZT-901'
rel --plan-picks 0.2.0
chk "ER 承載不明：--plan-picks 列 BACKPORT-REJECT（以 backport 取代）"  bash -c 'grep -q "BACKPORT-REJECT .*ZT-901 的合併 $2（計畫排除）要 revert" <<<"$1" && grep -qF "backport-register.sh $2 0.2.0" <<<"$1"' _ "$OUT" "${m3:0:12}"
rel
chk "ER 承載不明：出版 FAIL、不出新 rc"                       bash -c 'grep -qP "^RELEASE FAIL v0\.2\.0-rc\.\d+ backport 分支不合規：.*ZT-901 的合併 $2" <<<"$1" && [ "$(git -C "$3" tag -l "v0.2.0-rc.*" | sort -V | tail -1)" = "$4" ]' _ "$OUT" "${m3:0:12}" "$R" "$r9"
# 承載不明的項目出版 FAIL 不擋 --promote → promote-check 須 WAIT（PR #645 review 第 2 輪；計畫排除、main revert 各一）
PROMOTE_AFTER=0 rel --promote-check
chk "ER 承載不明（計畫排除）：promote-check WAIT，列出該合併並要求 backport 取代"  bash -c 'grep -q "^PCHECK 0.2.0 mainline WAIT v0.2.0-rc" <<<"$1" && grep -qF "承載不明、須以 backport 取代 revert 的合併（ZT-901 $2（計畫排除）" <<<"$1"' _ "$OUT" "${m3:0:12}"
setplan "$plan0" '**排除：** ZT-908'; g revert --no-edit -m 1 "$m3" >/dev/null
PROMOTE_AFTER=0 rel --promote-check
chk "ER 承載不明（main revert）：promote-check WAIT，列出該合併並要求 backport 取代"  bash -c 'grep -q "^PCHECK 0.2.0 mainline WAIT v0.2.0-rc" <<<"$1" && grep -qF "承載不明、須以 backport 取代 revert 的合併（ZT-901 $2（main已revert）" <<<"$1"' _ "$OUT" "${m3:0:12}"
rel --plan-picks 0.2.0
chk "ER 承載不明：BACKPORT-REJECT 要求舊 backport 分支仍在時先由 lead 刪除"  bash -c 'grep -qF "（分支 $2-backport-v0.2.0——改以 TaskID 登記則 ZT-901-backport-v0.2.0——已存在時，先由 lead 刪除舊分支與 worktree 再登記）" <<<"$1"' _ "$OUT" "$k3"
# 復原：舊的 sha 鍵無差異 backport 分支仍在 → 登記被拒 → lead 刪除舊分支與 worktree → 重新登記、swe 做 revert（內容不在本線＝空 commit）、--seal → 出新 rc
OUT=$(cd "$R" && bash scripts/backport-register.sh "$k3" 0.2.0 2>&1)
chk "ER 復原：舊 backport 分支仍在 → backport-register.sh 拒絕"  bash -c 'grep -qF "分支 $2-backport-v0.2.0 已存在（要重做請先由 lead 刪除該分支與 worktree）" <<<"$1"' _ "$OUT" "$k3"
g worktree prune; g branch -q -D "$k3-backport-v0.2.0"
OUT=$(cd "$R" && bash scripts/backport-register.sh "$k3" 0.2.0 2>&1); BW=$R-wt/$k3-backport-v0.2.0
git -C "$BW" commit -q --allow-empty -m "ZT-901: revert ${m3:0:12}（main 已 revert；內容不在本線）"
OUT=$(cd "$R" && bash scripts/backport-register.sh --seal "$k3-backport-v0.2.0" 2>&1); g worktree remove --force "$BW"
chk "ER 復原：刪除舊分支後重新登記並封存"                     last_re "^BACKPORT OK $k3-backport-v0\\.2\\.0 "
task ZT-901 swe-6 c6.rs "C v6"; rel; r10=$(lastrc 0.2.0)
chk "ER 復原：出新 rc（含 C v6、ZT-907 仍在、不含 A v3）"      bash -c 'grep -qP "^RELEASE PASS (.* )?$2( |$)" <<<"$1" && [ "$2" != "$3" ] && git -C "$4" cat-file -e "$2:$5/c6.rs" && git -C "$4" cat-file -e "$2:$5/ZT-907.rs" && ! git -C "$4" show "$2:$5/a.rs" | grep -qx "A v3"' _ "$OUT" "$r10" "$r9" "$R" "$SRCF"
chk "ER 復原：新 rc 合併清單不再含 ZT-901 的 $k3（backport 取代 revert）"  bash -c '! grep -q "^$2 " "$1"' _ "$(MANIF "$r10")" "$m3"
PROMOTE_AFTER=0 rel --promote-check
chk "ER 復原：promote-check 不再因承載不明 WAIT"              bash -c 'grep -q "^PCHECK 0.2.0 mainline " <<<"$1" && ! grep -qF "承載不明" <<<"$1" && ! grep -qF "$2" <<<"$1"' _ "$OUT" "${m3:0:12}"
echo "== VF ommd --version 新格式「<版號> (oh my jet)」（PR #573 起；REBRAND-version-check）：部署、回歸固定副本都接受，版號仍完全相等"
fresh vf
echo new > "$G/deploy-ci-fmt"
task ZT-901 swe-1 a.rs "A v1"; rel
chk "VF 新格式 rc.1 → RELEASE PASS"                         last_re '^RELEASE PASS v0\.2\.0-rc\.1$'
chk "VF deployed.json version＝「0.2.0-rc.1 (oh my jet)」"   bash -c '[ "$(jq -r .version "$1")" = "0.2.0-rc.1 (oh my jet)" ] && [ "$(jq -r .semver "$1")" = 0.2.0-rc.1 ]' _ "$(ST)/deployed.json"
mkdir -p "$G/acc"; printf '#!/usr/bin/env bash\necho "PASS 1 ok"\n' > "$G/acc/ZT-901.sh"
OUT=$(cd "$R" && REGRESS_DIR=$G/acc REGRESS_DRY=$G/regress.md bash scripts/regress-acceptance.sh --force 2>&1)
chk "VF 回歸：regress_pin 接受新格式，報告首行記「0.2.0-rc.1 (oh my jet)」"  bash -c 'head -1 "$1" | grep -qF "（$2 0.2.0-rc.1 (oh my jet)（固定副本 sha256 " && grep -q "^| ZT-901 | PASS" "$1"' _ "$G/regress.md" "$HOME/.cargo/bin/ommd"
echo newbad > "$G/deploy-ci-fmt"
task ZT-902 swe-1 b.rs "B v1"; rel
chk "VF 新格式但版號不符（假執行檔印 v0.3.0-rc.10，預期 v0.3.0-rc.1）→ deploy-ommd.sh --version 不符、RELEASE FAIL、沒有 v0.3.0-rc.1 tag"  bash -c 'grep -q "^RELEASE FAIL v0.3.0-rc.1" <<<"$(tail -1 <<<"$1")" && grep -qF -- "--version 不符" <<<"$1" && ! git -C "$2" rev-parse -q --verify refs/tags/v0.3.0-rc.1 >/dev/null' _ "$OUT" "$R"

echo "== NC 全程：本機不編譯（使用者 2026-12-10）——所有案例都沒有呼叫 cargo"
chk "NC 假 cargo 從未被呼叫（$E_LOG/cargo.log 不存在）"     fmissing "$E_LOG/cargo.log"
e2e_safe_end
e2e_finish
