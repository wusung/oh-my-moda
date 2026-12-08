#!/usr/bin/env bash
# cargo 包裝：同時進行的 Rust 編譯最多 CARGO_LIMIT 個（預設 2；使用者 2026-12-08「限制 rust build 只能 2 個」）。
# 安裝：ln -sf <repo>/scripts/cargo-limit.sh ~/.local/bin/cargo（~/.local/bin 在 PATH 中排在 ~/.cargo/bin 前）。
# 名額＝~/.local/state/oh-my-moda/cargo-slots/<n>.lock 的 flock；拿到名額後 exec 真正的 cargo，fd 繼承，cargo 結束即釋放（程序被殺也會釋放）。
# 只限會編譯的子命令；其他（metadata、fmt、--version…）直接放行。巢狀呼叫（測試或 build script 內再跑 cargo）以 CARGO_LIMIT_HELD 放行，避免死結。
# 觸發事件：無（同步鎖，不是監看）；等待時每 3 秒重試一次名額（flock 無法同時等多個檔）。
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
      exec "$REAL" "$@"
    fi
    exec 9>&-
  done
  if [ $said = 0 ]; then
    echo "cargo-limit：同時 Rust 編譯已達上限 $N，排隊等待名額（佔用者：$(cat "$D"/*.owner 2>/dev/null | tr '\n' ';')）" >&2
    said=1
  fi
  sleep 3
done
