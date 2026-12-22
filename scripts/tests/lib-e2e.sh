#!/usr/bin/env bash
# lib-e2e.sh — scripts/tests/*-e2e.sh 共用框架（由 e2e 腳本 source，不單獨執行）
#
# 提供：前置檢查（SRC、相依工具、GNU grep -P）、暫存目錄（mktemp -d＋trap 清理）、假工具（fake-bin/ 複製到暫存目錄並前置 PATH）、
#       chk 斷言與兩支 e2e 共用的 helper、假 repo（fresh／task）、SAFE 前後比對、失敗摘要與最後一行。
#       CI 假環境 e2e_ci_on／ci_mode／push_mode（release.sh rc build／test 改到 GitHub Actions 的推送與 ci-result 判定；見該函式註解）。
# 用法：SCRIPT_DIR=<本目錄>; . "$SCRIPT_DIR/lib-e2e.sh"; e2e_init <暫存目錄前綴>; …案例…; e2e_safe_end; e2e_finish
# 契約：最後一行 `E2E PASS <n>` 或 `E2E FAIL <失敗數>/<總數>`；exit 0（全過）／1（有失敗）；前置中止印 `ABORT <原因>`、exit 2。
# 環境：SRC=<repo 根> 覆寫被測 scripts/ 來源（預設＝本檔所在 repo 根，只讀）；E2E_KEEP=1 保留暫存目錄（路徑印到 stderr）；
#       E2E_REAL_REPO 覆寫 SAFE 檢查的真 repo（預設 /home/ubuntu/Workspace/oh-my-moda；不存在時兩次皆空）。
# git 設定隔離：GIT_CONFIG_NOSYSTEM=1；GIT_CONFIG_GLOBAL 一律指向當前假 HOME 的 .gitconfig（fresh 切換 HOME 時一起切），
#       所以外部設 GIT_CONFIG_GLOBAL=/dev/null（CI 隔離 runner 的 ~/.gitconfig）也不影響假 repo；結束時還原外部原值。
# shellcheck disable=SC2034   # 這裡指定的變數（R、G、OUT、NPASS…）由 source 本檔的 e2e 腳本使用

E2E_REAL_REPO=${E2E_REAL_REPO:-/home/ubuntu/Workspace/oh-my-moda}
# 真 repo 的「e2e 特有痕跡」（真 repo 有多個 agent 同時使用，只比對這些，不做整份相等比對）：
#   ref：ZT-9xx 任務分支／tag、e2e 的 batch-<1～3 位數>（真 repo 的 batch 是 batch-YYYYMMDD-HHMM）、e2e 的 DEVELOP-REGRESS-37237a7-swe-N（真 repo 有同前綴的 -mainfix 分支）
#   status：task()／direct() 在 oh-my-moda-cli/src/ 建立的檔名（取自兩支 e2e 實際用到的檔名）
E2E_REF_RE='^\S*(ZT-9\d\d|/batch-\d{1,3}(?=\s)|DEVELOP-REGRESS-37237a7-swe-\d)'
E2E_PATH_RE='oh-my-moda-cli/src/(a|a3|a5|b|c|d|dr|e|fail|misc|rg|rl|s5|s6|shared|x|y|zt9\d\d[a-z]?)\.rs"?$'

e2e_abort() { echo "ABORT $*"; exit 2; }

# e2e_init <前綴>：前置檢查、建暫存目錄、裝假工具、記錄 SAFE 基準
e2e_init() {
  SRC=${SRC:-$(cd "$SCRIPT_DIR/../.." && pwd)}
  SRC=$(cd "$SRC" 2>/dev/null && pwd) || e2e_abort "SRC 不存在：$SRC"
  [ -f "$SRC/scripts/release.sh" ] || e2e_abort "$SRC/scripts/release.sh 不存在"
  local t
  for t in git jq grep sed awk flock md5sum mktemp paste sort comm stat; do command -v "$t" >/dev/null || e2e_abort "缺少相依工具 $t（PATH=$PATH）"; done
  grep -qP '\d' <<<1 2>/dev/null || e2e_abort "grep 不支援 -P（需要 GNU grep＋PCRE）"
  E=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/$1.XXXXXX") || e2e_abort "mktemp 失敗"
  REALHOME=$HOME                                    # 執行開始時的真 HOME（只讀，用於 SAFE 比對）
  E2E_GCG0_SET=${GIT_CONFIG_GLOBAL+1}; E2E_GCG0=${GIT_CONFIG_GLOBAL-}
  trap e2e_cleanup EXIT
  W=$E/w; export E_LOG=$W/log; mkdir -p "$W" "$E_LOG" "$E/bin"
  local f
  for f in cargo herdr rg; do
    [ -f "$SCRIPT_DIR/fake-bin/$f" ] || e2e_abort "缺少假工具 $SCRIPT_DIR/fake-bin/$f"
    cp "$SCRIPT_DIR/fake-bin/$f" "$E/bin/$f"; chmod +x "$E/bin/$f"
  done
  export PATH=$E/bin:$PATH
  export GIT_CONFIG_NOSYSTEM=1
  SRC_REPO=$(git -C "$SRC" rev-parse --show-toplevel 2>/dev/null || echo "$SRC")
  NPASS=0; NFAIL=0; FAILS=(); OUT=""               # OUT＝最近一次被測指令的完整輸出（chk 失敗時印末 12 行）
  SAFE_REAL0=$(e2e_real_state); SAFE_SRC0=$(e2e_src_status); SAFE_MAIN0=$(e2e_main_traces)
}
e2e_restore_env() {
  export HOME=$REALHOME
  if [ -n "$E2E_GCG0_SET" ]; then export GIT_CONFIG_GLOBAL=$E2E_GCG0; else unset GIT_CONFIG_GLOBAL; fi
}
e2e_cleanup() { e2e_restore_env; if [ -n "${E2E_KEEP:-}" ]; then echo "E2E_KEEP：保留 $E" >&2; else rm -rf "$E"; fi; }
# 切換假 HOME（git 全域設定跟著切到假 HOME 的 .gitconfig）
e2e_home() { export HOME=$1 GIT_CONFIG_GLOBAL=$1/.gitconfig; }

# ── SAFE ────────────────────────────────────────────────────────────────
# SRC 所在 repo 的 ZT-9* ref 數、含暫存目錄的 worktree 數；真 HOME 的部署紀錄 mtime／lines 清單／出版狀態目錄
e2e_real_state() {
  local st=$REALHOME/.local/state/oh-my-moda
  { git -C "$SRC_REPO" for-each-ref --format='%(refname)' 2>/dev/null | grep -c 'ZT-9'
    git -C "$SRC_REPO" worktree list 2>/dev/null | grep -cF "$E"
    stat -c %Y "$st/deployed.json" 2>/dev/null; ls "$st/lines" 2>/dev/null
    [ -e "$st" ] && echo state=y || echo state=n
    ls -A "$st/release/" "$st/release/cut" 2>&1 | md5sum; } | paste -sd' '   # 只比名稱：ls -la 的 . ／.. 與子目錄 mtime 會被線上推進器改動而誤報（2026-12-20 多支 e2e SAFE 誤判）
}
e2e_src_status() { GIT_OPTIONAL_LOCKS=0 git -C "$SRC" status --porcelain 2>&1; }
# 真 repo 的 e2e 特有痕跡（refname objectname／status 路徑／含暫存目錄的 worktree）；真 repo 不存在時為空
e2e_main_traces() {
  git -C "$E2E_REAL_REPO" rev-parse --git-dir >/dev/null 2>&1 || return 0
  { GIT_OPTIONAL_LOCKS=0 git -C "$E2E_REAL_REPO" for-each-ref --format='%(refname) %(objectname)' 2>/dev/null | grep -P "$E2E_REF_RE" | sed 's/^/ref /'
    GIT_OPTIONAL_LOCKS=0 git -C "$E2E_REAL_REPO" status --porcelain --untracked-files=all 2>/dev/null | grep -P "$E2E_PATH_RE" | sed 's/^/status /'
    GIT_OPTIONAL_LOCKS=0 git -C "$E2E_REAL_REPO" worktree list 2>/dev/null | grep -F "$E" | sed 's/^/worktree /'; } | sort
}
# 結束前呼叫：還原 HOME／git 設定，跑 SAFE 與 TOOLS 檢查
e2e_safe_end() {
  e2e_restore_env
  local real1 src1 main1 newtr
  real1=$(e2e_real_state); src1=$(e2e_src_status); main1=$(e2e_main_traces)
  echo "== 安全：真實 repo／真實 HOME 未被觸碰"
  OUT="before=[$SAFE_REAL0] after=[$real1]"
  chk "SAFE SRC repo 無 ZT-9* ref、無 e2e worktree；真 HOME 部署紀錄與出版狀態目錄不變"  eq "$SAFE_REAL0" "$real1"
  OUT="git status --porcelain 差異（comm -3：左欄只在開始、右欄只在結束）：
$(comm -3 <(printf '%s\n' "$SAFE_SRC0" | sort) <(printf '%s\n' "$src1" | sort))"
  chk "SAFE SRC 工作樹 git status --porcelain 前後相同（沒寫進 repo）"  eq "$SAFE_SRC0" "$src1"
  newtr=$(comm -13 <(printf '%s\n' "$SAFE_MAIN0") <(printf '%s\n' "$main1") | grep -v '^$')
  OUT="$E2E_REAL_REPO 新出現的 e2e 痕跡：
$newtr"
  chk "SAFE 真 repo $E2E_REAL_REPO 沒有新出現的 e2e 痕跡（ZT-9* 等 ref、e2e 檔名、e2e worktree）"  eq "$newtr" ""
  OUT=$(cat "$E_LOG/rg.log" 2>/dev/null)
  chk "TOOLS 假 rg 沒有遇到不支援的選項"  bash -c '! grep -q "^rg UNSUPPORTED" "$1" 2>/dev/null' _ "$E_LOG/rg.log"
}
# 失敗摘要＋最後一行；exit 0／1
e2e_finish() {
  local f total=$((NPASS+NFAIL))
  echo
  echo "通過 $NPASS，失敗 $NFAIL"
  if [ "$NFAIL" -gt 0 ]; then
    echo "== 失敗摘要（$NFAIL 項）"
    for f in "${FAILS[@]}"; do echo "  ✗ $f"; done
    echo "E2E FAIL $NFAIL/$total"; exit 1
  fi
  echo "E2E PASS $NPASS"; exit 0
}

# ── 斷言與共用 helper ───────────────────────────────────────────────────
chk() { local n=$1; shift
  if "$@"; then NPASS=$((NPASS+1)); echo "  PASS $n"
  else NFAIL=$((NFAIL+1)); FAILS+=("$n"); echo "  FAIL $n"; echo "    條件：$*"; echo "    最近輸出（末 12 行）："; tail -12 <<<"$OUT" | sed 's/^/      | /'; fi; }
g()           { git -C "$R" "$@"; }
has_tag()     { g rev-parse -q --verify "refs/tags/$1" >/dev/null; }
in_tree()     { g cat-file -e "$1:oh-my-moda/crates/oh-my-moda-cli/src/$2" 2>/dev/null; }
not_in_tree() { ! in_tree "$@"; }
tree_has()    { g show "$1:oh-my-moda/crates/oh-my-moda-cli/src/$2" 2>/dev/null | grep -qF "$3"; }
out_has()     { grep -qF -- "$1" <<<"$OUT"; }
out_lacks()   { ! out_has "$1"; }
last_re()     { tail -1 <<<"$OUT" | grep -qP -- "$1"; }
semver_of()   { jq -r '.semver // ""' "$1" 2>/dev/null; }
prim_is()     { [ "$(semver_of "$HOME/.local/state/oh-my-moda/deployed.json")" = "$1" ]; }
eq()          { [ "$1" = "$2" ]; }
ne()          { [ "$1" != "$2" ]; }
ST()          { echo "$HOME/.local/state/oh-my-moda"; }
CUTF()        { echo "$HOME/.local/state/oh-my-moda/release/cut/v$1.txt"; }
MANIF()       { echo "$HOME/.local/state/oh-my-moda/release/manifest/$1.txt"; }
cutfield()    { awk -v k="$2" '$1=="#" && $2==k {$1=$2=""; sub(/^ +/, ""); print; exit}' "$(CUTF "$1")" 2>/dev/null; }
mergeof()     { g log --merges --format=%H --grep "^Merge branch '$1-$2'" main | head -1; }   # <TaskID> <swe 後綴>
setplan()     { { printf '# 出版計畫（e2e）\n\n'; printf '%s\n' "$@"; } > "$R/docs/releases/next.md"; g add docs/releases/next.md; g commit -q -m "release plan: e2e" -- docs/releases/next.md; }
# setst <TaskID> <狀態>：改 backlog 狀態並 commit 到 main（同 PM「Accept …」；正式版條件以 main 上該列狀態變更的 commit 時間為判定時間）
setst()       { sed -i -E "s/^\| $1 \|(.*)\| [A-Za-z ]+ \|$/| $1 |\1| $2 |/" "$R/oh-my-moda/docs/requirements/backlog.md"
                g commit -q -m "Accept $1: $2（e2e）" -- oh-my-moda/docs/requirements/backlog.md >/dev/null 2>&1 || true; }
regress_ok() { # <deployed.json>：在 main commit 回歸報告（REGRESS PASS）
  local h; h=$(jq -r .hash "$1"); printf '# 驗收回歸 %s\n\nREGRESS PASS\n' "$h" > "$R/oh-my-moda/docs/bootstrap/regress-$h.md"
  g add "oh-my-moda/docs/bootstrap/regress-$h.md"; g commit -q -m "驗收回歸 $h: PASS" -- "oh-my-moda/docs/bootstrap/regress-$h.md"; }
rel()  { OUT=$(cd "$R" && RELEASE_MIN_INTERVAL=0 bash "$R/scripts/release.sh" "$@" 2>&1); echo "$OUT" >> "$G/release.out"; echo "    \$ release.sh $* → $(tail -1 <<<"$OUT")"; }
plan() { OUT=$(cd "$R" && RELEASE_MIN_INTERVAL=0 bash "$R/scripts/release-plan.sh" "$@" 2>&1); echo "    \$ release-plan.sh $* → $(tail -1 <<<"$OUT")"; }
snap() { { g for-each-ref --format='%(refname) %(objectname)'; g rev-parse HEAD; g status --porcelain; md5sum "$R/docs/coordination/release-last.log" 2>/dev/null; ls "$R/handoff"; } | md5sum; }

# ── 假 repo ─────────────────────────────────────────────────────────────
fresh() { # <名稱>：拋棄式假 repo＋假 HOME；被測腳本複製進來並改指向假 repo
  local n=$1 f v
  G=$W/$n; R=$G/repo; e2e_home "$G/home"; mkdir -p "$R" "$HOME/.cargo/bin"
  printf '[user]\n\tname = e2e\n\temail = e2e@example.invalid\n[init]\n\tdefaultBranch = main\n[advice]\n\tdetachedHead = false\n' > "$HOME/.gitconfig"
  git init -q -b main "$R"
  mkdir -p "$R"/oh-my-moda/crates/oh-my-moda-cli/src "$R"/oh-my-moda/docs/requirements "$R"/oh-my-moda/docs/bootstrap \
           "$R"/docs/releases "$R"/docs/coordination "$R"/handoff "$R"/scripts
  printf '[workspace]\nmembers = ["crates/oh-my-moda-cli"]\n' > "$R/oh-my-moda/Cargo.toml"; : > "$R/oh-my-moda/Cargo.lock"
  printf '[package]\nname = "oh-my-moda-cli"\n\n[[bin]]\nname = "ommd"\npath = "src/main.rs"\n' > "$R/oh-my-moda/crates/oh-my-moda-cli/Cargo.toml"
  printf 'fn main() { let _ = option_env!("OMMD_VERSION"); }\n' > "$R/oh-my-moda/crates/oh-my-moda-cli/src/main.rs"
  printf 'line=0\n' > "$R/oh-my-moda/crates/oh-my-moda-cli/src/shared.rs"
  { echo '| ID | Title | Source | Status |'; echo '|---|---|---|---|'
    for v in $(seq 901 915); do echo "| ZT-$v | task $v | internal | Deployed |"; done; } > "$R/oh-my-moda/docs/requirements/backlog.md"
  printf '# cadence\n' > "$R/docs/releases/cadence.md"
  echo '# DEPLOYMENTS' > "$R/DEPLOYMENTS.md"
  for f in release.sh release-plan.sh lib-roles.sh lib-release.sh deploy-ommd.sh next-rc.sh regress-acceptance.sh backport-register.sh release-status.sh dashboard-data.sh lib-batch.sh cc-changelog.sh merge-guard.sh; do
    [ -f "$SRC/scripts/$f" ] || continue
    sed "s#/home/ubuntu/Workspace/oh-my-moda#$R#g" "$SRC/scripts/$f" > "$R/scripts/$f"; done
  mkdir -p "$R/scripts/py"; cp "$SRC"/scripts/py/*.py "$R/scripts/py/"   # merge-guard 第 5 項 bash_lint.py；lib-roles.sh 的 pr_review_*／pr_pick 等一行呼叫 pr_lib.py
  # 本機不編譯（使用者 2026-12-10）：deploy-ommd.sh 只裝 CI 執行檔。真 ci_fetch（gh／attestation／bwrap）由 deploy-ci-test.sh 測；
  #   這裡把它換成 e2e_ci_fetch：release.sh 傳 DEPLOY_CI_RUN（CI PASS）才給一個 --version 正確的假執行檔（預設「oh-my-moda-cli <semver>」；$G/deploy-ci-fmt=new →「<semver> (oh my jet)」、newbad →「<semver>0 (oh my jet)」）；$G/deploy-ci-mode=NONE → 沒有 artifact
  #   每次呼叫記到 $G/deploy-ci.log（run、分支、semver、lockfds）
  # shellcheck disable=SC2016   # 單引號內的 $… 是寫進假腳本的字面內容
  printf '%s\n' 'e2e_ci_fetch() {' \
    "  echo \"e2e_ci_fetch run=\${DEPLOY_CI_RUN:-} branch=\${DEPLOY_BRANCH:-} semver=\$semver lockfds=\$(ls -l /proc/\$\$/fd 2>/dev/null | grep -c '\\.release\\.lock')\" >> \"$G/deploy-ci.log\"" \
    "  [ \"\$(cat \"$G/deploy-ci-mode\" 2>/dev/null)\" != NONE ] || { CIWHY=\"e2e：run \${DEPLOY_CI_RUN:-?} 沒有 release-bin artifact\"; return 1; }" \
    '  [ -n "${DEPLOY_CI_RUN:-}" ] || { CIWHY="e2e：沒有 DEPLOY_CI_RUN（不是 CI PASS 的出版部署）"; return 1; }' \
    '  CIRUN=$DEPLOY_CI_RUN; CIDIR=$(mktemp -d) || return 1' \
    "  ov=\"oh-my-moda-cli \$semver\"; case \$(cat \"$G/deploy-ci-fmt\" 2>/dev/null) in new) ov=\"\$semver (oh my jet)\" ;; newbad) ov=\"\${semver}0 (oh my jet)\" ;; esac" \
    '  printf '"'"'#!/bin/sh\n[ "$1" = --version ] && echo "%s"\nexit 0\n'"'"' "$ov" > "$CIDIR/ommd"; chmod +x "$CIDIR/ommd"' \
    '  CISHA=$(sha256sum "$CIDIR/ommd" | cut -d" " -f1); }' > "$G/e2e-ci-fetch.sh"
  sed -i "s#^ci_fetch || fail #. \"$G/e2e-ci-fetch.sh\"; e2e_ci_fetch || fail #" "$R/scripts/deploy-ommd.sh"
  grep -q '^\. .*e2e-ci-fetch\.sh"; e2e_ci_fetch || fail ' "$R/scripts/deploy-ommd.sh" || e2e_abort "deploy-ommd.sh 的 ci_fetch 呼叫點找不到（e2e_ci_fetch 無法替換）"
  # 預設 ci.yml（觸發 release/v*、hotfix/v*）放在 init commit：出版一律推分支、以假 CI 判定（CI 是唯一判定）
  mkdir -p "$R/.github/workflows"; printf "$E2E_CI_YML" > "$R/.github/workflows/ci.yml"
  git init -q --bare "$G/origin.git"; g remote add origin "$G/origin.git"   # ci_tag_sync 以 ls-remote 查上一個 rc tag
  # shellcheck disable=SC2016
  printf '#!/usr/bin/env bash\necho "reload $(date +%%s%%N)" >> "%s/reload-%s.log"\n' "$E_LOG" "$n" > "$R/scripts/swe-ommd-reload.sh"
  # shellcheck disable=SC2016
  printf '#!/usr/bin/env bash\nd=$(mktemp -d "%s/sb.XXXX"); echo "SANDBOX $d"\n' "$G" > "$R/scripts/boot-sandbox.sh"
  printf 'docs/coordination/\n' > "$R/.gitignore"
  # 下一版規劃（推進器規則 1e）：預先放好各版號的規劃完成單，開放線不被擋
  for v in 0.1.4 0.2.0 0.3.0 0.4.0 0.5.0 0.6.0 0.7.0 0.8.0 0.9.0; do printf '# RELEASE-PLAN v%s\n\n## Reply\n**規劃完成：** e2e\n' "$v" > "$R/handoff/RELEASE-PLAN-v$v-pm.md"; done
  g add -A; g commit -q -m "init"
  echo "// base" >> "$R/oh-my-moda/crates/oh-my-moda-cli/src/main.rs"; g commit -q -am "base 0.1.3"
  g tag -a v0.1.3 -m "ommd v0.1.3 正式版"
  # 安全：被測腳本不得再指向真實 repo
  if grep -l '/home/ubuntu/Workspace/oh-my-moda' "$R"/scripts/*.sh; then e2e_abort "複製的腳本仍指向真實 repo"; fi
  grep -qx "ROOT=$R" "$R/scripts/lib-roles.sh" || e2e_abort "lib-roles ROOT 未改寫"
  BN=0
  e2e_ci_fakes
}
# ── CI 假環境（release.sh 的 rc build／test 改到 GitHub Actions，使用者 2026-12-08）──────────────
# fresh 一律裝好以下假環境（e2e_ci_fakes）並在 init commit 放預設 ci.yml；e2e_ci_on [樣態] 只換 ci.yml（release.sh 只在分支 ci.yml 的 on.push.branches 有觸發時才推），樣態：
#   （預設，＝fresh 的 ci.yml，不另 commit）行內清單含 release/v*、hotfix/v*｜multiline 多行清單＋行尾註解（觸發）｜notrigger 只有 main、batch-*（註解提到 release/v* 也不算）｜
#   xx 只有 xx-release/v*｜pronly release/v* 只在 pull_request 之下｜none 不放 ci.yml
#   並換上：
#   - 假 push-remote.sh：呼叫、OMMD_RELEASE_PUSH 與 lockfds（/proc/$$/fd 指向 .release.lock 的數量，應為 0）記到 $G/push.log；--branch 依 $G/push-mode：OK（預設）｜FAIL（含反引號、控制字元、超長的輸出，exit 1）｜
#     LEAK（gitleaks 發現，exit 4）；一般模式：把 tag 推到假 origin 後 PUSH SKIP（push-mode=SKIP：不推 tag，模擬補推略過）
#   - 假 ci-result.sh：每次呼叫記到 $G/ci.log（參數、CI_STALE、CI_REPO、lockfds、開始／結束 epoch 秒）；依 $G/ci-mode：PASS（預設；--sha 的樹 src/fail.rs 含 BAD → CI FAIL 4251 tests=1 fake::bad）｜FAILTESTS｜FAILBUILD｜ABORT｜
#     PENDING（立即）｜SLEEP（照 --timeout 睡滿再 PENDING，同真 ci-result）｜HANG（不理 --timeout 睡 30 秒）｜NORUN｜STALE｜ERROR｜
#     LIEPASS（印 CI PASS 但 exit 3：驗證以 exit code 判定）｜HOLD（建 hold 檔後 PASS：驗證途中 hold）｜
#     REAL（改跑假 repo 內真 ci-result.sh 的複本 ci-result-real.sh，搭配假 gh）
#   - 假 gh（$E/bin；被測腳本只在 CI 路徑呼叫）：呼叫記到 $E_LOG/gh.log；auth status → 0；repo view → me/repo；只回應讀取，其他 exit 1。
#     REAL 用，依 $GH_MODE_FILE（每個案例 $G/gh-mode）：pass（預設）｜fail（cargo test 失敗 ommd::t::real_fail）都回 release/v0.2.0 的已完成 push run 777
#     （另有 lint／scripts-e2e 失敗：驗證 --require 空不擋）；h1＝同 commit 有 main 已完成（FAIL）的 run 776＋出版分支還在跑的 run 777（審查 H1）
ci_mode()   { echo "$1" > "$G/ci-mode"; }
push_mode() { echo "$1" > "$G/push-mode"; }
E2E_CI_YML="on:\n  push:\n    # release/v*、hotfix/v*：release.sh 出 rc 時推出版分支\n    branches: [main, 'batch-*', 'release/v*', 'hotfix/v*']\n"
e2e_ci_on() {
  local y
  case "${1:-}" in
    "")        return 0 ;;   # fresh 的 ci.yml 已是預設樣態
    multiline) y="name: ci\non:\n  push:\n    branches:\n      - main\n      - 'batch-*'\n      - \"release/v*\"   # 出版分支\n      - hotfix/v*\n  pull_request:\n    branches: [main]\n" ;;
    notrigger) y="name: ci\non:\n  push:\n    # release/v*、hotfix/v*：release.sh 出 rc 時推出版分支（這裡只是註解）\n    branches: [main, 'batch-*']\n" ;;
    xx)        y="on:\n  push:\n    branches: [main, 'xx-release/v*', 'release/v1']  # release/v*\n" ;;
    pronly)    y="on:\n  pull_request:\n    branches: ['release/v*']\n  push:\n    branches: [main]\n" ;;
    none)      g rm -q .github/workflows/ci.yml; g commit -q -m "ci: e2e 移除 workflow" -- .github/workflows/ci.yml; return 0 ;;
  esac
  printf "$y" > "$R/.github/workflows/ci.yml"
  g add .github/workflows/ci.yml; g commit -q -m "ci: e2e workflow（$1）" -- .github/workflows/ci.yml
}
e2e_ci_fakes() {
  export GH_MODE_FILE=$G/gh-mode
  cat > "$R/scripts/push-remote.sh" <<EOF
#!/usr/bin/env bash
echo "push \$* OMMD_RELEASE_PUSH=\${OMMD_RELEASE_PUSH:-} lockfds=\$(ls -l /proc/\$\$/fd 2>/dev/null | grep -c '\.release\.lock')" >> "$G/push.log"
[ "\${1:-}" = --branch ] || { [ "\$(cat "$G/push-mode" 2>/dev/null)" = SKIP ] || git -C "$R" push -q origin --tags 2>/dev/null; echo "PUSH SKIP e2e"; exit 0; }   # 一般模式把 tag 推到假 origin（ci_tag_sync）；SKIP：不推
case "\$(cat "$G/push-mode" 2>/dev/null)" in
  FAIL) printf 'remote: x\nPUSH FAIL e2e 假推送失敗 \`rm -rf ~\` \033[31m%s\n' "\$(printf 'y%.0s' \$(seq 300))"; exit 1 ;;
  LEAK) echo "PUSH FAIL gitleaks 在 \$2 發現疑似憑證：generic-api-key a.rs@abc1234 \\\`x\\\`"; exit 4 ;;
esac
echo "PUSH OK 分支 \$2"
EOF
  cp "$SRC/scripts/ci-result.sh" "$R/scripts/ci-result-real.sh"
  cat > "$R/scripts/ci-result.sh" <<EOF
#!/usr/bin/env bash
t0=\$(date +%s); args=("\$@"); sha=""; t=""
while [ \$# -gt 0 ]; do case \$1 in --sha) sha=\$2; shift ;; --timeout) t=\$2; shift ;; esac; shift; done
fin() { echo "ci \${args[*]} CI_STALE=\${CI_STALE:-} CI_REPO=\${CI_REPO:-} lockfds=\$(ls -l /proc/\$\$/fd 2>/dev/null | grep -c '\.release\.lock') start=\$t0 end=\$(date +%s)" >> "$G/ci.log"; exit "\$1"; }
trap 'fin 143' TERM
case "\$(cat "$G/ci-mode" 2>/dev/null || echo PASS)" in
  PASS)      if git -C "$R" show "\$sha:oh-my-moda/crates/oh-my-moda-cli/src/fail.rs" 2>/dev/null | grep -q BAD; then
               echo "RUN 4251 commit=\$sha"; echo "FAILED oh_my_moda_cli::fake::bad"; echo "CI FAIL 4251 tests=1 oh_my_moda_cli::fake::bad"; fin 1; fi
             echo "RUN 4242 commit=\$sha"; echo "CI PASS 4242"; fin 0 ;;
  FAILTESTS) echo "RUN 4243 commit=\$sha"; echo "FAILED it_two::two"; echo "FAILED oh_my_moda_cli::t::one"; echo "test result: FAILED. 97 passed; 2 failed; 0 ignored"; echo "CI FAIL 4243 tests=2 it_two::two,oh_my_moda_cli::t::one"; fin 1 ;;
  FAILBUILD) echo "RUN 4244 commit=\$sha"; echo "test ci::noise ... FAILED"; echo "CI FAIL 4244 build cargo build 失敗"; fin 1 ;;
  ABORT)     echo "RUN 4245 commit=\$sha"; echo "ABORT oh-my-moda-cli:lib"; echo "CI FAIL 4245 abort=oh-my-moda-cli:lib"; fin 1 ;;
  PENDING)   echo "CI PENDING 逾時（commit \${sha:0:12}：4246=in_progress ）（已等 \${t}s）"; fin 2 ;;
  SLEEP)     sleep "\$t" >/dev/null 2>&1 & wait \$!; echo "CI PENDING 逾時（commit \${sha:0:12}：4246=in_progress ）（已等 \${t}s）"; fin 2 ;;
  HANG)      sleep 30 >/dev/null 2>&1 & wait \$!; echo "CI PASS 4247"; fin 0 ;;
  NORUN)     echo "CI PENDING 無 run（commit \${sha:0:12}）（已等 \${t}s）"; fin 2 ;;
  STALE)     echo "CI PENDING 只有 STALE run（queued 超過 \${CI_STALE}s，runner 不可用？）：4248=STALE （已等 \${t}s）"; fin 2 ;;
  ERROR)     echo "CI ERROR gh 未登入"; fin 3 ;;
  LIEPASS)   echo "CI PASS 4249"; fin 3 ;;
  HOLD)      mkdir -p "$HOME/.local/state/oh-my-moda/release"; echo "e2e 途中 hold" > "$HOME/.local/state/oh-my-moda/release/hold"; echo "CI PASS 4250"; fin 0 ;;
  REAL)      echo "ci \${args[*]} CI_STALE=\${CI_STALE:-} CI_REPO=\${CI_REPO:-} start=\$t0 real" >> "$G/ci.log"; exec bash "$R/scripts/ci-result-real.sh" "\${args[@]}" ;;
esac
echo "CI ERROR e2e 未知 ci-mode"; fin 3
EOF
  [ -x "$E/bin/gh" ] && return 0
  cat > "$E/bin/gh" <<'EOF'
#!/usr/bin/env bash
# 假 gh（e2e CI 路徑用）：只回應讀取；呼叫記到 $E_LOG/gh.log；模式讀 $GH_MODE_FILE（每個案例一份）
log=${E_LOG:?fake gh：E_LOG 未設定}; echo "gh $*" >> "$log/gh.log"
mode=$(cat "${GH_MODE_FILE:-/nonexistent}" 2>/dev/null || echo pass); now=$(date -u +%Y-%m-%dT%H:%M:%SZ); old=$(date -u -d '-5 min' +%Y-%m-%dT%H:%M:%SZ)
run() { printf '{"id":%s,"head_sha":"%s","status":"%s","conclusion":null,"event":"push","head_branch":"%s","created_at":"%s","head_repository":{"full_name":"me/repo"}}' "$@"; }
case "$1 $2" in
  "auth status") exit 0 ;;
  "--version "*) echo "gh version 2.0.0 (e2e)" ;;
  "repo view") echo me/repo ;;
  "run view") printf 'build-test\tcargo test\t2026-12-08T09:28:44.4067819Z %s\n' '     Running unittests src/main.rs (target/debug/deps/ommd-0123456789abcdef)' \
                'test t::real_fail ... FAILED' 'test result: FAILED. 1 passed; 1 failed; 0 ignored' 'error: test failed, to rerun pass `-p oh-my-moda-cli --bin ommd`' ;;
  "api repos/me/repo/actions/workflows/ci.yml/runs?head_sha="*)
    s=${2#*head_sha=}; s=${s%%&*}
    if [ "$mode" = h1 ]; then printf '{"workflow_runs":[%s,%s]}\n' "$(run 777 "$s" in_progress release/v0.2.0 "$now")" "$(run 776 "$s" completed main "$old")"
    else printf '{"workflow_runs":[%s]}\n' "$(run 777 "$s" completed release/v0.2.0 "$now")"; fi ;;
  "api repos/me/repo/actions/runs/777/jobs"*)
    if [ "$mode" = h1 ]; then echo '{"jobs":[{"id":5,"name":"build-test","status":"in_progress","conclusion":null,"steps":[{"name":"cargo build","status":"in_progress","conclusion":null}]}]}'; exit 0; fi
    t=success; [ "$mode" = fail ] && t=failure
    printf '{"jobs":[{"id":5,"name":"build-test","status":"completed","conclusion":"%s","steps":[{"name":"cargo build","status":"completed","conclusion":"success"},{"name":"cargo test","status":"completed","conclusion":"%s"}]},{"id":6,"name":"lint","status":"completed","conclusion":"failure","steps":[]},{"id":7,"name":"scripts-e2e","status":"completed","conclusion":"failure","steps":[]}]}\n' "$t" "$t" ;;
  "api repos/me/repo/actions/runs/776/jobs"*)
    echo '{"jobs":[{"id":8,"name":"build-test","status":"completed","conclusion":"failure","steps":[{"name":"cargo build","status":"completed","conclusion":"success"},{"name":"cargo test","status":"completed","conclusion":"failure"}]}]}' ;;
  *) exit 1 ;;
esac
EOF
  chmod +x "$E/bin/gh"
}
# task <TaskID> <swe 後綴> <檔名> <內容>：任務分支 commit → batch 分支 --no-ff 合併 → main fast-forward（同 batch-done.sh）
task() { local id=$1 sfx=$2 f=$3 c=$4 tw bw; tw=$R-wt/t-$id-$sfx
  BN=$((BN+1)); bw=$R-wt/batch-$BN
  g worktree add -q -b "$id-$sfx" "$tw" main
  printf '%s\n' "$c" > "$tw/oh-my-moda/crates/oh-my-moda-cli/src/$f"
  git -C "$tw" add -A; git -C "$tw" commit -q -m "$id: $c"
  g worktree add -q -b "batch-$BN" "$bw" main
  git -C "$bw" merge -q --no-ff "$id-$sfx" -m "Merge branch '$id-$sfx' into batch-$BN"
  g merge -q --ff-only "batch-$BN"
  g worktree remove --force "$tw"; g worktree remove --force "$bw"; g branch -q -D "$id-$sfx" "batch-$BN"; }
