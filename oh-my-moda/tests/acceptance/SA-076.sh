#!/usr/bin/env bash
# 驗收腳本 SA-076（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-019-json-schema.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 在沙盒內自行產生測試用 schema，不依賴沙盒外檔案。
cat > acc-schema-ok.json <<'EOF'
{"type":"object","properties":{"prompt":{"type":"string"}},"required":["prompt"]}
EOF
cat > acc-schema-bad.json <<'EOF'
{"type":"object","properties":{"prompt":{"type":"integer"}},"required":["prompt"]}
EOF

# 1 AC-019-01：執行 `ommd --json-schema schema.json --print "test"`，若 schema.json 定義正確，系統正常輸出 test，退出碼 0。
out=$(timeout 20 "$BIN" --json-schema acc-schema-ok.json --print "test" </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -q 'unexpected argument .--json-schema.'; then
  ng 1 "--json-schema 為未知選項（實際：exit $code，unexpected argument --json-schema）；未實作 --json-schema"
elif [ "$code" -eq 0 ]; then
  ok 1 "--json-schema 正確 schema 下正常執行並退出碼 0（實際 exit $code）：$out"
else
  ng 1 "--json-schema 正確 schema 下未正常退出（實際 exit $code）：$out"
fi

# 2 AC-019-02：若 schema.json 定義的欄位缺失或類型錯誤，系統回報 `Error: input does not match JSON schema`，退出碼非 0。
out=$(timeout 20 "$BIN" --json-schema acc-schema-bad.json --print "test" </dev/null 2>&1); code=$?
echo "$out" | head -20
if [ "$code" -ne 0 ] && echo "$out" | grep -q 'Error: input does not match JSON schema'; then
  ok 2 "schema 不匹配回報 Error: input does not match JSON schema 且退出碼非零（實際 exit $code）"
else
  ng 2 "schema 不匹配未回報預期錯誤（實際 exit $code）：$out"
fi

exit $fail
