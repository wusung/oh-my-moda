#!/usr/bin/env bash
# 驗收腳本 SA-153（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-153-permission-model.md）。用法：bash <本檔> <沙盒> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 AC-153-01：--print 無旗標 => deny；--permission-prompts auto => allow
out=$(timeout 30 "$BIN" --print "echo test" </dev/null 2>&1 | head -100)
if grep -q "tool calls denied by default" <<<"$out"; then
    ok 1 "--print 無旗標應該被拒絕"
else
    ng 1 "--print 無旗標應該被拒絕" ; echo "$out" | head -20
fi

out=$(timeout 30 "$BIN" --print "echo test" --permission-prompts auto </dev/null 2>&1 | head -100)
if grep -q "Permission auto-approved" <<<"$out" && grep -q "test" <<<"$out"; then
    ok 1 "--print --permission-prompts auto 應該允許執行"
else
    ng 1 "--print --permission-prompts auto 應該允許執行" ; echo "$out" | head -20
fi

# 2 AC-153-02：settings.json 含 deny Bash(git stash) => git stash 不執行
SETTINGS_DIR=$(mktemp -d)
cat > "$SETTINGS_DIR/settings.json" <<'EOF'
{
    "permissions": {
        "deny": ["Bash(git stash)"]
    }
}
EOF
out=$(OMD_SETTINGS_FILE="$SETTINGS_DIR/settings.json" timeout 30 "$BIN" --print "請用 Bash 工具執行：git stash" </dev/null 2>&1 | head -100)
if grep -q "tool calls denied by default" <<<"$out" && ! grep -q "Saved state" <<<"$out"; then
    ok 2 "settings 含 deny Bash(git stash) 應該阻擋 git stash"
else
    ng 2 "settings 含 deny Bash(git stash) 應該阻擋 git stash" ; echo "$out" | head -20
fi
rm -rf "$SETTINGS_DIR"

# 3 AC-153-03：矩陣測試（Manual×deny Bash）
out=$(timeout 30 "$BIN" --print "echo test" </dev/null 2>&1 | head -100)
if grep -q "tool calls denied by default" <<<"$out"; then
    ok 3 "Manual×deny Bash 應該被拒"
else
    ng 3 "Manual×deny Bash 應該被拒" ; echo "$out" | head -20
fi

# 4 AC-153-04：settings.json 語法損毀 => 拒絕
SETTINGS_DIR=$(mktemp -d)
cat > "$SETTINGS_DIR/settings.json" <<'EOF'
{
    "permissions": {
        "deny": ["Bash"
    ]
}
EOF
out=$(OMD_SETTINGS_FILE="$SETTINGS_DIR/settings.json" timeout 30 "$BIN" --print "echo test" </dev/null 2>&1 | head -100)
if grep -q "tool calls denied by default" <<<"$out" && (grep -q "設定檔" <<<"$out" || grep -q "錯誤" <<<"$out"); then
    ok 4 "settings 語法損毀應該導致拒絕"
else
    ng 4 "settings 語法損毀應該導致拒絕" ; echo "$out" | head -20
fi
rm -rf "$SETTINGS_DIR"

# 5 AC-153-05：permissions.deny 型別錯誤 => 拒絕，其他區域正常
SETTINGS_DIR=$(mktemp -d)
cat > "$SETTINGS_DIR/settings.json" <<'EOF'
{
    "permissions": {
        "deny": "not an array"
    },
    "model": "test"
}
EOF
out=$(OMD_SETTINGS_FILE="$SETTINGS_DIR/settings.json" timeout 30 "$BIN" --print "echo test" </dev/null 2>&1 | head -100)
if grep -q "tool calls denied by default" <<<"$out" && grep -q "permissions 區段" <<<"$out"; then
    ok 5 "permissions.deny 型別錯誤應該導致拒絕且其他區段生效"
else
    ng 5 "permissions.deny 型別錯誤應該導致拒絕且其他區段生效" ; echo "$out" | head -20
fi
rm -rf "$SETTINGS_DIR"

# 6 AC-153-06：--permission-prompts deny => 拒絕；user 且 stdin 非 TTY => 錯誤不阻塞
out=$(timeout 30 "$BIN" --print "echo test" --permission-prompts deny </dev/null 2>&1 | head -100)
if grep -q "tool calls denied by default" <<<"$out"; then
    ok 6 "--permission-prompts deny 應該拒絕"
else
    ng 6 "--permission-prompts deny 應該拒絕" ; echo "$out" | head -20
fi
# user with non-TTY
out=$(timeout 30 "$BIN" --print "echo test" --permission-prompts user </dev/null 2>&1 | head -100)
if grep -q "非互動模式無法詢問" <<<"$out" || grep -q "fail-fast" <<<"$out" || grep -q "拒絕" <<<"$out"; then
    ok 6 "--permission-prompts user 非互動應該錯誤不阻塞"
else
    ng 6 "--permission-prompts user 非互動應該錯誤不阻塞" ; echo "$out" | head -20
fi

# 7 AC-153-07：Bash bare deny => 拒絕；Bash(git *) deny => git status 被拒，ls 放行
# Bare deny
SETTINGS_DIR=$(mktemp -d)
cat > "$SETTINGS_DIR/settings.json" <<'EOF'
{
    "permissions": {
        "deny": ["Bash"]
    }
}
EOF
out=$(OMD_SETTINGS_FILE="$SETTINGS_DIR/settings.json" timeout 30 "$BIN" --print "ls" </dev/null 2>&1 | head -100)
if grep -q "tool calls denied by default" <<<"$out"; then
    ok 7 "Bash bare deny 應該拒絕 ls"
else
    ng 7 "Bash bare deny 應該拒絕 ls" ; echo "$out" | head -20
fi
# Bash(git *) deny
cat > "$SETTINGS_DIR/settings.json" <<'EOF'
{
    "permissions": {
        "deny": ["Bash(git *)"]
    }
}
EOF
out=$(OMD_SETTINGS_FILE="$SETTINGS_DIR/settings.json" timeout 30 "$BIN" --print "git status" </dev/null 2>&1 | head -100)
if grep -q "tool calls denied by default" <<<"$out"; then
    ok 7 "Bash(git *) deny 應該拒絕 git status"
else
    ng 7 "Bash(git *) deny 應該拒絕 git status" ; echo "$out" | head -20
fi
# D-067：ls 目標改為沙盒 cwd 內自建目錄（原為 /tmp）。本條驗的是 Bash(git *) deny 不擋非 git 指令，不是讀 cwd 外。
mkdir -p "$SB/sa153-ls" && : > "$SB/sa153-ls/f1"
out=$(OMD_SETTINGS_FILE="$SETTINGS_DIR/settings.json" timeout 30 "$BIN" --print "ls sa153-ls" </dev/null 2>&1 | head -100)
if ! grep -q "tool calls denied by default" <<<"$out"; then
    ok 7 "Bash(git *) deny 不應該阻擋 ls sa153-ls"
else
    ng 7 "Bash(git *) deny 不應該阻擋 ls sa153-ls" ; echo "$out" | head -20
fi
rm -rf "$SETTINGS_DIR"

# 8 AC-153-08：ask 規則命中：互動模式提示；--print 模式拒絕
skip 8 "ask 規則測試需互動，略過"

# 9 AC-153-09：allow 規則命中且無 deny/ask => 放行
SETTINGS_DIR=$(mktemp -d)
cat > "$SETTINGS_DIR/settings.json" <<'EOF'
{
    "permissions": {
        "allow": ["Bash"]
    }
}
EOF
out=$(OMD_SETTINGS_FILE="$SETTINGS_DIR/settings.json" timeout 30 "$BIN" --print "請用 Bash 工具執行：echo hello" </dev/null 2>&1 | head -100)
if grep -q "hello" <<<"$out" && ! grep -q "tool calls denied by default" <<<"$out"; then
    ok 9 "allow 規則應該放行 Bash"
else
    ng 9 "allow 規則應該放行 Bash" ; echo "$out" | head -20
fi
rm -rf "$SETTINGS_DIR"

# 10 AC-153-10：deny 規則命中訊息格式包含規則原文與「denied by settings」
SETTINGS_DIR=$(mktemp -d)
cat > "$SETTINGS_DIR/settings.json" <<'EOF'
{
    "permissions": {
        "deny": ["Bash(echo test)"]
    }
}
EOF
out=$(OMD_SETTINGS_FILE="$SETTINGS_DIR/settings.json" timeout 30 "$BIN" --print "請用 Bash 工具執行：echo test" </dev/null 2>&1 | head -100)
if grep -q "Bash(echo test)" <<<"$out" && grep -q "denied by settings" <<<"$out"; then
    ok 10 "deny 訊息應包含規則原文與 denied by settings"
else
    ng 10 "deny 訊息應包含規則原文與 denied by settings" ; echo "$out" | head -20
fi
rm -rf "$SETTINGS_DIR"

# 11 AC-153-11：文件檢查：--help、README 權限章節明示預設 deny、auto opt-in
# Check --help
out=$("$BIN" --help 2>&1)
if grep -q -- "--print.*imply.*deny" <<<"$out" || grep -q -- "--print.*預設 deny" <<<"$out"; then
    ok 11 "--help 明示 --print 預設 deny"
else
    ng 11 "--help 明示 --print 預設 deny" ; echo "$out" | head -20
fi
# Check README
README="/home/ubuntu/Workspace/oh-my-moda/README.md"
if grep -q -- "--print.*未指定時隱含.*deny" "$README" && grep -q -- "--permission-prompts auto.*明示 opt-in" "$README"; then
    ok 11 "README 明示預設 deny 與 auto opt-in"
else
    ng 11 "README 明示預設 deny 與 auto opt-in" ; head -20 "$README"
fi

exit $fail