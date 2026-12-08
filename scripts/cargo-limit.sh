#!/usr/bin/env bash
# cargo 包裝：同時進行的 Rust 編譯最多 CARGO_LIMIT 個（預設 2；使用者 2026-12-08「限制 rust build 只能 2 個」）。
# 安裝：ln -sf <repo>/scripts/cargo-limit.sh ~/.local/bin/cargo（~/.local/bin 在 PATH 中排在 ~/.cargo/bin 前）。
# 名額＝~/.local/state/oh-my-moda/cargo-slots/<n>.lock 的 flock；拿到名額後以子程序執行真正的 cargo（鎖 fd 不傳給 cargo 與其子孫），cargo 結束即釋放；本程序被殺也會釋放（TERM／INT／HUP 轉送給 cargo）。
# 只限會編譯的子命令；其他（metadata、fmt、--version…）直接放行。巢狀呼叫（測試或 build script 內再跑 cargo）以 CARGO_LIMIT_HELD 放行，避免死結。
# 觸發事件：無（同步鎖，不是監看）；等待時每 3 秒重試一次名額（flock 無法同時等多個檔）。
# sccache（使用者 2026-12-08「sccache 也做」）：拿到名額、exec 前，RUSTC_WRAPPER 未設且 ${SCCACHE_BIN:-~/.local/bin/sccache} 可執行時
#   （RUSTC_WRAPPER 已設，含 `RUSTC_WRAPPER=` 空字串停用，一律不覆寫）export RUSTC_WRAPPER＝該檔、SCCACHE_DIR（預設 ~/.cache/sccache）、SCCACHE_CACHE_SIZE（預設 30G）；沒有 sccache 時行為不變。
#   巢狀呼叫沿用外層環境。debug incremental 下工作區 crate 不進快取（依賴 crate 會），不關 incremental。
#   sccache 伺服器常駐但不繼承名額鎖 fd（2026-12-08 實測 v0.21.0：/proc/<server>/fd 無鎖檔、cargo 結束後名額可取）。安裝：scripts/sccache-install.sh。
set -u
REAL=${CARGO_LIMIT_REAL:-$HOME/.cargo/bin/cargo}
[ "$(readlink -f "$REAL")" = "$(readlink -f "$0")" ] && { echo "cargo-limit：CARGO_LIMIT_REAL 指向自己" >&2; exit 2; }
[ -n "${CARGO_LIMIT_HELD:-}" ] && exec "$REAL" "$@"

sub=""; skip=0
for a in "$@"; do
  if [ $skip = 1 ]; then skip=0; continue; fi
  case "$a" in
    +*) ;;
    --manifest-path|--config|-Z|-C|--color|--target-dir|--lockfile-path) skip=1 ;;
    -*) ;;
    *) sub=$a; break ;;
  esac
done
case "$sub" in
  build|b|check|c|test|t|install|run|r|clippy|bench|doc|d|rustc|rustdoc|fix|nextest|llvm-cov|miri) ;;
  *) exec "$REAL" "$@" ;;
esac

N=${CARGO_LIMIT:-2}
D=${CARGO_LIMIT_DIR:-$HOME/.local/state/oh-my-moda/cargo-slots}
mkdir -p "$D"
said=0; start=$(date +%s)
while :; do
  for ((i = 0; i < N; i++)); do
    exec 9>>"$D/$i.lock"
    if flock -n 9; then
      printf '%s pid=%s cwd=%s cargo %s\n' "$(date '+%F %T')" "$$" "$PWD" "$sub" > "$D/$i.owner"
      [ $said = 1 ] && echo "cargo-limit：取得 build 名額 $i（等了 $(( $(date +%s) - start )) 秒）" >&2
      export CARGO_LIMIT_HELD=$i
      if [ -z "${RUSTC_WRAPPER+set}" ]; then   # 已設（含設為空字串＝停用 sccache）就不動
        scc=${SCCACHE_BIN:-$HOME/.local/bin/sccache}
        if [ -f "$scc" ] && [ -x "$scc" ]; then
          export RUSTC_WRAPPER=$scc SCCACHE_DIR=${SCCACHE_DIR:-$HOME/.cache/sccache} SCCACHE_CACHE_SIZE=${SCCACHE_CACHE_SIZE:-30G}
        fi
      fi
      # 不 exec：cargo 以子程序執行且不繼承名額鎖 fd（9>&-），由本程序持鎖到 cargo 結束。
      # 起因 2026-12-08：exec 時 fd 9 傳給 cargo 的所有子孫，cargo test 啟動的 `ommd --interactive` 變孤兒後持有鎖數小時，兩個名額全被佔住、所有編譯排隊。
      # stdin 明確導回（0<&0）：非互動 shell 背景執行預設把 stdin 接到 /dev/null。
      "$REAL" "$@" 9>&- 0<&0 &
      cpid=$!
      trap 'kill -TERM "$cpid" 2>/dev/null' TERM HUP
      trap 'kill -INT "$cpid" 2>/dev/null' INT
      rc=0
      while kill -0 "$cpid" 2>/dev/null; do wait "$cpid"; rc=$?; done
      wait "$cpid" 2>/dev/null; r=$?; [ "$r" != 127 ] && rc=$r
      exit "$rc"
    fi
    exec 9>&-
  done
  if [ $said = 0 ]; then
    echo "cargo-limit：同時 Rust 編譯已達上限 $N，排隊等待名額（佔用者：$(cat "$D"/*.owner 2>/dev/null | tr '\n' ';')）" >&2
    said=1
  fi
  sleep 3
done
