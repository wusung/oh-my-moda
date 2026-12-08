#!/usr/bin/env bash
# scripts/wt-cleanup.sh 離線測試：拋棄式 repo＋worktree、假 herdr／gh（PATH 前置），以 WT_CLEANUP_ROOT／WT_CLEANUP_DIR 指向暫存目錄。
# 規則正本：.claude/skills/oh-my-moda-workflow/reference/lifecycle.md §7（worktree 清理）。
# 覆蓋：MERGED／STALE／ACTIVE（herdr cwd、行程 cwd、未提交改動、進行中批次單、開著的批次 PR、未結合併單、未結 verify-fail、< 6 小時）／
#       KEEP（受保護名稱、6～24 小時）／ORPHAN（不明目錄、prunable）；dry-run 不改任何東西；--apply 只刪該刪的；
#       有改動不刪；target 符號連結（路徑逃逸）拒絕；herdr 失敗時 --apply 拒絕。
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
mkdir -p "$HOME" "$T/bin"
printf '[user]\n\tname = t\n\temail = t@example.invalid\n[init]\n\tdefaultBranch = main\n' > "$GIT_CONFIG_GLOBAL"
R=$T/repo; W=$T/repo-wt; mkdir -p "$R" "$W"
# git 日期一律用「epoch +0000」（不帶時區的字串 git 與 date 解讀可能不同）
NOWE=$(date +%s); OLD="$((NOWE - 3 * 86400)) +0000"; MID="$((NOWE - 12 * 3600)) +0000"
# 假 herdr：HERDR_FAIL=1 時失敗；否則回 $T/herdr-cwds 每行一個 cwd
cat > "$T/bin/herdr" <<EOF
#!/usr/bin/env bash
[ -n "\${HERDR_FAIL:-}" ] && exit 1
[ "\$1 \$2" = "pane list" ] || exit 1
jq -Rn '{result:{panes:[inputs|select(length>0)|{cwd:.,foreground_cwd:.}]}}' < "$T/herdr-cwds"
EOF
# 假 gh：pr list 回 $T/gh-open 的 headRefName
cat > "$T/bin/gh" <<EOF
#!/usr/bin/env bash
[ "\$1 \$2" = "pr list" ] || exit 1
cat "$T/gh-open"
EOF
chmod +x "$T/bin/herdr" "$T/bin/gh"; : > "$T/gh-open"
export PATH=$T/bin:$PATH

cd "$R" || exit 1
git init -q . && mkdir -p handoff docs/batches oh-my-moda && echo base > oh-my-moda/a.txt && printf 'target\n' > oh-my-moda/.gitignore
GIT_COMMITTER_DATE=$OLD GIT_AUTHOR_DATE=$OLD git add -A && GIT_COMMITTER_DATE=$OLD GIT_AUTHOR_DATE=$OLD git commit -qm base
# mk <名稱> <old|mid|new> <merged|unmerged> [branch 名稱]
mk() {
  local n=$1 age=$2 st=$3 b=${4:-$1} d
  case $age in old) d=$OLD ;; mid) d=$MID ;; new) d="$NOWE +0000" ;; esac
  GIT_COMMITTER_DATE=$d GIT_AUTHOR_DATE=$d git -C "$R" worktree add -q -b "$b" "$W/$n" main
  echo "$n" > "$W/$n/oh-my-moda/$n.txt"
  git -C "$W/$n" add -A && GIT_COMMITTER_DATE=$d GIT_AUTHOR_DATE=$d git -C "$W/$n" commit -qm "$n change"
  [ "$st" = merged ] && GIT_COMMITTER_DATE=$d GIT_AUTHOR_DATE=$d git -C "$R" merge -q --no-ff --no-edit "$b"
  mkdir -p "$W/$n/oh-my-moda/target/debug" && head -c 4096 /dev/zero > "$W/$n/oh-my-moda/target/debug/blob"
  find "$W/$n" -path "$W/$n/.git" -prune -o -exec touch -h -d "@${d% *}" {} + ; }
mk merged1 old merged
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
mk X-1-swe-ommd old merged
mk batch-20991231-0002 old merged
mk develop old merged develop-br
mk release-v1.0.0 old merged release-br
mkdir -p "$W/junkdir" && echo j > "$W/junkdir/f"
mk gone1 old merged; rm -rf "${W:?}/gone1"
cd "$T" || exit 1

export WT_CLEANUP_ROOT=$R WT_CLEANUP_DIR=$W
snap() { (cd "$T" && find repo repo-wt outside -printf '%p %s\n' 2>/dev/null | sort; git -C "$R" branch --list | sort; git -C "$R" worktree list --porcelain) | sha256sum; }
line() { grep -E "^[A-Z]+ $W/$1 " "$T/out" | head -1; }
cls() { line "$1" | cut -d' ' -f1; }

# ── dry-run ───────────────────────────────────────────────────────────
s0=$(snap)
bash "$S" > "$T/out" 2>&1; rc=$?
chk "dry-run exit 0" '[ $rc = 0 ]'
chk "dry-run 不改任何檔案／分支／worktree" '[ "$(snap)" = "$s0" ]'
chk "最後一行 WT-CLEANUP DRY" 'tail -1 "$T/out" | grep -qE "^WT-CLEANUP DRY merged=[0-9]+ stale=[0-9]+ active=[0-9]+ orphan=[0-9]+ freed=[0-9.]+GB$"'
for c in "merged1 MERGED" "stale1 STALE" "dirty1 ACTIVE" "recent1 ACTIVE" "mid1 KEEP" "cwd1 ACTIVE" "proc1 ACTIVE" "batch1 ACTIVE" "pr1 ACTIVE" \
         "mr1 ACTIVE" "vf1 ACTIVE" "vf2 MERGED" "escape1 ACTIVE" "X-1-swe-ommd KEEP" "batch-20991231-0002 KEEP" "develop KEEP" "release-v1.0.0 KEEP" \
         "junkdir ORPHAN" "gone1 ORPHAN"; do
  n=${c% *}; want=${c#* }; got=$(cls "$n"); chk "分類 $n = $want（實得 ${got:-無}）" '[ "$got" = "$want" ]'
done
chk "理由：未提交改動" 'line dirty1 | grep -q 未提交'
chk "理由：開著的 PR／批次" 'line pr1 | grep -q 批次'
chk "理由：target 不合格" 'line escape1 | grep -q 不合格'
chk "主 tree 不列出" '! grep -qE "^[A-Z]+ $R " "$T/out"'
chk "計數 merged=2 stale=1 orphan=2" 'tail -1 "$T/out" | grep -q "merged=2 stale=1 active=9 orphan=2"'

# ── herdr 失敗時 --apply 拒絕 ─────────────────────────────────────────
s1=$(snap)
HERDR_FAIL=1 bash "$S" --apply > "$T/out2" 2>&1; rc=$?
chk "herdr 失敗 --apply 拒絕（exit 1、WT-CLEANUP FAIL）" '[ $rc = 1 ] && tail -1 "$T/out2" | grep -q "^WT-CLEANUP FAIL"'
chk "herdr 失敗時不改任何東西" '[ "$(snap)" = "$s1" ]'

# ── --apply ───────────────────────────────────────────────────────────
bash "$S" --apply > "$T/out3" 2>&1; rc=$?
chk "--apply exit 0、最後一行 DONE" '[ $rc = 0 ] && tail -1 "$T/out3" | grep -q "^WT-CLEANUP DONE merged=2 stale=1"'
chk "MERGED worktree 已移除" '[ ! -e "$W/merged1" ] && [ ! -e "$W/vf2" ]'
chk "MERGED 分支已刪" '! git -C "$R" rev-parse -q --verify refs/heads/merged1 >/dev/null && ! git -C "$R" rev-parse -q --verify refs/heads/SA-904-swe-2 >/dev/null'
chk "STALE 只刪 target、保留原始碼與分支" '[ ! -e "$W/stale1/oh-my-moda/target" ] && [ -f "$W/stale1/oh-my-moda/stale1.txt" ] && git -C "$R" rev-parse -q --verify refs/heads/stale1 >/dev/null'
chk "有改動者不刪（含 target）" '[ -f "$W/dirty1/oh-my-moda/untracked.txt" ] && [ -d "$W/dirty1/oh-my-moda/target" ]'
for n in recent1 mid1 cwd1 proc1 batch1 pr1 mr1 vf1 X-1-swe-ommd batch-20991231-0002 develop release-v1.0.0; do
  chk "ACTIVE／KEEP 不動：$n" '[ -d "$W/$n/oh-my-moda/target" ]'
done
chk "路徑逃逸拒絕：符號連結目標內容保留" '[ -f "$T/outside/precious" ] && [ -L "$W/escape1/oh-my-moda/target" ]'
chk "不明目錄不刪" '[ -f "$W/junkdir/f" ]'
chk "prunable 已 prune" '! git -C "$R" worktree list --porcelain | grep -q "$W/gone1"'
chk "動作行 DO worktree remove" 'grep -q "^DO worktree remove $W/merged1" "$T/out3"'

# ── 冪等：再跑一次 dry-run 沒有可刪的 ───────────────────────────────
bash "$S" > "$T/out4" 2>&1
chk "再跑 dry-run merged=0 stale=0" 'tail -1 "$T/out4" | grep -q "merged=0 stale=0"'

total=$((pass + fail))
if [ $fail = 0 ]; then echo "WT-CLEANUP-TEST PASS $total"; exit 0; fi
echo "WT-CLEANUP-TEST FAIL $fail/$total"; exit 1
