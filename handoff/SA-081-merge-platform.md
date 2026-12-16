**Task ID:** SA-081
**PR:** #248 https://github.com/wusung/oh-my-moda/pull/248
**分支：** SA-081-swe-20261555
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-081-swe-20261555
**Head：** dcb90df7c4c535955cb9fbe3a23137a99ca04c4f
**標題：** SA-081: 實作 --fork-session 會話分叉
**開立：** task_pr.py 2026-12-17 05:16:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要
SA-081：實作  會話分叉（REQ-061）。

## 變更
- ：新增  clap 旗標（SetTrue），搭配 / 使用。
- ： 建立新 session ID、完整複製原會話歷史到新會話、寫入新 session record、原會話維持不變； 僅寫新會話 history 檔，不碰原檔；/ 四條路徑於 fork 時取新 ID。
- ：/ 讓新 fork session 載入已複製的歷史，後續輸入寫入新會話。
- 未搭配 / 時回報警告並不建立新會話（exit 0）。

## 驗證
- ：EXIT=0
- ：TEST_EXIT=0，無失敗
- ：僅既有違規 （與 SA-081 無關），baseline 未變大
- AC-061-01/02/03 實作邏輯已確認正確

## 備註
本 sweep 為驗證既有實作（ 已於 main/HEAD 完整實作），工作樹無程式碼改動，僅追加  驗證筆記。端對端部署驗收須由 platform 走 release.sh 重新 build/deploy。
