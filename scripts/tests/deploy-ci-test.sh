#!/usr/bin/env bash
# deploy-ommd.sh 執行檔來源的沙盒測試：假 repo（被測腳本複製後改指向它）＋假 HOME＋假 gh（fixture 驅動，只回應唯讀查詢與 run download）＋假 cargo。
# 覆蓋：CI artifact 全部驗證通過 → 安裝該檔（原子替換、0755、.prev、deployed.json source、最後一行寫來源與 sha256）；--rollback 不變；
#       sha256 不符／別的 commit／event=pull_request／他 repo（head 或 base）／他 workflow／release-bin 失敗／沒有 artifact／artifact 過期／
#       artifact 多檔／BUILDINFO 不符／非 ELF／--version 失敗／--version 不符 → 本機 cargo install 退路且不裝可疑檔；
#       release-bin 未完成 → 等到成功；等逾時 → 退路；DEPLOY_LINE 並行槽走 CI 不碰主執行檔；DEPLOY_CI=0 不呼叫 gh；gh 從未被要求寫入。
# 用法：bash scripts/tests/deploy-ci-test.sh     相依：bash、git、jq、coreutils（od、sha256sum、timeout）、x86-64 Linux（執行假 ELF）
# 最後一行：E2E PASS <n> | E2E FAIL <失敗數>/<總數>；exit 0／1；前置中止 exit 2
set -u
SRC=$(cd "$(dirname "$0")/../.." && pwd)
for t in git jq od sha256sum timeout find; do command -v "$t" >/dev/null || { echo "ABORT 缺少 $t"; exit 2; }; done
[ "$(uname -sm)" = "Linux x86_64" ] || { echo "ABORT 需要 x86-64 Linux（假 ELF）"; exit 2; }
T=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/ommd-deploy-ci-test.XXXXXX") || exit 2
REALHOME=$HOME
trap 'export HOME=$REALHOME; rm -rf "$T"' EXIT
export HOME=$T/home GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=$T/home/.gitconfig
mkdir -p "$HOME/.cargo/bin"; printf '[user]\n\tname = t\n\temail = t@example.invalid\n[init]\n\tdefaultBranch = main\n[advice]\n\tdetachedHead = false\n' > "$GIT_CONFIG_GLOBAL"
R=$T/repo; FB=$T/bin; FX=$T/fx; export FX E_LOG=$T/log; mkdir -p "$R/scripts" "$FB" "$FX" "$E_LOG"
REAL=/home/ubuntu/Workspace/oh-my-moda
sed "s#$REAL#$R#g" "$SRC/scripts/deploy-ommd.sh" > "$R/scripts/deploy-ommd.sh"
grep -q "$REAL" "$R/scripts/deploy-ommd.sh" && { echo "ABORT 複製的腳本仍指向真 repo"; exit 2; }
printf '#!/usr/bin/env bash\nexit 0\n' > "$R/scripts/swe-ommd-reload.sh"
cp "$SRC/scripts/tests/fake-bin/cargo" "$FB/cargo"; chmod +x "$FB/cargo"
C=$R/oh-my-moda/crates/oh-my-moda-cli; mkdir -p "$C/src"
printf '[package]\nname = "oh-my-moda-cli"\nversion = "0.1.0"\n\n[[bin]]\nname = "ommd"\npath = "src/main.rs"\n' > "$C/Cargo.toml"
printf 'fn main() { let _ = option_env!("OMMD_VERSION"); }\n' > "$C/src/main.rs"
echo '# DEPLOYMENTS' > "$R/DEPLOYMENTS.md"
git -C "$R" init -q; git -C "$R" add -A; git -C "$R" commit -qm base
SHA=$(git -C "$R" rev-parse HEAD); OTHER=$(printf '%040d' 7)
REPO=wusung/oh-my-moda; RID=9001

# 假 gh：只回應 api（GET）與 run download；任何寫入型參數記 WRITE 並失敗
cat > "$FB/gh" <<'EOF'
#!/usr/bin/env bash
echo "gh $*" >> "$FX/gh.log"
case "$1" in
  api) shift
    for a in "$@"; do case $a in -X|--method|-f|-F|--field|--raw-field|--input) echo "WRITE gh api $*" | tee -a "$E_LOG/gh-write.log" >> "$FX/gh.log"; exit 1 ;; esac; done
    p=$1
    case $p in
      "repos/wusung/oh-my-moda/actions/workflows/ci.yml/runs?head_sha="*) cat "$FX/runs.json" ;;
      repos/wusung/oh-my-moda/actions/runs/*/jobs*) id=${p#*runs/}; id=${id%%/*}
        if [ -s "$FX/pending_$id" ]; then n=$(cat "$FX/pending_$id")
          if [ "$n" -gt 0 ]; then echo $((n-1)) > "$FX/pending_$id"; sed 's/"name":"release-bin","status":"completed","conclusion":"success"/"name":"release-bin","status":"in_progress","conclusion":null/' "$FX/jobs_$id.json"; exit 0; fi; fi
        cat "$FX/jobs_$id.json" 2>/dev/null || exit 1 ;;
      repos/wusung/oh-my-moda/actions/runs/*/artifacts*) id=${p#*runs/}; id=${id%%/*}; cat "$FX/arts_$id.json" 2>/dev/null || exit 1 ;;
      *) exit 1 ;;
    esac ;;
  run) [ "$2" = download ] || { echo "WRITE gh $*" | tee -a "$E_LOG/gh-write.log" >> "$FX/gh.log"; exit 1; }
    id=$3; shift 3; d=""; n=""; r=""
    while [ $# -gt 0 ]; do case $1 in -D) d=$2; shift ;; -n) n=$2; shift ;; -R) r=$2; shift ;; esac; shift; done
    [ "$r" = wusung/oh-my-moda ] && [ "$n" = ommd-release ] && [ -d "$FX/art_$id" ] && [ -n "$d" ] || exit 1
    mkdir -p "$d" && cp -a "$FX/art_$id/." "$d/" ;;
  *) echo "WRITE gh $*" | tee -a "$E_LOG/gh-write.log" >> "$FX/gh.log"; exit 1 ;;
esac
EOF
chmod +x "$FB/gh"; export PATH=$FB:$PATH

# ── fixture ──
le() { local v=$1 n=$2 i o=""; for ((i=0; i<n; i++)); do o+=$(printf '\\x%02x' $(( (v >> (8*i)) & 255 ))); done; printf '%s' "$o"; }
mkelf() { # <輸出> <印出的字串> [exit 碼 0|1]：最小 x86-64 ELF（write(1,msg)；exit）
  local out=$1 msg="$2"$'\n' rc=${3:-0} L n hdr code m="" i
  L=${#msg}; n=$((64 + 56 + 33 + L))
  hdr='\x7f\x45\x4c\x46\x02\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00'"$(le 2 2)$(le 62 2)$(le 1 4)$(le $((0x400000 + 120)) 8)$(le 64 8)$(le 0 8)$(le 0 4)$(le 64 2)$(le 56 2)$(le 1 2)$(le 0 2)$(le 0 2)$(le 0 2)"
  hdr+="$(le 1 4)$(le 5 4)$(le 0 8)$(le $((0x400000)) 8)$(le $((0x400000)) 8)$(le "$n" 8)$(le "$n" 8)$(le $((0x1000)) 8)"
  code='\xb8\x01\x00\x00\x00\xbf\x01\x00\x00\x00\x48\x8d\x35\x10\x00\x00\x00\xba'"$(le "$L" 4)"'\x0f\x05\xb8\x3c\x00\x00\x00'
  if [ "$rc" = 0 ]; then code+='\x31\xff'; else code+='\x66\x90'; fi; code+='\x0f\x05'
  for ((i=0; i<L; i++)); do m+=$(printf '\\x%02x' "'${msg:i:1}"); done
  # shellcheck disable=SC2059
  printf "$hdr$code$m" > "$out"   # 格式字串只有 \x 跳脫（無 %）
}
runj() { # <id> [head_sha] [event] [path] [head repo] [repo]
  printf '{"id":%s,"head_sha":"%s","event":"%s","path":"%s","status":"completed","conclusion":"success","created_at":"2026-12-08T10:00:00Z","head_branch":"release/v0.2.0","head_repository":{"full_name":"%s"},"repository":{"full_name":"%s"}}' \
    "$1" "${2:-$SHA}" "${3:-push}" "${4:-.github/workflows/ci.yml}" "${5:-$REPO}" "${6:-$REPO}"; }
setruns() { local IFS=,; printf '{"total_count":%s,"workflow_runs":[%s]}' "$#" "$*" > "$FX/runs.json"; }
setjobs() { # <run id> [release-bin conclusion] [job head_sha]
  printf '{"jobs":[{"id":1,"run_id":%s,"head_sha":"%s","name":"build-test","status":"completed","conclusion":"success"},{"id":2,"run_id":%s,"head_sha":"%s","name":"release-bin","status":"completed","conclusion":"%s"}]}' \
    "$1" "$SHA" "$1" "${3:-$SHA}" "${2:-success}" > "$FX/jobs_$1.json"; }
setarts() { # <run id> [expired] [name]
  printf '{"total_count":1,"artifacts":[{"id":5,"name":"%s","expired":%s,"workflow_run":{"id":%s,"head_sha":"%s"}}]}' "${3:-ommd-release}" "${2:-false}" "$1" "$SHA" > "$FX/arts_$1.json"; }
setart() { # <run id> <版本字串（ELF 印出）> [ommd exit 碼]：ommd＋BUILDINFO＋SHA256SUMS（BUILDINFO version 取自 $BIVER，預設 $VER）
  local d=$FX/art_$1; rm -rf "$d"; mkdir -p "$d"
  mkelf "$d/ommd" "$2" "${3:-0}"
  printf 'commit=%s\nrun=%s\nversion=%s\n' "${BICOMMIT:-$SHA}" "$1" "${BIVER:-$VER}" > "$d/BUILDINFO"
  (cd "$d" && sha256sum ommd BUILDINFO > SHA256SUMS); }
good() { # 全部合格的 fixture（run $RID、版本 $VER）
  rm -rf "${FX:?}"/*; setruns "$(runj $RID)"; setjobs $RID; setarts $RID; setart $RID "oh-my-moda-cli $VER"; }
VER=0.2.0-rc.1

NP=0; NF=0; FAILS=(); OUT=""; RC=0
dep() { OUT=$(cd "$R" && DEPLOY_REF=$SHA DEPLOY_CI_POLL=${POLL:-1} bash "$R/scripts/deploy-ommd.sh" "$@" 2>&1 </dev/null); RC=$?; }
ok() { local n=$1; shift
  if "$@"; then NP=$((NP+1)); echo "  PASS $n"; else NF=$((NF+1)); FAILS+=("$n"); echo "  FAIL $n"; echo "    條件：$*"; tail -8 <<<"$OUT" | sed 's/^/      | /'; fi; }
last_has() { tail -1 <<<"$OUT" | grep -qF -- "$1"; }
out_has()  { grep -qF -- "$1" <<<"$OUT"; }
cargo_n()  { cat "$E_LOG/cargo.log" 2>/dev/null | grep -c '^cargo install'; }
is_ci_bin() { cmp -s "$1" "$FX/art_$2/ommd"; }
P=$HOME/.cargo/bin/ommd; ST=$HOME/.local/state/oh-my-moda

# 本機退路案例：fixture 已設好；必須 PASS、來源＝本機、原因含 <片語>、跑了 cargo install、主執行檔不是 artifact 的檔
fallback() { # <名稱> <原因片語> [run id]
  local n=$1 why=$2 id=${3:-$RID} c0; c0=$(cargo_n); : > "$FX/gh.log"
  SEMVER_SET=$VER dep ZT-1
  ok "$n：DEPLOY PASS 且來源＝本機 cargo install"  last_has "來源：本機 cargo install（"
  ok "$n：退路原因含「$why」"  out_has "$why"
  ok "$n：有跑 cargo install"  [ "$(cargo_n)" -gt "$c0" ]
  ok "$n：主執行檔不是 CI artifact 的檔"  bash -c '! cmp -s "$1" "$2"' _ "$P" "$FX/art_$id/ommd"
  ok "$n：deployed.json source=local"  [ "$(jq -r .source "$ST/deployed.json")" = local ]
}

echo "== 1 CI artifact 全部驗證通過 → 安裝該檔"
printf '#!/bin/sh\necho "oh-my-moda-cli 0.1.0-old"\n' > "$P"; chmod 755 "$P"; cp "$P" "$T/old-ommd"
printf '{"hash":"old0000","bin":"ommd","semver":""}\n' > "$T/old-stamp"; mkdir -p "$ST"; cp "$T/old-stamp" "$ST/deployed.json"
good; : > "$FX/gh.log"; c0=$(cargo_n)
SEMVER_SET=$VER dep ZT-1
ok "1 exit 0、最後一行 DEPLOY PASS <hash>（來源：CI run $RID；sha256 …）"  bash -c '[ "$1" = 0 ] && tail -1 <<<"$2" | grep -qP "^DEPLOY PASS [0-9a-f]{7,}（來源：CI run 9001；sha256 [0-9a-f]{16}）$"' _ "$RC" "$OUT"
ok "1 沒有跑 cargo install"  [ "$(cargo_n)" = "$c0" ]
ok "1 主執行檔＝artifact 的 ommd"  is_ci_bin "$P" $RID
ok "1 權限 0755"  [ "$(stat -c %a "$P")" = 755 ]
ok "1 舊版保留為 .prev"  cmp -s "$P.prev" "$T/old-ommd"
ok "1 deployed.json source=ci-run-$RID、semver、sha256＝檔案前 16 碼"  bash -c '[ "$(jq -r .source "$1")" = ci-run-9001 ] && [ "$(jq -r .semver "$1")" = "$2" ] && [ "$(jq -r .sha256 "$1")" = "$(sha256sum "$3" | cut -c1-16)" ]' _ "$ST/deployed.json" "$VER" "$P"
ok "1 DEPLOYMENTS.md 記來源"  grep -qF -- "- 來源: CI run $RID" "$R/DEPLOYMENTS.md"
ok "1 tag v$VER 指向部署 commit"  [ "$(git -C "$R" rev-parse "v$VER^{commit}")" = "$SHA" ]
ok "1 沒有遺留暫存檔（.ci-bin.*、.ommd.new.*）"  bash -c '[ -z "$(find "$1" "$2" -maxdepth 1 -name ".ci-bin.*" -o -maxdepth 1 -name ".ommd.new.*")" ]' _ "$ST" "$HOME/.cargo/bin"
ok "1 gh 只有唯讀呼叫（含 run download）"  bash -c '! grep -q "^WRITE" "$1" && grep -q "^gh run download 9001 -R wusung/oh-my-moda -n ommd-release" "$1"' _ "$FX/gh.log"

echo "== 2 --rollback 行為不變"
dep --rollback
ok "2 DEPLOY PASS rollback、主執行檔回到舊版、紀錄回到舊紀錄"  bash -c '[ "$1" = 0 ] && tail -1 <<<"$2" | grep -q "^DEPLOY PASS rollback" && cmp -s "$3" "$4" && cmp -s "$5" "$6"' _ "$RC" "$OUT" "$P" "$T/old-ommd" "$ST/deployed.json" "$T/old-stamp"

echo "== 3 不帶 SEMVER_SET：預期版本＝crate 版本"
good; setart $RID "oh-my-moda-cli 0.1.0"; BIVER=0.1.0 setart $RID "oh-my-moda-cli 0.1.0"
dep ZT-1
ok "3 來源＝CI run（--version＝oh-my-moda-cli 0.1.0）"  bash -c 'tail -1 <<<"$1" | grep -qF "來源：CI run 9001" && cmp -s "$2" "$3"' _ "$OUT" "$P" "$FX/art_9001/ommd"

echo "== 4 來源驗證失敗 → 本機 cargo install 退路"
good; echo "0000000000000000000000000000000000000000000000000000000000000000  ommd" > "$FX/art_$RID/SHA256SUMS.x"
  { cat "$FX/art_$RID/SHA256SUMS.x"; grep ' BUILDINFO$' "$FX/art_$RID/SHA256SUMS"; } > "$FX/art_$RID/SHA256SUMS.y"; rm "$FX/art_$RID/SHA256SUMS.x"; mv "$FX/art_$RID/SHA256SUMS.y" "$FX/art_$RID/SHA256SUMS"
fallback "4a sha256 不符" "sha256 與 SHA256SUMS 不符"
good; setruns "$(runj $RID "$OTHER")"; fallback "4b run 是別的 commit" "沒有符合來源條件的 run"
good; setruns "$(runj $RID "$SHA" pull_request)"; fallback "4c event=pull_request" "沒有符合來源條件的 run"
good; setruns "$(runj $RID "$SHA" push .github/workflows/ci.yml evil/oh-my-moda)"; fallback "4d head repo 是 fork" "沒有符合來源條件的 run"
good; setruns "$(runj $RID "$SHA" push .github/workflows/ci.yml "$REPO" evil/oh-my-moda)"; fallback "4e repository 是他 repo" "沒有符合來源條件的 run"
good; setruns "$(runj $RID "$SHA" push .github/workflows/evil.yml)"; fallback "4f 別的 workflow" "沒有符合來源條件的 run"
good; setjobs $RID failure; fallback "4g release-bin 失敗" "release-bin failure"
good; setjobs $RID success "$OTHER"; fallback "4h job 的 head_sha 不符" "release-bin mismatch"
good; rm -f "$FX/arts_$RID.json"; printf '{"artifacts":[]}' > "$FX/arts_$RID.json"; fallback "4i 沒有 artifact" "沒有可用的 ommd-release artifact"
good; setarts $RID true; fallback "4j artifact 過期" "沒有可用的 ommd-release artifact"
good; echo x > "$FX/art_$RID/extra"; fallback "4k artifact 多一個檔" "artifact 內容不符"
good; BICOMMIT=$OTHER setart $RID "oh-my-moda-cli $VER"; fallback "4l BUILDINFO commit 不符" "BUILDINFO 的 commit"
good; printf '#!/bin/sh\necho "oh-my-moda-cli %s"\n' "$VER" > "$FX/art_$RID/ommd"; (cd "$FX/art_$RID" && sha256sum ommd BUILDINFO > SHA256SUMS)
  fallback "4m 不是 ELF" "不是 ELF 64 位元 x86-64"
good; setart $RID "oh-my-moda-cli $VER" 1; fallback "4n --version 執行失敗" "--version 執行失敗"
good; setart $RID "oh-my-moda-cli 0.2.0-rc.9"; fallback "4o --version 不符（rc 序號不同）" "--version 不符"
good; rm -f "$FX/jobs_$RID.json"; printf '{"jobs":[{"id":1,"run_id":%s,"head_sha":"%s","name":"build-test","status":"completed","conclusion":"success"}]}' $RID "$SHA" > "$FX/jobs_$RID.json"
  fallback "4p run 沒有 release-bin job" "沒有 release-bin job"
good; rm -f "$FX/runs.json"; fallback "4q gh 查詢失敗" "gh api 查 run 失敗"

echo "== 5 release-bin 未完成 → 等到成功"
good; echo 2 > "$FX/pending_$RID"; SEMVER_SET=$VER dep ZT-1
ok "5 等了兩輪後採用 CI run"  bash -c 'grep -c "^== 等 CI release-bin" <<<"$1" | grep -qx 2 && tail -1 <<<"$1" | grep -qF "來源：CI run 9001" && cmp -s "$2" "$3"' _ "$OUT" "$P" "$FX/art_9001/ommd"
good; echo 99 > "$FX/pending_$RID"; DEPLOY_CI_WAIT=2 fallback "5b 等逾時" "release-bin 未完成"

echo "== 6 多個 run：較新的 run 失敗、較舊的成功 → 用成功的那個"
good; setruns "$(runj 9002 | sed 's/10:00:00Z/11:00:00Z/')" "$(runj $RID)"; setjobs 9002 cancelled; SEMVER_SET=$VER dep ZT-1
ok "6 採用 run $RID"  bash -c 'tail -1 <<<"$1" | grep -qF "來源：CI run 9001"' _ "$OUT"

echo "== 7 DEPLOY_LINE 並行槽走 CI，不碰主執行檔"
good; cp "$P" "$T/prim"; DEPLOY_LINE=0.2.0 SEMVER_SET=$VER dep ZT-1
ok "7 並行槽 bin＝artifact、主執行檔不變"  bash -c 'tail -1 <<<"$1" | grep -qF "來源：CI run 9001" && cmp -s "$2" "$3" && cmp -s "$4" "$5"' _ "$OUT" "$ST/lines/v0.2.0/bin/ommd" "$FX/art_9001/ommd" "$P" "$T/prim"

echo "== 7b 驗證後、安裝前被換檔 → 安裝前再驗 sha256 擋下（DEPLOY FAIL，主執行檔不變、無暫存檔）"
good; cp "$P" "$T/before-swap"; mkelf "$T/evil" "oh-my-moda-cli $VER"; printf 'x' >> "$T/evil"
DEPLOY_CI_TEST_SWAP=$T/evil SEMVER_SET=$VER dep ZT-1
ok "7b exit 1、DEPLOY FAIL 安裝 CI 執行檔失敗"  bash -c '[ "$1" = 1 ] && tail -1 <<<"$2" | grep -q "^DEPLOY FAIL 安裝 CI 執行檔失敗"' _ "$RC" "$OUT"
ok "7b 主執行檔未被換成被竄改的檔"  bash -c 'cmp -s "$1" "$2" && ! cmp -s "$1" "$3"' _ "$P" "$T/before-swap" "$T/evil"
ok "7b 沒有遺留 .ommd.new.*"  bash -c '[ -z "$(find "$1" -maxdepth 1 -name ".ommd.new.*")" ]' _ "$HOME/.cargo/bin"
dep --rollback >/dev/null; cp "$T/before-swap" "$P"

echo "== 8 DEPLOY_CI=0 → 不呼叫 gh"
good; : > "$FX/gh.log"; DEPLOY_CI=0 SEMVER_SET=$VER dep ZT-1
ok "8 來源＝本機（DEPLOY_CI=0）且 gh 沒被呼叫"  bash -c 'tail -1 <<<"$1" | grep -qF "來源：本機 cargo install（DEPLOY_CI=0）" && [ ! -s "$2" ]' _ "$OUT" "$FX/gh.log"

echo "== 9 全程 gh 沒有寫入型呼叫"
ok "9 gh-write.log 為空（沒有寫入型 gh 呼叫）"  bash -c '[ ! -s "$1" ]' _ "$E_LOG/gh-write.log"

echo
echo "通過 $NP，失敗 $NF"
if [ "$NF" -gt 0 ]; then printf '  ✗ %s\n' "${FAILS[@]}"; echo "E2E FAIL $NF/$((NP+NF))"; exit 1; fi
echo "E2E PASS $NP"
