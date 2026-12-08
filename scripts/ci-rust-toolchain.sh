#!/usr/bin/env bash
# CI 用：確認 runner 主機的 rustup 工具鏈可信並裝好 oh-my-moda/rust-toolchain.toml 指定的版本與元件。
# 不自動下載安裝 rustup（安全審查 S4）：沒有 rustup 就 FAIL，請在 runner 主機以 runner 帳號手動安裝。
# 檢查（S5）：$HOME/.cargo/bin 的 cargo、rustc 必須是 rustup proxy（與 rustup 指向同一個檔案），
#   且 rustup which cargo 落在 rustup 管理的 toolchains 目錄。設了 GITHUB_PATH 時把 $HOME/.cargo/bin 加進 PATH。
# 用法：bash scripts/ci-rust-toolchain.sh        最後一行：TOOLCHAIN OK <rustc 版本> | TOOLCHAIN FAIL <原因>
set -uo pipefail
fail() { echo "TOOLCHAIN FAIL $1"; exit 1; }
[ -n "${HOME:-}" ] || fail "沒有 HOME"; cb=$HOME/.cargo/bin
[ -x "$cb/rustup" ] || fail "沒有 $cb/rustup：請在 runner 主機以 runner 帳號安裝 rustup（CI 不自動下載安裝）"
ru=$(readlink -f "$cb/rustup")
for p in cargo rustc; do
  [ -e "$cb/$p" ] || fail "沒有 $cb/$p"
  [ "$(readlink -f "$cb/$p")" = "$ru" ] || [ "$(stat -L -c %d:%i "$cb/$p")" = "$(stat -L -c %d:%i "$cb/rustup")" ] \
    || fail "$cb/$p 不是 rustup proxy（與 rustup 不是同一個檔案）"
done
export PATH=$cb:$PATH
"$cb/rustup" --version >/dev/null 2>&1 || fail "rustup --version 失敗"
cd "$(dirname "$0")/../oh-my-moda" || fail "找不到 oh-my-moda/"
[ -f rust-toolchain.toml ] || fail "找不到 oh-my-moda/rust-toolchain.toml"
out=$(rustup toolchain install 2>&1) || fail "rustup toolchain install 失敗：$(tail -2 <<<"$out" | tr '\n' ' ')"
rh=$(rustup show home 2>/dev/null) || fail "rustup show home 失敗"
w=$(rustup which cargo 2>/dev/null) || fail "rustup which cargo 失敗"
case "$w" in "$rh"/toolchains/*) ;; *) fail "cargo 不在 rustup toolchains 目錄（$w）" ;; esac
cargo fmt --version >/dev/null 2>&1 && cargo clippy --version >/dev/null 2>&1 || fail "rustfmt／clippy 元件未安裝"
[ -n "${GITHUB_PATH:-}" ] && echo "$cb" >> "$GITHUB_PATH"
echo "TOOLCHAIN OK $(rustc --version)"
