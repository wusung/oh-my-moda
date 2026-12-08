#!/usr/bin/env bash
# PreToolUse(Bash) hook：擋下會丟棄他人改動或改寫 main／develop 歷史的 git 指令。只在 moda 工作階段生效。
# 起因：2026-12-05 03:14 swe-1048 在主 working tree 執行 `git reset --hard origin/main && git clean -f -d`
#       （origin/main 是 22:52 的舊 GitHub 遠端），並 `git rebase origin/main` 改寫 main 歷史；
#       2026-12-04 22:52 有 swe 在主 tree 切到自己的分支，coordinator 的 commit 落到 swe 分支後被 reset 掉。
# 規則（skill reference/guards.md 原 Git Worktree §7）：
#   1 任何位置：reset --hard、clean、stash、checkout/restore 整個目錄、碰遠端（fetch/pull/push、origin/）、
#     改 main/develop 參照（branch -f、update-ref、refs/heads/main|develop）
#   2 主 working tree：switch、checkout 切分支、rebase、reset、commit --amend、merge（--abort 與 PM 的 changelog-* 分支 --ff-only 除外）、
#     commit 未以 -- 指定路徑、commit -a、add -A／-u／.
#   任何位置另禁 read-tree、checkout-index、symbolic-ref
#   3 develop（2026-12-07 起退役凍結）：develop worktree 只允許唯讀指令；任何位置禁止從 develop 開分支／worktree
#   4 release worktree（$ROOT-wt/release-v*）：只允許唯讀指令（release 分支只由 release.sh 管理）
#   5 review tab（OMMD_AGENT_ROLE=review）：只允許唯讀 git 子指令、不得執行 gh
#   6 backport 分支（*-backport-v<X.Y.Z>）只由 scripts/backport-register.sh 建立
# 判斷方式：先去掉引號內文字（commit 訊息、rg 樣式不算），再逐段（; && || |）判斷，段內追蹤 cd 後的目錄。
set -u
in=$(cat)
[ "${ANTHROPIC_BASE_URL:-}" = "http://127.0.0.1:4000" ] || [ "${OMMD_BASE_URL:-}" = "http://127.0.0.1:4000" ] || exit 0   # moda 與 ommd-moda（swe-ommd）都受防護（2026-12-07 安全審查）
# jq 缺少、損壞或輸入非 JSON → fail-closed（exit 2＝擋下，stderr 給 agent 看）；不得因 jq 失敗靜默放行（2026-12-08）
jq -e 'type=="object"' >/dev/null 2>&1 <<<"$in" || { echo "git-guard：jq 無法解析 hook 輸入（jq 缺少／損壞或輸入非 JSON），為安全起見擋下；請回報 coordinator 修 hook" >&2; exit 2; }
[ "$(jq -r '.tool_name // empty' <<<"$in")" = Bash ] || exit 0
c=$(jq -r '.tool_input.command // empty' <<<"$in")
dir=$(jq -r '.cwd // empty' <<<"$in")
ROOT=/home/ubuntu/Workspace/oh-my-moda
DEVWT=$ROOT-wt/develop
# 所有擋下（gh／cargo／backport／出版旗標／git）都寫擋下紀錄（guards.md：擋下紀錄在 docs/coordination/unexecuted-cmd.log；2026-12-08 修正 deny_json 路徑漏記）
deny_json() {
  echo "$(date '+%F %T') ${HERDR_PANE_ID:-?} DENY git | ${c:0:200}" 2>/dev/null >> $ROOT/docs/coordination/unexecuted-cmd.log
  jq -n --arg r "$1" '{hookSpecificOutput:{hookEventName:"PreToolUse",permissionDecision:"deny",permissionDecisionReason:$r}}'; exit 0; }
# 出版旗標只能由腳本內部設定（.git/hooks/pre-push、commit-msg、reference-transaction 以它們放行；2026-12-07 安全審查）。
# 必須在「指令含 git 字樣」過濾之前檢查：`OMMD_PUSH_OK=1 bash x.sh`、`export OMMD_RELEASE_TAG=1`、`env …`、`declare -x …` 都不含 git 字樣（2026-12-08 修正）。
# 擋「設定／匯出」：NAME=（含 env、export、引號內）、或 export／declare／typeset／readonly／local／read／mapfile／for／printf -v 後接 NAME。
# 只提到名稱（rg OMMD_PUSH_OK scripts/）不擋。RELEASE_WRITER（release.sh 寫入模式）與 GIT_CONFIG_COUNT／KEY_n／VALUE_n／PARAMETERS（以環境變數注入 core.hooksPath）同理。
FLAGS='OMMD_(RELEASE_TAG|PUSH_OK|BATCH_MERGE)|RELEASE_WRITER|GIT_CONFIG_(PARAMETERS|COUNT|KEY_[0-9]+|VALUE_[0-9]+)'
grep -qP "(?<![A-Za-z0-9_])($FLAGS)\s*\+?=|\b(export|declare|typeset|readonly|local|read|mapfile|readarray|for|printf\s+-v)\b[^;&|\n]*($FLAGS)\b" <<<"$c" \
  && deny_json "已攔截：agent 不得自行設定或匯出出版旗標（OMMD_RELEASE_TAG／OMMD_PUSH_OK／OMMD_BATCH_MERGE／RELEASE_WRITER）或以 GIT_CONFIG_* 注入 git 設定；push 與出版 tag 只能由 push-remote.sh／release.sh／deploy-ommd.sh 執行，直接呼叫 bash scripts/<腳本>.sh 即可（skill reference/guards.md）。只是要搜尋這些名稱時，樣式不要帶「=」。"
# GitHub PR 只由 scripts/pr-merge.sh（batch-done.sh）建立與合併；agent 直接 gh 合併／改遠端會繞過批次驗證（使用者 2026-12-07 改用 PR 合入 main）
grep -qP '(^|[;&|(\s])gh\s+(pr\s+(merge|create|close|edit|reopen|review)|api\b.*(-X|--method)\s*(DELETE|PATCH|PUT|POST)|repo\s+(edit|delete|rename)|release\s+(create|delete|edit))' <<<"$c" \
  && deny_json "git-guard：GitHub PR／遠端變更只由 scripts/pr-merge.sh（batch-done.sh）與 push-remote.sh 執行，agent 不得直接 gh pr merge／create 或改遠端（skill reference/lifecycle.md 原 Git Worktree §4）"
# Rust 編譯同時最多 2 個（使用者 2026-12-08）：一律用 PATH 上的 cargo（~/.local/bin/cargo → scripts/cargo-limit.sh 取名額），不得直接呼叫 ~/.cargo/bin/cargo 或關掉名額
grep -qP '(\.cargo/bin/cargo\b|\bCARGO_LIMIT(_HELD|_REAL|_DIR)?=|\bCARGO_LIMIT\b.*=)' <<<"$c" \
  && deny_json "git-guard：Rust 編譯同時最多 2 個，一律用 PATH 上的 cargo（cargo-limit.sh 排隊取名額），不得直接呼叫 ~/.cargo/bin/cargo 或改 CARGO_LIMIT*；排隊時等待即可（skill reference/roles.md 原 Notes）"
# review tab（PR review agent；review-start.sh 以 OMMD_AGENT_ROLE=review 啟動 moda，且不給 Bash）只讀：不得執行 gh
[ "${OMMD_AGENT_ROLE:-}" = review ] && grep -qP '(^|[;&|(\s])gh\s' <<<"$c" \
  && deny_json "git-guard：review tab 只讀，不執行 gh；審查資料在 review 單列出的檔案，判定只寫在自己的 review 單 Reply 區（pr-merge.sh 讀取後處理 PR）"
# backport 分支（<TaskID|sha>-backport-v<X.Y.Z>）只由 scripts/backport-register.sh 建立與登記：release.sh 只合併登記過、head 相符的分支
if ! grep -qP '^\s*bash\s+\S*scripts/backport-register\.sh(\s[^;&|`$()<>]*)?$' <<<"$c" && grep -qP -- '-backport-v\d' <<<"$c" \
   && grep -qP '\bgit\b.*\b(worktree\s+add|update-ref|(checkout|switch)\b.*\s-[bBcC]\b)|\bgit\b(?!.*\s(-[dDlavr]|-vv|--delete|--list|--contains|--show-current)\b).*\bbranch\b' <<<"$c"; then
  deny_json "git-guard：backport 分支只由 scripts/backport-register.sh 建立（bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh <TaskID|main 合併 sha> <X.Y.Z>），swe commit 後由 lead／triage 以 --seal 登記；release.sh 只合併登記過的 backport 分支（skill reference/release.md 原 Git Worktree §6）"
fi
grep -qE '\bgit\b' <<<"$c" || exit 0
deny() {
  deny_json "已攔截：$1（skill reference/guards.md 原 Git Worktree §7）。主 working tree 同時有其他角色未提交的改動，這類指令會把它們丟掉或改寫 main／develop 歷史。需要還原請只還原自己改的指定檔案；真的卡住就回報 lead，不要換別的寫法繞過。"
}
# 出版旗標只能由腳本內部設定（.git/hooks/pre-push、reference-transaction 以它們放行；2026-12-07 安全審查）
grep -qE 'OMMD_(RELEASE_TAG|PUSH_OK|BATCH_MERGE)|core\.hooksPath|hooksPath|--no-verify' <<<"$c" && deny "agent 不得自行設定出版旗標或停用 git hooks（push 與出版 tag 只能由 push-remote.sh／release.sh／deploy-ommd.sh 執行）"
# release/*、hotfix/* 分支只由 release.sh 建立與刪除（hotfix 身分、release 分支內容都影響出版；2026-12-07 安全審查）
grep -qP '\bgit\b.*\b(branch|checkout|switch|worktree|update-ref|tag)\b(?=.*\s(-[bBcCdDmM]|--delete|--move|--force|add|prune|remove)\b).*\b(release|hotfix)/v\d' <<<"$c" \
  && deny "release/*、hotfix/* 分支只由 release.sh 管理，agent 不得建立、刪除或改名"
# 去掉引號內容（保留引號本身），再以 ; & | 換行切段
stripped=$(sed -E "s/'[^']*'/''/g; s/\"[^\"]*\"/\"\"/g" <<<"$c")
G='\bgit((\s+(-C|-c|--git-dir|--work-tree)(=|\s+)\S+)|(\s+--?[a-z][a-z-]*))*\s+'   # git 與全域選項
# 停用 hook 的短旗標與低階建 commit（2026-12-08 安全審查：git commit -n／-an 等同 --no-verify；commit-tree 可造出內容不符的合併繞過批次閘門）
grep -qP "$G"'commit\b[^;&|]*\s-[a-zA-Z]*n[a-zA-Z]*(\s|$)' <<<"$stripped" && deny "git commit -n（--no-verify）會停用 git hooks，agent 不得使用"
grep -qP "$G"'commit-tree\b' <<<"$stripped" && deny "git commit-tree 會繞過 git hooks 與批次合併閘門，agent 不得使用"
where() { # 路徑 -> main|develop|wt|other
  case "$1" in
    "$DEVWT"|"$DEVWT"/*) echo develop ;;
    "$ROOT"-wt/release-v*|"$ROOT"-wt/hotfix-v*) echo release ;;   # hotfix worktree 同 release（2026-12-07 多版號線，安全審查）
    "$ROOT"-wt/*)        echo wt ;;
    "$ROOT"|"$ROOT"/*)   echo main ;;
    *)                   echo other ;;
  esac
}
while IFS= read -r seg; do
  [ -n "${seg// }" ] || continue
  # 段內的 cd 改變之後各段的目錄
  if [[ "$seg" =~ (^|[[:space:]])cd[[:space:]]+([^[:space:]]+) ]]; then d=${BASH_REMATCH[2]}; d=${d/#\~/$HOME}; [[ "$d" = /* ]] && dir=$d || dir=$dir/$d; fi
  grep -qE "$G" <<<"$seg" || continue
  t=$dir
  # 全域 -C/--work-tree 指定的目錄優先
  if [[ "$seg" =~ (-C|--work-tree)(=|[[:space:]]+)([^[:space:]]+) ]]; then t=${BASH_REMATCH[3]}; fi
  loc=$(where "$t")
  sub=$(grep -oP "${G}\K[a-z-]+" <<<"$seg" | head -1)
  rest=$(grep -oP "${G}${sub}\K.*" <<<"$seg" | head -1)

  # review tab 只讀：只放行唯讀 git 子指令
  if [ "${OMMD_AGENT_ROLE:-}" = review ]; then
    case "$sub" in
      log|status|diff|show|rev-parse|rev-list|merge-base|cat-file|ls-files|ls-tree|grep|blame|describe|name-rev|shortlog|for-each-ref|range-diff) ;;
      worktree) [ "$(awk '{print $1}' <<<"$rest")" = list ] || deny "review tab 只讀：git worktree 只能 list" ;;
      branch) { [ -z "${rest// }" ] || grep -qE -- '(^|\s)(--list|--show-current|--contains|--merged|--no-merged|-a|-r|--all)(\s|$)' <<<"$rest"; } \
                && ! grep -qE -- '(^|\s)(-[dDmMcCfu]|--delete|--move|--copy|--force|--set-upstream-to)\b' <<<"$rest" || deny "review tab 只讀：git branch 只能列出" ;;
      *) deny "review tab 只讀：只能用唯讀 git 指令（diff／log／show／rev-parse…），不得 git $sub" ;;
    esac
  fi
  case "$sub" in
    clean|stash)        deny "禁止 git $sub" ;;
    fetch|pull|push)    deny "禁止使用遠端（git $sub）；以本機 main／develop 為準" ;;
    update-ref)         deny "禁止 git update-ref" ;;
    # 2026-12-06 11:15 platform 在主 tree merge 被擋後改用 `git read-tree -m -u HEAD <分支>` 繞過，主 tree 105 個檔案被換成舊樹
    read-tree|checkout-index|symbolic-ref) deny "禁止 git $sub（會整批改寫 index／工作目錄或 HEAD）" ;;
  esac
  grep -qE '\borigin/' <<<"$rest" && deny "禁止使用遠端參照 origin/…"
  # develop 退役（使用者 2026-12-07：「好，照這個方案改」——main 主幹＋release 分支＋rc／正式版 tag）：不得再從 develop 開分支
  case "$sub" in worktree|branch|checkout|switch)
    grep -qE '(^|\s)develop\s*$' <<<"$rest" && deny "develop 已退役凍結（2026-12-07）：任務分支一律從 main 開（git -C $ROOT worktree add -b <TaskID>-<label> $ROOT-wt/<TaskID>-<label> main）" ;; esac
  case "$sub" in tag) grep -qE '(^|\s)(-d|--delete|-f|--force)(\s|$)' <<<"$rest" && deny "禁止刪除或覆寫 tag（v*-rc.N 候選版、v* 正式版是出版紀錄）" ;; esac
  grep -qE 'refs/heads/(main|develop)\b' <<<"$rest" && deny "禁止直接改 main／develop 參照"
  [ "$sub" = reset ] && grep -qE -- '--hard\b' <<<"$rest" && deny "禁止 git reset --hard"
  [ "$sub" = branch ] && grep -qE -- '(^|\s)(-f|--force|-M|-C)\b' <<<"$rest" && deny "禁止 git branch -f／-M（會改寫既有分支）"
  # checkout/restore：還原目錄（. :/ 或實際存在的目錄）一律禁止；restore --staged 只動 index，放行
  if [ "$sub" = checkout ] || { [ "$sub" = restore ] && ! grep -qE -- '--staged' <<<"$rest" ; }; then
    paths=$(sed -nE 's/.*\s--\s+(.*)/\1/p' <<<"$rest"); [ "$sub" = restore ] && [ -z "$paths" ] && paths=$rest
    for pth in $paths; do
      case "$pth" in -*) continue ;; esac
      { [ "$pth" = . ] || [ "$pth" = :/ ] || [ -d "$t/$pth" ] || [ -d "$pth" ]; } && deny "禁止還原整個目錄（git $sub $pth）"
    done
  fi
  case "$loc" in
    main)
      case "$sub" in switch|rebase|reset) deny "主 working tree 禁止 git $sub" ;; esac
      [ "$sub" = checkout ] && ! grep -qE '^\s+--\s+\S' <<<"$rest" && deny "主 working tree 禁止 git checkout 切分支（只能 git checkout -- <指定檔案>）"
      [ "$sub" = commit ] && grep -qE -- '--amend\b' <<<"$rest" && deny "主 working tree 禁止 commit --amend"
      # 2026-12-06 11:30 主 tree 的 index 已被別人整批改壞，有人 commit 時沒指定路徑，把 105 個檔案的舊版一起提交（skill reference/handoff.md §4.1 B.7）
      [ "$sub" = commit ] && ! grep -qE '(^|\s)--(\s|$)' <<<"$rest" && deny "主 working tree 的 git commit 必須指定自己的檔案：git -C $ROOT commit -m \"<msg>\" -- <檔案…>（index 可能有別人的改動）"
      [ "$sub" = commit ] && grep -qE -- '(^|\s)(-a|--all|-[a-zA-Z]*a[a-zA-Z]*)(\s|$)' <<<"${rest%% -- *}" && deny "主 working tree 禁止 git commit -a"
      [ "$sub" = add ] && grep -qE -- '(^|\s)(-A|--all|-u|--update|\.|:/|\*)(\s|$)' <<<"$rest" && deny "主 working tree 禁止 git add -A／-u／.（只 add 自己的檔案）"
      # main 的程式碼只由 batch-done.sh 合入（舊：integrate.sh）（2026-12-06 platform 兩次在主 tree merge D-023-swe-1079 卡在衝突）；
      # 例外：merge --abort；PM 的 changelog 分支以 --ff-only 合入（使用者 2026-12-06：「開 WT 改完直接 merge」）
      if [ "$sub" = merge ] && ! grep -qE -- '--abort\b' <<<"$rest"; then
        lbl=$(herdr tab list --workspace "${HERDR_WORKSPACE_ID:-wD}" 2>/dev/null | jq -r --arg t "${HERDR_TAB_ID:-}" '.result.tabs[]|select(.tab_id==$t)|.label')
        { [ "$lbl" = pm ] && grep -qE -- '--ff-only\b' <<<"$rest" && grep -qE '(^|\s)changelog-[A-Za-z0-9._-]+(\s|$)' <<<"$rest"; } \
          || deny "主 working tree 禁止 git merge（main 的程式碼只由 batch-done.sh 合入；批次合併請在 $ROOT-wt/batch-<id> 執行 git -C $ROOT-wt/batch-<id> merge …）。若已在主 tree 合併到一半：git -C $ROOT merge --abort"
      fi
      ;;
    develop|release)
      case "$sub" in
        log|status|diff|show|rev-parse|rev-list|branch|worktree|merge-base|cat-file|ls-files|grep|blame|describe|tag)
          [ "$sub" = branch ] && grep -qE -- '(^|\s)-[dD]\b' <<<"$rest" && deny "$loc worktree 禁止刪分支"
          [ "$sub" = tag ] && [ -n "${rest// }" ] && grep -qvE '^\s*(-l|--list)' <<<"$rest" && deny "$loc worktree 禁止打 tag（tag 由 deploy-ommd.sh／regress-acceptance.sh 打）" ;;
        *) [ "$loc" = develop ] && deny "develop 已退役凍結（2026-12-07），只能唯讀；任務分支從 main 開，合入走 platform 批次（batch-done.sh）"
           deny "release worktree 只由 release.sh 管理（禁止 git $sub）；修正請從 main 開分支走批次，release.sh 會 cherry-pick 到該線；cherry-pick 衝突時依 RELEASE-fail 單以 scripts/backport-register.sh 開 <TaskID>-backport-v<版號> 分支" ;;
      esac ;;
  esac
done < <(sed -E 's/(\&\&|\|\||;|\||\&)/\n/g' <<<"$stripped")
exit 0
