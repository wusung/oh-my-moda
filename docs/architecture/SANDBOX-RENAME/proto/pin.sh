#!/bin/bash
# 只保護檔案、沒有固定上層目錄時，沙箱能否搬走上層目錄後重建。用法：bash pin.sh <repo 外的拋棄式目錄>
set -u; R=$(mktemp -d "$1/pin-XXXX"); trap 'rm -rf "$R"' EXIT
C=(--ro-bind /usr /usr --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 --dev /dev --proc /proc --unshare-user --disable-userns)
for pin in 無 有; do
  rm -rf "$R/p"; mkdir -p "$R/p/.claude"; echo OLD > "$R/p/.claude/settings.json"
  P=(); [ $pin = 有 ] && P=(--bind "$R/p/.claude" /p/.claude)
  bwrap "${C[@]}" --bind "$R/p" /p "${P[@]}" --ro-bind "$R/p/.claude/settings.json" /p/.claude/settings.json -- \
    sh -c 'mv /p/.claude /p/moved && mkdir /p/.claude && echo PWN > /p/.claude/settings.json' 2>/dev/null
  echo "上層固定掛載：$pin → 主機上的設定檔：$(cat "$R/p/.claude/settings.json" 2>/dev/null)"
done
