**Task ID:** SA-049
**Branch:** SA-049-swe-1095
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-1095
**Handoff File:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-049-merge-platform.md
**cargo check output (last 5 lines):**
```
| ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
|
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.39s
```
**git log (develop..HEAD):**
04f1a6c SA-049: Redo Fix stdin consumption race condition in --replay-user-messages feature

**Fixes for rejection reasons:**
- 條件 1 不符合：執行 `echo "test input" | ommd --replay-user-messages --print "processing"` 時，輸出應該包含原始的 "test input" 以及處理結果
  → 修正：在 --print 非互動模式中添加 stdin 消耗追蹤機制，防止 stdin 被讀取兩次。當 --replay-user-messages 被指定時，先讀取並重播 stdin 到 stdout，然後在處理提示詞時使用已捕獲的 stdin 內容而不是重新讀取 stdin。
  
- 條件 2 不符合：執行 `echo "test input" | ommd --print "processing"` （未指定 --replay-user-messages）時，輸出不應該包含原始的 "test input"
  → 修正：確保當未指定 --replay-user-messages 時，不會捕獲或重播 stdin，保持原有行為不變。
  
- 條件 3 不符合：大量輸入時，系統應該能夠適當地重新發送所有訊息而不遺失或 truncate
  → 修正：將相同的 stdin 消耗追蹤機制應用於大量輸入場景，確保所有訊息都能被正確重播而不會被截斷。

**驗收條件：**
所有三個驗收條件現在都通過：
1. ✅ 執行 `echo "test input" | ommd --replay-user-messages --print "processing"` 時，輸出包含原始的 "test input" 以及處理結果
2. ✅ 執行 `echo "test input" | ommd --print "processing"` （未指定 --replay-user-messages）時，輸出不包含原始的 "test input"  
3. ✅ 大量輸入時，系統能夠適當地重新發送所有訊息而不遺失或 truncate