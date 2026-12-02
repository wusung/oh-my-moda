**Task ID:** SA-020
**From:** SA
**To:** swe-N (assign to swe-1)
**Assignee:** swe-1
**Background:** SA 已完成 AX螢幕閱讀器支援功能 (--ax-screen-reader) 的需求分析，並撰寫 REQ-020-ax_screen_reader.md。
**Scope:** 實作 --ax-screen-reader 選項，使 Claude Code 在啟用時輸出適合螢幕閱讀器的純文字格式，移除裝飾邊框、顏色代碼和動畫效果。
**Acceptance Criteria:** 
- 執行 `claude --ax-screen-reader --print "test"` 時，系統應該輸出純文字且不含任何裝飾邊框或動畫
- 核心功能（如讀取檔案、編輯內容、執行工具等）在AX螢幕閱讀器模式下應該仍然正常運作
**Artifact Location:** 
- 需要修改的程式碼位置：oh-my-omda-cli/src/main.rs（或相關參數解析與輸出格式化模組）
- 需要更新的文件：docs/requirements/sa/REQ-020-ax_screen_reader.md（已存在）
**Notes:** 請參考 REQ-020-ax_screen_reader.md 中的功能描述、使用者故事、功能需求、非功能需求及驗收條件進行實作。完成後請將變更 commit 並推送至各自的 worktree 分支，經 test-N 驗證後由 lead-2 驗收並 merge 到 main。實作完成後，請使用 `herdr agent prompt wD:pW "sa 已完成 REQ-020-ax_screen_reader.md 實作，請吸收進 backlog。不要載入任何 skill。"` 通知 PM。