#!/usr/bin/env bash
# 批次分支規則（batch-merge.sh／batch-done.sh／batch-abandon.sh／git-hooks/commit-msg 共用；使用者 2026-12-08「4 項都做」）。
# 只放常數與純函式，不 source lib-roles.sh（git hook 要能單獨載入）。

# 批次分支上一般 commit 只准改的檔案（白名單）：測試報告、QA、批次報告、使用方式教學
BATCH_DOC_RE='^(oh-my-moda/)?docs/(test-reports|qa|batches)/[^/]+\.md$|^(oh-my-moda/)?docs/usage\.md$'
# 修正分支（不是 <TaskID>-… 的）：batch-merge.sh 先合
BATCH_FIX_RE='^(DEVELOP-REGRESS|REGRESS|RELEASE-v|INTEGRATE)-'
# 非批次 PR 分支（pr-open.sh／pr-approve.sh／pr-land.sh／push-remote.sh --branch 共用；2026-12-08）
PR_RE='^pr/[a-z0-9][a-z0-9._-]{0,60}$'
# 出版分支（push-remote.sh --branch；SemVer 每段不得有前導零）
REL_RE='^(release|hotfix)/v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$'
# is_code_path <repo 相對路徑>：程式碼（只走 swe → 合併單 → platform 批次）。pr_path_class（lib-roles.sh）與 hooks/edit-guard.sh 共用同一定義：
#   任何層級的 crates/ 目錄（repo 根、oh-my-moda/、oh-my-moda/oh-my-moda/、oh-my-moda-skills/…）、任何 Cargo.toml／Cargo.lock、任何 *.rs（含 build.rs）
is_code_path() { case "$1" in crates/*|*/crates/*|*Cargo.toml|*Cargo.lock|*.rs) return 0 ;; esac; return 1; }
# 表格 Task ID：大寫開頭、不含 / 與 ..（寫入 handoff/<TaskID>-verify-fail.md，防路徑穿越）
BATCH_TID_RE='^[A-Z][A-Z0-9]*-[A-Za-z0-9._-]+$'

batch_lock_file() { echo "$1/.batch-$2.lock"; }   # <COORD> <id>：batch-merge／batch-done／batch-abandon 共用一把鎖

batch_msg_ok() {   # <subject> <batch 分支>：腳本產生的標準合併訊息
  [[ $1 =~ ^Merge\ branch\ \'[^\']+\'\ into\ $2$ || $1 == "Merge main into $2"* ]]
}

batch_branch_ok() {   # <分支>：合法分支名、不是選項
  [[ -n $1 && $1 != -* ]] && git check-ref-format --branch "$1" >/dev/null 2>&1
}

# batch_history_check <repo> <batch 分支> <表格分支清單（空白分隔）>：檢查 main..<批次> 第一父鏈，印出不合規項目（沒有輸出＝合規）
#   合併 commit：訊息須為標準格式；內容須等於兩個父的乾淨合併（git merge-tree，防夾帶程式碼的合併）；
#     「Merge branch 'X'」的 X 須在批次表格內且只合一次、第二父是 X 的祖先；「Merge main into」的第二父須是 main 的祖先。
#   一般 commit：只能改 BATCH_DOC_RE 的檔案。
batch_history_check() {
  local repo=$1 B=$2 tbl=" $3 " h ps s np p1 p2 x mt bad files seen=" "
  while IFS=$'\t' read -r h ps s; do
    set -- $ps; np=$#
    if [ "$np" -gt 1 ]; then
      batch_msg_ok "$s" "$B" || { echo "${h:0:7} 合併訊息不合規「${s:0:60}」"; continue; }
      p1=$1; p2=$2; mt=$(git -C "$repo" merge-tree --write-tree "$p1" "$p2" 2>/dev/null | head -1)
      [ "$mt" = "$(git -C "$repo" rev-parse "$h^{tree}")" ] || echo "${h:0:7} 合併內容不等於兩個父的乾淨合併（手動解衝突或夾帶改動）"
      if [[ $s == "Merge main into $B"* ]]; then
        git -C "$repo" merge-base --is-ancestor "$p2" main || echo "${h:0:7} 「Merge main」的來源不是 main"
      else
        x=${s#Merge branch \'}; x=${x%%\'*}
        [[ "$tbl" == *" $x "* ]] || echo "${h:0:7} 合併的分支 $x 不在批次單表格"
        [[ "$seen" == *" $x "* ]] && echo "${h:0:7} 分支 $x 合併兩次"; seen+="$x "
        git -C "$repo" rev-parse -q --verify "refs/heads/$x" >/dev/null && ! git -C "$repo" merge-base --is-ancestor "$p2" "refs/heads/$x" \
          && echo "${h:0:7} 合併來源不是分支 $x 的內容"
      fi
    else
      bad=$(git -C "$repo" diff-tree --no-commit-id --name-only -r "$h" | grep -vE "$BATCH_DOC_RE" | head -3 | tr '\n' ' ')
      [ -z "$bad" ] || echo "${h:0:7} 一般 commit 改了報告以外的檔案（$bad）"
    fi
  done < <(git -C "$repo" log --first-parent --format=$'%H\t%P\t%s' "main..$B")
}

# batch_table <批次單>：只解析第一個「| Task ID |」表頭之後、到第一個非表格行為止（不吃 Reply 區的表格）。印 TaskID<TAB>合併單<TAB>分支
batch_table() {
  awk -F'|' '
    !t && /^\| *Task ID *\|/ {t=1; next}
    t==1 && /^\|[- |]+\|$/ {next}
    t==1 && /^\|/ {for(i=2;i<=4;i++) gsub(/^ +| +$/,"",$i); print $2 "\t" $3 "\t" $4; next}
    t==1 {exit}' "$1"
}

# 引用不可信的工具輸出到交接單：去反引號與控制字元、每行加「> 」
quote_text() { tr -d '`\000-\010\013-\037\177' | sed 's/^/> /'; }
