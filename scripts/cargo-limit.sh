#!/usr/bin/env bash
# cargo 包裝：同時進行的 Rust 編譯最多 CARGO_LIMIT 個（預設 2；使用者 2026-12-08「限制 rust build 只能 2 個」）。
# 安裝：ln -sf <repo>/scripts/cargo-limit.sh ~/.local/bin/cargo（~/.local/bin 在 PATH 中排在 ~/.cargo/bin 前）。
# 名額＝~/.local/state/oh-my-moda/cargo-slots/<n>.lock 的 flock；拿到名額後以子程序執行真正的 cargo（鎖 fd 不傳給 cargo 與其子孫），本程序持鎖到 cargo 結束。
#   2026-12-08 起因：舊版 exec cargo，fd 9 傳給所有子孫，cargo test 留下的孤兒 `ommd --interactive` 持鎖數小時，兩個名額全被佔住。
#   訊號：Ctrl-C（INT／QUIT）送到整個 process group，cargo 自己收得到，不轉送（轉送會收兩次）；TERM／HUP 轉送給 cargo；
#   本程序被 SIGKILL 時 cargo 經 setpriv --pdeathsig KILL 一起結束（名額不會在 cargo 仍執行時被別人拿走；rustc 等孫程序跑完當次編譯即結束）。
# 只限會編譯的子命令；其他（metadata、fmt、--version…）直接放行。巢狀呼叫（測試或 build script 內再跑 cargo）以 CARGO_LIMIT_HELD 放行，避免死結。
# 觸發事件：無（同步鎖，不是監看）；等待時每 3 秒重試一次名額（flock 無法同時等多個檔）。
# sccache（使用者 2026-12-08「sccache 也做」）：拿到名額後，RUSTC_WRAPPER 未設、OMMD_NO_SCCACHE 未設且 ${SCCACHE_BIN:-~/.local/bin/sccache} 可執行時：
#   export RUSTC_WRAPPER＝該檔、SCCACHE_DIR（預設 ~/.cache/sccache）、SCCACHE_CACHE_SIZE（預設 30G）、SCCACHE_SERVER_UDS（預設 $XDG_RUNTIME_DIR/sccache.sock，
#   不開 TCP）、SCCACHE_IDLE_TIMEOUT（預設 1800 秒）；並先以 env -i 乾淨環境 `sccache --start-server`（伺服器常駐，不繼承 agent 環境與名額鎖；已在跑時啟動失敗即忽略）。
#   RUSTC_WRAPPER 已設（含 `RUSTC_WRAPPER=` 空字串停用）一律不覆寫；沒有 sccache 時行為不變；巢狀呼叫沿用外層環境。
#   信任邊界：出版／部署建置不用 agent 共用的快取：deploy-ommd.sh 設 OMMD_NO_SCCACHE=1；cwd 在 oh-my-moda-wt/{batch-*,release-v*,hotfix-v*} 下也自動停用。
#   debug incremental 下工作區 crate 不進快取（依賴 crate 會），不關 incremental。安裝：scripts/sccache-install.sh。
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
      # 出版／批次 worktree（release.sh、hotfix、batch-*）內的建置一律不用共用快取（OMMD_NO_SCCACHE 之外的第二道，不靠呼叫端記得設）
      case "$PWD/" in */oh-my-moda-wt/batch-*/*|*/oh-my-moda-wt/release-v*/*|*/oh-my-moda-wt/hotfix-v*/*) export OMMD_NO_SCCACHE=1 ;; esac
      if [ -z "${RUSTC_WRAPPER+set}" ] && [ -z "${OMMD_NO_SCCACHE:-}" ]; then   # RUSTC_WRAPPER 已設（含空字串＝停用）或出版建置就不動
        scc=${SCCACHE_BIN:-$HOME/.local/bin/sccache}
        if [ -f "$scc" ] && [ -x "$scc" ]; then
          export RUSTC_WRAPPER=$scc SCCACHE_DIR=${SCCACHE_DIR:-$HOME/.cache/sccache} SCCACHE_CACHE_SIZE=${SCCACHE_CACHE_SIZE:-30G} \
                 SCCACHE_SERVER_UDS=${SCCACHE_SERVER_UDS:-${XDG_RUNTIME_DIR:-/run/user/$(id -u)}/sccache.sock} SCCACHE_IDLE_TIMEOUT=${SCCACHE_IDLE_TIMEOUT:-1800}
          # 乾淨環境先啟動伺服器（否則由第一個 rustc 呼叫自動啟動，伺服器會繼承該 agent 的整份環境）；已在跑 → Address in use，忽略
          env -i HOME="$HOME" PATH="$PATH" ${TMPDIR:+TMPDIR="$TMPDIR"} SCCACHE_DIR="$SCCACHE_DIR" SCCACHE_CACHE_SIZE="$SCCACHE_CACHE_SIZE" \
              SCCACHE_SERVER_UDS="$SCCACHE_SERVER_UDS" SCCACHE_IDLE_TIMEOUT="$SCCACHE_IDLE_TIMEOUT" "$scc" --start-server </dev/null >/dev/null 2>&1 9>&-
        fi
      fi
      # cargo 以子程序執行：9>&- 不傳鎖 fd；0<&0 讓 stdin 照舊（非互動 shell 背景執行預設接 /dev/null）；
      # 子 shell 先 trap - INT QUIT 再 exec：非互動 shell 的背景工作預設忽略 INT／QUIT，不還原 Ctrl-C 會停不掉 cargo。
      PD=(); command -v setpriv >/dev/null 2>&1 && PD=(setpriv --pdeathsig KILL)
      ( trap - INT QUIT; exec "${PD[@]}" "$REAL" "$@" ) 9>&- 0<&0 &
      cpid=$!
      trap 'kill -TERM "$cpid" 2>/dev/null' TERM HUP
      trap ':' INT QUIT   # 只讓 wait 返回；cargo 自己收到同一個 Ctrl-C
      while :; do wait "$cpid"; rc=$?; kill -0 "$cpid" 2>/dev/null || break; done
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
