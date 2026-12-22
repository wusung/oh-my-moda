#!/usr/bin/env bash
# 驗收腳本 SA-092（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-072-update-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 2026-12-22 改版（v0.8.0-rc.17）：第一階段 AC-072-01～11 與 D-123 完全相同，直接執行 D-123.sh，不另寫一份。
# 舊版直接以部署的執行檔跑 update（會覆寫它自己），且「子命令未部署」的判定已過時，不再使用。第二階段 AC-072-12～25 不在本腳本。
exec bash "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/D-123.sh" "$@"
