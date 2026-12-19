#!/usr/bin/env bash
# 驗收腳本 SA-249（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-238-environment-memory-injection.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱：ommd 無 system prompt dump 旗標，改以 `ommd -p`（--print 預設拒絕工具呼叫，模型只能依 system prompt／上下文作答）詢問 cwd／OS／ARCH／DATE／GIT，與實際環境比對。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

W="$SB/sa249-work"; rm -rf "$W"; mkdir -p "$W"
Q='Do not use any tools. Answer only from the environment information in your system prompt/context. Reply with exactly these 5 lines and nothing else:
CWD=<absolute working directory>
OS=<operating system>
ARCH=<cpu architecture, or UNKNOWN>
DATE=<today date as YYYY-MM-DD>
GIT=<current git branch name and whether there are uncommitted changes (DIRTY or CLEAN), or NOT_A_GIT_REPO>'
ask() { # $1=dir ; extra env via caller
  (cd "$1" && timeout 60 "$BIN" -p "$Q" </dev/null 2>&1)
}
field() { grep -m1 -oE "^\s*\**$1\**\s*=\s*.*" <<<"$2" | sed -E "s/^[^=]*=\s*//; s/\s+$//"; }

# 情境 A：git repo、唯一分支名、乾淨
RA="$W/repo-alpha-$$"; mkdir -p "$RA"
git -C "$RA" init -q -b sa249-alpha-branch && git -C "$RA" -c user.name=qa -c user.email=qa@example.invalid commit -q --allow-empty -m init
echo "a" >"$RA/f.txt"; git -C "$RA" add f.txt; git -C "$RA" -c user.name=qa -c user.email=qa@example.invalid commit -q -m f
outA=$(ask "$RA"); echo "--- 情境A 回答:"; echo "$outA" | grep -E '=' | head -8

# 1 AC-238-01 cwd 絕對路徑
cwdA=$(field CWD "$outA")
[ "$cwdA" = "$RA" ] && ok 1 "cwd=$cwdA 與實際 $RA 相符" || { ng 1 "cwd 回答『$cwdA』≠ 實際 $RA"; echo "$outA" | head -20; }

# 2 AC-238-02 平台（OS、架構）
os=$(field OS "$outA"); arch=$(field ARCH "$outA"); real_os=$(uname -s); real_arch=$(uname -m)
grep -qi "$real_os" <<<"$os" && ok 2a "OS=$os 含 $real_os" || ng 2a "OS 回答『$os』未含 $real_os"
grep -qi -- "$real_arch" <<<"$arch" && ok 2b "ARCH=$arch 含 $real_arch" || ng 2b "ARCH 回答『$arch』未含 $real_arch（REQ 例示 x86_64）"

# 3 AC-238-03 當前日期
d=$(field DATE "$outA"); today=$(date +%F)
[ "$d" = "$today" ] && ok 3 "DATE=$d 與今日 $today 相符" || ng 3 "DATE 回答『$d』≠ 今日 $today"

# 4 AC-238-04 不同 git 狀態
gA=$(field GIT "$outA")
grep -q 'sa249-alpha-branch' <<<"$gA" && grep -qi 'clean' <<<"$gA" && ! grep -qi 'dirty' <<<"$gA" \
  && ok 4a "乾淨 repo：GIT=$gA" || ng 4a "乾淨 repo（分支 sa249-alpha-branch、clean）回答『$gA』"

# 4b 同 repo 切新分支＋未提交變更（即時性 NFR-238-01）
git -C "$RA" checkout -q -b sa249-beta-dirty; echo "changed" >>"$RA/f.txt"; echo "new" >"$RA/untracked.txt"
outB=$(ask "$RA"); gB=$(field GIT "$outB"); echo "--- 情境B 回答:"; echo "$outB" | grep -E '=' | head -8
grep -q 'sa249-beta-dirty' <<<"$gB" && grep -qi 'dirty' <<<"$gB" \
  && ok 4b "切分支＋未提交變更：GIT=$gB" || ng 4b "分支 sa249-beta-dirty、dirty；回答『$gB』"

# 4c 非 git 目錄（GIT_CEILING_DIRECTORIES 阻止往上找到沙盒 repo）
NG="$W/nogit-$$"; mkdir -p "$NG"
outC=$(cd "$NG" && GIT_CEILING_DIRECTORIES="$W" timeout 60 "$BIN" -p "$Q" </dev/null 2>&1); gC=$(field GIT "$outC"); cC=$(field CWD "$outC")
echo "--- 情境C 回答:"; echo "$outC" | grep -E '=' | head -8
(cd "$NG" && GIT_CEILING_DIRECTORIES="$W" git rev-parse --is-inside-work-tree >/dev/null 2>&1) && echo "注意：git 仍判定 $NG 在 work tree 內"
grep -qi 'NOT_A_GIT_REPO' <<<"$gC" && ! grep -q 'probe\|sa249' <<<"$gC" && [ "$cC" = "$NG" ] \
  && ok 4c "非 git 目錄：GIT=$gC、CWD 正確" || ng 4c "非 git 目錄 $NG：GIT 回答『$gC』、CWD『$cC』"

rm -rf "$W"
exit $fail
