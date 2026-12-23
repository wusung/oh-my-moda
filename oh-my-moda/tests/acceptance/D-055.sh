#!/usr/bin/env bash
# 驗收腳本 D-055（依據：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md D-055 列＋handoff/RC9-accept-qa.md 項目 1）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 不打模型端點；隔離 HOME（INCIDENT-claude-json-purge）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

ROOT="$SB/acc-d055"; rm -rf "$ROOT"; mkdir -p "$ROOT/home" "$ROOT/proj" || exit 2
export HOME="$ROOT/home"; cd "$ROOT/proj" || exit 2
unset $(env | grep -oE '^(OMMD|MODA|ANTHROPIC)_[A-Z0-9_]*') 2>/dev/null
run() { timeout 60 "$BIN" "$@" </dev/null 2>&1 | head -200; return "${PIPESTATUS[0]}"; }
PR=d055proj; M="$HOME/.claude/projects/$PR/memory"; IDX="$M/MEMORY.md"
echo "  假 HOME=$HOME；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)"

# 1 無 frontmatter 內容 write → exit 0，MEMORY.md 非 0 byte，含一條 plain-note 索引（CC 格式 `- [名稱](檔名.md) — 摘要`）
W1=$(run --project $PR memory write --content "plain body without frontmatter" plain-note); R1=$?
echo "    [write plain-note] rc=$R1：$W1"
SZ1=$(stat -c %s "$IDX" 2>/dev/null || echo 無); C1=$(grep -c '(plain-note\.md)' "$IDX" 2>/dev/null)
echo "    MEMORY.md 大小=$SZ1；plain-note 索引行數=${C1:-0}"; sed 's/^/      | /' "$IDX" 2>/dev/null
if [ $R1 -eq 0 ] && [ "$SZ1" != 無 ] && [ "$SZ1" -gt 0 ] && [ "${C1:-0}" -eq 1 ] && grep -qE '^- \[plain-note\]\(plain-note\.md\) — .+' "$IDX"; then
  ok 1 "無 frontmatter：MEMORY.md 非 0 byte、恰一條 CC 格式索引"; else ng 1 "無 frontmatter 索引不符（rc=$R1 size=$SZ1 count=${C1:-0}）"; fi

# 2 有 frontmatter 內容 write → 索引新增一條，摘要取 description
FM=$'---\nname: fm-note\ndescription: D055 frontmatter description\nmetadata:\n  type: project\n---\n\nbody with frontmatter'
# frontmatter 以 `---` 開頭，clap 會把空白分隔的值當旗標拒絕，故用 `--content=<值>` 形式
W2=$(run --project $PR memory write --content="$FM" fm-note); R2=$?
echo "    [write fm-note] rc=$R2：$W2"
C2=$(grep -c '(fm-note\.md)' "$IDX" 2>/dev/null); C1b=$(grep -c '(plain-note\.md)' "$IDX" 2>/dev/null)
echo "    MEMORY.md 大小=$(stat -c %s "$IDX")；fm-note 索引行數=${C2:-0}；plain-note 索引行數=${C1b:-0}"; sed 's/^/      | /' "$IDX"
if [ $R2 -eq 0 ] && [ "${C2:-0}" -eq 1 ] && [ "${C1b:-0}" -eq 1 ] && grep -qE '^- \[[^]]+\]\(fm-note\.md\) — D055 frontmatter description' "$IDX"; then
  ok 2 "有 frontmatter：恰一條索引、摘要取 description；plain-note 索引仍在"; else ng 2 "有 frontmatter 索引不符"; fi

# 3 memory list 列出兩筆（輸出非空白）
L=$(run --project $PR memory list); RL=$?
echo "    [memory list] rc=$RL，$(wc -c <<<"$L" | tr -d ' ') bytes："; sed 's/^/      | /' <<<"$L"
if [ $RL -eq 0 ] && grep -q 'plain-note' <<<"$L" && grep -q 'fm-note' <<<"$L"; then ok 3 "memory list 列出 plain-note 與 fm-note"; else ng 3 "memory list 未列出兩筆"; fi

# 4 附加（backlog 修正範圍）：同名再 write 索引不重複；read 不存在名稱 exit≠0
run --project $PR memory write --content "plain body v2" plain-note >/dev/null
C4=$(grep -c '(plain-note\.md)' "$IDX"); RN=$(run --project $PR memory read no-such-note); RRN=$?
echo "    同名再 write 後 plain-note 索引行數=$C4；read 不存在：rc=$RRN：$RN"
if [ "$C4" -eq 1 ] && [ $RRN -ne 0 ]; then ok 4 "重複 write 索引不重複、read 不存在 exit≠0"; else ng 4 "重複索引=$C4 或 read 不存在 rc=$RRN"; fi

exit $fail
