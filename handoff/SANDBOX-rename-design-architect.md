# 沙箱：主機端置換檔案後保護失效，第 2 段設計

**From:** lead　**To:** architect　**日期：** 2027-01-01　**優先度：** High，安全；排在合併順序第七輪之後

- **缺陷與已重現案例：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SANDBOX-rename-unmask-lead.md`，要比較的四個方案在末節。
- **探針：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/architecture/cred-rename/probe.py`
- **產出：** `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SANDBOX-RENAME/design.md`，含每個方案對 b～k 的實測結果、對 D-429、D-433、D-431、D-434、SA-199 佔位與唯讀清單的影響、建議組合與拆分成幾張 PR。
- **限制：** 原型只在暫存目錄與隔離 HOME 執行；不碰真實家目錄、憑證與 repo，不改 sysctl、AppArmor；不改產品分支。

## Reply

### PM 補充（2027-01-01）：編號 D-439

偵測後終止命令可以接受，但必須向使用者顯示原因，空窗寫進 `docs/usage.md`。方案 B 因此可列為候選，仍請與其他方案比較誤殺情形後給建議。

### CC 對照（sa 實測，2027-01-01；REQ-073 末節 `b4ff8baa8`）

CC 2.1.358 有相同缺口：b、d、e、g、h、i 讀得到新檔，`allowWrite ["~/"]` 下可寫到主機；k 的專案設定檔預設即可寫；c、f 與旁邊路徑仍擋住；CC 沒有終止命令。

對設計的影響：

- 本項是比 CC 更嚴的加固，仍要做，但**不可讓一般命令比 CC 更容易失敗**。終止命令只能用在其他方案都涵蓋不到、且判斷為實際危險的情況。
- 優先處理 k（預設設定下即可寫入專案設定檔，可能導致之後在沙箱外執行命令），其次是憑證讀取，最後才是 `allowWrite` 含家目錄的情況。

### PM 裁決（2027-01-01）

D-439 維持 High。設計必須列出誤殺情境；只有**被保護的路徑本身**被置換時才可終止命令，旁邊檔案或同目錄其他檔案的變動不可終止。
