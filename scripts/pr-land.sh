#!/usr/bin/env bash
# 非批次 PR（head 分支 pr/<slug>，coordinator 以 pr-open.sh 開；review tab PASS＋auto 才核准，資源類／策略面由使用者在 GitHub 按 Merge）合入 main。
#   2026-12-12：review PASS 的合併由 platform 執行 pr-merge.sh pr/<slug>，它以 PRLAND_REVIEW=1 呼叫本腳本（pr_lib.review_merge_denied 放行 platform tab）。
#   使用者 2026-12-08：「現在修改應該都是送 PR」「platform 應該是處理 PR merge 到 main」。批次 PR（batch-*）仍走 batch-done.sh／pr-merge.sh。
# 用法：bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-land.sh <PR 編號>   platform 執行（推進器規則 10d 通知）：判定 → 合併 → 本機 main 同步
#       pr-land.sh --check <PR 編號>   不改 GitHub、不動本機 main（會 fetch origin main；同一 head 的 CI 失敗結果寫快取）：判定能否合併
#       pr-land.sh --scan              推進器規則 10d：每個 OPEN 的 pr/* PR 印一行 --check 結果；每個已合入未同步的 PR 印 PR SYNC／PR SYNC-FAIL
# 判定（依序；--check 與一般模式相同；全部通過前不寫 GitHub、不推本機 main）：
#   1. head 分支符合 lib-batch.sh PR_RE（batch-* 與其他分支 → FAIL）、base＝main、head 在本 repo（非 fork）；MERGED → 只做同步；
#      CLOSED（未合併）→ FAIL；一般模式另刪殘留的同步標記並通知 coordinator 一次（--scan 同）。
#   2. 路徑（git diff --no-renames，以 merge-base origin/main 為準；分類見 lib-roles.sh pr_path_class）：程式碼 → FAIL；需使用者核准 → REQUIRES-USER
#      （review PASS 也不合併，等使用者在 GitHub 按 Merge）。
#   3. mergeable：CONFLICTING → FAIL；UNKNOWN → WAIT。
#   4. CI：ci-result.sh --pr <n> --timeout ${PR_LAND_CI_TIMEOUT:-0} --baseline <merge-base origin/main> --require scripts-e2e,lint 為 PASS／NOREGRESS、
#      判定的 run commit＝PR head，且該 run 的 scripts-e2e、lint job 都存在且 conclusion＝success（skipped／cancelled／不存在不算）。
#      PENDING → WAIT；CI ERROR → ERROR（「CI ERROR 無基準：」除外 → FAIL：merge-base 太舊，要 pr/ 分支合入最新 main 重推）；失敗與 main 自己的失敗相同（scripts/py/main_broken.py pr-wait）→ PR WAIT #n CI 失敗與 main 相同（…）；
#      其他 → FAIL（同一 (n, head) 快取在 docs/coordination/.pr-land-cache/，不重跑 ci-result）。
#   5. 核准（scripts/py/pr_lib.py approval；2026-12-09 pr-approve 登記停用，PR_APPROVED_DIR 的舊登記檔一律忽略，一般模式記一行 log）：只認環境
#      PRLAND_REVIEW=1（pr-merge.sh 呼叫時帶；--scan 不帶）且 review 判定（保存的判定或 review 單）對此 head 為 PASS、分級 auto。
#      碰 REQUIRES-USER 或 pr_policy 敏感清單 → WAIT user-merge（等使用者在 GitHub 按 Merge；MERGED 後只做同步）。其餘 → PR WAIT #n 未核准。
#   6. 主 working tree 沒有和 PR 改動重疊的未提交檔（只看重疊：主 tree 長期有他人未提交改動，fast-forward 只在重疊時失敗）→ 否則 WAIT。
#   7. git merge-tree --write-tree main <head> 無衝突（否則 FAIL）；一般模式另要求主 tree 在 main（否則 WAIT）。
# 合併（一般模式；以上全部通過才開始寫入）：origin/main 不是本機 main 祖先（GitHub 上直接合併過）→ 以合併後的同步方式（見下）先同步
#   → push_main（lib-roles.sh；push-remote.sh exit 0＝OK／SKIP 才繼續，否則 WAIT）→ 本機 main＝origin/main＝GitHub main（ls-remote；否則 WAIT）
#   → merge-tree 以最新本機 main 再驗一次 → 合併前再讀一次 PR（OPEN、base main、head＝登記的 head）
#   → index.lock 檢查（存在 → WAIT；此後到 gh pr merge 之間沒有網路呼叫）→ 寫同步標記 → gh pr merge <n> --merge --match-head-commit <head>
#   （只用 merge commit，理由同 pr-merge.sh）。
# 合併後（標記 docs/coordination/.pr-land-sync/<n>：merge commit、失敗次數、原因、head；在呼叫 gh pr merge 之前就寫，沒合併成功且 PR 仍 OPEN 才移除——
#   e2e S11：合併成功後被中斷也找得到；--scan 另兜底列出 GitHub 已 MERGED、merge commit 不在本機 main 的 pr/ PR）：驗證 merge commit（≥2 親代、含 PR head）
#   → 刪遠端 pr/ 分支（遠端 head 已含於 merge commit 時）→ 本機 main 同步：是 merge commit 的祖先 → git merge --ff-only；分岔（本機有 GitHub 沒有的 commit，
#   推進器規則 11 常態）→ merge-tree 無衝突就建同步 commit（第一親代本機 main、第二親代 merge commit）再 ff，有衝突才 SYNC-FAIL（不 reset、不遺失 commit）。
#   之後的任何失敗 → PR SYNC-FAIL #n <原因>（與合併前的 FAIL 分開；通知 coordinator「已合入 GitHub，本機同步失敗」；推進器每 30 分鐘推 platform 重跑，連續 3 次上報）。
# 冪等：PR 已合併 → 只做同步，回「（已合入）」。一般模式 flock（.pr-land.lock；推進器規則 11 在持有期間不自動 commit；push-remote.sh 一般模式在持有期間回 PUSH SKIP）。
#   gh 呼叫一律 timeout 60。fetch origin main 合併前只一次（--scan 在外層 fetch 一次，子程序以 PRLAND_FETCHED=1 略過；PRLAND_REPO／CI_REPO 沿用外層 repo 名）。
# 通知 coordinator（COORD_PANE，【回覆 coordinator】；訊息去控制字元、UTF-8 安全截斷）：一般模式與 --scan 的 FAIL（同一 PR head 一次）、SYNC-FAIL（同一原因一次）、
#   CLOSED 清除殘留標記（一次）；--scan 的暫時性錯誤（gh 失敗）只寫 log，同一 PR／整體連續 3 輪才通知。WAIT 不通知。合併成功清除該 PR 的通知與快取紀錄。
# 最後一行：PR MERGED #<n> <merge commit 40 位>[（已合入）] | PR READY #<n> <head 40 位>[ REQUIRES-USER]（--check） | PR WAIT #<n> <原因>
#           | PR ERROR #<n> <原因>（暫時性） | PR FAIL #<n> <原因> | PR SYNC-FAIL #<n> <原因>
#   --scan：每 PR 一行上述結果＋PR SYNC #<n> | PR SYNC-FAIL #<n> count=<k> <原因> | PR CLOSED #<n> <說明>；最後一行 PRLAND SCAN <PR 數> | PRLAND SCAN FAIL <原因>
# exit：MERGED／READY／SCAN 0；FAIL 1；WAIT 2；SYNC-FAIL 3；ERROR 4
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
SYNC=$COORD/.pr-land-sync; CACHE=$COORD/.pr-land-cache; ERRC=$COORD/.pr-land-err
MODE=run; case "${1:-}" in --check) MODE=check; shift ;; --scan) MODE=scan; shift ;; esac
cd "$ROOT" || exit 1
if ! command -v gh >/dev/null || ! command -v jq >/dev/null; then
  [ "$MODE" = scan ] && { echo "PRLAND SCAN FAIL 沒有 gh／jq"; exit 1; }
  echo "PR FAIL #${1:-?} 沒有 gh／jq"; exit 1
fi
G() { timeout 60 gh "$@"; }
REPO=${PRLAND_REPO:-}
need_repo() { [[ $REPO =~ ^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$ ]] || REPO=$(G repo view --json nameWithOwner -q .nameWithOwner 2>/dev/null); [[ $REPO =~ ^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$ ]]; }
fetch_main() { [ -n "${PRLAND_FETCHED:-}" ] && return 0; timeout 120 git fetch -q origin main >/dev/null 2>&1; PRLAND_FETCHED=1; }   # --scan 子程序沿用外層的 fetch
notify() { # <key> <訊息>：通知 coordinator，同一 key 一次；訊息去控制字元、UTF-8 安全截 1500 字（含分支名、CI 輸出等外部字串）
  local k=$COORD/.pr-land-notified-$1; [ -f "$k" ] && return 0
  command herdr agent prompt "$COORD_PANE" "$(safe_text "$2" 1500)" >/dev/null 2>&1 && touch "$k"; }
closed_msg() { echo "【回覆 coordinator】pr-land.sh：PR #$1 已關閉（未合併），已刪除殘留的同步標記 $SYNC/$1（不再提示 platform 同步）。"; }
drop_mark() { [ -n "$1" ] && rm -f -- "$SYNC/$1"; }   # <PR 編號>：刪同步標記
errcount() { # <key> → 連續次數（+1）
  local f=$ERRC-$1 k; k=$(( $(cat "$f" 2>/dev/null || echo 0) + 1 )); echo "$k" > "$f"; echo "$k"; }

if [ "$MODE" = scan ]; then
  if ! open_json=$(G pr list --state open --base main --limit 100 --json number,headRefName,headRefOid,isCrossRepository 2>/dev/null); then
    k=$(errcount scan); log pr "pr-land --scan：gh pr list 失敗（連續 $k 輪）"
    [ "$k" -ge 3 ] && notify scan-err "【回覆 coordinator】pr-land.sh --scan：gh pr list 連續 $k 輪失敗（gh 未登入或網路？），非批次 PR 暫停判定。"
    echo "PRLAND SCAN FAIL gh pr list 失敗（連續 $k 輪）"; exit 1
  fi
  rm -f "$ERRC-scan" "$COORD/.pr-land-notified-scan-err"
  fetch_main; need_repo || REPO=""   # 外層 fetch 一次、取 repo 名一次，子程序（--check）沿用
  export PRLAND_FETCHED=1 PRLAND_REPO=$REPO
  c=0
  while IFS=$'\t' read -r num h; do
    [ -n "$num" ] || continue; c=$((c+1))
    r=$(bash "$0" --check "$num" 2>&1 | tail -1); echo "$r"
    case "$r" in
      "PR FAIL #$num "*) rm -f "$ERRC-$num"; notify "$num-${h:0:12}" "$(python3 -I "$ROOT/scripts/py/pr_lib.py" --root "$ROOT" land-fail-msg "$num" "$h" "${r#PR FAIL #"$num" }")" ;;
      "PR ERROR #$num "*) k=$(errcount "$num"); log pr "pr-land --scan：PR #$num 暫時性錯誤（連續 $k 輪）：$(safe_text "$r" 200)"
        [ "$k" -ge 3 ] && notify "$num-err" "【回覆 coordinator】pr-land.sh --scan：PR #$num 判定連續 $k 輪暫時性錯誤：${r#PR ERROR #"$num" }" ;;
      *) rm -f "$ERRC-$num" "$COORD/.pr-land-notified-$num-err" ;;
    esac
  done < <(jq -r --arg re "$PR_RE" '.[]|select(.isCrossRepository==false and (.headRefName|test($re)))|[.number,.headRefOid]|@tsv' <<<"$open_json")
  open=" $(jq -r '[.[].number]|join(" ")' <<<"$open_json") "; seen=" "
  for f in "$SYNC"/*; do
    [ -f "$f" ] && [[ ${f##*/} =~ ^[0-9]+$ ]] || continue
    num=${f##*/}
    [[ $open == *" $num "* ]] && continue   # PR 仍 OPEN（合併前被中斷的標記）：上面的判定行已涵蓋
    if [ "$(G pr view "$num" --json state -q .state 2>/dev/null)" = CLOSED ]; then   # 關閉未合併：殘留標記刪除並通知一次（查不到狀態 → 照舊列 SYNC）
      drop_mark "$num"; notify "closed-$num" "$(closed_msg "$num")"; log pr "pr-land --scan：PR #$num 已關閉（未合併），刪除殘留同步標記"
      echo "PR CLOSED #$num 已關閉（未合併），已刪除同步標記"; continue
    fi
    seen+="$num "
    k=$(sed -n 2p "$f"); if [[ $k =~ ^[1-9][0-9]*$ ]]; then echo "PR SYNC-FAIL #$num count=$k $(sed -n 3p "$f" | cut -c1-300)"; else echo "PR SYNC #$num"; fi
  done
  # 兜底（e2e S11）：GitHub 上已 MERGED、merge commit 不在本機 main 的 pr/ PR，沒有標記也列為 SYNC
  if merged_json=$(G pr list --state merged --base main --limit 30 --json number,headRefName,isCrossRepository,mergeCommit 2>/dev/null); then
    while IFS=$'\t' read -r num mc; do
      [[ $seen == *" $num "* ]] && continue
      git cat-file -e "$mc^{commit}" 2>/dev/null && git merge-base --is-ancestor "$mc" main 2>/dev/null && continue
      echo "PR SYNC #$num"
    done < <(jq -r --arg re "$PR_RE" '.[]|select(.isCrossRepository==false and (.headRefName|test($re)) and (.mergeCommit.oid // "" | test("^[0-9a-f]{40}$")))|[.number,.mergeCommit.oid]|@tsv' <<<"$merged_json")
  else log pr "pr-land --scan：gh pr list --state merged 失敗（本輪略過兜底）"; fi
  echo "PRLAND SCAN $c"; exit 0
fi

n=${1:-}; [[ $n =~ ^[0-9]+$ ]] || { echo "PR FAIL #? 用法：pr-land.sh [--check] <PR 編號> | --scan"; exit 1; }
BR=""; HEAD_OID=""; M=""; MARKED=""
wait_() { echo "PR WAIT #$n $1"; exit 2; }
err_() { [ "$MODE" = run ] && log pr "pr-land ERROR #$n $(safe_text "$1" 200)"; echo "PR ERROR #$n $1"; exit 4; }
fail() { if [ "$MODE" = run ]; then
    [[ $BR =~ $PR_RE && $HEAD_OID =~ ^[0-9a-f]{40}$ ]] && notify "$n-${HEAD_OID:0:12}" "$(python3 -I "$ROOT/scripts/py/pr_lib.py" --root "$ROOT" land-fail-msg "$n" "$HEAD_OID" "$1")"
    log pr "pr-land FAIL #$n $(safe_text "$1" 200)"; fi
  echo "PR FAIL #$n $1"; exit 1; }
wmark() { # <merge commit|空> <失敗次數> <原因>：同步標記 $SYNC/<n>（第 4 行 head <PR head>）
  printf '%s\n%s\n%s\nhead %s\n' "$1" "$2" "$3" "$HEAD_OID" > "$SYNC/.$n.tmp" && mv -f "$SYNC/.$n.tmp" "$SYNC/$n"; }
cfail() { mkdir -p "$CACHE" && printf '%s\n' "$1" > "$CACHE/$n-$HEAD_OID"; fail "$1"; }   # 只跟 head 有關的 CI 失敗：快取
syncfail() { # <原因>：已合入 GitHub、本機同步失敗
  local k=1
  if [ -n "$MARKED" ] && [ -f "$SYNC/$n" ]; then k=$(( $(sed -n 2p "$SYNC/$n" 2>/dev/null || echo 0) + 1 ))
    wmark "$M" "$k" "$(tr '\n' ' ' <<<"$1" | cut -c1-300)"; fi
  notify "$n-sync-$(cksum <<<"$1" | cut -d' ' -f1)" "【回覆 coordinator】pr-land.sh：PR #$n 已合入 GitHub${M:+（${M:0:12}）}，本機同步失敗：$(safe_text "$1" 400)；修復後重跑 bash $ROOT/scripts/pr-land.sh $n（推進器每 30 分鐘提示 platform 重跑，連續 3 次失敗上報）。"
  log pr "pr-land SYNC-FAIL #$n（第 $k 次）$(safe_text "$1" 200)"; echo "PR SYNC-FAIL #$n $1"; exit 3; }
if [ "$MODE" = run ]; then exec 9>"$COORD/.pr-land.lock"; flock -w 600 9 || wait_ "另一個 pr-land.sh 執行中"; fi

SYNC_ERR=
sync_to() { # <commit> <說明>：本機 main 帶到含 <commit>；本機 main 是祖先 → ff；分岔且 merge-tree 無衝突 → 建同步 commit（第一親代＝本機 main、
  #   第二親代＝<commit>）再 ff（不 reset、不遺失本機 commit；e2e S11b／S27：推進器規則 11 讓本機 main 幾乎總是領先 GitHub）。成功 0；失敗 1＋SYNC_ERR
  local T=$1 C t lm out _ c=0
  for _ in 1 2 3 4 5; do
    git merge-base --is-ancestor "$T" main && return 0
    lm=$(git rev-parse main)
    if git merge-base --is-ancestor "$lm" "$T"; then C=$T
    elif t=$(git merge-tree --write-tree "$lm" "$T" 2>/dev/null); then
      C=$(git commit-tree "$(head -1 <<<"$t")" -p "$lm" -p "$T" -m "Merge $2 into main（本機 main 同步，pr-land.sh）" 2>&1) \
        || { SYNC_ERR="建立本機 main 同步 commit 失敗：$(tail -1 <<<"$C" | cut -c1-200)"; return 1; }
    else SYNC_ERR="本機 main 與 ${T:0:12}（$2）衝突，無法自動同步：本機有 GitHub 沒有的 commit（$(git log --format='%h %s' "$T..$lm" | head -3 | tr '\n' ';' | cut -c1-200)）；請 coordinator 裁決處理後重跑"; return 1
    fi
    out=$(git merge -q --ff-only "$C" 2>&1) && return 0
    if grep -q 'index\.lock' <<<"$out"; then [ $((c+=1)) -lt 3 ] && { sleep 2; continue; }; break; fi
    grep -qE 'would be overwritten|untracked working tree files' <<<"$out" && break
    sleep 1   # main 剛被推進（其他角色 commit）：重算
  done
  if grep -q 'index\.lock' <<<"$out"; then SYNC_ERR="index.lock 存在（另一個 git 程序執行中或殘留）：$(grep -m1 'index\.lock' <<<"$out" | cut -c1-200)"
  elif grep -qE 'would be overwritten|untracked working tree files' <<<"$out"; then
    SYNC_ERR="主 working tree 未提交改動擋住本機 main 同步（$(grep -A3 -E 'would be overwritten|untracked working tree' <<<"$out" | sed -n 2,4p | tr -s ' \t\n' ' ' | cut -c1-200)）：請 triage 清理"
  else SYNC_ERR="git merge --ff-only 失敗：$(tail -2 <<<"$out" | tr '\n' ' ' | cut -c1-200)"; fi
  return 1; }
sync_main() { # 本機 main 同步到 merge commit $M；失敗 → SYNC-FAIL
  [ "$(git symbolic-ref -q HEAD)" = refs/heads/main ] || syncfail "主 working tree 不在 main（$(git symbolic-ref -q --short HEAD || echo detached HEAD)），無法同步本機 main"
  sync_to "$M" "PR #$n merge ${M:0:7}" || syncfail "$SYNC_ERR"; }

landed() { # [merge commit] [註記]：已確認 MERGED
  local rh
  M=${1:-}
  mark() { local k; k=$(sed -n 2p "$SYNC/$n" 2>/dev/null); [[ $k =~ ^[0-9]+$ ]] || k=0   # 保留先前的失敗次數（推進器據此上報）
    wmark "$M" "$k" "$(sed -n 3p "$SYNC/$n" 2>/dev/null)"; }
  { mkdir -p "$SYNC" && mark; } 2>/dev/null && MARKED=1 || syncfail "寫同步標記失敗（$SYNC/$n）"
  [[ $M =~ ^[0-9a-f]{40}$ ]] || M=$(G pr view "$n" --json mergeCommit -q '.mergeCommit.oid // empty' 2>/dev/null)
  [[ $M =~ ^[0-9a-f]{40}$ ]] || syncfail "取不到 merge commit（gh 失敗？）"
  mark
  timeout 120 git fetch -q origin main >/dev/null 2>&1 || true   # 合併後取 merge commit（必要的第二次 fetch）
  git cat-file -e "$M^{commit}" 2>/dev/null || syncfail "fetch 後本機沒有 merge commit $M（網路？）"
  [ "$(git rev-list --parents -n1 "$M" | wc -w)" -ge 3 ] || syncfail "PR 不是以 merge commit 合併（$M 只有一個親代：squash／rebase 會破壞任務辨識）"
  git merge-base --is-ancestor "$HEAD_OID" "$M" || syncfail "merge commit $M 不含 PR head $HEAD_OID"
  rh=$(timeout 60 git ls-remote origin "refs/heads/$BR" 2>/dev/null | cut -f1)
  if [ -n "$rh" ] && git merge-base --is-ancestor "$rh" "$M" 2>/dev/null; then   # 分支名已驗白名單；遠端有合併後的新 commit 就不刪
    need_repo && G api -X DELETE "repos/$REPO/git/refs/heads/$BR" >/dev/null 2>&1 || log pr "pr-land #$n 刪除遠端分支 $BR 失敗（不影響合入）"
  fi
  sync_main
  drop_mark "$n"; rm -f "$COORD"/.pr-land-notified-"$n"-* "$CACHE/$n"-* "$ERRC-$n"
  log pr "pr-land MERGED $BR PR #$n → ${M:0:7}（本機 main $(git rev-parse --short main)）"
  echo "PR MERGED #$n $M${2:-}"; exit 0; }

# stdout／stderr 分開收：gh ≥2.105 在 stderr 印「gh event listen」提示，混進 JSON 會解析失敗（2026-12-12 #71／#72 卡住）
ve=$(mktemp); trap 'rm -f "$ve"' EXIT
v=$(G pr view "$n" --json state,baseRefName,headRefName,headRefOid,isCrossRepository,mergeable,mergeCommit 2>"$ve") \
  || { grep -qiE 'no pull requests? found|could not resolve' "$ve" && fail "PR 不存在"; err_ "gh pr view 失敗（gh 未登入或網路？）：$(tail -1 "$ve" | cut -c1-200)"; }
# 一次解析（\x1f 分隔：tab 是 IFS 空白，空欄位會被合併而錯位；外部字串去控制字元）
IFS=$'\x1f' read -r BR HEAD_OID st mergeable base xrepo mcommit < <(jq -r '[.headRefName, .headRefOid, .state, .mergeable, .baseRefName, .isCrossRepository, .mergeCommit.oid]
  |map(if . == null then "" else tostring end | gsub("[\u0000-\u001f]"; ""))|join("\u001f")' <<<"$v" 2>/dev/null) || err_ "解析 gh pr view 失敗"
[[ $BR == batch-* ]] && fail "批次 PR（$(safe_text "$BR" 80)）走 batch-done.sh／pr-merge.sh，不由 pr-land.sh 合併"
[[ $BR =~ $PR_RE ]] || fail "head 分支 $(safe_text "${BR:-（空）}" 80) 不是 pr/<slug>，pr-land.sh 不處理"
[ "$xrepo" = false ] || fail "PR 來自 fork，不合併"
[ "$base" = main ] || fail "base 不是 main（$(safe_text "$base" 60)）"
[ "$st" = CLOSED ] || [[ $HEAD_OID =~ ^[0-9a-f]{40}$ ]] || err_ "取不到 PR head"   # CLOSED 不需要 head
case "$st" in
  MERGED) [ "$MODE" = check ] && { echo "PR MERGED #$n $mcommit"; exit 0; }
          landed "$mcommit" "（已合入）" ;;
  CLOSED) if [ "$MODE" = run ] && [ -f "$SYNC/$n" ]; then   # 殘留的同步標記（合併前被中斷後 PR 被關閉）：刪除並通知一次
            drop_mark "$n"; notify "closed-$n" "$(closed_msg "$n")"; log pr "pr-land #$n 已關閉（未合併），刪除殘留同步標記"; fi
          echo "PR FAIL #$n PR 已關閉（未合併）"; exit 1 ;;
  OPEN) [ "$MODE" = run ] && drop_mark "$n" ;;   # 前一次在 gh pr merge 前後被中斷留下的標記：PR 仍 OPEN＝沒合併
  *) err_ "PR 狀態不明：$(safe_text "$st" 40)" ;;
esac
# ── 判定（全部通過前不推本機 main、不寫 GitHub）──
fetch_main
git rev-parse -q --verify refs/remotes/origin/main >/dev/null || err_ "本機沒有 origin/main"
git cat-file -e "$HEAD_OID^{commit}" 2>/dev/null || timeout 120 git fetch -q origin "refs/heads/$BR" >/dev/null 2>&1
git cat-file -e "$HEAD_OID^{commit}" 2>/dev/null || err_ "本機沒有 PR head ${HEAD_OID:0:12}（fetch 失敗？）"
mb=$(git merge-base origin/main "$HEAD_OID") || fail "PR head 與 origin/main 沒有共同祖先"
cls=$(git diff -z --no-renames --name-only "$mb" "$HEAD_OID" | pr_path_class)   # --no-renames：改名的舊路徑也檢查
code=$(grep -P '^CODE\t' <<<"$cls" | cut -f2 | head -3 | paste -sd' ')
[ -z "$code" ] || fail "PR 動到程式碼（$code）：程式碼只走 task PR（swe → task_pr.py），不經 pr/ PR"
REQU=$(grep -P '^USER\t' <<<"$cls" | cut -f2 | head -5 | paste -sd' ')
# UNKNOWN：main 剛被推（推進器規則 11 同一輪先推交接單）時 GitHub 要重算，單次查詢幾乎必中；稍等重查（2026-12-12 #71 連續多輪卡 UNKNOWN）
for ((i=${PRLAND_UNKNOWN_TRIES:-4}; i>0; i--)); do [ "$mergeable" = UNKNOWN ] || break
  sleep "${PRLAND_UNKNOWN_SLEEP:-5}"; mergeable=$(G pr view "$n" --json mergeable -q .mergeable 2>/dev/null | tr -cd 'A-Z_') || mergeable=UNKNOWN; done
case "$mergeable" in
  MERGEABLE) ;;
  CONFLICTING) fail "與 main 衝突：請在 pr/ 分支合入最新 main 後以 pr-open.sh 重推" ;;
  *) wait_ "GitHub 尚未算出能否合併（mergeable=${mergeable:-?}）" ;;
esac
cr=""; [[ $(head -1 "$CACHE/$n-$HEAD_OID" 2>/dev/null) =~ (CI\ FAIL\ |run=)([0-9]+) ]] && cr=${BASH_REMATCH[2]}   # 快取的失敗 run 已重跑成功（gh run rerun）→ 快取失效（2026-12-14 #107）
[ -n "$cr" ] && [ "$(G run view "$cr" --json conclusion -q .conclusion 2>/dev/null)" = success ] && rm -f "$CACHE/$n-$HEAD_OID"
[ -f "$CACHE/$n-$HEAD_OID" ] && fail "$(head -1 "$CACHE/$n-$HEAD_OID")（同一 head 已判定，未重跑 CI 查詢）"
ci=$(CI_REPO=${REPO:-${CI_REPO:-}} bash "$ROOT/scripts/ci-result.sh" --pr "$n" --timeout "${PR_LAND_CI_TIMEOUT:-0}" --baseline "$mb" --require scripts-e2e,lint 2>&1); rc=$?
cl=$(tail -1 <<<"$ci" | tr -d '\000-\037' | cut -c1-300)
case "$rc" in
  0) ;;
  2) wait_ "$cl" ;;
  3) [[ $cl == "CI ERROR 無基準："* ]] && cfail "$cl"; err_ "$cl" ;;   # 無基準＝merge-base 太舊：FAIL（快取、通知一次），不當暫時性錯誤
  *) w=$(python3 -I "$ROOT/scripts/py/main_broken.py" --root "$ROOT" pr-wait "$n" "$HEAD_OID" <<<"$ci") && wait_ "$w"; cfail "$cl" ;;   # 與 main 的失敗相同 → WAIT（不快取、不通知）
esac
rs=$(grep -oP '^RUN \S+ commit=\K[0-9a-f]{40}' <<<"$ci" | head -1); run=$(grep -oP '^RUN \K[0-9]+' <<<"$ci" | head -1)
[ "$rs" = "$HEAD_OID" ] || wait_ "CI 判定的 commit ${rs:-?} 不是 PR head ${HEAD_OID:0:12}（PR 剛更新），等新 head 的 CI"
need_repo || err_ "取不到 repo 名稱（gh 未登入？）"
j=$(G api "repos/$REPO/actions/runs/$run/jobs?per_page=100" 2>/dev/null) || err_ "查 run $run 的 jobs 失敗"
# scripts-e2e 與 lint 必須存在且 conclusion＝success（ci-result.sh 的 --require 只擋 failure；pr/ PR 要求更嚴）
jb=$(jq -r '["scripts-e2e","lint"] as $r | [ $r[] as $n | ([.jobs[]?|select(.name==$n)]|last) as $x
      | select(($x.conclusion // "") != "success") | "\($n)=\(if $x == null then "不存在" else ($x.conclusion // $x.status // "?") end)" ] | join(",")' <<<"$j" 2>/dev/null) \
  || err_ "解析 run $run 的 jobs 失敗"
if [ -n "$jb" ]; then
  grep -qE '=(queued|in_progress|waiting|pending|requested)(,|$)' <<<"$jb" && wait_ "CI job 尚未完成（$jb）"
  # 被取消的 job 重跑可能成功：附 run 編號，上面的快取失效判斷才認得（2026-12-26 #833 重跑全綠後仍停兩小時）
  [[ $jb == *=cancelled* ]] && rn=" run=$run" || rn=""
  cfail "CI job 未成功（$jb）：pr/ PR 的 scripts-e2e 與 lint 須為 success（skipped／cancelled／不存在不算通過）$rn"
fi
ap=$(python3 -I "$ROOT/scripts/py/pr_lib.py" --root "$ROOT" approval "$PR_APPROVED_DIR" "$n" "$HEAD_OID" "$REQU" "${PRLAND_REVIEW:-}" "$mb" "$MODE")   # 核准：只認（PRLAND_REVIEW=1）review PASS＋auto
[[ $ap == "OK "* ]] || wait_ "${ap#WAIT }"
ov=$(comm -z -12 <(git status --porcelain=v1 -z -uall | while IFS= read -r -d '' e; do printf '%s\0' "${e:3}"; case "${e:0:1}" in R|C) IFS= read -r -d '' e && printf '%s\0' "$e" ;; esac; done | sort -zu) \
                 <(git diff -z --no-renames --name-only "$mb" "$HEAD_OID" | sort -zu) | tr '\0' '\n' | head -3 | paste -sd'；')
[ -z "$ov" ] || wait_ "主 working tree 有和 PR 重疊的未提交改動（$ov），合併後無法 ff 本機 main：請 triage 清理後重跑"
mt_ok() { git merge-tree --write-tree "$(git rev-parse main)" "$HEAD_OID" >/dev/null 2>&1 \
  || fail "本機 main（$(git rev-parse --short=12 main)）與 PR head 合併有衝突：請在 pr/ 分支合入最新 main 後以 pr-open.sh 重推"; }
mt_ok
[ "$MODE" = check ] && { echo "PR READY #$n $HEAD_OID${REQU:+ REQUIRES-USER}"; exit 0; }
[ "$(git symbolic-ref -q HEAD)" = refs/heads/main ] || wait_ "主 working tree 不在 main，合併後無法 ff 本機 main：請 triage 處理"

# ── 合併前（判定全部通過後才寫入）：本機 main 推上 GitHub，與 origin/main、GitHub main 一致（e2e S27：GitHub main 有本機沒有的 commit → 先同步再推）──
if ! git merge-base --is-ancestor refs/remotes/origin/main main; then
  sync_to refs/remotes/origin/main "origin/main $(git rev-parse --short refs/remotes/origin/main)" || wait_ "合併前同步 GitHub main 失敗：$SYNC_ERR"
fi
push_main || wait_ "推本機 main 失敗（$(cut -c1-200 <<<"$PUSH_LAST")）：合併前本機 main 須先推上 GitHub"
lm=$(git rev-parse main); gm=$(timeout 60 git ls-remote origin refs/heads/main 2>/dev/null | cut -f1)
[ "$lm" = "$gm" ] && [ "$(git rev-parse refs/remotes/origin/main)" = "$lm" ] \
  || wait_ "本機 main ${lm:0:12} 與 origin/main $(git rev-parse --short=12 refs/remotes/origin/main)／GitHub main ${gm:0:12} 不同（推送後又有新 commit？），下一輪重試"
mt_ok   # 同步／推送後本機 main 可能前進：以最新 main 再驗一次（本機運算）
r=$(python3 -I "$ROOT/scripts/py/pr_lib.py" --root "$ROOT" premerge "$n" "$HEAD_OID" "$PR_APPROVED_DIR" "$REQU" "${PRLAND_REVIEW:-}" "$mb" "$MODE" "$ap") || { [[ $r == ERROR* ]] && err_ "${r#ERROR }"; wait_ "${r#WAIT }"; }   # 合併前重新驗證（PR 狀態、head、核准不變）
# index.lock：寫同步標記前一刻檢查（此後到 gh pr merge 之間沒有網路呼叫；e2e S06：lock 在時不先在 GitHub 合併）
[ -e "$(git rev-parse --git-path index.lock)" ] && wait_ "index.lock 存在（另一個 git 程序執行中或殘留），合併後無法同步本機 main：未合併，下一輪重試"
# 呼叫 gh pr merge 之前就寫同步標記（e2e S11：合併成功後、寫標記前被 kill → --scan 找不到、本機 main 沒人同步）；沒合併成功再移除
{ mkdir -p "$SYNC" && wmark "" 0 "合併中（pr-land.sh 執行 gh pr merge）"; } 2>/dev/null || wait_ "寫同步標記失敗（$SYNC/$n），不合併"
if ! o=$(G pr merge "$n" --merge --match-head-commit "$HEAD_OID" 2>&1); then
  v=$(G pr view "$n" --json state,headRefOid 2>/dev/null)
  if [ "$(jq -r '.state // ""' <<<"$v")" != MERGED ]; then
    [ "$(jq -r '.state // ""' <<<"$v")" = OPEN ] && drop_mark "$n"   # 確定沒合併才移除；查不到狀態就留著，由 --scan 兜底
    [ "$(jq -r '.headRefOid // ""' <<<"$v")" = "$HEAD_OID" ] || wait_ "PR head 在判定後變動（${HEAD_OID:0:12} → $(jq -r '.headRefOid // "?"' <<<"$v" | cut -c1-12)），未合併；需重新核准新 head"
    err_ "gh pr merge 失敗（可重跑）：$(tail -2 <<<"$o" | tr '\n' ' ' | cut -c1-300)"
  fi
fi
log pr "pr-land #$n $BR 已以 merge commit 合併（head ${HEAD_OID:0:7}；$cl）"
landed
