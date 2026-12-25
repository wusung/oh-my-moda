#!/usr/bin/env bash
# deploy-ommd.sh 執行檔來源的沙盒測試：假 repo（被測腳本複製後改指向它）＋假 HOME＋假 gh（fixture 驅動：唯讀 api、run download、
#   attestation verify（檢查參數）、--version）＋假 cargo（只用來證明沒被呼叫）＋假 cp（模擬驗證後換檔）；bwrap 有可用的就用真的，否則用假 bwrap。
# 覆蓋（coordinator 審查 C／D；使用者 2026-12-10「所有需要 build 都用 github action 處理」）：CI artifact 全部驗證通過 → 安裝（原子替換、0755、.prev、
#   deployed.json source／ci_run／sha256 64 碼、attestation 參數、下載到 XDG_RUNTIME_DIR、不留暫存檔）；--rollback 不變；
#   沒有 SEMVER_SET／REF=main → DEPLOY FAIL、不呼叫 gh；DEPLOY_CI=0 已無作用（仍只用 CI）；
#   各項來源／完整性驗證失敗 → DEPLOY FAIL「沒有可用的 CI 執行檔（原因），本機不編譯」，主執行檔／.prev／部署紀錄不變、沒有呼叫 cargo；
#   DEPLOY_CI_RUN 只認該 run、不查清單；最新 run 未完成就等、不退回較舊 run；gh 重試 3 次；等待逾時；驗證後換檔 → DEPLOY FAIL；
#   worktree HEAD 不符；gh 全程沒有寫入；全程沒有呼叫 cargo。
# 用法：bash scripts/tests/deploy-ci-test.sh     相依：bash、git、jq、coreutils（od、dd、sha256sum、timeout）、x86-64 Linux（執行假 ELF）
# 最後一行：E2E PASS <n> | E2E FAIL <失敗數>/<總數>；exit 0／1；前置中止 exit 2
set -u
SRC=$(cd "$(dirname "$0")/../.." && pwd)
for t in git jq od dd sha256sum timeout find; do command -v "$t" >/dev/null || { echo "ABORT 缺少 $t"; exit 2; }; done
[ "$(uname -sm)" = "Linux x86_64" ] || { echo "ABORT 需要 x86-64 Linux（假 ELF）"; exit 2; }
T=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/ommd-deploy-ci-test.XXXXXX") || exit 2
REALHOME=$HOME
trap 'export HOME=$REALHOME; rm -rf "$T"' EXIT
export HOME=$T/home GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=$T/home/.gitconfig XDG_RUNTIME_DIR=$T/xdg
mkdir -p "$HOME/.cargo/bin" "$XDG_RUNTIME_DIR"; printf '[user]\n\tname = t\n\temail = t@example.invalid\n[init]\n\tdefaultBranch = main\n[advice]\n\tdetachedHead = false\n' > "$GIT_CONFIG_GLOBAL"
R=$T/repo; FB=$T/bin; FX=$T/fx; BWD=$T/bw; export FX E_LOG=$T/log; mkdir -p "$R/scripts" "$FB" "$FX" "$E_LOG" "$BWD"
REAL=/home/ubuntu/Workspace/oh-my-moda
sed "s#$REAL#$R#g" "$SRC/scripts/deploy-ommd.sh" > "$R/scripts/deploy-ommd.sh"
grep -q "$REAL" "$R/scripts/deploy-ommd.sh" && { echo "ABORT 複製的腳本仍指向真 repo"; exit 2; }
mkdir -p "$R/scripts/py"; cp "$SRC"/scripts/py/*.py "$R/scripts/py/"   # deploy-ommd.sh 的 --version 比對（REBRAND-version-check）
printf '#!/usr/bin/env bash\nexit 0\n' > "$R/scripts/swe-ommd-reload.sh"
# 假 cargo：共用 fake-bin/cargo（每次呼叫記到 $E_LOG/cargo.log）；本機不編譯，cargo.log 應全程不存在
cp "$SRC/scripts/tests/fake-bin/cargo" "$FB/cargo"; chmod +x "$FB/cargo"
# 假 env：env -i 呼叫時把參數記到 $FX/env-i.log（-i 之後的 NAME=VALUE＝子程序的全部環境），再交給真的 env
printf '#!/bin/sh\n[ "$1" = -i ] && echo "$*" >> "%s/env-i.log"\nexec /usr/bin/env "$@"\n' "$FX" > "$FB/env"; chmod +x "$FB/env"
C=$R/oh-my-moda/crates/oh-my-moda-cli; mkdir -p "$C/src"
printf '[package]\nname = "oh-my-moda-cli"\nversion = "0.1.0"\n\n[[bin]]\nname = "ommd"\npath = "src/main.rs"\n' > "$C/Cargo.toml"
printf 'fn main() { let _ = option_env!("OMMD_VERSION"); }\n' > "$C/src/main.rs"
echo '# DEPLOYMENTS' > "$R/DEPLOYMENTS.md"
git -C "$R" init -q; git -C "$R" add -A; git -C "$R" commit -qm base
SHA=$(git -C "$R" rev-parse HEAD); OTHER=$(printf '%040d' 7)
REPO=wusung/oh-my-moda; RID=9001; BR=release/v0.2.0; VER=0.2.0-rc.1

# 假 gh：api（GET）、run download、attestation verify、--version；任何寫入型參數記 WRITE 並失敗
cat > "$FB/gh" <<'EOF'
#!/usr/bin/env bash
echo "gh $*" >> "$FX/gh.log"
w() { echo "WRITE gh $*" | tee -a "$E_LOG/gh-write.log" >> "$FX/gh.log"; exit 1; }
case "$1" in
  --version) echo "gh version $(cat "$FX/ghver" 2>/dev/null || echo 2.105.0) (2026-11-17)" ;;
  api) shift
    for a in "$@"; do case $a in -X|--method|-f|-F|--field|--raw-field|--input) w api "$@" ;; esac; done
    [ -f "$FX/apifail" ] && exit 1
    p=$1
    case $p in
      "repos/wusung/oh-my-moda/actions/workflows/ci.yml/runs?head_sha="*) cat "$FX/runs.json" ;;
      "repos/wusung/oh-my-moda/actions/artifacts?name=ommd-release"*) cat "$FX/repo_arts.json" 2>/dev/null || exit 1 ;;
      repos/wusung/oh-my-moda/actions/runs/*/jobs*) id=${p#*runs/}; id=${id%%/*}
        n=$(cat "$FX/pending_$id" 2>/dev/null || echo 0)
        if [ "$n" -gt 0 ]; then echo $((n-1)) > "$FX/pending_$id"; cat "$FX/jobs_$id.pending.json"; exit 0; fi
        cat "$FX/jobs_$id.json" 2>/dev/null || exit 1 ;;
      repos/wusung/oh-my-moda/actions/runs/*/artifacts*) id=${p#*runs/}; id=${id%%/*}; cat "$FX/arts_$id.json" 2>/dev/null || exit 1 ;;
      repos/wusung/oh-my-moda/actions/runs/*) id=${p#*runs/}; cat "$FX/run_$id.json" 2>/dev/null || exit 1 ;;
      *) exit 1 ;;
    esac ;;
  run) [ "$2" = download ] || w "$@"
    [ -f "$FX/dlfail" ] && exit 1
    id=$3; shift 3; d=""; n=""; r=""
    while [ $# -gt 0 ]; do case $1 in -D) d=$2; shift ;; -n) n=$2; shift ;; -R) r=$2; shift ;; esac; shift; done
    echo "download-dir $d" >> "$FX/gh.log"
    [ "$r" = wusung/oh-my-moda ] && [ "$n" = ommd-release ] && [ -d "$FX/art_$id" ] && [ -n "$d" ] || exit 1
    mkdir -p "$d" && cp -a "$FX/art_$id/." "$d/" ;;
  attestation)
    [ "$2" = verify ] || w "$@"
    [ "${3:-}" = --help ] && { [ -f "$FX/nosrcref" ] && echo "Flags: --repo --signer-workflow --cert-identity string --source-digest --deny-self-hosted-runners" || echo "Flags: --repo --signer-workflow --cert-identity string --source-digest --source-ref --deny-self-hosted-runners"; exit 0; }
    f=$3; shift 3; declare -A A=(); dsh=""
    while [ $# -gt 0 ]; do case $1 in --deny-self-hosted-runners) dsh=1 ;; --*) A[$1]=$2; shift ;; esac; shift; done
    echo "verify $f repo=${A[--repo]:-} wf=${A[--signer-workflow]:-} id=${A[--cert-identity]:-} digest=${A[--source-digest]:-} ref=${A[--source-ref]:-} deny=$dsh" >> "$FX/attest.log"
    [ -f "$FX/attest_fail" ] && exit 1
    [ "${A[--repo]:-}" = wusung/oh-my-moda ] && [ -z "${A[--signer-workflow]:-}" ] && [ "${A[--cert-identity]:-}" = "https://github.com/wusung/oh-my-moda/.github/workflows/ci.yml@refs/heads/$(cat "$FX/expect_br")" ] \
      && [ "${A[--source-digest]:-}" = "$(cat "$FX/expect_sha")" ] && [ "${A[--source-ref]:-}" = "refs/heads/$(cat "$FX/expect_br")" ] && [ "$dsh" = 1 ] \
      && [ "$(sha256sum "$f" | cut -d' ' -f1)" = "$(cat "$FX/attested")" ] || exit 1 ;;
  *) w "$@" ;;
esac
EOF
chmod +x "$FB/gh"
# 假 cp：$FX/swap 存在時，複製到 .ommd.new.* 的內容換成 swap（模擬驗證後、安裝前被換檔）
cat > "$FB/cp" <<'EOF'
#!/usr/bin/env bash
last=${!#}
if [ -f "$FX/swap" ] && [[ ${last##*/} == .ommd.new.* ]]; then exec /bin/cp "$FX/swap" "$last"; fi
exec /bin/cp "$@"
EOF
chmod +x "$FB/cp"
# bwrap：真的可用就用真的；否則用假 bwrap（只把 --ro-bind <檔> /ommd 對應的檔帶參數執行）
if bw=$(command -v bwrap) && env -i PATH=/usr/bin:/bin "$bw" --unshare-all --die-with-parent --ro-bind /usr /usr --ro-bind /lib /lib --ro-bind /lib64 /lib64 --tmpfs /tmp /usr/bin/true 2>/dev/null; then
  BWNOTE="真 bwrap（$bw）"; BWIMPL=$bw
else
  BWNOTE="假 bwrap（此環境 bwrap 不可用）"; BWIMPL=$T/bwrap-impl
  cat > "$BWIMPL" <<'EOF'
#!/usr/bin/env bash
src=""; while [ $# -gt 0 ]; do case $1 in --ro-bind) [ "$3" = /ommd ] && src=$2; shift 3 ;; --tmpfs) shift 2 ;; /ommd) shift; exec "$src" "$@" ;; *) shift ;; esac; done; exit 1
EOF
  chmod +x "$BWIMPL"
fi
# PATH 上的 bwrap 是記錄外殼：把收到的環境變數（＝bwrap 帶給 ommd 的全部環境）寫到 $FX/bwrap-env，再交給真／假 bwrap（審查 e2e A1.11）
printf '#!/bin/sh\nenv > "%s/bwrap-env"\necho "$*" > "%s/bwrap-args"\nexec "%s" "$@"\n' "$FX" "$FX" "$BWIMPL" > "$BWD/bwrap"; chmod +x "$BWD/bwrap"
export PATH=$FB:$BWD:$PATH
# 沒有 bwrap 的 PATH：/usr/bin、/bin 除 bwrap 外的執行檔（symlink）
NOBW=$T/nobw; mkdir -p "$NOBW"; for d in /usr/bin /bin; do for f in "$d"/*; do b=${f##*/}; [ "$b" = bwrap ] || [ -L "$NOBW/$b" ] || ln -s "$f" "$NOBW/$b" 2>/dev/null; done; done

# ── fixture ──
# 最小 x86-64 ELF（write(1,msg)；exit rc），標頭欄位位移以常數命名；產生後以自我探針確認可執行且輸出正確
EHDR=64; PHDR=56; CODE=33; VADDR=$((0x400000)); OFF_CLASS=4; OFF_MACHINE=18
le() { local v=$1 n=$2 i o=""; for ((i=0; i<n; i++)); do o+=$(printf '\\x%02x' $(( (v >> (8*i)) & 255 ))); done; printf '%s' "$o"; }
mkelf() { # <輸出> <印出的字串> [exit 碼 0|1]
  local out=$1 msg="$2"$'\n' rc=${3:-0} L n hdr code m="" i
  L=${#msg}; n=$((EHDR + PHDR + CODE + L))
  hdr='\x7f\x45\x4c\x46\x02\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00'"$(le 2 2)$(le 62 2)$(le 1 4)$(le $((VADDR + EHDR + PHDR)) 8)$(le $EHDR 8)$(le 0 8)$(le 0 4)$(le $EHDR 2)$(le $PHDR 2)$(le 1 2)$(le 0 2)$(le 0 2)$(le 0 2)"
  hdr+="$(le 1 4)$(le 5 4)$(le 0 8)$(le $VADDR 8)$(le $VADDR 8)$(le "$n" 8)$(le "$n" 8)$(le $((0x1000)) 8)"
  code='\xb8\x01\x00\x00\x00\xbf\x01\x00\x00\x00\x48\x8d\x35\x10\x00\x00\x00\xba'"$(le "$L" 4)"'\x0f\x05\xb8\x3c\x00\x00\x00'
  if [ "$rc" = 0 ]; then code+='\x31\xff'; else code+='\x66\x90'; fi; code+='\x0f\x05'   # xor edi,edi｜nop（edi 仍為 1）
  for ((i=0; i<L; i++)); do m+=$(printf '\\x%02x' "'${msg:i:1}"); done
  # shellcheck disable=SC2059
  printf "$hdr$code$m" > "$out"; chmod 755 "$out"   # 格式字串只有 \x 跳脫（無 %）
}
mkslp() { # <輸出>：nanosleep({60,0}) 後 exit 0 的最小 ELF（模擬執行中的舊版；系統的 sleep 可能是 multicall，改名後不能跑）
  local out=$1 code n
  code='\x48\x8d\x3d\x12\x00\x00\x00\xb8\x23\x00\x00\x00\x31\xf6\x0f\x05\xb8\x3c\x00\x00\x00\x31\xff\x0f\x05'"$(le 60 8)$(le 0 8)"
  n=$((EHDR + PHDR + 25 + 16))
  # shellcheck disable=SC2059
  printf '\x7f\x45\x4c\x46\x02\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00'"$(le 2 2)$(le 62 2)$(le 1 4)$(le $((VADDR + EHDR + PHDR)) 8)$(le $EHDR 8)$(le 0 8)$(le 0 4)$(le $EHDR 2)$(le $PHDR 2)$(le 1 2)$(le 0 2)$(le 0 2)$(le 0 2)$(le 1 4)$(le 5 4)$(le 0 8)$(le $VADDR 8)$(le $VADDR 8)$(le "$n" 8)$(le "$n" 8)$(le $((0x1000)) 8)$code" > "$out"; chmod 755 "$out"; }
patch() { printf "$3" | dd of="$1" bs=1 seek="$2" conv=notrunc status=none; }   # <檔> <位移> <\x 位元組>
mkelf "$T/probe" "probe ok"; o=$("$T/probe"); r=$?; mkelf "$T/probe1" "x" 1; "$T/probe1" >/dev/null; r1=$?
[ "$o" = "probe ok" ] && [ "$r" = 0 ] && [ "$r1" = 1 ] || { echo "ABORT mkelf 自我探針失敗（輸出「$o」rc=$r／$r1）"; exit 2; }

runj() { # <id> [head_sha] [event] [path] [head repo] [repo] [branch] [created] [status]
  printf '{"id":%s,"head_sha":"%s","event":"%s","path":"%s","status":"%s","conclusion":null,"created_at":"%s","head_branch":"%s","head_repository":{"full_name":"%s"},"repository":{"full_name":"%s"}}' \
    "$1" "${2:-$SHA}" "${3:-push}" "${4:-.github/workflows/ci.yml}" "${9:-completed}" "${8:-2026-12-08T10:00:00Z}" "${7:-$BR}" "${5:-$REPO}" "${6:-$REPO}"; }
setruns() { local IFS=, r; printf '{"total_count":%s,"workflow_runs":[%s]}' "$#" "$*" > "$FX/runs.json"
  for r in "$@"; do printf '%s' "$r" > "$FX/run_$(jq -r .id <<<"$r").json"; done; }
jobj() { printf '{"id":%s,"run_id":%s,"head_sha":"%s","name":"%s","status":"%s","conclusion":%s}' "$RANDOM" "$1" "${4:-$SHA}" "$2" "${5:-completed}" "$3"; }
setjobs() { # <run id> [release-bin] [build-test] [lint] [release-bin head_sha] [release-bin run_id]：conclusion（JSON 字面）
  local id=$1 rb=${2:-'"success"'} bt=${3:-'"success"'} li=${4:-'"success"'}
  printf '{"jobs":[%s,%s,%s]}' "$(jobj "$id" build-test "$bt")" "$(jobj "$id" lint "$li")" "$(jobj "${6:-$id}" release-bin "$rb" "${5:-$SHA}")" > "$FX/jobs_$id.json"
  printf '{"jobs":[%s,%s,%s]}' "$(jobj "$id" build-test "$bt")" "$(jobj "$id" lint "$li")" "$(jobj "$id" release-bin null "$SHA" in_progress)" > "$FX/jobs_$id.pending.json"; }
artj() { printf '{"id":%s,"name":"%s","expired":%s,"size_in_bytes":%s,"workflow_run":{"id":%s,"head_sha":"%s"}}' "$RANDOM" "${2:-ommd-release}" "${3:-false}" "${4:-1000}" "${5:-$1}" "${6:-$SHA}"; }
setarts() { local id=$1 IFS=,; shift; printf '{"total_count":%s,"artifacts":[%s]}' "$#" "$*" > "$FX/arts_$id.json"; }
setart() { # <run id> <ELF 印出的字串> [exit 碼]：ommd＋BUILDINFO（$BI 覆寫整份內容）＋SHA256SUMS；attested＝該 ommd
  local d=$FX/art_$1; rm -rf "$d"; mkdir -p "$d"
  mkelf "$d/ommd" "$2" "${3:-0}"
  if [ -n "${BI:-}" ]; then printf '%s\n' "$BI" > "$d/BUILDINFO"
  else printf 'commit=%s\nrun=%s\nversion=%s\nlock_sha256=%s\n' "$SHA" "$1" "$VER" "$(printf '%064d' 1)" > "$d/BUILDINFO"; fi
  (cd "$d" && sha256sum ommd BUILDINFO > SHA256SUMS); sha256sum "$d/ommd" | cut -d' ' -f1 > "$FX/attested"; }
resum() { (cd "$FX/art_$1" && sha256sum ommd BUILDINFO > SHA256SUMS); sha256sum "$FX/art_$1/ommd" | cut -d' ' -f1 > "$FX/attested"; }
good() { # 全部合格的 fixture（run $RID、分支 $BR、版本 $VER）
  rm -rf "${FX:?}"/*; echo "$SHA" > "$FX/expect_sha"; echo "$BR" > "$FX/expect_br"
  setruns "$(runj $RID)"; setjobs $RID; setarts $RID "$(artj $RID)"; setart $RID "oh-my-moda-cli $VER"; }

NP=0; NF=0; FAILS=(); OUT=""; RC=0
dep() { OUT=$(cd "$R" && DEPLOY_REF=${DREF:-$SHA} DEPLOY_CI_POLL=${POLL:-1} bash "$R/scripts/deploy-ommd.sh" "$@" 2>&1 </dev/null); RC=$?; }
ok() { local n=$1; shift
  if "$@"; then NP=$((NP+1)); echo "  PASS $n"; else NF=$((NF+1)); FAILS+=("$n"); echo "  FAIL $n"; echo "    條件：$*"; tail -8 <<<"$OUT" | sed 's/^/      | /'; fi; }
last_has() { tail -1 <<<"$OUT" | grep -qF -- "$1"; }
out_has()  { grep -qF -- "$1" <<<"$OUT"; }
cargo_n()  { cat "$E_LOG/cargo.log" 2>/dev/null | grep -c '^cargo'; }
ghn()      { cat "$FX/gh.log" 2>/dev/null | grep -c -- "$1"; }
P=$HOME/.cargo/bin/ommd; ST=$HOME/.local/state/oh-my-moda

# 沒有可用的 CI 執行檔（本機不編譯，使用者 2026-12-10）：fixture 已設好；必須 exit 1、最後一行 DEPLOY FAIL 寫明原因 <片語>、
#   主執行檔／.prev／部署紀錄都不變（在備份 .prev 之前結束）、沒有呼叫 cargo、沒有遺留暫存檔
snap_bin() { for f in "$P" "$P.prev" "$ST/deployed.json" "$ST/deployed.json.prev"; do md5sum < "$f" 2>/dev/null || echo none; done | paste -sd' '; }
noart_chk() { # <名稱> <原因片語> <部署前 snap_bin>
  ok "$1：exit 1、DEPLOY FAIL 沒有可用的 CI 執行檔（原因含「$2」），本機不編譯"  bash -c '[ "$1" = 1 ] && tail -1 <<<"$2" | grep -q "^DEPLOY FAIL 沒有可用的 CI 執行檔（.*），本機不編譯$" && tail -1 <<<"$2" | grep -qF -- "$3"' _ "$RC" "$OUT" "$2"
  ok "$1：主執行檔、.prev、部署紀錄都不變；沒有呼叫 cargo；沒有遺留暫存檔"  bash -c '[ "$(snap_bin)" = "$1" ] && [ "$(cargo_n)" = 0 ] && [ -z "$(find "$2" "$3" -maxdepth 1 \( -name "ommd-ci.*" -o -name ".ommd.new.*" \))" ]' _ "$3" "$XDG_RUNTIME_DIR" "$HOME/.cargo/bin"
}
export -f snap_bin cargo_n; export P ST
noart() { # <名稱> <原因片語>（env 前綴照常傳給 deploy-ommd.sh）
  local s0; s0=$(snap_bin); : > "$FX/gh.log"
  SEMVER_SET=${SEMVER_SET:-$VER} dep ZT-1
  noart_chk "$1" "$2" "$s0"
}
echo "（bwrap：$BWNOTE）"

echo "== 1 CI artifact 全部驗證通過 → 安裝該檔"
printf '#!/bin/sh\necho "oh-my-moda-cli 0.1.0-old"\n' > "$P"; chmod 755 "$P"; cp "$P" "$T/old-ommd"
printf '{"hash":"old0000","bin":"ommd","semver":""}\n' > "$T/old-stamp"; mkdir -p "$ST"; cp "$T/old-stamp" "$ST/deployed.json"
good; : > "$FX/gh.log"; c0=$(cargo_n)
SEMVER_SET=$VER dep ZT-1
ok "1 exit 0、最後一行 DEPLOY PASS <hash>（來源：CI run $RID；sha256 …16 碼）"  bash -c '[ "$1" = 0 ] && tail -1 <<<"$2" | grep -qP "^DEPLOY PASS [0-9a-f]{7,}（來源：CI run 9001；sha256 [0-9a-f]{16}）$"' _ "$RC" "$OUT"
ok "1 沒有跑 cargo install"  [ "$(cargo_n)" = "$c0" ]
ok "1 主執行檔＝artifact 的 ommd、權限 0755"  bash -c 'cmp -s "$1" "$2" && [ "$(stat -c %a "$1")" = 755 ]' _ "$P" "$FX/art_$RID/ommd"
ok "1 舊版保留為 .prev"  cmp -s "$P.prev" "$T/old-ommd"
ok "1 deployed.json：source、ci_run、ci_why 空、sha256 完整 64 碼"  bash -c '[ "$(jq -r .source "$1")" = ci-run-9001 ] && [ "$(jq -r .ci_run "$1")" = 9001 ] && [ "$(jq -r .ci_why "$1")" = "" ] && [ "$(jq -r .sha256 "$1")" = "$(sha256sum "$2" | cut -d" " -f1)" ]' _ "$ST/deployed.json" "$P"
ok "1 DEPLOYMENTS.md 記來源、不打任何 tag"  bash -c 'grep -qF -- "- 來源: CI run 9001" "$1" && [ -z "$(git -C "$2" tag -l)" ]' _ "$R/DEPLOYMENTS.md" "$R"
ok "1 attestation verify 參數：repo、cert-identity＝ci.yml@refs/heads/$BR（完全比對，不用前綴比對的 signer-workflow）、source-digest＝commit、source-ref＝refs/heads/$BR、deny-self-hosted"  \
  grep -qxF "verify $XDG_RUNTIME_DIR/$(sed -n 's#^download-dir '"$XDG_RUNTIME_DIR"'/##p' "$FX/gh.log" | head -1)/ommd repo=wusung/oh-my-moda wf= id=https://github.com/wusung/oh-my-moda/.github/workflows/ci.yml@refs/heads/$BR digest=$SHA ref=refs/heads/$BR deny=1" "$FX/attest.log"
ok "1 下載到 XDG_RUNTIME_DIR（不在 state 目錄），結束後暫存目錄與 .ommd.new.* 都清掉"  bash -c 'grep -q "^download-dir $1/ommd-ci\." "$2" && [ -z "$(ls -A "$1")" ] && [ -z "$(find "$3" "$4" -maxdepth 1 \( -name ".ci-bin.*" -o -name "ommd-ci.*" -o -name ".ommd.new.*" \))" ]' _ "$XDG_RUNTIME_DIR" "$FX/gh.log" "$ST" "$HOME/.cargo/bin"
ok "1 有查 build-test、lint、release-bin（jobs）與 artifact；沒有 runs/<id> 單筆查詢（未給 DEPLOY_CI_RUN）"  bash -c '[ "$(grep -c "runs/9001/jobs" "$1")" -ge 1 ] && grep -q "runs/9001/artifacts" "$1" && ! grep -qE "actions/runs/9001\$" "$1"' _ "$FX/gh.log"

echo "== 1b 舊版 ommd 正在執行時安裝（常駐 swe-ommd 情境）：rename 換檔（inode 改變）、沒有 ETXTBSY；--version 預檢不帶入呼叫端的環境變數"
mkslp "$P"; "$P" & RUNPID=$!; sleep 0.3; kill -0 "$RUNPID" || { echo "ABORT mkslp 探針：舊版程序沒有在執行"; exit 2; }; ino0=$(stat -c %i "$P")
good; GH_TOKEN=ghp_e2e_secret OPENAI_API_KEY=sk-e2e MODA_API_KEY=x GITHUB_TOKEN=y SEMVER_SET=$VER dep ZT-1
ok "1b 舊版執行中 → DEPLOY PASS 來源 CI、沒有 Text file busy"  bash -c '[ "$1" = 0 ] && tail -1 <<<"$2" | grep -qF "來源：CI run 9001" && ! grep -qi "text file busy" <<<"$2"' _ "$RC" "$OUT"
ok "1b 主執行檔 inode 改變（rename，不是覆寫原檔）、內容＝artifact、執行中的舊程序仍在"  bash -c '[ "$(stat -c %i "$1")" != "$2" ] && cmp -s "$1" "$3" && kill -0 "$4"' _ "$P" "$ino0" "$FX/art_$RID/ommd" "$RUNPID"
ok "1b bwrap（--version 預檢）收到的環境只有 PATH=/usr/bin:/bin，沒有任何 TOKEN／KEY"  bash -c '[ -s "$1" ] && ! grep -qiE "token|key" "$1" && [ "$(grep -v "^PWD=" "$1" | LC_ALL=C sort | paste -sd,)" = "PATH=/usr/bin:/bin" ]' _ "$FX/bwrap-env"
ok "1b bwrap 隔離參數：--unshare-all --die-with-parent、只唯讀掛 /usr /lib /lib64 與 ommd、/tmp 為 tmpfs"  \
  bash -c '[[ $(cat "$1") =~ ^--unshare-all\ --die-with-parent\ --ro-bind\ /usr\ /usr\ --ro-bind\ /lib\ /lib\ --ro-bind\ /lib64\ /lib64\ --ro-bind\ [^\ ]+/ommd\ /ommd\ --tmpfs\ /tmp\ /ommd\ --version$ ]]' _ "$FX/bwrap-args"
ok "1b 安裝後 --version／--help 以 env -i 執行，環境只有 PATH、HOME（沒有 TOKEN／KEY／SECRET；審查 e2e 資訊項）"  \
  bash -c 'for a in --version --help; do l=$(grep -F " $2 $a" "$1" | tail -1); [ "$l" = "-i PATH=/usr/bin:/bin HOME=$3 $2 $a" ] || exit 1; done; ! grep -F " $2 " "$1" | grep -qiE "token|key|secret"' _ "$FX/env-i.log" "$P" "$HOME"
echo "== 1c 新格式 --version「<版號> (oh my jet)」（PR #573 起；REBRAND-version-check）：版號完全相等 → 安裝"
good; setart $RID "$VER (oh my jet)"; SEMVER_SET=$VER dep ZT-1
ok "1c DEPLOY PASS 來源 CI、主執行檔＝artifact、deployed.json version＝新格式輸出"  bash -c '[ "$1" = 0 ] && tail -1 <<<"$2" | grep -qF "來源：CI run 9001" && cmp -s "$3" "$4" && [ "$(jq -r .version "$5")" = "$6 (oh my jet)" ]' _ "$RC" "$OUT" "$P" "$FX/art_$RID/ommd" "$ST/deployed.json" "$VER"
kill "$RUNPID" 2>/dev/null; wait "$RUNPID" 2>/dev/null
cp "$T/old-ommd" "$P"; cp "$T/old-stamp" "$ST/deployed.json"; SEMVER_SET=$VER dep ZT-1 >/dev/null; cp "$T/old-ommd" "$P.prev"; cp "$T/old-stamp" "$ST/deployed.json.prev"

echo "== 2 --rollback 行為不變"
dep --rollback
ok "2 DEPLOY PASS rollback、主執行檔回到舊版、紀錄回到舊紀錄"  bash -c '[ "$1" = 0 ] && tail -1 <<<"$2" | grep -q "^DEPLOY PASS rollback" && cmp -s "$3" "$4" && cmp -s "$5" "$6"' _ "$RC" "$OUT" "$P" "$T/old-ommd" "$ST/deployed.json" "$T/old-stamp"

echo "== 3 手動部署：不帶 SEMVER_SET、或 DEPLOY_REF=main → DEPLOY FAIL（沒有 CI 執行檔、本機不編譯）、不呼叫 gh（審查 B3）；DEPLOY_CI=0 已無作用"
good; s0=$(snap_bin); : > "$FX/gh.log"; dep ZT-1
noart_chk "3 不帶 SEMVER_SET" "未指定 SEMVER_SET（手動部署）" "$s0"
ok "3 gh.log 為空"  bash -c '[ ! -s "$1" ]' _ "$FX/gh.log"
good; s0=$(snap_bin); : > "$FX/gh.log"; DREF=main SEMVER_SET=$VER dep ZT-1
noart_chk "3b DEPLOY_REF=main" "DEPLOY_REF=main（手動部署）" "$s0"
ok "3b gh.log 為空"  bash -c '[ ! -s "$1" ]' _ "$FX/gh.log"
good; DEPLOY_CI=0 SEMVER_SET=$VER dep ZT-1
ok "3c DEPLOY_CI=0 已無作用：仍走 CI 並 PASS（不退回本機）"  bash -c '[ "$1" = 0 ] && tail -1 <<<"$2" | grep -qF "來源：CI run 9001" && [ "$(cargo_n)" = 0 ]' _ "$RC" "$OUT"

echo "== 4 來源／完整性驗證失敗 → DEPLOY FAIL（沒有可用的 CI 執行檔，本機不編譯），現有執行檔不動"
good; { echo "$(printf '%064d' 0)  ommd"; grep ' BUILDINFO$' "$FX/art_$RID/SHA256SUMS"; } > "$FX/x"; mv "$FX/x" "$FX/art_$RID/SHA256SUMS"
noart "4a ommd sha256 不符" "sha256 與 SHA256SUMS 不符"
good; echo x >> "$FX/art_$RID/BUILDINFO"; sha256sum "$FX/art_$RID/ommd" | cut -d' ' -f1 > "$FX/attested"
noart "4a2 BUILDINFO sha256 不符" "sha256 與 SHA256SUMS 不符"
good; setruns "$(runj $RID "$OTHER")"; noart "4b run 是別的 commit" "沒有符合來源條件的 run"
good; setruns "$(runj $RID "$SHA" pull_request)"; noart "4c event=pull_request" "沒有符合來源條件的 run"
good; setruns "$(runj $RID "$SHA" push .github/workflows/ci.yml evil/oh-my-moda)"; noart "4d head repo 是 fork" "沒有符合來源條件的 run"
good; setruns "$(runj $RID "$SHA" push .github/workflows/ci.yml "$REPO" evil/oh-my-moda)"; noart "4e repository 是他 repo" "沒有符合來源條件的 run"
good; setruns "$(runj $RID "$SHA" push .github/workflows/evil.yml)"; noart "4f 別的 workflow" "沒有符合來源條件的 run"
good; setruns "$(runj $RID "$SHA" push .github/workflows/ci.yml "$REPO" "$REPO" release/v0.3.0)"; noart "4f2 別的分支" "沒有符合來源條件的 run"
good; setjobs $RID '"failure"'; noart "4g release-bin 失敗" "release-bin failure"
good; setjobs $RID '"success"' '"success"' '"success"' "$OTHER"; noart "4h release-bin job 的 head_sha 不符" "release-bin mismatch"
good; setjobs $RID '"success"' '"success"' '"success"' "$SHA" 9999; noart "4h2 release-bin job 的 run_id 不符" "release-bin mismatch"
good; setjobs $RID '"success"' '"failure"'; noart "4h3 build-test 失敗（release-bin 成功）" "build-test failure"
good; setjobs $RID '"success"' '"success"' '"failure"'; noart "4h4 lint 失敗（release-bin 成功）" "lint failure"
good; printf '{"jobs":[%s,%s]}' "$(jobj $RID build-test '"success"')" "$(jobj $RID lint '"success"')" > "$FX/jobs_$RID.json"; noart "4p run 已完成但沒有 release-bin job" "沒有 release-bin job"
good; setarts $RID; noart "4i 沒有 artifact" "沒有恰好一個可用的 ommd-release artifact"
good; setarts $RID "$(artj $RID ommd-release true)"; noart "4j artifact 過期" "沒有恰好一個可用的 ommd-release artifact"
good; setarts $RID "$(artj $RID)" "$(artj $RID)"; noart "4j2 兩個 artifact" "符合 2 個"
good; setarts $RID "$(artj $RID ommd-release false 1000 $RID "$OTHER")"; noart "4j3 artifact workflow_run.head_sha 不符" "沒有恰好一個可用的 ommd-release artifact"
good; setarts $RID "$(artj $RID ommd-release false 1000 9999)"; noart "4j4 artifact workflow_run.id 不符" "沒有恰好一個可用的 ommd-release artifact"
good; setarts $RID "$(artj $RID ommd-release false $(( 200 * 1024 * 1024 + 1 )))"; noart "4j5 artifact 大小超過 200 MiB" "超過上限"
good; setarts $RID "$(artj $RID ommd-release false 600000)"; truncate -s 300M "$FX/art_$RID/ommd"
  noart "4j6 zip 約 600 KB、解壓後 ommd 300 MiB（審查 e2e F30b）→ ulimit -f 在解壓途中中止（審查 C11）" "解壓途中超過上限 209715200（ulimit -f 中止下載）"
ok "4j6 超過上限不重試下載"  [ "$(ghn '^download-dir')" = 1 ]
good; setarts $RID "$(artj $RID ommd-release false 600000)"; head -c $(( 200 * 1024 * 1024 + 4096 )) /dev/zero > "$FX/art_$RID/ommd"
  noart "4j7 解壓後 200 MiB＋4 KiB（在 ulimit 餘裕內）→ 解壓後 stat 檢查仍擋" "解壓後 ommd 大小 209719296 超過上限"
chk_ulimit() { grep -qF 'ulimit -f "$CI_FSIZE_KIB"' "$1" && grep -qF 'CI_FSIZE_KIB=$(( (CI_MAX_BYTES + 1024 * 1024) / 1024 ))' "$1" && [ "$(bash -c 'ulimit -f 2; head -c 4096 /dev/zero > "$0"; stat -c %s "$0"' "$2/ulprobe" 2>/dev/null)" = 2048 ]; }
ok "4j8 deploy-ommd.sh 以 ulimit -f（bash 單位 1 KiB；200 MiB＋1 MiB）包住 gh run download"  chk_ulimit "$R/scripts/deploy-ommd.sh" "$FX"
good; echo x > "$FX/art_$RID/extra"; noart "4k artifact 多一個檔" "artifact 內容不符"
good; mkdir "$FX/art_$RID/sub"; noart "4k2 artifact 有子目錄" "artifact 內容不符"
good; ln -s ommd "$FX/art_$RID/link"; noart "4k3 artifact 有 symlink" "artifact 內容不符"
good; echo x > "$FX/art_$RID/.hidden"; noart "4k4 artifact 有隱藏檔" "artifact 內容不符"
good; rm "$FX/art_$RID/BUILDINFO"; ln -s SHA256SUMS "$FX/art_$RID/BUILDINFO"; noart "4k5 BUILDINFO 是 symlink" "artifact 內容不符"
bi() { printf 'commit=%s\nrun=%s\nversion=%s\nlock_sha256=%s' "${1:-$SHA}" "${2:-$RID}" "${3:-$VER}" "$(printf '%064d' 1)"; }
good; BI=$(bi "$OTHER") setart $RID "oh-my-moda-cli $VER"; noart "4l BUILDINFO commit 不符" "BUILDINFO commit 不符"
good; BI=$(bi "$SHA" 9999) setart $RID "oh-my-moda-cli $VER"; noart "4l2 BUILDINFO run 不符" "BUILDINFO run 不符"
good; BI=$(bi "$SHA" "$RID" 0.2.0-rc.7) setart $RID "oh-my-moda-cli 0.2.0-rc.7"; noart "4l3 BUILDINFO version 不符（較新）" "版本不符"
good; BI=$(bi "$SHA" "$RID" 0.2.0-rc.1) setart $RID "oh-my-moda-cli 0.2.0-rc.1"; VER0=$VER; VER=0.2.0-rc.2; noart "4l4 GitHub tag 落後（CI 推算較舊的 rc）" "GitHub tag 落後"; VER=$VER0
good; BI="$(bi)"$'\n'"commit=$SHA" setart $RID "oh-my-moda-cli $VER"; noart "4l5 BUILDINFO 重複鍵" "BUILDINFO 格式不符"
good; BI="$(bi)"$'\n'"extra=1" setart $RID "oh-my-moda-cli $VER"; noart "4l6 BUILDINFO 未知鍵" "BUILDINFO 格式不符"
good; BI="commit=$SHA"$'\n'"run=$RID"$'\n'"version=$VER" setart $RID "oh-my-moda-cli $VER"; noart "4l7 BUILDINFO 少 lock_sha256" "BUILDINFO 格式不符"
good; printf '#!/bin/sh\necho "oh-my-moda-cli %s"\n' "$VER" > "$FX/art_$RID/ommd"; resum $RID; noart "4m 不是 ELF" "不是 ELF 64 位元"
good; patch "$FX/art_$RID/ommd" $OFF_MACHINE '\xb7\x00'; resum $RID; noart "4m2 aarch64 ELF" "不是 ELF 64 位元"
good; patch "$FX/art_$RID/ommd" $OFF_CLASS '\x01'; resum $RID; noart "4m3 32 位元 ELF" "不是 ELF 64 位元"
good; setart $RID "oh-my-moda-cli $VER" 1; noart "4n --version 執行失敗" "--version（bwrap 隔離）執行失敗"
good; setart $RID "oh-my-moda-cli 0.2.0-rc.9"; noart "4o --version 不符" "--version 不符"
good; setart $RID "0.2.0-rc.9 (oh my jet)"; noart "4o2 新格式 --version 版號不符" "--version 不符"
good; setart $RID "0.2.0-rc.10 (oh my jet)"; noart "4o3 新格式版號只差尾碼（不是「包含」比對）" "--version 不符"
good; setart $RID "$VER (oh my jet) extra"; noart "4o4 新格式後面多字" "--version 不符"
good; setart $RID "other-cli $VER"; noart "4o5 舊格式套件名不符" "--version 不符"
good; touch "$FX/attest_fail"; noart "4s attestation 驗證失敗" "attestation 驗證失敗"
good; echo release/v9.9.9 > "$FX/expect_br"; noart "4s2 attestation 的 source-ref 不符" "attestation 驗證失敗"
good; echo 2.63.0 > "$FX/ghver"; noart "4t gh 版本過低（2.63.0）" "gh 版本 2.63.0 低於 2.63.1"
good; touch "$FX/nosrcref"; noart "4t2 gh attestation verify 不支援 --source-ref → DEPLOY FAIL 寫明原因（不得默默省略，審查 S6）" "不支援 --source-ref／--cert-identity"
ok "4t2 不支援 --source-ref 時沒有執行 attestation verify"  bash -c '! grep -q "^verify " "$1" 2>/dev/null' _ "$FX/attest.log"
good; s0=$(snap_bin); OUT=$(cd "$R" && PATH=$FB:$NOBW DEPLOY_REF=$SHA SEMVER_SET=$VER bash "$R/scripts/deploy-ommd.sh" ZT-1 2>&1 </dev/null); RC=$?
  noart_chk "4u 沒有 bwrap" "沒有 bwrap" "$s0"
good; DEPLOY_CI_WAIT=abc noart "4v DEPLOY_CI_WAIT 格式錯誤" "DEPLOY_CI_WAIT／DEPLOY_CI_POLL 格式錯誤"
good; touch "$FX/apifail"; noart "4q gh 查詢失敗" "gh api 查 run 失敗（3 次）"
ok "4q 查 run 重試 3 次"  [ "$(ghn 'actions/workflows/ci.yml/runs')" = 3 ]
good; touch "$FX/dlfail"; noart "4r download 失敗" "gh run download run 9001 失敗（3 次）"
ok "4r download 重試 3 次"  [ "$(ghn '^gh run download')" = 3 ]

echo "== 5 等待：最新 run 未完成就等它；逾時 → DEPLOY FAIL；總時間有上限"
good; echo 2 > "$FX/pending_$RID"; SEMVER_SET=$VER dep ZT-1
ok "5 等了兩輪後採用 CI run"  bash -c '[ "$(grep -c "^== 等 CI run 9001（release-bin 未完成）" <<<"$1")" = 2 ] && tail -1 <<<"$1" | grep -qF "來源：CI run 9001" && cmp -s "$2" "$3"' _ "$OUT" "$P" "$FX/art_9001/ommd"
good; echo 99 > "$FX/pending_$RID"; t0=$(date +%s); DEPLOY_CI_WAIT=3 noart "5b 等逾時" "等待逾時"
ok "5b 總時間 ≤ DEPLOY_CI_WAIT＋60"  [ $(( $(date +%s) - t0 )) -le 63 ]
good; setruns "$(runj 9002 "$SHA" push .github/workflows/ci.yml "$REPO" "$REPO" "$BR" 2026-12-08T11:00:00Z in_progress)" "$(runj $RID)"; setjobs 9002; echo 99 > "$FX/pending_9002"
  DEPLOY_CI_WAIT=2 noart "5c 較新的 run 還在跑、較舊的成功 → 等較新的，不退回較舊的" "run 9002 等待逾時"
good; setruns "$(runj 9002 "$SHA" push .github/workflows/ci.yml "$REPO" "$REPO" "$BR" 2026-12-08T11:00:00Z)" "$(runj $RID)"; setjobs 9002 '"cancelled"'
  noart "5d 較新的 run 失敗、較舊的成功 → 不退回較舊的" "run 9002 不可用"
good; setruns "$(runj 9002 "$SHA" push .github/workflows/ci.yml "$REPO" "$REPO" "$BR" 2026-12-08T11:00:00Z)" "$(runj $RID)"; setjobs 9002; setarts 9002 "$(artj 9002)"; setart 9002 "oh-my-moda-cli $VER"
  SEMVER_SET=$VER dep ZT-1; ok "5e 較新的 run 成功 → 用較新的"  last_has "來源：CI run 9002"

echo "== 6 DEPLOY_CI_RUN：只認該 run、不查 run 清單（審查 B2）"
good; : > "$FX/gh.log"; DEPLOY_CI_RUN=$RID DEPLOY_BRANCH=$BR SEMVER_SET=$VER dep ZT-1
ok "6 採用 run $RID、沒有查 run 清單"  bash -c 'tail -1 <<<"$1" | grep -qF "來源：CI run 9001" && ! grep -q "workflows/ci.yml/runs" "$2" && grep -qE "actions/runs/9001$" "$2"' _ "$OUT" "$FX/gh.log"
good; setruns "$(runj $RID "$OTHER")"; DEPLOY_CI_RUN=$RID noart "6b DEPLOY_CI_RUN 的 run 是別的 commit" "run 9001 不符來源條件"
good; DEPLOY_CI_RUN=$RID DEPLOY_BRANCH=hotfix/v0.2.0 noart "6c DEPLOY_BRANCH 與 run 分支不符" "run 9001 不符來源條件"
good; DEPLOY_CI_RUN=$RID DEPLOY_BRANCH=release/v0.3.0 noart "6d DEPLOY_BRANCH 與 SEMVER_SET 不符" "DEPLOY_BRANCH 與 SEMVER_SET 不符"

echo "== 7 DEPLOY_LINE 並行槽走 CI，不碰主執行檔"
good; cp "$P" "$T/prim"; DEPLOY_LINE=0.2.0 SEMVER_SET=$VER dep ZT-1
ok "7 並行槽 bin＝artifact、主執行檔不變"  bash -c 'tail -1 <<<"$1" | grep -qF "來源：CI run 9001" && cmp -s "$2" "$3" && cmp -s "$4" "$5"' _ "$OUT" "$ST/lines/v0.2.0/bin/ommd" "$FX/art_9001/ommd" "$P" "$T/prim"
good; mkelf "$FX/swap" "oh-my-moda-cli $VER"; printf 'x' >> "$FX/swap"; DEPLOY_LINE=0.2.0 SEMVER_SET=$VER dep ZT-1
ok "7b 並行槽安裝失敗訊息不含路徑（keep 變數，審查 C11）"  bash -c '[ "$1" = 1 ] && tail -1 <<<"$2" | grep -qxF "DEPLOY FAIL 安裝 CI 執行檔失敗（並行槽，主執行檔不受影響）"' _ "$RC" "$OUT"

echo "== 8 驗證後、安裝前被換檔（假 cp）→ 再驗 sha256 擋下"
good; cp "$P" "$T/before-swap"; mkelf "$FX/swap" "oh-my-moda-cli $VER"; printf 'x' >> "$FX/swap"
SEMVER_SET=$VER dep ZT-1
ok "8 exit 1、DEPLOY FAIL 安裝 CI 執行檔失敗（舊版仍在 .prev）"  bash -c '[ "$1" = 1 ] && tail -1 <<<"$2" | grep -qF "DEPLOY FAIL 安裝 CI 執行檔失敗（舊版仍在 $3.prev，可 --rollback）"' _ "$RC" "$OUT" "$P"
ok "8 主執行檔未被換成被竄改的檔、沒有遺留 .ommd.new.*"  bash -c 'cmp -s "$1" "$2" && ! cmp -s "$1" "$3" && [ -z "$(find "$4" -maxdepth 1 -name ".ommd.new.*")" ]' _ "$P" "$T/before-swap" "$FX/swap" "$HOME/.cargo/bin"

echo "== 10 worktree：HEAD 不符 → FAIL"
good; h7=$(git -C "$R" rev-parse --short "$SHA"); git -C "$R" commit -q --allow-empty -m other; O2=$(git -C "$R" rev-parse HEAD)
git -C "$R" worktree add -q --detach "$R-wt/.deploy-$h7" "$O2"
SEMVER_SET=$VER dep ZT-1
ok "10 既有 worktree 不在 DEPLOY_REF → DEPLOY FAIL"  bash -c '[ "$1" = 1 ] && tail -1 <<<"$2" | grep -qF "不在 $3"' _ "$RC" "$OUT" "$SHA"
git -C "$R" worktree remove --force "$R-wt/.deploy-$h7" 2>/dev/null; git -C "$R" worktree prune

echo "== 11 執行檔名不是 ommd → 不找 CI"
git -C "$R" checkout -q -b other "$SHA"; sed -i 's/^name = "ommd"/name = "ommx"/' "$C/Cargo.toml"; git -C "$R" commit -qam ommx; S3=$(git -C "$R" rev-parse HEAD); git -C "$R" checkout -q main
good; echo "$S3" > "$FX/expect_sha"; DREF=$S3 noart "11 執行檔名不是 ommd" "執行檔名 ommx 不是 CI artifact 的 ommd"
ok "11 沒有查 run"  bash -c '! grep -q "actions/" "$1"' _ "$FX/gh.log"

echo "== 12 沒有本機退路就沒有連續退路通知：連續失敗不寫 deploy-ci-streak、DEPLOY-CI-FALLBACK 交接單、DEPLOY-CI-NOTIFY；deploy-ci.log 只記成功的 CI 來源"
good; rm -f "$ST/deploy-ci-streak" "$R/handoff/DEPLOY-CI-FALLBACK-lead.md"; touch "$FX/attest_fail"; n1=""
for i in 1 2 3; do SEMVER_SET=$VER dep ZT-1; out_has DEPLOY-CI-NOTIFY && n1=y; done
ok "12 連續 3 次失敗：沒有 DEPLOY-CI-NOTIFY、沒有 streak 檔、沒有交接單"  bash -c '[ -z "$1" ] && [ ! -e "$2" ] && [ ! -e "$3" ]' _ "$n1" "$ST/deploy-ci-streak" "$R/handoff/DEPLOY-CI-FALLBACK-lead.md"
ok "12c deploy-ci.log 只有 CI 來源（沒有本機 cargo install）"  bash -c 'grep -qF "CI run 9001" "$1" && ! grep -q "本機" "$1"' _ "$ST/deploy-ci.log"

echo "== 14 ci.yml release-bin（審查 A1／A3）：GitHub 代管 runner、needs、最小權限、action 釘 SHA、--locked、attestation、與 build-test 同 toolchain、next-rc.sh"
RBJ=$(awk '/^  release-bin:$/ {f=1; print; next} f && /^  [A-Za-z0-9_-]+:$/ {exit} f' "$SRC/.github/workflows/ci.yml")
rbj() { grep -qE -- "$1" <<<"$RBJ"; }
ok "14 needs: [changes, build-test, lint]"  rbj '^    needs: \[changes, build-test, lint\]$'
ok "14 推 main（程式或 scripts 有變動）也建置，版號帶 commit hash，且寫入 GITHUB_ENV（非註解內）"  bash -c 'grep -qF "refs/heads/main" <<<"$1" && grep -qF "echo \"OMMD_VERSION=0.0.0-main.g\${GITHUB_SHA:0:9}\" | tee -a \"\$GITHUB_ENV\"" <<<"$1"' _ "$RBJ"
ok "14 runs-on: ubuntu-latest（不用 self-hosted）"  bash -c 'grep -qx "    runs-on: ubuntu-latest" <<<"$1" && ! grep -q "self-hosted" <<<"$1"' _ "$RBJ"
ok "14 permissions 只有 contents: read、id-token: write、attestations: write"  \
  bash -c '[ "$(awk "/^    permissions:\$/ {f=1; next} f && /^      / {print; next} f {exit}" <<<"$1" | LC_ALL=C sort | paste -sd,)" = "      attestations: write,      contents: read,      id-token: write" ]' _ "$RBJ"
ok "14 每個 uses 都釘 40 位 commit SHA 並在註解寫 tag"  bash -c 'n=$(grep -c "uses:" <<<"$1"); [ "$n" -ge 3 ] && [ "$(grep -cE "uses: [A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+@[0-9a-f]{40} +# v[0-9]" <<<"$1")" = "$n" ]' _ "$RBJ"
ok "14 attest-build-provenance 簽 release-bin/ommd，且在上傳之前"  bash -c 'a=$(grep -n "uses: actions/attest-build-provenance@" <<<"$1" | cut -d: -f1); u=$(grep -n "uses: actions/upload-artifact@" <<<"$1" | cut -d: -f1); [ -n "$a" ] && [ -n "$u" ] && [ "$a" -lt "$u" ] && grep -qF "subject-path: \${{ runner.temp }}/release-bin/ommd" <<<"$1"' _ "$RBJ"
ok "14 cargo generate-lockfile＋cargo build --release --locked、BUILDINFO 記 lock_sha256"  bash -c 'grep -q "run: cargo generate-lockfile && sha256sum Cargo.lock" <<<"$1" && grep -q "run: cargo build --release --locked -p oh-my-moda-cli --bin ommd" <<<"$1" && grep -q "lock_sha256=%s" <<<"$1"' _ "$RBJ"
ok "14 toolchain 與 build-test 同一支 ci-rust-toolchain.sh；版號用 next-rc.sh"  bash -c 'grep -q "run: bash ../scripts/ci-rust-toolchain.sh" <<<"$1" && awk "/^  build-test:\$/ {f=1; next} f && /^  [A-Za-z0-9_-]+:\$/ {exit} f" "$2" | grep -q "bash ../scripts/ci-rust-toolchain.sh" && grep -q "bash scripts/next-rc.sh" <<<"$1"' _ "$RBJ" "$SRC/.github/workflows/ci.yml"

echo "== 15 next-rc.sh（release.sh 與 ci.yml 共用，審查 B4）"
NR=$T/nr; git init -q "$NR"; git -C "$NR" commit -q --allow-empty -m x
ok "15 沒有 tag → rc.1"  [ "$(bash "$SRC/scripts/next-rc.sh" 0.2.0 "$NR")" = 0.2.0-rc.1 ]
for t in v0.2.0-rc.1 v0.2.0-rc.2 v0.2.0-rc.10 v0.2.0-rc.099 v0.2.0-rc.99x v0.2.0-rc.50-hot v0.2.1-rc.70 v0.2.0x-rc.80 v10.2.0-rc.90; do git -C "$NR" tag "$t"; done
ok "15 只認 v<X.Y.Z>-rc.<不含前導零的整數>，取最大＋1（數值排序）"  [ "$(bash "$SRC/scripts/next-rc.sh" 0.2.0 "$NR")" = 0.2.0-rc.11 ]
ok "15 版號格式錯 → exit 2"  bash -c '! bash "$1" 0.2 "$2" >/dev/null 2>&1; [ "$(bash "$1" 0.2 "$2" >/dev/null 2>&1; echo $?)" = 2 ]' _ "$SRC/scripts/next-rc.sh" "$NR"
ok "15 release.sh next_rc 呼叫 next-rc.sh"  grep -qF 'next_rc() { bash "$ROOT/scripts/next-rc.sh" "$1" "$ROOT"' "$SRC/scripts/release.sh"

echo "== 16 --main（版本控管停用）：最新的 main artifact → 安裝；不打 tag；已是最新 → SKIP；rollback 掉的版本不裝回"
MV=0.0.0-main.g${SHA:0:9}
goodm() { # [版號] [artifact 的分支]
  rm -rf "${FX:?}"/*; echo "$SHA" > "$FX/expect_sha"; echo main > "$FX/expect_br"
  setruns "$(runj $RID "$SHA" push .github/workflows/ci.yml "$REPO" "$REPO" main)"; setjobs $RID; setarts $RID "$(artj $RID)"
  BI="commit=$SHA"$'\n'"run=$RID"$'\n'"version=${1:-$MV}"$'\n'"lock_sha256=$(printf '%064d' 1)" setart $RID "${1:-$MV} (oh my jet)"
  printf '{"artifacts":[{"expired":false,"created_at":"2026-12-25T00:00:00Z","workflow_run":{"id":%s,"head_sha":"%s","head_branch":"%s"}}]}' $RID "$SHA" "${2:-main}" > "$FX/repo_arts.json"; }
mreset() { cp "$T/old-ommd" "$P"; cp "$T/old-stamp" "$ST/deployed.json"; rm -f "$ST/deploy-hold"; }
mreset; goodm; dep --main
ok "16 --main：DEPLOY PASS、紀錄 hash／semver、沒有 tag"  bash -c '[ "$1" = 0 ] && tail -1 <<<"$2" | grep -q "^DEPLOY PASS " && [ "$(jq -r .semver "$3")" = "$4" ] && [[ $5 == "$(jq -r .hash "$3")"* ]] && [ -z "$(git -C "$6" tag -l)" ]' _ "$RC" "$OUT" "$ST/deployed.json" "$MV" "$SHA" "$R"
: > "$FX/gh.log"; dep --main
ok "16b 再跑一次 → DEPLOY SKIP、不查 gh"  bash -c '[ "$1" = 0 ] && tail -1 <<<"$2" | grep -q "^DEPLOY SKIP " && [ ! -s "$3" ]' _ "$RC" "$OUT" "$FX/gh.log"
dep --rollback; goodm; dep --main
ok "16c --rollback 後不自動裝回"  bash -c 'tail -1 <<<"$1" | grep -qF "已被 --rollback" && cmp -s "$2" "$3"' _ "$OUT" "$P" "$T/old-ommd"
mreset; goodm "$MV" release/v0.2.0; dep --main
ok "16d 沒有 main 的 artifact → SKIP"  bash -c '[ "$1" = 0 ] && tail -1 <<<"$2" | grep -qF "main 還沒有 CI 執行檔" && cmp -s "$3" "$4"' _ "$RC" "$OUT" "$P" "$T/old-ommd"
mreset; goodm; dep --main; dep --rollback
SA0=$SHA; git -C "$R" commit -q --allow-empty -m scripts-only; SHA=$(git -C "$R" rev-parse HEAD); goodm; dep --main; SHA=$SA0
ok "16f --rollback 後，只改 scripts（程式與被還原版本相同）的 main commit 不裝回"  bash -c 'tail -1 <<<"$1" | grep -qF "與已被 --rollback 的版本程式相同" && cmp -s "$2" "$3"' _ "$OUT" "$P" "$T/old-ommd"
mreset; goodm 0.0.0-main.g000000000; dep --main
ok "16e main 建置版號的 hash 不符 → FAIL、主執行檔不變"  bash -c '[ "$1" = 1 ] && tail -1 <<<"$2" | grep -qF "版本不符" && cmp -s "$3" "$4"' _ "$RC" "$OUT" "$P" "$T/old-ommd"

echo "== 13 全程 gh 沒有寫入型呼叫；全程沒有呼叫 cargo（本機不編譯）"
ok "13 gh-write.log 為空"  bash -c '[ ! -s "$1" ]' _ "$E_LOG/gh-write.log"
ok "13 cargo.log 不存在"  bash -c '[ ! -e "$1" ]' _ "$E_LOG/cargo.log"

echo
echo "通過 $NP，失敗 $NF"
if [ "$NF" -gt 0 ]; then printf '  ✗ %s\n' "${FAILS[@]}"; echo "E2E FAIL $NF/$((NP+NF))"; exit 1; fi
echo "E2E PASS $NP"
