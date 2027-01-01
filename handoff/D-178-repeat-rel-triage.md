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

### 結果（rel-triage，2027-01-01）

| 對象 | 次數 | 失敗 | 耗時 min／avg／max |
|---|---|---|---|
| `d053_mcp_scope::g_no_browser_only_prints_url`（現行版） | 50 | 0 | 0.48／0.56／0.65 秒 |
| 對照：`c6f0d1937^` 的舊版 | 50 | 0 | 0.48／0.55／0.64 秒 |
| `d235_worktree_state::l11_parallel_sessions_do_not_interfere` | 25＋25 | 0 | 2.83～3.44 秒 |

- 程式：worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-178-repeat`，commit `cfb6e268d`（`tests/it/d178_repeat.rs`）；拋棄式，不開 PR、不合併。
- 指令：`scripts/cargo-limit.sh check -p oh-my-moda-cli --tests` 通過、`module_lint.py` OK；`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d178_g_`，另一次過濾字串 `d178_l11_`（分兩次以避開時限）。
- run：g https://github.com/wusung/oh-my-moda/actions/runs/53019977764 ；l11 https://github.com/wusung/oh-my-moda/actions/runs/53020911247 ，皆 `success`。l11 那次排隊約 27 分鐘，本機 `quick_test` 回 `QUICK FAIL 等待逾時`，數字取自完成後的 log。
- log 存檔：`/home/ubuntu/Workspace/ommd-sandbox/D-178-repeat-logs/`（沙盒會被清，長期以 run 頁面為準）。

```
[g-current] CPU=4 busy_threads=8 n=50｜開始 loadavg=2.07｜結束 5.63｜合計 通過=50 失敗=0
[g-old-control] CPU=4 busy_threads=8 n=50｜開始 loadavg=5.63｜結束 7.74｜對照失敗次數=0/50
[l11-b] 開始 loadavg=2.39｜結束 10.36｜通過=25 失敗=0
[l11-a] 開始 loadavg=10.36｜結束 12.29｜通過=25 失敗=0
```

**負載：** 忙迴圈在第 1 次執行前就啟動，但 1 分鐘 loadavg 有延遲：g 現行版約前 21 次低於 CPU 數 4，之後超過。

**解讀限制（驗收時須一併記錄）：**

- 舊版對照也是 0/50，這組負載沒有重現原缺陷，50/50 不能單獨證明修正有效。
- D-261 沒有專屬交接單，`l11` 名稱依 backlog D-261 列與 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-235-L11-worktree-remove-race-pm.md` 核對。D-261 在 backlog 仍是 Pending，50/50 只代表這次沒觸發競態，不是已修好的證據。
