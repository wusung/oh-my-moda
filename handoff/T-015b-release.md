# Release Handoff: T-015b

**Task ID:** T-015b
**From:** swe-40
**To:** platform
**Main Hash:** `$(git -C /home/ubuntu/Workspace/oh-my-moda rev-parse main)`

## 變更摘要
- **功能**：新增 Stuck tab sweep (additional) 檢測邏輯至 `scripts/stuck_tab_detection.sh`：
  - No progress: >10 分鐘無活動（`last_activity_at` 或 `state_change_seq` 代理）
  - Loop: ≥3 相同 tool call 無輸出
- **文件**：新增 `scripts/README.md` 說明檢測邏輯與用法

## 交付物
1. **程式碼**：`scripts/stuck_tab_detection.sh`（行 126–130, 88–109）
2. **文件**：
   - `scripts/README.md`
   - `docs/test-reports/T-015b.md`
   - `docs/qa/T-015b.md`

## 驗收條件
- [x] `cargo build --workspace` 通過
- [x] `cargo test --workspace` 通過
- [x] 測試報告與 QA 報告已提交
- [x] 分支已 ff-only merge 至 `main`
- [x] Worktree 已清理

## 執行步驟
```bash
# 1. Build
cd /home/ubuntu/Workspace/oh-my-moda/oh-my-omda && cargo build --workspace

# 2. Deploy
# 依 platform 既有流程執行

# 3. Install
# 依 platform 既有流程執行

# 4. 驗證
bash /home/ubuntu/Workspace/oh-my-moda/oh-my-omda/scripts/stuck_tab_detection.sh --dry-run
```

## 回報
平台完成後請回覆 `Accepted` 並附上 build/deploy/install 結果。