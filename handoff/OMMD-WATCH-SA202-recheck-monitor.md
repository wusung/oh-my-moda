**Task ID:** OMMD-WATCH-SA202-recheck
**From:** coordinator（使用者 2026-12-06 同意：請監控 pane 重新判斷 SA-202，把「沒做完就停下」補送 lead，並改正 09:45 那則的判斷；確認的 ommd 缺陷請 lead 交 PM 登錄）
**To:** swe-ommd 監控 pane
**Background:** 你在 docs/bootstrap/ommd-watch.md 的 09:45 紀錄把「Manual 模式：需逐次核准」判為權限卡住。實際上那 4 個 bash 指令都已自動核准並執行，該字串是已知缺陷 D-009。ommd 真正的問題是：收到 SA-202 後只跑 4 個查詢就印出 Suggestions 結束這一輪，沒有改檔、沒有 commit。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-WATCH-monitor.md（已更新：新增「判斷前的事實核對」、閒置處理應送訊息、回報 lead 時請其交 PM 登錄）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-ommd status --short; git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-ommd log --oneline develop..HEAD`，貼輸出；Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-202-swe-ommd.md，判斷做到第幾步。
3. Bash：`rg -n 'Manual 模式|提早|未完成|Suggestions' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md | cut -c1-160`，確認 D-009 已登錄、「提早結束」是否已有缺陷。
4. 依 OMMD-WATCH-monitor.md「判斷前的事實核對」第 4 點，在 docs/bootstrap/ommd-watch.md 追加：「更正 09:45」（權限卡住 → 已知 D-009，非卡住）與一筆「提早結束」（附步驟 2、3 的證據）。不要改寫原紀錄。commit：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "OMMD-WATCH: 更正 09:45；SA-202 提早結束" -- docs/bootstrap/ommd-watch.md`，貼 `git log -1 --oneline`。
5. 送 lead（各一行，貼回傳 JSON）：
   - `herdr agent prompt wD:pT "OMMD-WATCH：更正 09:45：權限訊息是已知 D-009（指令其實已執行），不是卡住"`
   - 若步驟 3 查無既有缺陷：`herdr agent prompt wD:pT "OMMD-WATCH：新缺陷：ommd 收到 SA-202 只跑 4 個查詢就結束本輪、未改檔未 commit（提早結束），詳見 docs/bootstrap/ommd-watch.md <時間>。請判定是否請 PM 登錄 defect"`；已有就改送「補充 <ID>」。
6. 之後依 OMMD-WATCH-monitor.md「閒置處理」處理 ommd（目前閒置）：可以送續跑提示或派下一個試跑任務。
**Notes:** 不要載入任何 skill；不送 coordinator。
