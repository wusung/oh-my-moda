#!/usr/bin/env bash
# 驗收腳本 SA-383（REQ-333 第 0 批，AC-333-01／02；backlog SA-383 列；Source=sa）。
# 驗收條件：
#   AC-333-01：外掛含技能、MCP、代理、命令 → stderr 一行警告，列出三種元件與數量；技能可用（exit 0）。
#   AC-333-02：只有 .mcp.json、只有 agents/、只有 commands/ 的外掛各一 → plugin install / plugin validate / --plugin-dir 均 exit 0；
#             空外掛（無任何元件） → exit 1。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，預設 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

export HOME="$SB/SA-383-home"; mkdir -p "$HOME"
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1 OMMD_API_KEY="sa383-fake" OMMD_BASE_URL="http://127.0.0.1:1" OMMD_MODEL="sa383-stub"
cd "$SB" || exit 2
BINP=$(command -v "$BIN") || { echo "FAIL 0 找不到執行檔 $BIN"; exit 1; }
echo "受測執行檔：$BINP；$("$BINP" --version </dev/null 2>&1 | head -1)"
for c in python3; do command -v "$c" >/dev/null || { echo "需要 $c"; exit 2; }; done

PLUG="$SB/sa383-plugs"; rm -rf "$PLUG"; mkdir -p "$PLUG"

# AC-333-01：技能＋MCP＋代理＋命令的外掛
F="$PLUG/plug-full"; mkdir -p "$F/skills/plug-full" "$F/agents" "$F/commands"
printf -- '---\nname: plug-full\ndescription: QA plug-full\n---\nReply QA-plug-full.\n' > "$F/skills/plug-full/SKILL.md"
printf -- '{\n  "mcpServers": {\n    "demo_s1": {\n      "command": "sh",\n      "args": ["-c", "echo pong"]\n    }\n  }\n}\n' > "$F/.mcp.json"
printf -- '---\nname: toppy\ndescription: top agent\n---\n# toppy\n' > "$F/agents/top.md"
printf -- '---\nname: about\ndescription: about command\n---\n# about\n$ARGUMENTS\n' > "$F/commands/about.md"

# AC-333-02：三類單一元件外掛（各只含該類型，無 SKILL.md）+ 空外掛
M="$PLUG/only-mcp"; mkdir -p "$M"
printf -- '{\n  "mcpServers": {\n    "demo_s1": {\n      "command": "sh",\n      "args": ["-c", "echo pong"]\n    }\n  }\n}\n' > "$M/.mcp.json"
A="$PLUG/only-agent"; mkdir -p "$A/agents"
printf -- '---\nname: t\ndescription: t\n---\n# t\n' > "$A/agents/t.md"
C="$PLUG/only-cmd"; mkdir -p "$C/commands"
printf -- '---\nname: c\ndescription: c\n---\n# c\n$ARGUMENTS\n' > "$C/commands/c.md"
V="$PLUG/plug-void"; mkdir -p "$V"   # 完全空：無任何元件

echo "=== AC-333-01：plug-full 安裝警告 ==="
out=$(timeout 60 "$BINP" plugin install "$F" </dev/null 2>&1); rc=$?
echo "$out" | head -40
warn=$(printf '%s' "$out" | grep -c 'ommd does not load these components yet')
echo "--- rc=$rc warn=$warn ---"
if [ "$rc" -eq 0 ] && [ "$warn" -ge 1 ] \
   && printf '%s' "$out" | grep -q 'MCP servers 1' \
   && printf '%s' "$out" | grep -q 'agents 1' \
   && printf '%s' "$out" | grep -q 'commands 1' \
   && printf '%s' "$out" | grep -q '已載入 1 個元件'; then
  ok 1 "stderr 一行警告列出 MCP servers 1、agents 1、commands 1；技能可用（已載入 1 個元件，exit 0）"
else
  ng 1 "警告或技能載入不符合 AC-333-01（rc=$rc，warn=$warn）"
fi

echo "=== AC-333-02：三類單一元件 + 空外掛 ==="
ac2_ok=1
for p in only-mcp only-agent only-cmd; do
  oi=$(timeout 60 "$BINP" plugin install "$PLUG/$p" </dev/null 2>&1); ri=$?
  ov=$(timeout 60 "$BINP" plugin validate "$PLUG/$p" </dev/null 2>&1); rv=$?
  od=$(timeout 60 "$BINP" --plugin-dir "$PLUG/$p" -p "/exit" </dev/null 2>&1; printf '\n__END__'; ) ; rd=$?
  echo "install $p rc=$ri；validate $p rc=$rv；--plugin-dir $p rc=$rd；install 輸出：$(printf '%s' "$oi" | tail -1)"
  if [ "$ri" -ne 0 ] || [ "$rv" -ne 0 ] || [ "$rd" -ne 0 ]; then ac2_ok=0; fi
done
ov=$(timeout 60 "$BINP" plugin validate "$V" </dev/null 2>&1); rv=$?
oi=$(timeout 60 "$BINP" plugin install "$V" </dev/null 2>&1); ri=$?
od=$(timeout 60 "$BINP" --plugin-dir "$V" -p "/exit" </dev/null 2>&1; printf '\n__END__'; ) ; rd=$?
echo "空外掛 validate rc=$rv；install rc=$ri；--plugin-dir rc=$rd；輸出：$(printf '%s' "$oi" "$ov" | tail -2)"
if [ "$ac2_ok" -eq 1 ] && [ "$rv" -ne 0 ] && [ "$ri" -ne 0 ]; then
  ok 2 "三類單一元件外掛 install/validate/--plugin-dir 均 exit 0；空外掛 install/validate 均非 0（no plugins found）"
else
  ng 2 "AC-333-02 不符合（空外掛 validate=$rv install=$ri；單一元件 ac2_ok=$ac2_ok）"
fi

exit $fail
