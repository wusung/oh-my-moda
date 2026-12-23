# 驗收腳本共用（不是驗收腳本，副檔名不用 .sh 以免被回歸執行）：ommd 的 scratchpad 放在本次沙盒，結束時刪除，不留在 /tmp/ommd-<uid>。
# 用法：在腳本第一個指令之前寫  . "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"
# 做法：建立 <沙盒>/.ommd-tmp.XXXXXX，以子行程重跑同一支腳本（引數、stdin、輸出、結束碼不變），子行程結束後刪除目錄；
#       由外層刪除，所以不受腳本自己的 trap EXIT 或 exec 影響，逾時收到 TERM 也會刪除。
# 使用 qa_lib.py 的 Python 腳本由 qa_lib.py 自行設定。驗證預設位置的 SA-197、D-164 不使用本檔。
if [ -z "${QA_OMMD_TMP:-}" ] && [ -d "${1:-}" ]; then
  QA_OMMD_TMP=$(mktemp -d "$(cd "$1" && pwd)/.ommd-tmp.XXXXXX") || exit 2
  export QA_OMMD_TMP; trap : TERM INT HUP
  bash "$0" "$@"; _qa_rc=$?
  rm -rf -- "$QA_OMMD_TMP" 2>/dev/null; exit "$_qa_rc"
fi
[ -z "${QA_OMMD_TMP:-}" ] || export OMMD_TMPDIR="$QA_OMMD_TMP"
# 多數腳本開頭會清掉所有 OMMD_*；保留本檔設定的 OMMD_TMPDIR，其餘照常 unset
unset() {
  local _qa_a; local -a _qa_k=()
  for _qa_a; do [ "$_qa_a" = OMMD_TMPDIR ] || _qa_k+=("$_qa_a"); done
  [ ${#_qa_k[@]} -eq 0 ] || builtin unset "${_qa_k[@]}"
}
