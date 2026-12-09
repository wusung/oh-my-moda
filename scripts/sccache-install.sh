#!/usr/bin/env bash
# 安裝固定版本的 sccache 供 cargo-limit.sh 設為 RUSTC_WRAPPER（使用者 2026-12-08「sccache 跟清理 worktree 也做」；安裝由 coordinator 執行）。
# 薄包裝：版本、下載網址、封包／執行檔 sha256、--version 檢查都在 scripts/ci-install-tools.sh 的 `sccache)` 項（單一正本）；
#   這裡只把驗證過的執行檔放到 <目錄>/sccache。已存在且內容相同就略過；不同就原子取代（同目錄暫存檔＋mv）。
# 用法：bash scripts/sccache-install.sh [目錄]   目錄預設 ~/.local/bin（測試可指向暫存目錄）
#   下載快取：${CI_TOOLS_DIR:-~/.cache/ommd-ci/tools}/sccache-<版本>/sccache
# 最後一行：SCCACHE OK <版本> <路徑> | SCCACHE FAIL <原因>；exit 0／1
set -u
fail() { echo "SCCACHE FAIL $*"; exit 1; }
[ "$(uname -s)-$(uname -m)" = Linux-x86_64 ] || fail "只支援 Linux x86_64（目前 $(uname -s)-$(uname -m)）"
dir=${1:-${HOME:?}/.local/bin}; dest=$dir/sccache
out=$(GITHUB_PATH='' bash "$(dirname "$0")/ci-install-tools.sh" sccache 2>&1 | tail -1)
case "$out" in "TOOLS OK sccache="*) src=${out#TOOLS OK sccache=} ;; *) fail "ci-install-tools.sh：$out" ;; esac
ver=$(basename "$(dirname "$src")"); ver=${ver#sccache-}
if [ -f "$dest" ] && cmp -s "$src" "$dest"; then echo "已安裝且內容相同，略過"; echo "SCCACHE OK $ver $dest"; exit 0; fi
[ -e "$dest" ] && [ ! -f "$dest" ] && fail "$dest 存在但不是一般檔案，不覆寫"
mkdir -p "$dir" || fail "無法建立目錄 $dir"
install -m 0755 "$src" "$dir/.sccache.tmp.$$" && mv -f "$dir/.sccache.tmp.$$" "$dest" || { rm -f "$dir/.sccache.tmp.$$"; fail "寫入 $dest 失敗"; }
cmp -s "$src" "$dest" || fail "安裝後內容不符 $dest"
echo "SCCACHE OK $ver $dest"
