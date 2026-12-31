**Task ID:** D-178（驗收證據）
**From:** lead　**To:** rel-triage

# 在 CPU 滿載下連續執行指定測試 50 次

驗收條件是測試 `d053_mcp_scope` 的 `g_no_browser_only_prints_url` 在 CPU 滿載下連續 50 次全部通過。目前的 `D-178.sh` 沒有執行該測試，也沒有製造負載。

## 做法

1. 建拋棄式 worktree：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b D-178-repeat /home/ubuntu/Workspace/oh-my-moda-wt/D-178-repeat main`。這個分支不開 PR、不合併。
2. 在 `<wt>/oh-my-moda/crates/oh-my-moda-cli/tests/it/` 新增 `d178_repeat.rs`，並在 `main.rs` 依字母序登記。測試內容：
   - 開 `available_parallelism()` × 2 個忙迴圈執行緒，直到結束。
   - 以 `std::env::current_exe()` 執行子行程，參數為 `<測試完整路徑> --exact --nocapture`，依序 50 次。
   - 每次都斷言結束碼為 0，且輸出含 `1 passed`；0 項視為失敗。失敗時印出該次完整輸出，全部跑完再判定。
   - 印出每次耗時、開始與結束時的 `/proc/loadavg`、CPU 數。
3. 同檔加對照：同樣負載，但把測試換回修正前的版本（`c6f0d1937` 的上一版），另存成不同名稱，跑 50 次並印出失敗次數。對照沒有失敗也照實寫，不因此判定無效。
4. 本機只跑 `check`。測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d178_`。若超過 GitHub 工作時限，拆成兩個測試各 25 次。
5. D-261 的 `l11` 也需要連續 50 次的證據，用同一個檔順便做，前綴 `d178_l11_`；對象測試名稱先由 D-261 的交接單核對。
6. 把指令、run 編號與真實輸出寫在 Reply，再請 qa（`wD:p434`）寫入 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-178.md` 的「## 重驗」段。做不到滿載時寫明原因並通知 pm。

## Reply
