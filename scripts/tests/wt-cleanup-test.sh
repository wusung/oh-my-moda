#!/usr/bin/env bash
# scripts/wt-cleanup.sh 離線測試：拋棄式 repo＋worktree、假 herdr／gh（PATH 前置），以 WT_CLEANUP_ROOT／WT_CLEANUP_DIR 指向暫存目錄。
# 規則正本：.claude/skills/oh-my-moda-workflow/reference/lifecycle.md §7（worktree 清理）。
# 覆蓋：MERGED／STALE／ACTIVE（herdr cwd、行程 cwd、未提交改動、gitignored 檔、分支自己的開著 PR、進行中批次單、開著的批次 PR、
#       未結合併單、未結 verify-fail、未結派工單、< 6 小時）／KEEP（受保護名稱、6～24 小時、剛派工未 commit）／SKIP（名稱含 |）／
#       ORPHAN（不明目錄、prunable）；*-swe-ommd 交 SWEOMMD（wt_sweommd.py，細節見 test_wt_sweommd.py；此處只驗串接）；dry-run 不改任何東西；--apply 只刪該刪的；
#       有改動不刪；target 符號連結（路徑逃逸）拒絕；herdr／gh 失敗時 --apply 拒絕；apply 時重查發現使用中 → SKIP、PARTIAL、exit 1。
# 用法：bash scripts/tests/wt-cleanup-test.sh   最後一行：WT-CLEANUP-TEST PASS <n> | WT-CLEANUP-TEST FAIL <失敗數>/<總數>
# shellcheck disable=SC2034   # s0／s1／rc 在 chk 的 eval 字串內使用
set -u
SRC=$(cd "$(dirname "$0")/../.." && pwd)
S=$SRC/scripts/wt-cleanup.sh
T=$(mktemp -d "${TMPDIR:-/tmp}/wt-cleanup-test.XXXXXX") || { echo "WT-CLEANUP-TEST FAIL mktemp"; exit 1; }
SLEEPER=""
trap '[ -n "$SLEEPER" ] && kill "$SLEEPER" 2>/dev/null; [ -n "${WT_CLEANUP_TEST_KEEP:-}" ] && cp "$T"/out* "$WT_CLEANUP_TEST_KEEP"/; rm -rf "$T"' EXIT
pass=0; fail=0
ok() { pass=$((pass + 1)); echo "PASS $1"; }
ng() { fail=$((fail + 1)); echo "FAIL $1：$2"; }
chk() { if eval "$2"; then ok "$1"; else ng "$1" "$2"; fi; }

export HOME=$T/home GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=$T/home/.gitconfig
unset XDG_STATE_HOME   # 登記路徑規則：${XDG_STATE_HOME:-$HOME/.local/state}/oh-my-moda/active；測試固定用 HOME 下的路徑
mkdir -p "$HOME" "$T/bin"
printf '[user]\n\tname = t\n\temail = t@example.invalid\n[init]\n\tdefaultBranch = main\n' > "$GIT_CONFIG_GLOBAL"
R=$T/repo; W=$T/repo-wt; mkdir -p "$R" "$W"
# git 日期一律用「epoch +0000」（不帶時區的字串 git 與 date 解讀可能不同）
NOWE=$(date +%s); OLD="$((NOWE - 3 * 86400)) +0000"; MID="$((NOWE - 12 * 3600)) +0000"
# 假 herdr：HERDR_FAIL=1 時失敗；否則回 $T/herdr-cwds 每行一個 cwd；
#   HERDR_LATE=<路徑>：第 2 次起的呼叫多回這個 cwd（模擬分類後、動作前有 agent 進入）
cat > "$T/bin/herdr" <<EOF
#!/usr/bin/env bash
[ -n "\${HERDR_FAIL:-}" ] && exit 1
[ "\$1 \$2" = "tab list" ] && { echo '{"result":{"tabs":[]}}'; exit 0; }
[ "\$1 \$2" = "pane list" ] || exit 1
n=\$(cat "$T/herdr-n" 2>/dev/null || echo 0); n=\$((n + 1)); echo \$n > "$T/herdr-n"
{ cat "$T/herdr-cwds"; [ -n "\${HERDR_LATE:-}" ] && [ \$n -ge 2 ] && echo "\$HERDR_LATE"; } | jq -Rn '{result:{panes:[inputs|select(length>0)|{cwd:.,foreground_cwd:.}]}}'
EOF
# 假 gh：GH_FAIL=1 時失敗；pr list 回 $T/gh-open 的 headRefName
cat > "$T/bin/gh" <<EOF
#!/usr/bin/env bash
[ -n "\${GH_FAIL:-}" ] && exit 1
[ "\$1 \$2" = "pr list" ] || exit 1
cat "$T/gh-open"
EOF
chmod +x "$T/bin/herdr" "$T/bin/gh"; : > "$T/gh-open"
export PATH=$T/bin:$PATH

cd "$R" || exit 1
git init -q . && mkdir -p handoff docs/batches oh-my-moda/docs/requirements && echo base > oh-my-moda/a.txt && printf 'target\nCargo.lock\n.env\n' > oh-my-moda/.gitignore
printf '| ID | Source | Item | Status |\n|----|----|----|----|\n| SA-907 | sa | x | In Progress |\n| SA-908 | sa | y | Done |\n' > oh-my-moda/docs/requirements/backlog.md
GIT_COMMITTER_DATE=$OLD GIT_AUTHOR_DATE=$OLD git add -A && GIT_COMMITTER_DATE=$OLD GIT_AUTHOR_DATE=$OLD git commit -qm base
# mk <名稱> <old|mid|new> <merged|unmerged|nocommit> [branch 名稱]
mk() {
  local n=$1 age=$2 st=$3 b=${4:-$1} d
  case $age in old) d=$OLD ;; mid) d=$MID ;; new) d="$NOWE +0000" ;; esac
  GIT_COMMITTER_DATE=$d GIT_AUTHOR_DATE=$d git -C "$R" worktree add -q -b "$b" "$W/$n" main
  if [ "$st" != nocommit ]; then
    echo "$n" > "$W/$n/oh-my-moda/$n.txt"
    git -C "$W/$n" add -A && GIT_COMMITTER_DATE=$d GIT_AUTHOR_DATE=$d git -C "$W/$n" commit -qm "$n change"
  fi
  [ "$st" = merged ] && GIT_COMMITTER_DATE=$d GIT_AUTHOR_DATE=$d git -C "$R" merge -q --no-ff --no-edit "$b"
  mkdir -p "$W/$n/oh-my-moda/target/debug" && head -c 4096 /dev/zero > "$W/$n/oh-my-moda/target/debug/blob"
  find "$W/$n" -path "$W/$n/.git" -prune -o -exec touch -h -d "@${d% *}" {} + ; }
mk merged1 old merged;   echo lock > "$W/merged1/oh-my-moda/Cargo.lock"; touch -d "@${OLD% *}" "$W/merged1/oh-my-moda/Cargo.lock"   # cargo 產生的 Cargo.lock（gitignored）不算改動
mk stale1 old unmerged
mk dirty1 old merged;    echo x > "$W/dirty1/oh-my-moda/untracked.txt"
mk recent1 new unmerged
mk mid1 mid unmerged
mk cwd1 old merged;      echo "$W/cwd1/oh-my-moda" > "$T/herdr-cwds"
mk proc1 old merged;     (cd "$W/proc1/oh-my-moda" && exec sleep 300) & SLEEPER=$!
mk batch1 old unmerged SA-901-swe-1
printf '| Task ID | 合併單 | 分支 | worktree |\n|---|---|---|---|\n| SA-901 | x | SA-901-swe-1 | %s |\n' "$W/batch1" > "$R/handoff/BATCH-20991231-0000-platform.md"
mk pr1 old unmerged SA-902-swe-1
printf '| Task ID |\n|---|\n| SA-902 | x | SA-902-swe-1 | %s |\n' "$W/pr1" > "$R/handoff/BATCH-20991231-0001-platform.md"
echo report > "$R/docs/batches/20991231-0001.md"; git -C "$R" add docs/batches && GIT_COMMITTER_DATE=$OLD git -C "$R" commit -qm report
echo batch-20991231-0001 > "$T/gh-open"
mk mr1 old unmerged SA-903-swe-1;  printf '**Task ID:** SA-903\n**Worktree:** %s\n' "$W/mr1" > "$R/handoff/SA-903-merge-platform.md"
mk vf1 old merged SA-904-swe-1;    printf "分支 SA-904-swe-1 失敗：%s\n" "$W/vf1" > "$R/handoff/SA-904-verify-fail.md"
mk vf2 old merged SA-904-swe-2     # 同任務另一個 worktree：verify-fail 沒提到它 → 不算
mk escape1 old unmerged
mkdir -p "$T/outside" && echo keep > "$T/outside/precious" && rm -rf "$W/escape1/oh-my-moda/target" && ln -s "$T/outside" "$W/escape1/oh-my-moda/target"
mk X-1-swe-ommd old merged                     # *-swe-ommd 交 SWEOMMD：只有 2 個 → 都是最近 2 個 KEEP
mk SA-905-swe-ommd old unmerged; printf '**Worktree:** %s\n' "$W/SA-905-swe-ommd" > "$R/handoff/SA-905-merge-platform.md"   # SWEOMMD KEEP（不走 STALE）
mk ign1 old merged;      echo SECRET=1 > "$W/ign1/oh-my-moda/.env"; touch -d "@${OLD% *}" "$W/ign1/oh-my-moda/.env"    # gitignored 檔 → ACTIVE（審查實測 .env 被刪）
mk fresh1 old nocommit                          # 剛派工、沒有自己的 commit → KEEP（不是 MERGED）
mk pr2 old unmerged SA-906-swe-1;  echo SA-906-swe-1 >> "$T/gh-open"   # 分支自己的 PR 開著
mk disp1 old merged SA-907-swe-1;  echo "派工 $W/disp1" > "$R/handoff/SA-907-swe-1.md"   # 派工單比 commit 新、backlog In Progress → ACTIVE
mk disp2 old merged SA-908-swe-1;  echo "派工 $W/disp2" > "$R/handoff/SA-908-swe-1.md"   # 同上但 backlog Done → MERGED
mk victim old merged;    echo x > "$W/victim/oh-my-moda/u.txt"
mk "pipe|victim" old merged pipe-br               # 名稱含 |（審查 H5：舊版 --apply 會作用到 victim）→ SKIP
mk late1 old merged                             # apply 時重查發現使用中 → SKIP
mk batch-20991231-0002 old merged
mk develop old merged develop-br
mk release-v1.0.0 old merged release-br
mkdir -p "$W/junkdir" && echo j > "$W/junkdir/f"
mk gone1 old merged; rm -rf "${W:?}/gone1"
# D-187：假 /proc（PROC_GUARD_PROC）。4242＝讀不到 cwd／exe 的 ommd，PWD 在 ommd1 內 → ommd1 ACTIVE；
# 4243＝讀不到 cwd／exe 的 sshd-session、無證據 → 只印 UNKNOWN，不擋任何候選
mk ommd1 old merged
FP=$T/fakeproc; mkdir -p "$FP/4242" "$FP/4243"; U=$(id -u)
printf 'Name:\tommd\nUid:\t%s\t%s\t%s\t%s\n' "$U" "$U" "$U" "$U" > "$FP/4242/status"; printf '4242 (ommd) S 1 4242\n' > "$FP/4242/stat"
printf 'ommd\n' > "$FP/4242/comm"; printf 'ommd\0--interactive\0' > "$FP/4242/cmdline"; printf 'PWD=%s\0' "$W/ommd1/oh-my-moda" > "$FP/4242/environ"
echo x > "$FP/4242/cwd"; echo x > "$FP/4242/exe"
printf 'Name:\tsshd-session\nUid:\t%s\t%s\t%s\t%s\n' "$U" "$U" "$U" "$U" > "$FP/4243/status"; printf '4243 (sshd-session) S 1 4243\n' > "$FP/4243/stat"
printf 'sshd-session\n' > "$FP/4243/comm"; printf 'sshd-session\0' > "$FP/4243/cmdline"; : > "$FP/4243/environ"
echo x > "$FP/4243/cwd"; echo x > "$FP/4243/exe"
cd "$T" || exit 1

export WT_CLEANUP_ROOT=$R WT_CLEANUP_DIR=$W PROC_GUARD_PROC=$FP
snap() { (cd "$T" && find repo repo-wt outside -printf '%p %s\n' 2>/dev/null | sort; git -C "$R" branch --list | sort; git -C "$R" worktree list --porcelain) | sha256sum; }
line() { grep -F "$W/$1 " "$T/out" | grep -E '^[A-Z]+ ' | head -1; }
cls() { line "$1" | cut -d' ' -f1; }

# ── dry-run ───────────────────────────────────────────────────────────
s0=$(snap)
bash "$S" > "$T/out" 2>&1; rc=$?
chk "dry-run exit 0" '[ $rc = 0 ]'
chk "dry-run 不改任何檔案／分支／worktree" '[ "$(snap)" = "$s0" ]'
chk "最後一行 WT-CLEANUP DRY" 'tail -1 "$T/out" | grep -qE "^WT-CLEANUP DRY merged=[0-9]+ stale=[0-9]+ active=[0-9]+ orphan=[0-9]+ freed=[0-9.]+GB$"'
for c in "merged1 MERGED" "stale1 STALE" "dirty1 ACTIVE" "recent1 ACTIVE" "mid1 KEEP" "cwd1 ACTIVE" "proc1 ACTIVE" "batch1 ACTIVE" "pr1 ACTIVE" \
         "mr1 ACTIVE" "vf1 ACTIVE" "vf2 MERGED" "escape1 ACTIVE" "X-1-swe-ommd SWEOMMD" "SA-905-swe-ommd SWEOMMD" "ign1 ACTIVE" "fresh1 KEEP" \
         "pr2 ACTIVE" "disp1 ACTIVE" "disp2 MERGED" "victim ACTIVE" "late1 MERGED" "ommd1 ACTIVE" "batch-20991231-0002 KEEP" "develop KEEP" "release-v1.0.0 KEEP" \
         "junkdir ORPHAN" "gone1 ORPHAN"; do
  n=${c% *}; want=${c#* }; got=$(cls "$n"); chk "分類 $n = $want（實得 ${got:-無}）" '[ "$got" = "$want" ]'
done
chk "理由：未提交改動" 'line dirty1 | grep -q 未提交'
chk "理由：開著的 PR／批次" 'line pr1 | grep -q 批次'
chk "理由：target 不合格" 'line escape1 | grep -q 不合格'
chk "理由：gitignored 檔列出 .env" 'line ign1 | grep -q "gitignored 檔：oh-my-moda/.env"'
chk "理由：讀不到 cwd／exe 的 ommd pid 4242（D-187）" 'line ommd1 | grep -q "pid 4242"'
chk "UNKNOWN 行印出 pid 4243（不靜默略過）" 'grep -q "^UNKNOWN pid=4243 " "$T/out"'
chk "理由：分支自己的 PR" 'line pr2 | grep -q "分支有開著的 PR"'
chk "理由：派工單未結" 'line disp1 | grep -q 派工單未結'
chk "名稱含 | → SKIP（%q 輸出）" 'grep -q "^SKIP .*pipe\\\\|victim .*名稱含不允許" "$T/out"'
chk "主 tree 不列出" '! grep -qE "^[A-Z]+ $R " "$T/out"'
chk "計數 merged=4 stale=1 active=14 orphan=2；SWEOMMD keep=2" 'tail -1 "$T/out" | grep -q "merged=4 stale=1 active=14 orphan=2" && grep -q "^SWEOMMD-TOTAL keep=2 exempt=0 backup=0 remove=0 " "$T/out"'

# ── herdr 失敗時 --apply 拒絕 ─────────────────────────────────────────
s1=$(snap)
HERDR_FAIL=1 bash "$S" --apply > "$T/out2" 2>&1; rc=$?
chk "herdr 失敗 --apply 拒絕（exit 1、WT-CLEANUP FAIL）" '[ $rc = 1 ] && tail -1 "$T/out2" | grep -q "^WT-CLEANUP FAIL"'
chk "herdr 失敗時不改任何東西" '[ "$(snap)" = "$s1" ]'
GH_FAIL=1 bash "$S" --apply > "$T/out2b" 2>&1; rc=$?
chk "gh 失敗 --apply 拒絕" '[ $rc = 1 ] && tail -1 "$T/out2b" | grep -q "^WT-CLEANUP FAIL.*gh"'
chk "gh 失敗時不改任何東西" '[ "$(snap)" = "$s1" ]'

# ── --apply ───────────────────────────────────────────────────────────
rm -f "$T/herdr-n"
HERDR_LATE=$W/late1/oh-my-moda bash "$S" --apply > "$T/out3" 2>&1; rc=$?
chk "--apply 有 SKIP → PARTIAL、exit 1、實際執行數" '[ $rc = 1 ] && tail -1 "$T/out3" | grep -q "^WT-CLEANUP PARTIAL merged=3 stale=1 pruned=1 skipped=1 "'
chk "apply 時重查發現使用中 → SKIP、不刪" 'grep -q "^SKIP $W/late1 執行前重查變成 ACTIVE" "$T/out3" && [ -d "$W/late1/oh-my-moda/target" ]'
chk "MERGED worktree 已移除" '[ ! -e "$W/merged1" ] && [ ! -e "$W/vf2" ] && [ ! -e "$W/disp2" ]'
chk "名稱含 | 者與 victim 都沒被動" '[ -d "$W/pipe|victim/oh-my-moda/target" ] && [ -f "$W/victim/oh-my-moda/u.txt" ] && [ -d "$W/victim/oh-my-moda/target" ]'
chk "gitignored .env 沒被刪" '[ -f "$W/ign1/oh-my-moda/.env" ]'
chk "剛派工的 worktree 與分支保留" '[ -d "$W/fresh1" ] && git -C "$R" rev-parse -q --verify refs/heads/fresh1 >/dev/null'
chk "SWEOMMD 保留的 2 個不動（含 target）" '[ -d "$W/SA-905-swe-ommd/oh-my-moda/target" ] && [ -d "$W/X-1-swe-ommd/oh-my-moda/target" ] && grep -q "^SWEOMMD-DONE removed=0 " "$T/out3"'
chk "MERGED 分支已刪" '! git -C "$R" rev-parse -q --verify refs/heads/merged1 >/dev/null && ! git -C "$R" rev-parse -q --verify refs/heads/SA-904-swe-2 >/dev/null'
chk "STALE 只刪 target、保留原始碼與分支" '[ ! -e "$W/stale1/oh-my-moda/target" ] && [ -f "$W/stale1/oh-my-moda/stale1.txt" ] && git -C "$R" rev-parse -q --verify refs/heads/stale1 >/dev/null'
chk "有改動者不刪（含 target）" '[ -f "$W/dirty1/oh-my-moda/untracked.txt" ] && [ -d "$W/dirty1/oh-my-moda/target" ]'
for n in recent1 mid1 cwd1 proc1 batch1 pr1 mr1 vf1 pr2 disp1 batch-20991231-0002 develop release-v1.0.0; do
  chk "ACTIVE／KEEP 不動：$n" '[ -d "$W/$n/oh-my-moda/target" ]'
done
chk "路徑逃逸拒絕：符號連結目標內容保留" '[ -f "$T/outside/precious" ] && [ -L "$W/escape1/oh-my-moda/target" ]'
chk "不明目錄不刪" '[ -f "$W/junkdir/f" ]'
chk "prunable 已清登記" '! git -C "$R" worktree list --porcelain | grep -q "$W/gone1"'
chk "動作行 DO worktree remove" 'grep -q "^DO worktree remove $W/merged1" "$T/out3"'

# ── 冪等：再跑一次 dry-run 沒有可刪的 ───────────────────────────────
bash "$S" > "$T/out4" 2>&1
chk "再跑 dry-run 只剩 late1（merged=1 stale=0）" 'tail -1 "$T/out4" | grep -q "merged=1 stale=0"'

# ── ommd 登記（D-187）：/proc 讀不到 ommd 的 cwd，只能靠登記。假 /proc（OMMD_ACTIVE_PROC）＋假登記，不讀真實行程 ──
# 存活且 pid_start 相符 → late1 ACTIVE、不刪；pid_start 不符（pid 重用）→ 照舊 MERGED；登記格式錯誤 → --apply 拒絕
PROC=$T/fakeproc; REG=$HOME/.local/state/oh-my-moda/active
mkdir -p "$PROC/4242" "$REG"
printf '4242 (ommd) S %s777\n' "$(printf '0 %.0s' {1..18})" > "$PROC/4242/stat"
printf '777\t%s\n' "$W/late1/oh-my-moda" > "$REG/4242"
OMMD_ACTIVE_PROC=$PROC bash "$S" > "$T/out5" 2>&1
cls_in() { grep -F "$W/$2 " "$1" | grep -E '^[A-Z]+ ' | head -1 | cut -d' ' -f1; }   # 指定輸出檔的類別
chk "登記存活（pid_start 相符）→ late1 ACTIVE" '[ "$(cls_in "$T/out5" late1)" = ACTIVE ]'
OMMD_ACTIVE_PROC=$PROC bash "$S" --apply > "$T/out6" 2>&1; rc=$?
chk "登記存活時 --apply 不刪 late1 目錄" '[ $rc = 0 ] && [ -d "$W/late1" ] && ! grep -q "DO worktree remove $W/late1" "$T/out6"'
printf '999\t%s\n' "$W/late1/oh-my-moda" > "$REG/4242"
OMMD_ACTIVE_PROC=$PROC bash "$S" > "$T/out7" 2>&1
chk "pid_start 不符（pid 重用）→ 不視為使用中（late1 MERGED）" '[ "$(cls_in "$T/out7" late1)" = MERGED ]'
printf 'garbage\n' > "$REG/4242"
s8=$(snap)
OMMD_ACTIVE_PROC=$PROC bash "$S" --apply > "$T/out8" 2>&1; rc=$?
chk "登記格式錯誤 --apply 拒絕（exit 1、WT-CLEANUP FAIL）且不改東西" '[ $rc = 1 ] && tail -1 "$T/out8" | grep -q "^WT-CLEANUP FAIL.*登記" && [ "$(snap)" = "$s8" ]'
rm -rf "$REG"; echo x > "$REG"   # 登記目錄不可讀（此處以「非目錄」模擬）→ 拒絕 --apply
s9=$(snap)
OMMD_ACTIVE_PROC=$PROC bash "$S" --apply > "$T/out10" 2>&1; rc=$?
chk "登記目錄不可讀 --apply 拒絕且不改東西" '[ $rc = 1 ] && tail -1 "$T/out10" | grep -q "^WT-CLEANUP FAIL.*登記" && [ "$(snap)" = "$s9" ]'
rm -f "$REG"
bash "$S" > "$T/out9" 2>&1
chk "無登記（刪除後）→ late1 照舊 MERGED" '[ "$(cls_in "$T/out9" late1)" = MERGED ]'

total=$((pass + fail))
if [ $fail = 0 ]; then echo "WT-CLEANUP-TEST PASS $total"; exit 0; fi
echo "WT-CLEANUP-TEST FAIL $fail/$total"; exit 1
