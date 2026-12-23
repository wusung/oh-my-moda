#!/usr/bin/env bash
# 驗收腳本 SA-001（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-001-builtin-tools.md）。用法：bash <本檔> <沙盒> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 給定一個存在的檔案路徑，使用 Read 工具應該能夠正確讀取檔案內容
echo "hello world" > test_read.txt
out=$(timeout 30 "$BIN" --model NVIDIA-Nemotron-3-Super-120B-A12B "Read the file test_read.txt and output its content exactly" </dev/null 2>&1)
if echo "$out" | grep -q "hello world"; then
  ok 1 "讀取檔案內容"
else
  ng 1 "讀取檔案內容"
  echo "$out" | head -20
fi

# 2 給定一個檔案路徑和內容，使用 Write 工具應該能夠建立檔案並寫入指定內容
out=$(timeout 30 "$BIN" --model NVIDIA-Nemotron-3-Super-120B-A12B "Write the text 'test write content' to a file named test_write.txt" </dev/null 2>&1)
if [ -f test_write.txt ] && [ "$(cat test_write.txt)" = "test write content" ]; then
  ok 2 "建立檔案並寫入內容"
else
  ng 2 "建立檔案並寫入內容"
  echo "$out" | head -20
fi

# 3 給定一個存在的檔案、搜尋模式和替換內容，使用 Edit 工具應該能夠正確編輯檔案
echo "original line" > test_edit.txt
out=$(timeout 30 "$BIN" --model NVIDIA-Nemotron-3-Super-120B-A12B "In the file test_edit.txt, replace the line 'original line' with 'edited line'" </dev/null 2>&1)
if [ -f test_edit.txt ] && [ "$(cat test_edit.txt)" = "edited line" ]; then
  ok 3 "編輯檔案"
else
  ng 3 "編輯檔案"
  echo "$out" | head -20
fi

# 4 給定一個有效的系統指令，使用 Bash 工具應該能夠執行該指令並返回結果
out=$(timeout 30 "$BIN" --model NVIDIA-Nemotron-3-Super-120B-A12B "Run the command 'echo hello bash' and output the result" </dev/null 2>&1)
if echo "$out" | grep -q "hello bash"; then
  ok 4 "執行系統指令"
else
  ng 4 "執行系統指令"
  echo "$out" | head -20
fi

# 5 給定一個目錄路徑和檔案模式，使用 Glob 工具應該能夠列出所有匹配的檔案路徑
mkdir -p test_glob_dir
touch test_glob_dir/file1.txt test_glob_dir/file2.log test_glob_dir/file3.txt
out=$(timeout 30 "$BIN" --model NVIDIA-Nemotron-3-Super-120B-A12B "List all .txt files in the directory test_glob_dir using Glob tool" </dev/null 2>&1)
if echo "$out" | grep -q "test_glob_dir/file1.txt" && echo "$out" | grep -q "test_glob_dir/file3.txt" && ! echo "$out" | grep -q "test_glob_dir/file2.log"; then
  ok 5 "列出匹配的檔案路徑"
else
  ng 5 "列出匹配的檔案路徑"
  echo "$out" | head -20
fi

# 6 給定一個檔案路徑和搜尋關鍵字，使用 Grep 工具應該能夠找到所有包含關鍵字的行
echo -e "apple\nbanana\napricot" > test_grep.txt
out=$(timeout 30 "$BIN" --model NVIDIA-Nemotron-3-Super-120B-A12B "Search for lines containing 'ap' in the file test_grep.txt using Grep tool" </dev/null 2>&1)
if echo "$out" | grep -q "apple" && echo "$out" | grep -q "apricot" && ! echo "$out" | grep -q "banana"; then
  ok 6 "找到包含關鍵字的行"
else
  ng 6 "找到包含關鍵字的行"
  echo "$out" | head -20
fi

# 7 給定一個有效的 URL，使用 WebFetch 工具應該能夠擷取網頁內容並返回文字結果
# We'll use a simple, reliable URL for testing
out=$(timeout 30 "$BIN" --model NVIDIA-Nemotron-3-Super-120B-A12B "Fetch the content of the URL 'https://httpbin.org/html' and extract the title" </dev/null 2>&1)
if echo "$out" | grep -q "Herman Melville"; then
  ok 7 "擷取網頁內容"
else
  ng 7 "擷取網頁內容"
  echo "$out" | head -20
fi

exit $fail