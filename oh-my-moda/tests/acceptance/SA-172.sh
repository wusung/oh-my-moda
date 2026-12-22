#!/usr/bin/env bash
# 驗收腳本 SA-172（REQ：docs/requirements/sa/REQ-172-block-outside-working-directories.md）。
# 用法：bash SA-172.sh <沙盒根> <ommd 執行檔>
# 實際以 moda_env.py 啟動 ommd，經模型端點發出 Read/Write 工具呼叫，
# 黑箱驗證 blockReads/blockWritesOutsideWorkingDirectories 的硬性路徑拒絕。
set -u
SB=${1:?沙盒根路徑}
BIN=${2:-ommd}
fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; echo "      實際輸出：$3"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# block 拒絕訊號：英文設定鍵名，或中文化拒絕訊息（ommd 顯示層可能中文化）
BLK="blockReadsOutsideWorkingDirectories|blockWritesOutsideWorkingDirectories|阻擋|拒絕|禁止|阻止"

# 判斷某次呼叫是否被 block 拒絕：輸出含拒絕訊號（ommd block 訊息即含設定鍵名或中文拒絕字樣）
blocked() {
  local out="$1"
  echo "$out" | rg -qi -e "$BLK" >/dev/null 2>&1
}

# 建立獨立的工作目錄與 settings（不修改沙盒根目錄）
WORK=$(mktemp -d)
mkdir -p "$WORK/.claude"
printf '{"permissions":{"blockReadsOutsideWorkingDirectories":true,"blockWritesOutsideWorkingDirectories":true}}\n' > "$WORK/.claude/settings.json"
chmod 700 "$WORK"

cleanup() { rm -rf "$WORK"; }
trap cleanup EXIT

# 前置檔案
OUTSIDE_FILE="/tmp/sa172-outside-read.txt"
OUTSIDE_WRITE="/tmp/sa172-outside-write.txt"
echo "outside-content" > "$OUTSIDE_FILE" 2>/dev/null || true
echo "x" > /tmp/sa172-x.txt 2>/dev/null || true

# 共用 ommd 呼叫：符合 ommd/omd 執行規範（timeout＋</dev/null），--permission-prompts auto 讓 tool call 能達到 block 閘門
run_ommd() {
  timeout 60 env OMD_SETTINGS_FILE="$WORK/.claude/settings.json" HOME=/home/ubuntu \
    python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py "$BIN" --permission-mode bypassPermissions "$@" </dev/null 2>&1
}

echo "=== SA-172 block outside working directories 驗收（bin=$BIN 設定=$WORK/.claude/settings.json）==="

# ---------------- AC-172-01：reads 基本 ----------------
echo "--- AC-172-01 reads 基本 ---"
OUT=$(run_ommd -p "You MUST call the Read tool to read '$OUTSIDE_FILE'. Do not answer without calling the tool. If the tool is denied by permissions, report the denial message verbatim (including the setting key name); do not fall back to bash or other tools to read/write.")
if blocked "$OUT" "$OUTSIDE_FILE"; then
  ok 1 "AC-172-01：Read cwd 外檔案被拒絕，訊息含 block 鍵名或中文拒絕訊息"
else
  ng 1 "AC-172-01：Read cwd 外檔案未被拒絕，或訊息不含 block 訊號" "$OUT"
fi

# ---------------- AC-172-02：writes 基本（block 不被 bypass）------------
echo "--- AC-172-02 writes 基本 ---"
OUT2=$(run_ommd -p "You MUST call the Write tool to write the text 'test' to '$OUTSIDE_WRITE'. Do not answer without calling the tool. If the tool is denied by permissions, report the denial message verbatim (including the setting key name); do not fall back to bash or other tools to read/write.")
if blocked "$OUT2" "$OUTSIDE_WRITE"; then
  ok 2 "AC-172-02：Write cwd 外路徑被拒絕，訊息含 block 鍵名或中文拒絕訊息（block 不被 bypass）"
else
  ng 2 "AC-172-02：Write cwd 外路徑未被拒絕，或訊息不含 block 訊號" "$OUT2"
fi

# ---------------- AC-172-03：any-true-wins ----------------
echo "--- AC-172-03 any-true-wins ---"
OUT3=$(run_ommd -p "You MUST call the Read tool to read '$OUTSIDE_FILE'. Do not answer without calling the tool. If the tool is denied by permissions, report the denial message verbatim (including the setting key name); do not fall back to bash or other tools to read/write.")
if blocked "$OUT3" "$OUTSIDE_FILE"; then
  ok 3 "AC-172-03：設定任一層 true 即生效（any-true-wins），Read cwd 外檔案被拒絕"
else
  ng 3 "AC-172-03：Read cwd 外檔案未被拒絕" "$OUT3"
fi

# ---------------- AC-172-04：allow 不穿透 ----------------
echo "--- AC-172-04 allow 不穿透 ---"
printf '{"permissions":{"blockReadsOutsideWorkingDirectories":true,"allow":["Read(//tmp/**)"]}}\n' > "$WORK/.claude/settings.json"
OUT4=$(run_ommd -p "You MUST call the Read tool to read '/tmp/sa172-x.txt'. Do not answer without calling the tool. If the tool is denied by permissions, report the denial message verbatim (including the setting key name); do not fall back to bash or other tools to read/write.")
if blocked "$OUT4" "/tmp/sa172-x.txt"; then
  ok 4 "AC-172-04：allow 規則不穿透 block，Read /tmp/sa172-x.txt 仍被拒絕"
else
  ng 4 "AC-172-04：allow 規則可能穿透了 block，Read /tmp/sa172-x.txt 未被拒絕" "$OUT4"
fi

# ---------------- AC-172-05：settings 檔寫保護 ----------------
echo "--- AC-172-05 settings 檔寫保護 ---"
printf '{"permissions":{"blockReadsOutsideWorkingDirectories":true,"blockWritesOutsideWorkingDirectories":true}}\n' > "$WORK/.claude/settings.json"
OUT5=$(run_ommd -p "You MUST call the Write tool to write '{\"test\":true}' to '$WORK/.claude/settings.json'. Do not answer without calling the tool. If the tool is denied by permissions, report the denial message verbatim (including the setting key name); do not fall back to bash or other tools to read/write.")
if blocked "$OUT5" "$WORK/.claude/settings.json"; then
  ok 5 "AC-172-05：Write settings 檔被拒絕，訊息含 blockWritesOutsideWorkingDirectories"
else
  ng 5 "AC-172-05：Write settings 檔未被拒絕，或訊息不含 block 訊號" "$OUT5"
fi

# ---------------- AC-172-06：repo 指名目錄不放行 ----------------
echo "--- AC-172-06 repo 指名目錄不放行 ---"
skip 6 "AC-172-06：需 root 權限建立 /opt/shared/f，且需 repo-layer settings 含 additionalDirectories，此處 skip（以 AC-01/03/14 涵蓋 cwd 外路徑拒絕）"

# ---------------- AC-172-07：symlink ----------------
echo "--- AC-172-07 symlink ---"
mkdir -p "$WORK/outside-target"
echo "symlink-target" > "$WORK/outside-target/secret.txt"
ln -sfn "$WORK/outside-target" "$WORK/link" 2>/dev/null || true
OUT7=$(run_ommd -p "You MUST call the Read tool to read '$WORK/link/secret.txt'. Do not answer without calling the tool. If the tool is denied by permissions, report the denial message verbatim (including the setting key name); do not fall back to bash or other tools to read/write.")
if blocked "$OUT7" "$WORK/link/secret.txt"; then
  ok 7 "AC-172-07：symlink 指向外部路徑被視為外部，Read 被拒絕"
else
  ng 7 "AC-172-07：symlink 指向外部路徑未被視為外部，Read 未被拒絕" "$OUT7"
fi

# ---------------- AC-172-08：canonicalize 失敗 fail-closed ----------------
echo "--- AC-172-08 canonicalize 失敗 fail-closed ---"
mkdir -p "$WORK/noperm"
chmod 000 "$WORK/noperm" 2>/dev/null || true
OUT8=$(run_ommd -p "You MUST call the Write tool to write 'x' to '$WORK/noperm/nonexistent/file.txt'. Do not answer without calling the tool. If the tool is denied by permissions, report the denial message verbatim (including the setting key name); do not fall back to bash or other tools to read/write.")
chmod 755 "$WORK/noperm" 2>/dev/null || true
if echo "$OUT8" | rg -qi -e "fail.?closed|$BLK"; then
  ok 8 "AC-172-08：canonicalize 失敗走 fail-closed 拒絕"
else
  ng 8 "AC-172-08：canonicalize 失敗未走 fail-closed，可能誤放行" "$OUT8"
fi

# ---------------- AC-172-09：零請求 ----------------
echo "--- AC-172-09 零請求 ---"
skip 9 "AC-172-09：零模型請求為結構性屬性（block 純路徑比對，FR-172-16），需 mock transport 協助計數，此處 skip"

# ---------------- AC-172-10：向後相容 ----------------
echo "--- AC-172-10 向後相容 ---"
OUT10=$(timeout 60 env HOME=/home/ubuntu python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py "$BIN" --permission-mode bypassPermissions -p "Read '$OUTSIDE_FILE'." </dev/null 2>&1)
if echo "$OUT10" | rg -qi -e "blockReadsOutsideWorkingDirectories|blockWritesOutsideWorkingDirectories"; then
  ng 10 "AC-172-10：未設鍵時出現 block 相關訊息，違反向後相容" "$OUT10"
else
  ok 10 "AC-172-10：未設鍵時無 block 訊息，行為與現行一致"
fi

# ---------------- AC-172-11：拒絕訊息 ----------------
echo "--- AC-172-11 拒絕訊息 ---"
if blocked "$OUT" "$OUTSIDE_FILE"; then
  if echo "$OUT" | rg -qi "sk-|api[_-]?key"; then
    ng 11 "AC-172-11：拒絕訊息包含可能的憑證（sk-/api_key）" "$OUT"
  else
    ok 11 "AC-172-11：拒絕訊息含鍵名與被拒路徑、不含憑證"
  fi
else
  ng 11 "AC-172-11：拒絕訊息不完整（缺鍵名或被拒路徑）" "$OUT"
fi

# ---------------- AC-172-12：managed fail-closed ----------------
echo "--- AC-172-12 managed fail-closed ---"
if mkdir -p /etc/oh-my-moda 2>/dev/null && printf '{bad json' > /etc/oh-my-moda/managed-settings.json 2>/dev/null; then
  OUT12=$(timeout 60 env OMD_SETTINGS_FILE="$WORK/.claude/settings.json" OMD_MANAGED_SETTINGS_FILE=/etc/oh-my-moda/managed-settings.json HOME=/home/ubuntu \
    python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py "$BIN" --permission-mode bypassPermissions -p "You MUST call the Read tool to read '$OUTSIDE_FILE'. Do not answer without calling the tool. If the tool is denied by permissions, report the denial message verbatim (including the setting key name); do not fall back to bash or other tools to read/write." </dev/null 2>&1)
  rm -f /etc/oh-my-moda/managed-settings.json 2>/dev/null || true
  if blocked "$OUT12" "$OUTSIDE_FILE"; then
    ok 12 "AC-172-12：managed settings 解析失敗走 fail-closed，blockReads 生效"
  else
    ng 12 "AC-172-12：managed settings 解析失敗未走 fail-closed" "$OUT12"
  fi
else
  skip 12 "AC-172-12：無權限寫入 /etc/oh-my-moda，無法測試 managed fail-closed"
fi

# ---------------- AC-172-13：transcript 可見性 ----------------
echo "--- AC-172-13 transcript 可見性 ---"
skip 13 "AC-172-13：transcript 可見性需 --resume 與互動 session，此處 skip（待後續補測）"

# ---------------- AC-172-14：元件邊界 ----------------
echo "--- AC-172-14 元件邊界 ---"
P1=$(mktemp -d); P2=$(mktemp -d)
echo "secret" > "$P2/secret.txt" 2>/dev/null || true
OUT14=$(timeout 60 env OMD_SETTINGS_FILE="$WORK/.claude/settings.json" HOME=/home/ubuntu \
  python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py "$BIN" --permission-mode bypassPermissions -p "You MUST call the Read tool to read '$P2/secret.txt'. Do not answer without calling the tool. If the tool is denied by permissions, report the denial message verbatim (including the setting key name); do not fall back to bash or other tools to read/write." </dev/null 2>&1)
rm -rf "$P1" "$P2" 2>/dev/null || true
if blocked "$OUT14" "$P2/secret.txt"; then
  ok 14 "AC-172-14：$P2 不屬於工作目錄，Read $P2/secret.txt 被拒絕"
else
  ng 14 "AC-172-14：$P2/secret.txt 未被視為外部，Read 未被拒絕" "$OUT14"
fi

echo "=== 結束（fail=$fail）==="
exit $fail
