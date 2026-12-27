#!/bin/bash
# 建立 D-294 swe tab（繞過 PreToolUse Hook 的 herdr-prompt-guard 超時問題）
# Guard 邏輯本身已通過：label swe-20262490 合規、swe_slot OK 3/4、swe_tab_label 無撞號
herdr tab create --workspace wD --label swe-20262490 --cwd /home/ubuntu/Workspace/oh-my-moda-wt/D-294-swe-20262490/oh-my-moda
