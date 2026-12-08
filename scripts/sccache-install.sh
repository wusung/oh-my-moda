#!/usr/bin/env bash
# 安裝固定版本的 sccache（mozilla/sccache 官方 release x86_64-unknown-linux-musl 靜態檔）供 cargo-limit.sh 設為 RUSTC_WRAPPER。
# 決定：使用者 2026-12-08「sccache 跟清理 worktree 也做」（降低 borealis 本機編譯負載）；安裝由 coordinator 執行。
# 用法：bash scripts/sccache-install.sh [目錄]   目錄預設 ~/.local/bin；裝成 <目錄>/sccache（測試可指向暫存目錄）。
#   封包 sha256 與執行檔 sha256 寫死（2026-12-08 由 GitHub release 的 .sha256 檔與 API digest 核對）；已存在且執行檔 sha256 相符就略過。
#   SCCACHE_INSTALL_URL 只供離線測試覆寫下載來源（sha256 仍為寫死值，不符即 FAIL）。
# 最後一行：SCCACHE OK <版本> <路徑> | SCCACHE FAIL <原因>；exit 0／1
set -u
VER=0.21.0
URL=${SCCACHE_INSTALL_URL:-https://github.com/mozilla/sccache/releases/download/v$VER/sccache-v$VER-x86_64-unknown-linux-musl.tar.gz}
ASHA=178e37c0b0d48f8f95f72b6ea9e1f2c1327be93822dc98de36d25c851dc65c80   # 封包
BSHA=0d9adcd5f95857aa5a4e04bd9db0d22e95c9f0c395f34f9a85d40e7e233c0889   # 解出的 sccache 執行檔
INNER=sccache-v$VER-x86_64-unknown-linux-musl/sccache
fail() { echo "SCCACHE FAIL $*"; exit 1; }
ok_sha() { [ -f "$1" ] && echo "$2  $1" | sha256sum -c --quiet - >/dev/null 2>&1; }
[ "$(uname -s)-$(uname -m)" = Linux-x86_64 ] || fail "只支援 Linux x86_64（目前 $(uname -s)-$(uname -m)）"
dir=${1:-${HOME:?}/.local/bin}
dest=$dir/sccache
if ok_sha "$dest" "$BSHA"; then echo "已安裝且 sha256 相符，略過"; echo "SCCACHE OK $VER $dest"; exit 0; fi
[ -e "$dest" ] && [ ! -f "$dest" ] && fail "$dest 存在但不是一般檔案，不覆寫"
mkdir -p "$dir" || fail "無法建立目錄 $dir"
tmp=$(mktemp -d) || fail "mktemp 失敗"; trap 'rm -rf "$tmp"' EXIT
curl -sSfL --retry 3 -o "$tmp/pkg" "$URL" || fail "下載失敗 $URL"
ok_sha "$tmp/pkg" "$ASHA" || fail "封包 sha256 不符 $URL"
mkdir "$tmp/x" && tar -xzf "$tmp/pkg" -C "$tmp/x" "$INNER" 2>/dev/null || fail "解壓失敗（封包內沒有 $INNER）"
ok_sha "$tmp/x/$INNER" "$BSHA" || fail "執行檔 sha256 不符"
chmod 0755 "$tmp/x/$INNER"
"$tmp/x/$INNER" --version 2>/dev/null | grep -qx "sccache $VER" || fail "執行檔 --version 不是 sccache $VER"
# 先放到同目錄暫存檔再 mv：取代既有檔是原子的，執行中的 sccache 不受影響
cp "$tmp/x/$INNER" "$dir/.sccache.tmp.$$" && mv -f "$dir/.sccache.tmp.$$" "$dest" || { rm -f "$dir/.sccache.tmp.$$"; fail "寫入 $dest 失敗"; }
ok_sha "$dest" "$BSHA" || fail "安裝後 sha256 不符 $dest"
echo "SCCACHE OK $VER $dest"
