#!/bin/bash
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
#   6 backport 分支（*-backport-v<X.Y.Z>）只由 scripts/backport-register.sh 建立（只看 worktree add／checkout／switch／branch／update-ref 建立的分支名）
#   7 gh 只放行唯讀子指令（白名單）；出版旗標不得設定或匯出；停用 git hooks（hooksPath、--no-verify、commit -n）一律擋
# 判斷方式：lib-hook.sh 的 hook_lex 依 shell 詞法正規化（"git"、g\it、gi""t、$'git'、續行、註解、heredoc 本文），
#   逐個簡單指令（; && || | & 換行 ( ) $( )）判斷；略過變數設定與包裝指令（env／sudo／xargs／timeout…）找到真正的指令；
#   cd／pushd 追蹤之後的目錄；-C、--git-dir、--work-tree、GIT_DIR=、GIT_WORK_TREE= 決定 git 作用的目錄。
set -u
. "${BASH_SOURCE[0]%/*}/lib-hook.sh" 2>/dev/null || { echo "git-guard：lib-hook.sh 載入失敗（檔案或 /usr/bin/perl 缺少），為安全起見擋下；請回報 coordinator 修 hook" >&2; exit 2; }
hook_is_agent_session || exit 0   # 先判斷工作階段：非 moda／ommd-moda 直接放行（不讀 stdin、不跑 fail-closed 外殼；2026-12-09 審查 Q2）
hook_failclosed git "$0" "$@"   # 內層崩潰（rc 非 0／2）→ exit 2 擋下
in=$(cat)
# jq 缺少、損壞或輸入非 JSON → fail-closed（exit 2＝擋下，stderr 給 agent 看）；不得因 jq 失敗靜默放行（2026-12-08）
jq -e 'type=="object"' >/dev/null 2>&1 <<<"$in" || { echo "git-guard：jq 無法解析 hook 輸入（jq 缺少／損壞或輸入非 JSON），為安全起見擋下；請回報 coordinator 修 hook" >&2; exit 2; }
[ "$(jq -r '.tool_name // empty' <<<"$in")" = Bash ] || exit 0
c=$(jq -r '.tool_input.command // empty' <<<"$in")
dir=$(jq -r '.cwd // empty' <<<"$in")
ROOT=/home/ubuntu/Workspace/oh-my-moda
DEVWT=$ROOT-wt/develop
# 所有擋下都寫擋下紀錄（類別 gh／cargo／backport／flag／git；憑證值遮蔽，見 lib-hook.sh hook_log）
deny_json() { hook_deny git "$1" "$c" "$2"; }
hook_lex "$c"
S=$HSTRUCT; F=$HFULL
# ── 出版旗標（2026-12-07 安全審查；2026-12-08 審查 H2：正規化後比對、改在 git 字樣過濾之前）──────────
# .git/hooks/pre-push、commit-msg、reference-transaction 以這些環境變數放行，只能由腳本內部設定。
# 擋：任何位置的 NAME=（含 env、引號拆字、env -S "…"）；或 export／declare／typeset／readonly／local／read／mapfile／readarray／unset 當指令時的參數、
#     for 的迴圈變數、printf -v 的目標是旗標名稱。只提到名稱（rg OMMD_PUSH_OK、git log -S OMMD_PUSH_OK、[ $RELEASE_WRITER = 1 ]）不擋；
#     名稱後面緊接「=」的字面（例：搜尋樣式 'OMMD_PUSH_OK=1'）一律視為設定。
# GIT_CONFIG_*：以環境變數注入 git 設定（core.hooksPath、include.path）。例外：GIT_CONFIG_GLOBAL=/dev/null、GIT_CONFIG_NOSYSTEM=1 只會關掉設定（乾淨環境跑測試用）。
# OMMD_AGENT_ROLE（2026-12-10 A2）：git-guard／path-typo-guard 以它辨識角色（review 才能寫判定）；agent 自設＝冒充 review。
# OMMD_TEST_ROOT（2026-12-10 A5）：task_pr.py／migrate_merge_tickets.py 的測試注入根目錄；agent 自設可讓 task_pr.py 以 OMMD_PR_PUSH=1 呼叫假的 push-remote.sh。
FLAGS='OMMD_(RELEASE_TAG|PUSH_OK|BATCH_MERGE|PR_PUSH|RELEASE_PUSH|AGENT_ROLE|TEST_ROOT)|RELEASE_WRITER|PRLAND_REVIEW|GIT_CONFIG_(PARAMETERS|COUNT|KEY_[0-9]+|VALUE_[0-9]+|GLOBAL|SYSTEM|NOSYSTEM)'
FLAGMSG="已攔截：agent 不得自行設定或匯出出版旗標（OMMD_RELEASE_TAG／OMMD_PUSH_OK／OMMD_BATCH_MERGE／OMMD_PR_PUSH／OMMD_RELEASE_PUSH／RELEASE_WRITER／PRLAND_REVIEW）、角色變數 OMMD_AGENT_ROLE、測試變數 OMMD_TEST_ROOT，或以 GIT_CONFIG_* 注入 git 設定；push 與出版 tag 只能由 push-remote.sh／release.sh／deploy-ommd.sh 執行，需要時直接 bash scripts/<腳本>.sh（skill reference/guards.md）。"
# 2026-12-08 重播：引號參數內的旗標字樣（sed／grep 的樣式、echo 文字）不算注入。逐字判斷：
#   ①任何字以「旗標名=」開頭（指令前的設定、env 'X=1'、export 的參數…）→ 擋；
#   ②不是純資料指令（sed／grep／rg／echo／printf／cat／jq…以外，含 bash -c、eval、env -S、git -c alias）的參數裡，任何位置出現「旗標名=」→ 擋。
# 殘餘風險：GNU sed 的 e 指令可執行 shell（詞法比對，不是沙盒；見 guards.md）。
FLAGDATA=' sed grep egrep fgrep rg ag echo printf cat head tail wc sort uniq cut tr ls jq yq diff cmp comm test [ [[ stat touch mkdir cp mv ln chmod tee '
TA=""; TF=""
for ((k = 0; k < HCN; k++)); do
  hook_words "$k"; [ ${#HW[@]} -gt 0 ] || continue
  hook_head; w0=${HW[HH]:-}
  for a in "${HW[@]}"; do case $a in GIT_CONFIG_GLOBAL=/dev/null|GIT_CONFIG_NOSYSTEM=1) ;; *) TA+=$'\n'$a ;; esac; done
  [[ -n $w0 && $FLAGDATA == *" ${w0##*/} "* && $HCHAIN != *" env "* ]] || TF+=" ${HW[*]} "
  case $w0 in
    export|declare|typeset|readonly|local|read|mapfile|readarray|unset)
      for a in "${HW[@]:HH+1}"; do [[ $a == -* ]] && continue; grep -qP "^($FLAGS)(=|$)" <<<"$a" && deny_json flag "$FLAGMSG"; done ;;
    for) grep -qP "^($FLAGS)$" <<<"${HW[HH+1]:-}" && deny_json flag "$FLAGMSG" ;;
    printf) for ((j = HH + 1; j < ${#HW[@]}; j++)); do
              case ${HW[j]} in -v) grep -qP "^($FLAGS)$" <<<"${HW[j+1]:-}" && deny_json flag "$FLAGMSG" ;; -v?*) grep -qP "^($FLAGS)$" <<<"${HW[j]#-v}" && deny_json flag "$FLAGMSG" ;; esac
            done ;;
  esac
done
TF=${TF//GIT_CONFIG_GLOBAL=\/dev\/null[^A-Za-z0-9_.\/-]/ }; TF=${TF//GIT_CONFIG_NOSYSTEM=1[^A-Za-z0-9_.\/-]/ }
{ grep -qP "(?m)^($FLAGS)\+?=" <<<"$TA" || grep -qP "(?<![A-Za-z0-9_\$\{])($FLAGS)\+?=" <<<"$TF"; } && deny_json flag "$FLAGMSG"
# ── 受保護路徑（2026-12-08 安全審查；lib-hook.sh hook_pathclass）──────────────────────────
# 憑證（~/.config/gh、claude-oauth、litellm-moda/master_key、nvidia）：任何指令的參數或重導向碰到就擋（cat／less／head／cp／base64…）。
# 主 tree 的 scripts/hooks、scripts/git-hooks、.github、oh-my-moda/rust-toolchain.toml、oh-my-moda/.cargo，與 ~/.local/state/oh-my-moda/pr-approved/：
#   寫入就擋——重導向 > >> 的目標、tee／cp／mv／rm／ln／install／rsync／touch／truncate／chmod／chown／mkdir／rmdir／unlink／dd／patch 的參數、sed -i／perl -i 的檔案；
#   bash -c／sh -c／eval／python -c／perl -e 的字串含受保護路徑且含寫入字樣也擋。拋棄式 worktree（oh-my-moda-wt/*、/tmp）不受限。
PROTMSG_cred="已攔截：不得讀取或複製憑證檔（~/.config/gh、~/.config/claude-oauth、~/.config/litellm-moda/master_key、~/.config/nvidia；AGENTS.md 產品原則「憑證」）。需要 gh 的唯讀查詢直接用 gh 指令。"
PROTMSG_guard="已攔截：主 tree 的 scripts/hooks、scripts/git-hooks、.github、oh-my-moda/rust-toolchain.toml、oh-my-moda/.cargo 是防護與建置設定，moda agent 不得直接寫入；請在自己的 worktree 改、走合併單（skill reference/guards.md）。"
PROTMSG_approved="已攔截：~/.local/state/oh-my-moda/pr-approved/ 是 PR 核准登記，只由核准流程寫入，agent 不得寫入（skill reference/guards.md）。"
pdir=$dir
for ((k = 0; k < HCN; k++)); do
  hook_words "$k"; [ ${#HW[@]} -gt 0 ] || continue
  hook_head; w0=${HW[HH]:-}; b0=${w0##*/}
  case $b0 in cd|pushd) for a in "${HW[@]:HH+1}"; do [[ $a == -* ]] && continue; pdir=$(hook_norm "$a" "$pdir"); break; done ;; esac
  wr=0; ii=0
  case $b0 in
    tee|cp|mv|rm|ln|install|rsync|touch|truncate|chmod|chown|mkdir|rmdir|unlink|dd|patch|shred) wr=1 ;;
    sed|perl) for a in "${HW[@]:HH+1}"; do [[ $a == -i* || $a == --in-place* || ( $b0 = perl && $a == -[a-zA-Z]*i* ) ]] && wr=1; done; [ "$b0" = perl ] && ii=1 ;;
    sh|bash|zsh|dash|ksh|eval|python|python3|ruby|node) ii=1 ;;
  esac
  for a in "${HW[@]}"; do
    a=${a#of=}; a=${a#if=}
    hook_maybeprot "$a" || continue
    cls=$(hook_pathclass "$(hook_norm "$a" "$pdir")")
    [ "$cls" = cred ] && deny_json cred "$PROTMSG_cred"
    [ -n "$cls" ] && [ "$wr" = 1 ] && { v=PROTMSG_$cls; deny_json "$cls" "${!v}"; }
    # 字串型腳本（bash -c '…'）：含受保護路徑字樣且含寫入字樣
    if [ "$ii" = 1 ] && [[ $a == *[[:space:]]* ]]; then
      [[ $a =~ (\.config/(gh|claude-oauth|litellm-moda/master_key|nvidia)) ]] && deny_json cred "$PROTMSG_cred"
      if [[ $a =~ (scripts/(git-)?hooks|\.github/|rust-toolchain\.toml|oh-my-moda/\.cargo|pr-approved) && $a =~ (\>|sed[[:space:]]+-i|perl[[:space:]]+-[a-z]*i|(^|[[:space:];|&])(cp|mv|rm|tee|ln|install|truncate|chmod)[[:space:]]|open\(|write) ]]; then
        [[ $a =~ pr-approved ]] && deny_json approved "$PROTMSG_approved"; deny_json guard "$PROTMSG_guard"
      fi
    fi
  done
  # 重導向：讀寫憑證都擋；寫入受保護路徑擋
  for ((i = 0; i < ${#HR[@]}; i += 2)); do
    op=${HR[i]}; tg=${HR[i+1]:-}; [ -n "$tg" ] || continue
    hook_maybeprot "$tg" || continue
    cls=$(hook_pathclass "$(hook_norm "$tg" "$pdir")")
    [ "$cls" = cred ] && deny_json cred "$PROTMSG_cred"
    [ -n "$cls" ] && [[ $op == *'>'* ]] && { v=PROTMSG_$cls; deny_json "$cls" "${!v}"; }
  done
done
# ── coordinator 專用腳本與狀態覆寫（2026-12-09 審查 S1）──────────────────────────────
# a. pr-approve.sh／pr-open.sh：moda agent 不得以任何形式執行——直接、bash／sh／source、env／VAR= 前綴（hook_head 略過包裝與設定）、
#    cd 後相對路徑或絕對路徑（比對 basename）、glob（pr-appro*.sh）、bash -c／eval 字串；cp／ln／install／rsync／mv 複製成別名也擋。bash -n（只檢查語法）放行。
# c. pr-land.sh／push-remote.sh：不得在同一則指令以 HOME=／GH_CONFIG_DIR=／XDG_CONFIG_HOME= 改寫環境執行（前綴、env、export 都算；會換掉 gh 帳號與狀態目錄）。
# d. pr-merge.sh pr/<slug>、pr-merge.sh <TaskID>-…／出版線修正分支（大寫字母開頭的分支；2026-12-10 A4）：合併只由 platform 執行
#    （使用者 2026-12-12「讓 platform 合併吧！ 開放自動合併。」；推進器在 PR APPROVED 時推 platform），其他 moda agent 不得執行
#    （--status 唯讀放行，triage 查狀態用）；批次（pr-merge.sh <batch id>）照舊。platform 判定：scripts/py/pr_lib.py is-platform 以本 hook 程序的
#    HERDR_PANE_ID／HERDR_TAB_ID 查 herdr，tab label＝platform（指令前綴改 HERDR_* 不影響 hook 自己的環境）。pr-land.sh 帶 PRLAND_REVIEW 由上方 FLAGS 擋（任何 PRLAND_REVIEW= 設定都擋）。
# 只防出錯的 agent（變數組出的路徑、先寫腳本再執行等擋不住）；pr-approve.sh 已停用（只印已停用並 exit 1），名稱仍列入擋下清單。
COORDONLY_RE='^pr-(approve|open)\.sh$'; ENVSCR_RE='^(pr-land|push-remote)\.sh$'; PRMERGE_RE='^pr-merge\.sh$'
scr_match() { # <字> <ERE>：basename 符合；或含 glob 字元且可能展開成符合的腳本名
  local w=${1##*/} x
  [[ $w =~ $2 ]] && return 0
  [[ $w == *[*?[]* ]] || return 1
  # shellcheck disable=SC2053   # 右側不加引號：把字當 glob 樣式比對
  for x in pr-approve.sh pr-open.sh pr-land.sh push-remote.sh pr-merge.sh; do [[ $x =~ $2 && $x == $w ]] && return 0; done
  return 1; }
runs_co=0; runs_env=0; runs_prm=0
for ((k = 0; k < HCN; k++)); do
  hook_words "$k"; [ ${#HW[@]} -gt 0 ] || continue
  hook_head; w0=${HW[HH]:-}; b0=${w0##*/}; cand=("$w0")
  case $b0 in
    bash|sh|zsh|dash|ksh) [[ " ${HW[*]:HH+1} " == *" -n "* ]] || cand+=("${HW[@]:HH+1}") ;;
    source|.|eval|exec|cp|ln|install|rsync|mv|perl|python|python3) cand+=("${HW[@]:HH+1}") ;;
  esac
  for a in "${cand[@]}"; do
    scr_match "$a" "$COORDONLY_RE" && runs_co=1
    scr_match "$a" "$ENVSCR_RE" && runs_env=1
    if scr_match "$a" "$PRMERGE_RE" && [[ " ${HW[*]:HH+1} " != *" --status "* ]]; then for x in "${HW[@]:HH+1}"; do [[ $x == pr/* || $x =~ ^[A-Z]+-[A-Za-z0-9] ]] && runs_prm=1; done; fi
    if [[ $a == *[[:space:]]* ]]; then   # bash -c '…'／eval 的字串
      [[ $a =~ pr-(approve|open)\.sh ]] && runs_co=1
      [[ $a =~ (pr-land|push-remote)\.sh ]] && runs_env=1
      [[ $a =~ pr-merge\.sh[^\;\|\&]*[[:space:]](pr/|[A-Z]+-[A-Za-z0-9]) && ! $a =~ pr-merge\.sh[[:space:]]+--status ]] && runs_prm=1
    fi
  done
done
[ "$runs_prm" = 1 ] && ! python3 -I "$ROOT/scripts/py/pr_lib.py" is-platform >/dev/null 2>&1 \
  && deny_json prmerge-pr "已攔截：pr-merge.sh pr/<slug>、<TaskID>-…、出版線修正分支（PR 合併與合入後收尾）只由 platform 執行（推進器在 review PASS＋CI 通過＋auto 後通知 platform），其他 moda agent 不得執行（skill reference/lifecycle.md §3.10）。"
[ "$runs_co" = 1 ] && deny_json coord-only "已攔截：pr-open.sh 只由 coordinator 執行（開 PR 是 coordinator 的職責），moda agent 不得以任何形式執行或複製。程式碼走 swe → task_pr.py 開 task PR → review → pr-merge.sh 合併；腳本／流程文件的修改交 coordinator 開 PR（skill reference/lifecycle.md §3.10）。"
[ "$runs_env" = 1 ] && grep -qP '(?<![A-Za-z0-9_])(HOME|GH_CONFIG_DIR|XDG_CONFIG_HOME)\+?=' <<<"$F" \
  && deny_json env-override "已攔截：不得以 HOME=／GH_CONFIG_DIR=／XDG_CONFIG_HOME= 改寫環境執行 pr-land.sh／push-remote.sh（會換掉 gh 帳號、狀態目錄與核准登記）；直接 bash /home/ubuntu/Workspace/oh-my-moda/scripts/<腳本>.sh（skill reference/guards.md）。"
# ── gh：只放行唯讀子指令（白名單；2026-12-08 審查 H1／M4）。PR／遠端變更只由 scripts/pr-merge.sh（batch-done.sh）與 push-remote.sh 執行 ─────
GHMSG="已攔截：gh 只能用唯讀子指令（pr view／list／status／diff／checks、run view／list／download、gh api 的 GET 查詢、auth status（不得帶 -t／--show-token／--json）…）；PR 建立合併、留言、workflow、secret、release、repo 設定等遠端變更只由 scripts/pr-merge.sh（batch-done.sh）、push-remote.sh、scripts/py/task_pr.py（swe 開 task PR）、pr-open.sh（coordinator）、pr-land.sh（推進器／platform）執行（skill reference/lifecycle.md 原 Git Worktree §4、§3.10）"
gh_api_ok() { # gh api 的參數：只允許 GET、不帶欄位或輸入、不得 graphql、不得覆寫方法
  local a p="" m=GET skip=""
  for a in "$@"; do
    if [ -n "$skip" ]; then case $skip in method) m=$a ;; header) [[ ${a,,} == *method* ]] && return 1 ;; esac; skip=""; continue; fi
    case $a in
      -X|--method) skip=method ;;
      -X?*) m=${a#-X} ;;
      --method=*) m=${a#*=} ;;
      -f|-F|--field|--raw-field|--input|-f?*|-F?*|--field=*|--raw-field=*|--input=*) return 1 ;;
      -H|--header) skip=header ;;
      --header=*|-H?*) [[ ${a,,} == *method* ]] && return 1 ;;
      -q|--jq|-t|--template|-p|--preview|--cache|--hostname) skip="val" ;;
      -*) ;;
      *) [ -z "$p" ] && p=$a ;;
    esac
  done
  [ "${m^^}" = GET ] && [[ ${p,,} != graphql && ${p,,} != */graphql ]]
}
for ((k = 0; k < HCN; k++)); do
  hook_words "$k"; [ ${#HW[@]} -gt 0 ] || continue
  hook_head; w0=${HW[HH]:-}; [ "${w0##*/}" = gh ] || continue
  # review tab（PR review agent；review-start.sh 以 OMMD_AGENT_ROLE=review 啟動 moda，且不給 Bash）只讀：不得執行 gh
  [ "${OMMD_AGENT_ROLE:-}" = review ] && deny_json gh "git-guard：review tab 只讀，不執行 gh；審查資料在 review 單列出的檔案，判定只寫在自己的 review 單 Reply 區（pr-merge.sh 讀取後處理 PR）"
  args=("${HW[@]:HH+1}"); pos=(); skip=0
  for a in "${args[@]}"; do
    [ "$skip" = 1 ] && { skip=0; continue; }
    case $a in -R|--repo) skip=1 ;; -*) ;; *) pos+=("$a") ;; esac
    [ ${#pos[@]} -ge 2 ] && break
  done
  p1=${pos[0]:-}; p2=${pos[1]:-}
  case $p1:$p2 in
    pr:view|pr:list|pr:status|pr:diff|pr:checks|issue:view|issue:list|issue:status|run:view|run:list|run:download|run:watch|\
    repo:view|repo:list|release:view|release:list|release:download|workflow:view|workflow:list|label:list|cache:list|\
    search:*|status:*|help:*|version:*|:*) ;;
    auth:status)   # 2026-12-09 審查 S2：-t／--show-token（含 =）會印出 token；--json／--jq／--template 可取出 token 欄位
      for a in "${args[@]}"; do
        case $a in --show-token|--show-token=*|--json|--json=*|--jq|--jq=*|--template|--template=*) deny_json gh "$GHMSG" ;; esac
        [[ $a =~ ^-[a-zA-Z]*[tq] ]] && deny_json gh "$GHMSG"   # -t、-q 與合併短旗標（-at、-th）
      done ;;
    api:*) for ((j = 0; j < ${#args[@]}; j++)); do [ "${args[j]}" = api ] && break; done
           gh_api_ok "${args[@]:j+1}" || deny_json gh "$GHMSG" ;;
    *) deny_json gh "$GHMSG" ;;
  esac
done
# Rust 編譯同時最多 3 個（使用者 2026-12-28；原 2 個）：一律用 PATH 上的 cargo（~/.local/bin/cargo → scripts/cargo-limit.sh 取名額），不得直接呼叫 ~/.cargo/bin/cargo 或關掉名額
grep -qP '(\.cargo/bin/cargo\b|(?<![A-Za-z0-9_$])CARGO_LIMIT[A-Z_]*\+?=)' <<<"$F" \
  && deny_json cargo "git-guard：Rust 編譯同時最多 3 個，一律用 PATH 上的 cargo（cargo-limit.sh 排隊取名額），不得直接呼叫 ~/.cargo/bin/cargo 或改 CARGO_LIMIT*；排隊時等待即可（skill reference/roles.md 原 Notes）"
# backport 分支（<TaskID|sha>-backport-v<X.Y.Z>）只由 scripts/backport-register.sh 建立與登記：release.sh 只合併登記過、head 相符的分支
#   只看建立分支的 git 子指令與其參數（逐個簡單指令；scripts/py/backport_branch_guard.py），2026-12-22 起不再比對整段指令（--detach worktree＋merge backport 分支被誤擋）
if [[ $F == *-backport-v* ]] && ! printf '%s\n' "${HCL[@]:1:HCN}" | python3 -I "$ROOT/scripts/py/backport_branch_guard.py" >/dev/null 2>&1; then   # exit 1 建立、2 解析失敗 → 擋（fail-closed）
  deny_json backport "git-guard：backport 分支只由 scripts/backport-register.sh 建立（bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh <TaskID|main 合併 sha> <X.Y.Z>），swe commit 後由 lead／triage 以 --seal 登記；release.sh 只合併登記過的 backport 分支（skill reference/release.md 原 Git Worktree §6）"
fi
grep -qE '\bgit\b' <<<"$S" || exit 0
deny() {
  deny_json git "已攔截：$1（skill reference/guards.md 原 Git Worktree §7）。主 working tree 同時有其他角色未提交的改動，這類指令會把它們丟掉或改寫 main／develop 歷史。需要還原請只還原自己改的指定檔案；真的卡住就回報 lead。"
}
# release/*、hotfix/* 分支只由 release.sh 建立與刪除（hotfix 身分、release 分支內容都影響出版；2026-12-07 安全審查）
grep -qP '\bgit\b.*\b(branch|checkout|switch|worktree|update-ref|tag)\b(?=.*\s(-[bBcCdDmM]|--delete|--move|--force|add|prune|remove)\b).*\b(release|hotfix)/v\d' <<<"$S" \
  && deny "release/*、hotfix/* 分支只由 release.sh 管理，agent 不得建立、刪除或改名"
G='\bgit((\s+(-C|-c|--git-dir|--work-tree|--namespace|--config-env|--exec-path|--super-prefix)(=|\s+)\S+)|(\s+--?[a-zA-Z][a-zA-Z-]*(=\S+)?))*\s+'   # git 與全域選項（含大寫 -P 等）
# 停用 hook 的短旗標與低階建 commit（2026-12-08 安全審查：git commit -n／-an 等同 --no-verify；commit-tree 可造出內容不符的合併繞過批次閘門）
grep -qP "$G"'commit\b[^;&|]*\s-[a-zA-Z]*n[a-zA-Z]*(\s|$)' <<<"$S" && deny "git commit -n（--no-verify）會停用 git hooks，agent 不得使用"
grep -qP "$G"'commit-tree\b' <<<"$S" && deny "git commit-tree 會繞過 git hooks 與批次合併閘門，agent 不得使用"
where() { # 路徑 -> main|develop|wt|other
  case "$1" in
    "$DEVWT"|"$DEVWT"/*) echo develop ;;
    "$ROOT"-wt/release-v*|"$ROOT"-wt/hotfix-v*) echo release ;;   # hotfix worktree 同 release（2026-12-07 多版號線，安全審查）
    "$ROOT"-wt/*)        echo wt ;;
    "$ROOT"|"$ROOT"/*)   echo main ;;
    *)                   echo other ;;
  esac
}
abspath() { local d=${1/#\~/$HOME}; [[ $d == /* ]] && echo "$d" || echo "$dir/$d"; }
gd=""   # export GIT_DIR／GIT_WORK_TREE 之後各段的目錄
for ((k = 0; k < HCN; k++)); do
  hook_words "$k"; [ ${#HW[@]} -gt 0 ] || continue
  hook_head; w0=${HW[HH]:-}
  # cd／pushd 改變之後各段的目錄；export GIT_DIR=… 同理
  case $w0 in
    cd|pushd) for a in "${HW[@]:HH+1}"; do [[ $a == -* ]] && continue; dir=$(abspath "$a"); break; done; continue ;;
    export) for a in "${HW[@]:HH+1}"; do case $a in GIT_DIR=*|GIT_WORK_TREE=*) gd=$(abspath "${a#*=}"); gd=${gd%/.git} ;; esac; done; continue ;;
  esac
  [ "${w0##*/}" = git ] || continue
  # 結構字串：含空白或特殊字元的字（commit 訊息等）換成 ''
  # 含 $( )／反引號的字：展開結果無法靜態得知，換成 __DYN__；子指令位置是 __DYN__ → 擋，-C／--git-dir 目標是 __DYN__ → 視為主 tree（最嚴）
  seg=""; dyn=0; for a in "${HW[@]:HH}"; do [[ $a == *'$()'* ]] && { dyn=1; seg+="__DYN__ "; continue; }; if [ -z "$a" ] || [[ $a == *[[:space:]\;\&\|\<\>\(\)\`]* ]]; then seg+="'' "; else seg+="$a "; fi; done
  seg="git ${seg#* }"
  # git 作用的目錄：-C／--work-tree／--git-dir ＞ GIT_DIR=／GIT_WORK_TREE=（同指令或 export）＞ cd 追蹤
  t=$dir; [ -n "$gd" ] && t=$gd
  for a in "${HW[@]:0:HH}"; do case $a in GIT_DIR=*|GIT_WORK_TREE=*) t=$(abspath "${a#*=}"); t=${t%/.git} ;; esac; done
  if [[ "$seg" =~ (-C|--work-tree|--git-dir)(=|[[:space:]]+)([^[:space:]]+) ]]; then t=$(abspath "${BASH_REMATCH[3]}"); t=${t%/.git}; fi
  loc=$(where "$t")
  [[ $t == *__DYN__* || $t == *'$()'* ]] && loc=main
  sub=$(grep -oP "${G}\K[a-z-]+" <<<"$seg" | head -1)
  rest=$(grep -oP "${G}${sub}\K.*" <<<"$seg" | head -1)
  [ -z "$sub" ] && [ "$dyn" = 1 ] && deny "git 的子指令由 \$( )／反引號產生，無法判斷是否安全；請直接寫出子指令"
  # 停用 git hooks：-c／--config-env／git config 設定 core.hooksPath 或 include.path／includeIf；--no-verify（含縮寫 --no-v…）
  grep -qiP '(^|\s)--no-v[a-z]*(\s|=|$)' <<<"$seg" && deny "--no-verify 會停用 git hooks，agent 不得使用"
  grep -qiP '((^|\s)-c\s+|--config-env[=\s]|\bconfig\b.*)\b(core\.hookspath|include\.path|includeif\.)' <<<"$seg" && deny "agent 不得改 core.hooksPath／include.path（會停用 git hooks）"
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
      # 2026-12-14 推進器把主 tree 未提交的 boot3_hooks.rs 派給 triage，被直接 commit（9fdbd920）並隨 main 同步推上去，未經 PR／CI，main CI 紅燈
      [ "$sub" = commit ] && grep -qP "(^|\s)(\./|$ROOT/)?(oh-my-moda/(?!docs/|tests/acceptance/)|scripts/|\.github/)" <<<"${rest#* -- }" && deny "主 working tree 禁止 commit 程式碼（oh-my-moda/〔docs/、tests/acceptance/ 除外〕、scripts/、.github/）：程式碼只經 task PR（task_pr.py）或 pr/* PR 合入；主 tree 的未提交改動交 lead 搬到 worktree"
      # main 的程式碼只由 batch-done.sh 合入（舊：integrate.sh）（2026-12-06 platform 兩次在主 tree merge D-023-swe-1079 卡在衝突）；
      # 例外：merge --abort；PM（pm 或出版專用 rel-pm，2026-12-13）的 changelog 分支以 --ff-only 合入（使用者 2026-12-06：「開 WT 改完直接 merge」）
      if [ "$sub" = merge ] && ! grep -qE -- '--abort\b' <<<"$rest"; then
        lbl=$(herdr tab list --workspace "${HERDR_WORKSPACE_ID:-wD}" 2>/dev/null | jq -r --arg t "${HERDR_TAB_ID:-}" '.result.tabs[]|select(.tab_id==$t)|.label')
        { { [ "$lbl" = pm ] || [ "$lbl" = rel-pm ]; } && grep -qE -- '--ff-only\b' <<<"$rest" && grep -qE '(^|\s)changelog-[A-Za-z0-9._-]+(\s|$)' <<<"$rest"; } \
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
done
exit 0
