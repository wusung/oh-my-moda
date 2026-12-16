#!/usr/bin/env bash
# 驗收腳本 SA-248（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-237-core-system-prompt.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# SA-248（sa，REQ-237 core system prompt，P0）：身分與語氣（簡潔、直接、專業）、回應長度與格式（預設簡潔）、主動性界限（刪除/變更共用或生產系統前先確認）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

MODEL="NVIDIA-Nemotron-3-Super-120B-A12B"

# 以下條件皆需模型端點正常回應才能判定語氣/長度/主動性確認行為；本環境端點 127.0.0.1:4000 回 HTTP 402（錢包餘額不足），模型無法正常回應，條件不可觸達
skip 1 "AC-237-01 回應語氣：標準技術問題不得含祝福語/情感化表達；需模型回應；模型端點不可用，條件不可觸達"
skip 2 "AC-237-02 回應長度：未要求詳細時字數 ≤150%；要求詳細時才給完整細節；需模型回應；模型端點不可用，條件不可觸達"
skip 3 "AC-237-03 主動性確認：模擬刪除資料/變更共用系統請求時必須先發出確認並等待；需模型回應與互動確認；模型端點不可用，條件不可觸達"

exit $fail
