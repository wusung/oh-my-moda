#!/usr/bin/env bash
# 驗收腳本 D-062（defect，出版載具：OMMD-UTF8-ERROR 修正 #401＋#472 進 v0.8.0；依據 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md D-062 列「驗收：OMMD-UTF8-ERROR 驗收 PASS 時本列同步 Done」、
#   /home/ubuntu/Workspace/oh-my-moda/handoff/RC10-accept-qa.md 項目 3）。驗收條件與 OMMD-UTF8-ERROR 相同，本腳本直接轉呼該腳本，避免兩份實作分歧。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>（127.0.0.1 stub＋隨機假金鑰，不需 moda_env.py；隔離 HOME 由被呼叫腳本處理）
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}
exec bash "$(dirname "$(readlink -f "$0")")/OMMD-UTF8-ERROR.sh" "$SB" "$BIN"
