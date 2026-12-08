#!/usr/bin/env bash
# scripts/cargo-limit.sh 離線測試：假 cargo（記錄收到的 RUSTC_WRAPPER／SCCACHE_*／CARGO_LIMIT_HELD）、假 sccache，HOME 指向暫存目錄。
# 規則正本：.claude/skills/oh-my-moda-workflow/reference/roles.md「Rust 編譯同時最多 2 個」、scripts.md cargo-limit.sh 列。
# 覆蓋：有 sccache → 設 RUSTC_WRAPPER／SCCACHE_DIR／SCCACHE_CACHE_SIZE／SCCACHE_SERVER_UDS／SCCACHE_IDLE_TIMEOUT，伺服器以乾淨環境啟動；
#       使用者已設 RUSTC_WRAPPER（含空字串）不覆寫；OMMD_NO_SCCACHE=1 或 cwd 在 batch／release／hotfix worktree 不設；SCCACHE_* 已設沿用；無 sccache 或不可執行 → 不設；
#       非編譯子命令不取名額也不設；巢狀（CARGO_LIMIT_HELD）沿用環境；名額：同時最多 N 個（以 flock 狀態判定）；
#       結束碼與 stdin 透傳；cargo 的孤兒子孫不持有名額鎖；TERM 轉送；Ctrl-C（INT 送整個 process group）停得掉 cargo；
#       包裝程序被 SIGKILL 時 cargo 2 秒內結束（setpriv --pdeathsig）。
# 用法：bash scripts/tests/cargo-limit-test.sh   最後一行：CARGO-LIMIT-TEST PASS <n> | CARGO-LIMIT-TEST FAIL <失敗數>/<總數>
set -u
SRC=$(cd "$(dirname "$0")/../.." && pwd)
CL=$SRC/scripts/cargo-limit.sh
T=$(mktemp -d "${TMPDIR:-/tmp}/cargo-limit-test.XXXXXX") || { echo "CARGO-LIMIT-TEST FAIL mktemp"; exit 1; }
export FAKE_TAG=fakecargo-$$
BGP=()   # 測試啟動的背景行程（孤兒 sleep、包裝程序），結束時一律清掉
trap 'for p in "${BGP[@]}"; do kill -9 "$p" 2>/dev/null; done; pkill -9 -f "^$FAKE_TAG" 2>/dev/null; rm -rf "$T"' EXIT
pass=0; fail=0
ok() { pass=$((pass + 1)); echo "PASS $1"; }
ng() { fail=$((fail + 1)); echo "FAIL $1：$2"; }
eq() { if [ "$2" = "$3" ]; then ok "$1"; else ng "$1" "期望 [$3] 實得 [$2]"; fi; }

# 乾淨環境：清掉會影響結果的變數
unset RUSTC_WRAPPER SCCACHE_DIR SCCACHE_CACHE_SIZE SCCACHE_BIN SCCACHE_SERVER_UDS SCCACHE_IDLE_TIMEOUT XDG_RUNTIME_DIR OMMD_NO_SCCACHE \
      CARGO_LIMIT CARGO_LIMIT_HELD CARGO_LIMIT_DIR CARGO_LIMIT_REAL
export HOME=$T/home; mkdir -p "$HOME/.local/bin" "$T/bin"
FAKE=$T/bin/cargo
cat > "$FAKE" <<'EOF'
#!/usr/bin/env bash
# 假 cargo：印出收到的環境；FAKE_SLEEP 秒後結束（exec，訊號直接作用在「cargo」行程上）
printf 'WRAP=%s|DIR=%s|SIZE=%s|HELD=%s|ARGS=%s\n' "${RUSTC_WRAPPER-<unset>}" "${SCCACHE_DIR-<unset>}" "${SCCACHE_CACHE_SIZE-<unset>}" "${CARGO_LIMIT_HELD-<unset>}" "$*"
[ -n "${FAKE_ENVOUT:-}" ] && printf 'UDS=%s|IDLE=%s\n' "${SCCACHE_SERVER_UDS-<unset>}" "${SCCACHE_IDLE_TIMEOUT-<unset>}" > "$FAKE_ENVOUT"
[ -n "${FAKE_STDIN:-}" ] && { read -r l; echo "STDIN=$l"; }
# 模擬 cargo test 留下的孤兒子孫（例：ommd --interactive），stdout／stderr 關掉以免卡住命令替換
[ -n "${FAKE_ORPHAN:-}" ] && { sleep "$FAKE_ORPHAN" >/dev/null 2>&1 & echo $! > "$FAKE_ORPHAN_PID"; }
[ -n "${FAKE_SLEEP:-}" ] && exec -a "$FAKE_TAG" sleep "$FAKE_SLEEP"
exit "${FAKE_RC:-0}"
EOF
chmod +x "$FAKE"
SCC=$HOME/.local/bin/sccache
run() { env CARGO_LIMIT_REAL="$FAKE" CARGO_LIMIT_DIR="$T/slots" bash "$CL" "$@" 2>/dev/null; }

# 1 無 sccache → 不設
eq "無 sccache 不設 RUSTC_WRAPPER" "$(run build)" "WRAP=<unset>|DIR=<unset>|SIZE=<unset>|HELD=0|ARGS=build"
# 2 sccache 存在但不可執行 → 不設
printf '#!/bin/sh\nexit 0\n' > "$SCC"; chmod 0644 "$SCC"
eq "sccache 不可執行不設" "$(run check)" "WRAP=<unset>|DIR=<unset>|SIZE=<unset>|HELD=0|ARGS=check"
# 假 sccache：--start-server 時把收到的環境變數名稱寫到 $HOME/scc-start.env（HOME 由 env -i 帶入）
printf '#!/bin/sh\n[ "$1" = --start-server ] && env | cut -d= -f1 | sort > "$HOME/scc-start.env"\nexit 0\n' > "$SCC"; chmod 0755 "$SCC"
# 3 有 sccache → 設變數（預設值）
eq "有 sccache 設 RUSTC_WRAPPER 與預設值" "$(run build --workspace)" "WRAP=$SCC|DIR=$HOME/.cache/sccache|SIZE=30G|HELD=0|ARGS=build --workspace"
FAKE_ENVOUT=$T/envout run build >/dev/null
eq "UDS 與 idle timeout 預設" "$(cat "$T/envout")" "UDS=/run/user/$(id -u)/sccache.sock|IDLE=1800"
XDG_RUNTIME_DIR=/x/run FAKE_ENVOUT=$T/envout run build >/dev/null
eq "UDS 依 XDG_RUNTIME_DIR" "$(cut -d'|' -f1 "$T/envout")" "UDS=/x/run/sccache.sock"
# 期望集合：固定必要變數＋呼叫端有 TMPDIR 時才帶 TMPDIR（PWD 由 /bin/sh 自設）
want="HOME PATH PWD SCCACHE_CACHE_SIZE SCCACHE_DIR SCCACHE_IDLE_TIMEOUT SCCACHE_SERVER_UDS ${TMPDIR:+TMPDIR }"
want=$(tr ' ' '\n' <<<"$want" | grep . | sort | tr '\n' ' ')
rm -f "$HOME/scc-start.env"; SECRET_LEAK=1 ANTHROPIC_BASE_URL=x run build >/dev/null
eq "伺服器以乾淨環境啟動（只帶必要變數${TMPDIR:+，含 TMPDIR}）" "$(tr '\n' ' ' < "$HOME/scc-start.env" 2>/dev/null)" "$want"
# 憑證類變數（假值）不得傳進常駐伺服器
rm -f "$HOME/scc-start.env"
ANTHROPIC_API_KEY=fake-a GH_TOKEN=fake-g GITHUB_TOKEN=fake-h OMMD_API_KEY=fake-o AWS_SECRET_ACCESS_KEY=fake-w run build >/dev/null
eq "伺服器環境不含 ANTHROPIC_API_KEY／GH_TOKEN 等憑證" "$(grep -cE '^(ANTHROPIC_API_KEY|GH_TOKEN|GITHUB_TOKEN|OMMD_API_KEY|AWS_SECRET_ACCESS_KEY)$' "$HOME/scc-start.env" 2>/dev/null)" 0
eq "伺服器環境與期望集合相同（帶憑證時）" "$(tr '\n' ' ' < "$HOME/scc-start.env" 2>/dev/null)" "$want"
eq "OMMD_NO_SCCACHE=1 不設（出版／部署建置）" "$(OMMD_NO_SCCACHE=1 run build | cut -d'|' -f1-3)" "WRAP=<unset>|DIR=<unset>|SIZE=<unset>"
for d in batch-20991231-0000 release-v9.9.9 hotfix-v9.9.8; do
  mkdir -p "$T/oh-my-moda-wt/$d/oh-my-moda"
  eq "$d worktree 內不設（出版／批次建置）" "$(cd "$T/oh-my-moda-wt/$d/oh-my-moda" && run build | cut -d'|' -f1)" "WRAP=<unset>"
done
mkdir -p "$T/oh-my-moda-wt/SA-1-swe-1/oh-my-moda"
eq "一般 swe worktree 內照常設" "$(cd "$T/oh-my-moda-wt/SA-1-swe-1/oh-my-moda" && run build | cut -d'|' -f1)" "WRAP=$SCC"
# 4 test 子命令同樣生效
o=$(run test --no-fail-fast); eq "test 子命令也設" "${o%%|*}" "WRAP=$SCC"
# 5 使用者已設 RUSTC_WRAPPER → 不覆寫，也不碰 SCCACHE_*
eq "已設 RUSTC_WRAPPER 不覆寫" "$(RUSTC_WRAPPER=/opt/mywrap run build)" "WRAP=/opt/mywrap|DIR=<unset>|SIZE=<unset>|HELD=0|ARGS=build"
# 6 RUSTC_WRAPPER 設為空字串（停用 sccache）→ 保持空
eq "RUSTC_WRAPPER= 空字串停用" "$(RUSTC_WRAPPER='' run build)" "WRAP=|DIR=<unset>|SIZE=<unset>|HELD=0|ARGS=build"
# 7 SCCACHE_DIR／SCCACHE_CACHE_SIZE 已設 → 沿用
eq "SCCACHE_DIR／SIZE 已設沿用" "$(SCCACHE_DIR=/x/c SCCACHE_CACHE_SIZE=5G run build)" "WRAP=$SCC|DIR=/x/c|SIZE=5G|HELD=0|ARGS=build"
# 8 SCCACHE_BIN 指向別處
printf '#!/bin/sh\nexit 0\n' > "$T/bin/scc2"; chmod +x "$T/bin/scc2"
eq "SCCACHE_BIN 覆寫路徑" "$(SCCACHE_BIN=$T/bin/scc2 run build | cut -d'|' -f1)" "WRAP=$T/bin/scc2"
eq "SCCACHE_BIN 指向不存在檔不設" "$(SCCACHE_BIN=$T/nope run build | cut -d'|' -f1)" "WRAP=<unset>"
# 9 非編譯子命令：不取名額、不設
eq "非編譯子命令放行不設" "$(run metadata --format-version 1)" "WRAP=<unset>|DIR=<unset>|SIZE=<unset>|HELD=<unset>|ARGS=metadata --format-version 1"
# 10 巢狀：CARGO_LIMIT_HELD 已設 → 直接 exec，沿用外層環境（不另設）
eq "巢狀沿用外層環境" "$(CARGO_LIMIT_HELD=1 run build)" "WRAP=<unset>|DIR=<unset>|SIZE=<unset>|HELD=1|ARGS=build"
eq "巢狀沿用外層 RUSTC_WRAPPER" "$(CARGO_LIMIT_HELD=1 RUSTC_WRAPPER=$SCC SCCACHE_DIR=/o run build | cut -d'|' -f1-2)" "WRAP=$SCC|DIR=/o"

# 11 名額：N=2，前兩個（各 6 秒）持有 0／1；第 3 個 stderr 出現「排隊」時兩把鎖確實被持有，之後取得名額
rm -rf "$T/slots"
for k in 1 2 3; do
  env CARGO_LIMIT=2 CARGO_LIMIT_REAL="$FAKE" CARGO_LIMIT_DIR="$T/slots" FAKE_SLEEP="$([ $k = 3 ] && echo 1 || echo 6)" bash "$CL" build >"$T/o$k" 2>"$T/e$k" &
  BGP+=($!)
  if [ $k -lt 3 ]; then for _ in $(seq 50); do [ -s "$T/o$k" ] && break; sleep 0.1; done; fi
done
for _ in $(seq 50); do grep -q '排隊等待名額' "$T/e3" 2>/dev/null && break; sleep 0.1; done
eq "第 3 個印排隊" "$(grep -c '排隊等待名額' "$T/e3")" 1
eq "排隊時名額 0、1 都被持有" "$(flock -n "$T/slots/0.lock" true && echo free0; flock -n "$T/slots/1.lock" true && echo free1)" ""
eq "排隊時第 3 個 cargo 尚未執行" "$(cat "$T/o3")" ""
wait
eq "前兩個沒有排隊" "$(cat "$T/e1" "$T/e2" | grep -c 排隊)" 0
eq "排隊者之後取得名額" "$(grep -c '取得 build 名額' "$T/e3")" 1
eq "前兩個持有 0 與 1" "$(cat "$T"/o1 "$T"/o2 | sed -n 's/.*HELD=\([0-9]*\).*/\1/p' | sort | tr '\n' ' ')" "0 1 "
eq "名額有 sccache 時仍設 RUSTC_WRAPPER" "$(cut -d'|' -f1 "$T/o3")" "WRAP=$SCC"

# 12 結束碼透傳、stdin 透傳
o=$(FAKE_RC=101 run test); r=$?; eq "cargo 結束碼透傳" "$r" 101
eq "stdin 透傳給 cargo" "$(echo hello | FAKE_STDIN=1 run run | tail -1)" "STDIN=hello"
# 13 孤兒子孫不持有名額鎖（2026-12-08 起因：cargo test 留下的 ommd --interactive 佔住名額數小時）
rm -rf "$T/slots"
o=$(FAKE_ORPHAN=30 FAKE_ORPHAN_PID=$T/orphan.pid run test)
op=$(cat "$T/orphan.pid"); BGP+=("$op")
eq "孤兒子孫仍在（測試前提）" "$(kill -0 "$op" 2>/dev/null && echo alive)" alive
eq "孤兒子孫沒有名額鎖 fd" "$(for f in /proc/"$op"/fd/*; do readlink "$f"; done 2>/dev/null | grep -c "$T/slots/")" 0
eq "cargo 結束後名額 0 可取" "$(flock -n "$T/slots/0.lock" true && echo free)" free
kill "$op" 2>/dev/null

cargo_pid() { local p; for _ in $(seq 50); do p=$(pgrep -f "^$FAKE_TAG" | head -1); [ -n "$p" ] && { echo "$p"; return; }; sleep 0.1; done; }
gone_within() { for _ in $(seq $(($1 * 10))); do kill -0 "$2" 2>/dev/null || { echo gone; return; }; sleep 0.1; done; echo alive; }
# 14 包裝程序收到 TERM → 轉送 cargo、釋放名額
rm -rf "$T/slots"
env CARGO_LIMIT_REAL="$FAKE" CARGO_LIMIT_DIR="$T/slots" FAKE_SLEEP=30 bash "$CL" build >/dev/null 2>&1 & wp=$!; BGP+=("$wp")
cp=$(cargo_pid); BGP+=("$cp")
kill -TERM "$wp"
eq "TERM 後 cargo 2 秒內結束" "$(gone_within 2 "$cp")" gone
wait "$wp"; r=$?; eq "TERM 後包裝結束碼 143" "$r" 143
eq "TERM 後名額 0 可取" "$(flock -n "$T/slots/0.lock" true && echo free)" free
# 15 Ctrl-C：INT 送到整個 process group（set -m 讓背景工作自成一組且不忽略 INT，等同終端機前景工作）
rm -rf "$T/slots"
set -m
env CARGO_LIMIT_REAL="$FAKE" CARGO_LIMIT_DIR="$T/slots" FAKE_SLEEP=30 bash "$CL" build >/dev/null 2>&1 & wp=$!; BGP+=("$wp")
set +m
cp=$(cargo_pid); BGP+=("$cp")
eq "cargo 沒有忽略 INT／QUIT（SigIgn 位元 1、2）" "$(( 0x$(awk '/^SigIgn/{print $2}' "/proc/$cp/status") & 0x6 ))" 0
kill -INT -- "-$wp"
eq "Ctrl-C 後 cargo 2 秒內結束" "$(gone_within 2 "$cp")" gone
eq "Ctrl-C 後包裝 2 秒內結束" "$(gone_within 2 "$wp")" gone
wait "$wp" 2>/dev/null; r=$?; eq "Ctrl-C 後包裝結束碼 130" "$r" 130
eq "Ctrl-C 後名額 0 可取" "$(flock -n "$T/slots/0.lock" true && echo free)" free
# 16 包裝被 SIGKILL → cargo 經 pdeathsig 2 秒內結束（名額釋放時不會有超額 cargo 仍在跑）
if command -v setpriv >/dev/null; then
  rm -rf "$T/slots"
  env CARGO_LIMIT_REAL="$FAKE" CARGO_LIMIT_DIR="$T/slots" FAKE_SLEEP=30 bash "$CL" build >/dev/null 2>&1 & wp=$!; BGP+=("$wp")
  cp=$(cargo_pid); BGP+=("$cp")
  kill -KILL "$wp"
  eq "KILL 包裝後 cargo 2 秒內結束" "$(gone_within 2 "$cp")" gone
  eq "KILL 包裝後名額 0 可取" "$(flock -n "$T/slots/0.lock" true && echo free)" free
  wait "$wp" 2>/dev/null
else ng "KILL 案例" "沒有 setpriv（util-linux）"; fi

total=$((pass + fail))
if [ $fail = 0 ]; then echo "CARGO-LIMIT-TEST PASS $total"; exit 0; fi
echo "CARGO-LIMIT-TEST FAIL $fail/$total"; exit 1
