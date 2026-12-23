#!/usr/bin/env bash
# 驗收腳本 SA-121（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-121-plugin-install-json-status.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# Isolate HOME to sandbox to avoid touching user's actual ~/.claude
export HOME="$SB"
mkdir -p "$HOME/.claude"

# 需要 jq 解析 --json 輸出
if ! command -v jq >/dev/null 2>&1; then
    skip all "jq 未安裝，無法驗證 JSON 類型"; exit 0
fi

# stdout 與 stderr 分開：JSON 只比對 stdout（stderr 可以有警告）；stdout 必須剛好是一個 JSON，混入其他文字就 FAIL
ERR="$SB/stderr.txt"
js() { jq -se "length == 1 and (.[0] | ($1))" <<<"$out" >/dev/null 2>&1; }

# 建立測試外掛（SKILL.md frontmatter 含 install 欄位，即 REQ-121 的外掛安裝命令）
make_plugin() {
    local name="$1"; local install_cmd="$2"; local dir="$SB/plugins/$name"
    mkdir -p "$dir"
    if [ -n "$install_cmd" ]; then
        printf -- '---\nname: %s\ndescription: sa121 test plugin\ninstall: "%s"\n---\nbody\n' "$name" "$install_cmd" > "$dir/SKILL.md"
    else
        printf -- '---\nname: %s\ndescription: sa121 test plugin\n---\nbody\n' "$name" > "$dir/SKILL.md"
    fi
    echo "$dir"
}

# AC-121-01：install 命令向 stderr 寫入內容 → commandPrinted == true
make_plugin stderr-plugin 'echo install-noise >&2'
out=$(timeout 60 "$BIN" plugin install "$SB/plugins/stderr-plugin" --json 2>"$ERR"); rc=$?
if [[ $rc -ne 0 ]]; then ng 1 "plugin install --json 退出碼非零：$rc"; echo "$out"; tail -5 "$ERR"
elif ! js '.commandPrinted == true and .commandFailed == false'; then
    ng 1 "commandPrinted 應為 true、commandFailed 應為 false：$out"
else ok 1 "install 命令寫入 stderr：commandPrinted=true"; fi

# AC-121-02：install 命令無 stderr 輸出 → commandPrinted == false
make_plugin silent-plugin 'exit 0'
out=$(timeout 60 "$BIN" plugin install "$SB/plugins/silent-plugin" --json 2>"$ERR"); rc=$?
if [[ $rc -ne 0 ]]; then ng 2 "plugin install --json 退出碼非零：$rc"; echo "$out"; tail -5 "$ERR"
elif ! js '.commandPrinted == false and .commandFailed == false'; then
    ng 2 "commandPrinted 應為 false：$out"
else ok 2 "install 命令無 stderr：commandPrinted=false"; fi

# AC-121-03：install 命令 exit 1 → commandFailed == true；正常結束 → false
make_plugin fail-plugin 'exit 1'
out=$(timeout 60 "$BIN" plugin install "$SB/plugins/fail-plugin" --json 2>"$ERR"); rc=$?
if [[ $rc -ne 0 ]]; then ng 3 "plugin install --json 退出碼非零：$rc"; echo "$out"; tail -5 "$ERR"
elif ! js '.commandFailed == true'; then
    ng 3 "exit 1 時 commandFailed 應為 true：$out"
else ok 3 "install 命令 exit 1：commandFailed=true"; fi

# AC-121-04：install 命令 sleep 超過逾時上限被終止 → commandFailed == true
make_plugin slow-plugin 'sleep 60'
out=$(timeout 90 "$BIN" plugin install "$SB/plugins/slow-plugin" --json 2>"$ERR"); rc=$?
if [[ $rc -ne 0 ]]; then ng 4 "plugin install --json 退出碼非零：$rc"; echo "$out"; tail -5 "$ERR"
elif ! js '.commandFailed == true'; then
    ng 4 "逾時 kill 時 commandFailed 應為 true：$out"
else ok 4 "install 命令逾時被終止：commandFailed=true"; fi

# AC-121-05：無 install 命令的外掛 → 兩欄皆 false，不報錯
make_plugin plain-plugin ''
out=$(timeout 60 "$BIN" plugin install "$SB/plugins/plain-plugin" --json 2>"$ERR"); rc=$?
if [[ $rc -ne 0 ]]; then ng 5 "無 install 命令不得報錯：$rc"; echo "$out"; tail -5 "$ERR"
elif ! js '.commandPrinted == false and .commandFailed == false'; then
    ng 5 "無 install 命令時兩欄應皆為 false：$out"
else ok 5 "無 install 命令：兩欄皆 false"; fi

# AC-121-06：jq 解析 --json 取兩欄，型別為 boolean
make_plugin bool-plugin 'echo x >&2; exit 0'
out=$(timeout 60 "$BIN" plugin install "$SB/plugins/bool-plugin" --json 2>"$ERR"); rc=$?
if [[ $rc -ne 0 ]]; then ng 6 "plugin install --json 退出碼非零：$rc"; echo "$out"; tail -5 "$ERR"
elif ! js '(.commandPrinted | type) == "boolean" and (.commandFailed | type) == "boolean"'; then
    ng 6 "兩欄型別必須為 boolean：$out"
else ok 6 "commandPrinted/commandFailed 均為 JSON boolean"; fi

exit $fail
