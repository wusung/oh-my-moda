#!/usr/bin/env bash
# CI 用：安裝固定版本的 jq／shellcheck／gitleaks／cargo-audit／cargo-deny 官方 release 靜態檔（不用 sudo、不重用 PATH 上的同名工具）。
# 用法：bash scripts/ci-install-tools.sh <tool…>   tool：jq shellcheck gitleaks cargo-audit cargo-deny sccache（sccache 供 borealis 本機，scripts/sccache-install.sh 呼叫）
#   安裝到持久目錄 ${CI_TOOLS_DIR:-$HOME/.cache/ommd-ci/tools}/<tool>-<版本>/<tool>；已存在時重驗執行檔 sha256（不符就重新下載）。
#   下載檔驗證封包 sha256，解出的執行檔再驗執行檔 sha256；有設 vchk 的工具另驗 `--version` 輸出含該字串。curl 只允許 https（含轉址）、限制檔案大小。設了 GITHUB_PATH 時把各工具目錄寫進去（排在 PATH 最前）。
# 最後一行：TOOLS OK <tool=路徑…> | TOOLS FAIL <原因>
set -euo pipefail
[ $# -gt 0 ] || { echo "TOOLS FAIL 用法：ci-install-tools.sh <jq|shellcheck|gitleaks…>"; exit 1; }
if [ -n "${CI_TOOLS_DIR:-}" ]; then base=$CI_TOOLS_DIR
elif [ -n "${HOME:-}" ]; then base=$HOME/.cache/ommd-ci/tools
else echo "TOOLS FAIL 沒有 CI_TOOLS_DIR 也沒有 HOME，不知道裝到哪裡"; exit 1; fi
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
fail() { echo "TOOLS FAIL $1"; exit 1; }
ok_sha() { [ -f "$1" ] && echo "$2  $1" | sha256sum -c --quiet - >/dev/null 2>&1; }
res=""
for t in "$@"; do
  # 工具 版本 下載網址 封包 sha256 執行檔 sha256 封包內路徑（空＝封包本身就是執行檔）；vchk＝`--version` 須含的字串（空＝不檢查）
  vchk=""
  case "$t" in
    jq) ver=1.7.1; url=https://github.com/jqlang/jq/releases/download/jq-1.7.1/jq-linux-amd64
        asha=5942c9b0934e510ee61eb3e30273f1b3fe2590df93933a93d7c58b81d19c8ff5; bsha=$asha; inner="" ;;
    shellcheck) ver=0.11.0; url=https://github.com/koalaman/shellcheck/releases/download/v0.11.0/shellcheck-v0.11.0.linux.x86_64.tar.xz
        asha=8c3be12b05d5c177a04c29e3c78ce89ac86f1595681cab149b65b97c4e227198; bsha=4da528ddb3a4d1b7b24a59d4e16eb2f5fd960f4bd9a3708a15baddbdf1d5a55b
        inner=shellcheck-v0.11.0/shellcheck ;;
    gitleaks) ver=8.30.1; url=https://github.com/gitleaks/gitleaks/releases/download/v8.30.1/gitleaks_8.30.1_linux_x64.tar.gz
        asha=551f6fc83ea457d62a0d98237cbad105af8d557003051f41f3e7ca7b3f2470eb; bsha=88f91962aa2f93ac6ab281d553b9e125f5197bbbce38f9f2437f7299c32e5509
        inner=gitleaks ;;
    cargo-audit) ver=0.23.0; url=https://github.com/rustsec/rustsec/releases/download/cargo-audit/v0.23.0/cargo-audit-x86_64-unknown-linux-musl-v0.23.0.tgz
        asha=4f01c74ed84b2dffd0b1d37012a62cdf2a92c96e25bdf8eec7fcc0d4d3eb7811; bsha=ae133cc7bdfc6d61d1f9d000da3259423f1a232e6275e9ade45b4b4c67207b64
        inner=cargo-audit-x86_64-unknown-linux-musl-v0.23.0/cargo-audit ;;
    cargo-deny) ver=0.22.3; url=https://github.com/EmbarkStudios/cargo-deny/releases/download/0.22.3/cargo-deny-0.22.3-x86_64-unknown-linux-musl.tar.gz
        asha=f035cdae94653ba549241b4ef9e442b35649e9f7f5c1ee462381571763a9ff8c; bsha=5e7b8eeebfd444dad8e949ca7ba2148091fd56e5a7e6464dc59c76a2225f81ad
        inner=cargo-deny-0.22.3-x86_64-unknown-linux-musl/cargo-deny ;;
    sccache) ver=0.21.0; url=https://github.com/mozilla/sccache/releases/download/v0.21.0/sccache-v0.21.0-x86_64-unknown-linux-musl.tar.gz
        asha=178e37c0b0d48f8f95f72b6ea9e1f2c1327be93822dc98de36d25c851dc65c80; bsha=0d9adcd5f95857aa5a4e04bd9db0d22e95c9f0c395f34f9a85d40e7e233c0889
        inner=sccache-v0.21.0-x86_64-unknown-linux-musl/sccache; vchk="sccache 0.21.0" ;;   # 2026-12-08 核對 release .sha256 檔與 API digest
    *) fail "不支援的工具 $t" ;;
  esac
  d=$base/$t-$ver; b=$d/$t
  if ! ok_sha "$b" "$bsha"; then
    curl -sSfL --proto =https --proto-redir =https --max-filesize 209715200 --retry 3 -o "$tmp/pkg" "$url" || fail "下載失敗 $url"
    ok_sha "$tmp/pkg" "$asha" || fail "封包 sha256 不符 $url"
    if [ -z "$inner" ]; then cp "$tmp/pkg" "$tmp/$t"
    else mkdir -p "$tmp/x" && tar -xf "$tmp/pkg" -C "$tmp/x" "$inner" || fail "解壓 $t 失敗"; mv "$tmp/x/$inner" "$tmp/$t"; rm -rf "$tmp/x"; fi
    ok_sha "$tmp/$t" "$bsha" || fail "$t 執行檔 sha256 不符"
    if [ -n "$vchk" ]; then chmod 0755 "$tmp/$t"; "$tmp/$t" --version 2>/dev/null | grep -qF -- "$vchk" || fail "$t --version 不含「$vchk」"; fi
    mkdir -p "$d"; install -m 0755 "$tmp/$t" "$b.new" && mv -f "$b.new" "$b"
    ok_sha "$b" "$bsha" || fail "$t 安裝後 sha256 不符"
  fi
  [ -n "${GITHUB_PATH:-}" ] && echo "$d" >> "$GITHUB_PATH"
  res+="$t=$b "
done
echo "TOOLS OK ${res% }"
