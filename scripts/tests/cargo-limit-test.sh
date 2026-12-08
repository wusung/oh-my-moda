#!/usr/bin/env bash
# scripts/cargo-limit.sh 離線測試：假 cargo（記錄收到的 RUSTC_WRAPPER／SCCACHE_*／CARGO_LIMIT_HELD）、假 sccache，HOME 指向暫存目錄。
# 規則正本：.claude/skills/oh-my-moda-workflow/reference/roles.md「Rust 編譯同時最多 2 個」、scripts.md cargo-limit.sh 列。
# 覆蓋：有 sccache → 設 RUSTC_WRAPPER／SCCACHE_DIR／SCCACHE_CACHE_SIZE；使用者已設 RUSTC_WRAPPER（含空字串）不覆寫；
#       SCCACHE_DIR／SCCACHE_CACHE_SIZE 已設不覆寫；無 sccache 或不可執行 → 不設；非編譯子命令不取名額也不設；
#       巢狀（CARGO_LIMIT_HELD）沿用環境；名額：同時最多 N 個（N=2 時第 3 個排隊，前者結束後取得）；
#       結束碼與 stdin 透傳；cargo 的孤兒子孫不持有名額鎖；包裝程序收到 TERM 時轉送並釋放名額。
# 用法：bash scripts/tests/cargo-limit-test.sh   最後一行：CARGO-LIMIT-TEST PASS <n> | CARGO-LIMIT-TEST FAIL <失敗數>/<總數>
set -u
SRC=$(cd "$(dirname "$0")/../.." && pwd)
CL=$SRC/scripts/cargo-limit.sh
T=$(mktemp -d "${TMPDIR:-/tmp}/cargo-limit-test.XXXXXX") || { echo "CARGO-LIMIT-TEST FAIL mktemp"; exit 1; }
trap 'rm -rf "$T"' EXIT
pass=0; fail=0
ok() { pass=$((pass + 1)); echo "PASS $1"; }
ng() { fail=$((fail + 1)); echo "FAIL $1：$2"; }
eq() { if [ "$2" = "$3" ]; then ok "$1"; else ng "$1" "期望 [$3] 實得 [$2]"; fi; }

# 乾淨環境：清掉會影響結果的變數
unset RUSTC_WRAPPER SCCACHE_DIR SCCACHE_CACHE_SIZE SCCACHE_BIN CARGO_LIMIT CARGO_LIMIT_HELD CARGO_LIMIT_DIR CARGO_LIMIT_REAL
export HOME=$T/home; mkdir -p "$HOME/.local/bin" "$T/bin"
FAKE=$T/bin/cargo
cat > "$FAKE" <<'EOF'
#!/usr/bin/env bash
# 假 cargo：印出收到的環境；FAKE_SLEEP 秒後結束（測名額）
printf 'WRAP=%s|DIR=%s|SIZE=%s|HELD=%s|ARGS=%s\n' "${RUSTC_WRAPPER-<unset>}" "${SCCACHE_DIR-<unset>}" "${SCCACHE_CACHE_SIZE-<unset>}" "${CARGO_LIMIT_HELD-<unset>}" "$*"
[ -n "${FAKE_SLEEP:-}" ] && sleep "$FAKE_SLEEP"
[ -n "${FAKE_STDIN:-}" ] && { read -r l; echo "STDIN=$l"; }
# 模擬 cargo test 留下的孤兒子孫（例：ommd --interactive），stdout／stderr 關掉以免卡住命令替換
[ -n "${FAKE_ORPHAN:-}" ] && { sleep "$FAKE_ORPHAN" >/dev/null 2>&1 & echo $! > "$FAKE_ORPHAN_PID"; }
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
chmod 0755 "$SCC"
# 3 有 sccache → 設三個變數（預設值）
eq "有 sccache 設 RUSTC_WRAPPER 與預設值" "$(run build --workspace)" "WRAP=$SCC|DIR=$HOME/.cache/sccache|SIZE=30G|HELD=0|ARGS=build --workspace"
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

# 11 名額：N=2，同時啟動 3 個各 4 秒 → 前兩個立即取得 0／1，第三個排隊（stderr 印排隊）後取得
rm -rf "$T/slots"
for k in 1 2 3; do
  ( env CARGO_LIMIT=2 CARGO_LIMIT_REAL="$FAKE" CARGO_LIMIT_DIR="$T/slots" FAKE_SLEEP=4 bash "$CL" build >"$T/o$k" 2>"$T/e$k"; date +%s >"$T/end$k" ) &
  sleep 0.5
done
wait
queued=$(grep -l '排隊等待名額' "$T"/e1 "$T"/e2 "$T"/e3 2>/dev/null | wc -l)
eq "第 3 個排隊（恰 1 個印排隊）" "$queued" 1
eq "排隊者取得名額" "$(grep -c '取得 build 名額' "$T/e3")" 1
held=$(cat "$T"/o1 "$T"/o2 "$T"/o3 | sed -n 's/.*HELD=\([0-9]*\).*/\1/p' | sort | tr '\n' ' ')
eq "三者都持有名額（0 0 1 或 0 1 1）" "$(case "$held" in '0 0 1 '|'0 1 1 ') echo ok ;; *) echo "$held" ;; esac)" ok
# 第 3 個結束時間至少比第 1 個晚 3 秒（需要等名額，不是同時跑）
d=$(( $(cat "$T/end3") - $(cat "$T/end1") ))
eq "同時最多 2 個（第 3 個晚於第 1 個結束 ≥3 秒）" "$([ "$d" -ge 3 ] && echo ok || echo "差 $d 秒")" ok
eq "名額有 sccache 時仍設 RUSTC_WRAPPER" "$(cut -d'|' -f1 "$T/o3")" "WRAP=$SCC"


# 12 結束碼透傳、stdin 透傳
o=$(FAKE_RC=101 run test); r=$?; eq "cargo 結束碼透傳" "$r" 101
eq "stdin 透傳給 cargo" "$(echo hello | FAKE_STDIN=1 run run | tail -1)" "STDIN=hello"
# 13 孤兒子孫不持有名額鎖（2026-12-08 起因：cargo test 留下的 ommd --interactive 佔住名額數小時）
rm -rf "$T/slots"
o=$(FAKE_ORPHAN=30 FAKE_ORPHAN_PID=$T/orphan.pid run test)
op=$(cat "$T/orphan.pid")
eq "孤兒子孫仍在（測試前提）" "$(kill -0 "$op" 2>/dev/null && echo alive)" alive
eq "孤兒子孫沒有名額鎖 fd" "$(for f in /proc/"$op"/fd/*; do readlink "$f"; done 2>/dev/null | grep -c "$T/slots/")" 0
eq "cargo 結束後名額 0 可取" "$(flock -n "$T/slots/0.lock" true && echo free)" free
kill "$op" 2>/dev/null
# 14 包裝程序收到 TERM → 轉送 cargo、釋放名額
rm -rf "$T/slots"
( env CARGO_LIMIT_REAL="$FAKE" CARGO_LIMIT_DIR="$T/slots" FAKE_SLEEP=30 bash "$CL" build >/dev/null 2>&1 ) & wp=$!
sleep 1; cl=$(pgrep -P "$wp" -f cargo-limit.sh | head -1); [ -n "$cl" ] || cl=$wp
kill -TERM "$cl" 2>/dev/null; sleep 1
eq "TERM 後假 cargo 已結束" "$(pgrep -f "$T/bin/cargo build" >/dev/null && echo alive || echo gone)" gone
eq "TERM 後名額 0 可取" "$(flock -n "$T/slots/0.lock" true && echo free)" free
wait "$wp" 2>/dev/null

total=$((pass + fail))
if [ $fail = 0 ]; then echo "CARGO-LIMIT-TEST PASS $total"; exit 0; fi
echo "CARGO-LIMIT-TEST FAIL $fail/$total"; exit 1
