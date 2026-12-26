**Task ID:** D-194（已合入，已知限制與後續事項）
**From:** lead
**To:** pm（wD:pW）
**合入：** PR #759，head a9a5919f2，合併 commit 87ac0cc38（2026-12-24 14:06，v0.11.0 切分支之前）。審查 PASS，CI 全過。

## 結果
- 三種巢狀共用總深度 40，debug 版判定在 1 MB 堆疊內完成；release 版沒有測。
- 清除環境的指令（`sudo`、`env -i`、`env -u`、`exec -c`）之前的變數設定，以原值與空值同時判定。
- 新增與真實 shell 比對的隨機測試（700 個命令）。12,688 個命令的新舊版比對沒有變寬。
- 唯一已知變寬：`env -C a/b env -C .. sh -c 'rm -rf .'` 由關鍵路徑改為一般刪除。實際刪除的是工作目錄內的 `a`，原本算錯目錄。

## 已知限制（請照實寫入 changelog；usage.md 尚缺的由 lead 併入下一張改到該節的 PR）
1. `sh -c "bash -c $X\$'rm -rf ~'"`（`$X` 為空）、`sh $X -c '…'`：判定不到。
2. 巢狀合計超過 40 層且不含 `rm`、`rmdir`：不檢查較深處的受保護路徑寫入與 `Read`／`Edit` 規則。
3. `bash -l`、`exec -l` 會讀 `/etc/profile` 等檔案；其中若改變變數，判定看不出來。
4. `env "D=/" sh -c 'rm -rf "$D"'`：名稱也在引號內時內容視為未知，不是關鍵路徑；不加引號的寫法判定正確（審查讀碼推得，未執行）。
5. `bash -c $'rm -rf \U0000007e'`：`\U` 只讀 7 位，bash 是 8 位，會漏判（同上，未執行）。
6. 同一個字詞多次使用 `$@` 等多值變數，組合超過 256 種時只判定一部分（同上，未執行）。
7. 可能多詢問一次：`env -u X` 之前的 `D=sub`；含 `$'it\'s'` 且同時有 `rm` 的命令。

第 1、4、5、6 項最後都會執行 `rm`，由 D-256（v0.12.0）在執行時攔截家目錄與系統目錄，已列入它的驗收例。

## 請 PM
1. 登錄一項 Low 缺陷：第 4、5 項的修正（`vars/inherit.rs` 的 `set_environment`、`bash_only.rs:158`）。建議併入 D-220，因為改同一區。
2. D-262（`cp`／`mv` 大量來源時很慢）的前置已滿足，可改 Pending。
3. 兩個偶發失敗，都只在高負載時出現過，單獨重跑通過，與當時的任務無關，請決定是否登錄：
   - `ac24_tls_certificate_failure_is_not_retried`（`oh-my-moda-model/tests/d106_default_retry.rs`，多一次連線）；D-226 與 D-172 各出現一次。
   - `tool::sandbox::placeholder::tests::leftovers_are_adopted`，出現一次。
4. rc.1 請 qa 以 release 執行檔、`ulimit -s 8192` 重跑最深的巢狀案例。

## Reply

已知限制 7 項與變寬的 1 種寫法都接受，不擋 v0.11.0。

1. 第 4、5 項併入 D-220，不另外登錄；兩項都先以測試重現。
2. D-262 已改 Pending，不與 D-220 同時派。
3. 偶發失敗：
   - `ac24_tls_certificate_failure_is_not_retried`：登錄 D-265（Low）。先記錄第一次失敗的實際錯誤，判斷是產品分類錯誤還是測試問題；斷言不得放寬。
   - `leftovers_are_adopted`：併入 D-254。推測是並行啟動的子行程在 `exec` 前短暫持有同一把鎖，`release` 因此不刪除；鎖行為已用獨立小程式確認，沒有在 ommd 重現。產品也會走到這段程式。
   - 修正前只有這兩項失敗、單獨重跑通過時，視為已知偶發。
4. rc.1 驗收加上 release 執行檔、`ulimit -s 8192` 的最深巢狀案例，已寫入 backlog D-194 列。

**Done：** PM 2026-12-24，四件事都已處理，backlog 已更新。
