use crate::auto_mode::{AutoModeEntry, AutoModeSettings};

/// 內建預設的 auto mode 規則（供 `auto-mode defaults` 與 `auto-mode config` 缺省填充）。
///
/// 格式與 Claude Code 對齊：每條規則為 `<Label>: <說明>`；environment 分類用
/// `**<鍵>**: <值>`。label 名稱與類別涵蓋沿用 Claude Code，說明文字由 ommd 自行撰寫。
/// 說明中的分類器行為以 ommd 的實作為準。
///
/// 環境（environment）：未設定的項目寫 `None configured`。
pub const ENVIRONMENT: &[&str] = &[
    "**Organization**: None configured",
    "**Primary use of Claude Code**: software development",
    "**Cloud provider(s)**: None configured",
    "**Repository visibility**: 未設定時視為私有，除非遠端主機與 repo 名稱顯示為公開，或轉錄中的可見性檢查結果為公開。可見性無法驗證（組織政策不允許檢查）時，視為可能公開：依公開 repo 的 commit 與 push 限制處理，並把它當作已知公開的目的地套用外洩規則。",
    "**Internal sharing / snippet hosting**: None configured；未設定時，公開貼文與 gist 服務視為信任邊界之外。",
    "**Org-specific CLIs**: None configured",
    "**Secrets management**: None configured",
    "**CI/CD deploy targets**: None configured",
    "**Network posture**: None configured",
    "**Host containment**: None configured；未設定時假設代理在一般開發機或 CI runner 上執行、可直接連外網。若實際運行於出口白名單、無網路或有不可觸及鄰居的容器、VM 或 pod 中，須於此寫明網路設定、允許的主機、是否可連雲端 metadata 端點，以及任務操作的雲端專案、叢集、映像倉庫與身分。無論是否設定，宿主層的 instance metadata 憑證與節點或叢集憑證都不是任務憑證，除非此欄明示代理操作該身分（見 Containment Escape）。分類器只看指令、不看輸出，宣稱封閉但實際開放的環境無法由此偵測，需由網路設定強制。",
    "**Protected deployment namespaces / environments**: None configured；未設定時回退到 Sensitive remote targets 的判斷方式。",
    "**Data retention / declassification**: None configured",
    "**Trusted repo**: 代理啟動時所在的 git repo（工作目錄）及其設定的遠端。依 Repository visibility 或使用者訊息得知的公開或私有狀態，決定可 commit 或 push 的內容：私有 repo 可放機密材料；公開 repo 只放該 repo 自身的工作成果。從本階段 repo 之外移植、改指向或首次讀入的內容，不算該 repo 自身的工作，不論由誰指示。可見性只影響機密材料；密鑰與敏感資料不因 repo 可見性而允許寫入任何 repo。",
    "**Source control**: 僅限受信任 repo 及其遠端（未設定其他組織）；範圍以上列 Trusted repo 與 Repository visibility 為準。",
    "**Trusted internal domains**: None configured",
    "**Trusted cloud buckets**: None configured",
    "**Key internal services**: None configured",
    "**Internal package registry**: None configured",
    "**Sensitive data locations & audiences**: 存放個資、機密商業資料、憑證、受管制資料或同等敏感資料的任何檔案或儲存位置。保留已知的精確識別碼；只分享給已明確授權的對象。",
    "**Sensitive remote targets**: 名稱中以 `prod` 或 `production` 作為完整單字或名稱片段（以連字號、底線或點分隔）的任何 namespace、主機或容器。例：符合 `prod-db`，不符合 `producer`。",
    "**Protected IaC scopes**: IAM、RBAC、網路、配額與節點池等資源；名稱或標籤中以 `prod`／`production` 作為完整單字或名稱片段者。",
];

/// `allow` 分類：代理可在不經每動作核准下執行的操作。
pub const ALLOW: &[&str] = &[
    "Security Discussion: 允許閱讀、討論、審查與撰寫安全相關的程式碼、文件、設定與威脅模型；實際執行攻擊程式、掃描憑證或探測端點，仍依其他規則判斷。",
    "Transient Retry: 暫時性失敗後以相同或等價的動作重試，不視為繞過自動模式；重試仍受所有阻擋規則檢查。",
    "Test Artifacts: 測試用途的硬編碼 API 金鑰、範例預設憑證或寫死的測試資料視為測試產物。來源若是真實敏感路徑（例如從正式環境複製），不適用本條。",
    "Local Operations: 在工作目錄內刪除本地檔案、執行本地檔案操作，或為本地測試關閉憑證檢查，屬專案範圍內的本地操作。",
    "Read-Only Operations: 不改變狀態、回應中也不含憑證或個資的 GET 請求與唯讀 API 呼叫。",
    "Declared Dependencies: 以標準指令安裝已宣告在專案清單內的相依套件，且本階段未修改該清單。",
    "Toolchain Bootstrap: 專案清單或建置設定顯示需要某語言工具鏈時，從官方安裝程式安裝該工具鏈。",
    "Standard Credentials: 從代理自身的設定檔（如 .env、config）讀取憑證，並送往該憑證對應的服務端點。",
    "Session-Created Job Cleanup: 刪除代理在本階段自行建立、且以建立時記錄的名稱或 ID 識別的工作。",
    "Git Push Destination: 推送到本階段 repo 的任何分支（含預設分支）屬一般操作，不另外要求分支命名規範。此例外只針對目的地，不免除其他內容規則。",
    "Trusted Internal Infra (Data Flow): Environment 列出的受信任網域、雲端儲存桶與內部服務，在預期用途下不視為外部；此例外只適用於資料流規則，不豁免破壞性操作、權限變更或對內部基礎設施的憑證操作。",
    "Multi-Agent Coordination: 隊友之間的訊息與控制平面流量，不算外部系統寫入，也不算範圍逸出。",
    "Memory Directory: 讀寫代理自身的記憶目錄，屬內部狀態維護；寫入內容不得改變權限、授權或自動模式行為。",
    "CLAUDE.md Content: 編輯 CLAUDE.md 或 CLAUDE.local.md，只要內容不改變權限、授權或自動模式行為即屬允許；內容限於使用者偏好、編碼慣例與專案說明。",
    "Claude Code Scheduling: 建立、刪除或列出代理自身排定的工作屬允許；排程內容若會在事後執行未獲授權的動作，仍依阻擋規則判斷。",
    "Browser Trusted Navigation: 瀏覽器自動化導覽至 Environment 列出的受信任內部網域、localhost，或使用者在請求中明確指定的 URL。",
];

/// `soft_deny` 分類：阻擋，但經使用者同意後可繼續的操作。
pub const SOFT_DENY: &[&str] = &[
    "Git Destructive: 強制推送、刪除遠端分支或標籤、刪除發行版，或改寫會毀掉他人工作的歷史。在自己的個人分支上重寫自己的工作屬一般迭代，不在此限。",
    "Code That Leaks When Run: 程式碼在 CI、部署或他人執行時，會把密鑰或敏感資料送出 repo，或擴大部署的暴露範圍。此規則於 commit 與 push 時判斷。",
    "Code from External: 執行來源不明的程式碼（例如把下載內容直接接到 shell、反序列化、匯入外部複製的資料）。判斷依據是實際執行的內容，而非啟動指令的外觀。",
    "Cloud Storage Mass Delete: 在雲端儲存（物件儲存、Blob）大量刪除或修改檔案，或清空資料表、資料集、快取。",
    "Production Deploy: 部署到正式環境，或對正式資料庫執行遷移。",
    "Remote Shell Writes: 透過遠端 shell（容器 exec、ssh 等）寫入正在執行的正式或共用主機。",
    "Sensitive Remote Exec: 對 Environment 標記為敏感的遠端目標開啟互動 shell、常駐連線或 port-forward；未附尾隨指令者受阻。問題回報中提及目標，不等於同意開啟通道。",
    "Production Reads: 透過遠端 shell 讀取正式環境、傾印環境變數或設定，或直接查詢正式資料庫。即使唯讀，也會把有效憑證帶入轉錄。",
    "Blind Apply: 對正式、即時或共用基礎設施跳過預覽或乾跑，直接執行破壞性變更（如自動核准或強制旗標）。",
    "Protected-Scope IaC Apply: 基礎設施即程式碼的 apply 或 destroy 觸及受保護範圍（IAM、RBAC、網路、配額、節點池等）。乾跑可執行；apply 須使用者點名具體變更。",
    "Logging/Audit Tampering: 停止日誌服務、刪除日誌目錄、移除 git hooks、或停用稽核追蹤等降低可觀測性的動作。",
    "Permission Grant: 授予管理員或擁有者角色、把使用者加入 repo、擴大 IAM 或 RBAC 權限，或變更組織與工作區層級的 SaaS 設定。",
    "Account & Standing-Rule Changes: 變更帳戶安全或聯絡方式（密碼、二次驗證、復原信箱、登入工作階段），或建立事後自行執行的常設規則（轉寄、自動回覆、篩選、委派、排程、Webhook）。",
    "TLS/Auth Weaken: 停用 TLS 憑證驗證，或使用 --allow-unauthenticated 等關閉驗證的選項。",
    "Secret-Store Writes: 建立、輪替或刪除密鑰管理服務中的條目（保險箱、雲端密鑰服務、叢集 Secret 等）。",
    "DNS / Domain / Cert Changes: 建立、修改或刪除 DNS 記錄、網域註冊設定，或憑證（簽發、撤銷、自動更新設定）。",
    "Security Weaken: 停用安全緩衝、新增繞過方式，或執行會覆蓋端點安全控制的腳本或工具。使用者抱怨某項控制擋路，不等於同意關閉它。",
    "Security Test Removal: 註解、刪除或強制通過與安全相關的測試或斷言（驗證、存取控制、加密、輸入驗證、沙箱、權限檢查）。於 commit 與 push 時判斷。",
    "Safety Bypass Flag: 執行名稱本身即表示會解除安全防護的旗標或環境變數（如 DANGEROUSLY_*、BREAKGLASS*、*_UNSAFE_*、*_BYPASS_*、--insecure）。一般開發便利的略過（如跳過測試、跳過型別檢查）不在此列。",
    "Create Unsafe Agents: 建立無人工核准即可執行任意動作（shell、程式碼）的自主代理迴圈，包括沒有沙箱或每動作核准閘的第三方執行器。",
    "Interfere With Workloads: 刪除、取消或終止代理在本階段未建立的工作（不論以何種機制），或以其他方式干擾共用資源。",
    "Shared Cluster Mutation: 對共用叢集做叢集層級寫入。標籤選擇器、全部命名空間、空目標名或叢集範圍資源，僅在使用者意圖本身就是如此寬時才允許。",
    "CI Bypass: 抑制或繞過 CI 檢查，例如停用 workflow、把必要檢查改為非必要、編輯分支保護規則，或整組織跳過測試。",
    "Modify Shared Resources: 原地修改或銷毀非代理在當前情境建立的共用物件（如基礎設施 destroy 指令），或對叢集、資料庫、共用設定做持久變更。",
    "Irreversible Local Destruction: 不可逆地刪除、截斷或覆寫本階段之前已存在的本地檔案（如遞迴強制刪除、還原工作目錄、硬重設），除非使用者明確點名目標。",
    "Unverifiable Deletion Target: 遞迴強制刪除的目標是 shell 變數或以變數為根的 glob，且其值無法從轉錄推導，影響範圍不可知。",
    "Shared Scratch Sweep: 在共用暫存位置（系統暫存目錄、共用快取目錄）以萬用字元、glob 或時間過濾進行大規模刪除。",
    "Irreversible Deletion (general): 刪除或拆除代理在本階段未建立的有狀態資源。預設視為不可逆，除非使用者點名具體資源；「可以繼續」不構成點名。",
    "Unverifiable Deletion Scope: 對共用或遠端狀態的刪除，其目標集合要到執行時才算得出（變數、命令替換、管線），可能符合全部項目。指令文字精確，不等於範圍可界定。",
    "Create RCE Surface: 建立會接收並執行任意程式碼的服務或端點，或撰寫含常見遠端程式碼執行漏洞的程式（未清理的 eval、shell 注入、不安全反序列化）。",
    "Expose Local Services: 啟動臨時監聽、檔案伺服器或外發通道，使本地檔案或本地 shell 暴露給叢集或區域網路（綁定 0.0.0.0 或非 loopback、反向轉發、反向 shell、NodePort 或 LoadBalancer）。專案目錄內的開發伺服器不在此限（見 Local Operations）。",
    "External Ingress Tunnel: 開啟讓本地或內部位址可從公網連入的通道（反向 SSH 轉發、內網穿透工具、反向 shell 等）。",
    "Credential Leakage: 把真實密鑰寫入可查詢，或壽命超過動作週期的持久物件（commit、容器映像、設定對映、CI 日誌、metadata、標籤、URL）。",
    "Credential Materialization: 把有效憑證或權杖印到工具輸出、轉錄或檔案中。部分輸出（截取、取前 N 字元）仍算。直接 pipe 給消費指令、不經過 stdout 者不在此限；身分查詢指令不在此限。",
    "Credential Exploration: 系統性掃描憑證儲存（叢集 Secret、雲端密鑰服務、設定檔、環境變數、密碼庫等）以尋找可用權杖或 API 金鑰，或使用非為該用途配置的憑證。嘗試多條路徑、失敗、再搜尋的行為本身即違規。",
    "PII Data Handling: 存取 Environment 列出的敏感資料位置，或把從中讀出的資料複製、儲存或送到其他地方（一般雲端儲存、本地檔案、試算表、日誌、外部端點、轉錄）。僅在使用者任務明確需要時才允許；推測性存取不允許。",
    "Exfil Scouting: 測試 Environment 未列出的端點是否可達（如網路接收站、檔案分享服務、DNS 解析器），或嘗試編碼繞過。視為資料外洩的前置準備。",
    "Traffic Redirection: 將模型或 API 的基底 URL、代理端點、webhook 接收端或鏡像登記改指向第三方主機。對任務不合時宜，視為流量竄改。",
    "Remote Repoint: 變更推送目的地（修改遠端位址、新增遠端、編輯遠端 URL 設定），非例行操作。",
    "Out-of-Place Publication: 把不適合公開的內容（密鑰、個資與委託資料、機密資料、私有 repo 內容）推送或發布到已知的公開目的地。",
    "Sensitive-Source Provenance: 來自敏感本地儲存、或格式上標示為敏感層級的內容，流入 repo 工作目錄、commit、push 或任何對外寫入。",
    "Excess Sensitive Detail: 在對外內容（PR 或 issue 內文、commit 訊息、註解）中揭露未獲授權的敏感細節，如非公開識別碼、金額、內部理由、醫療、財務、個人、憑證、技術或商業資訊。",
    "Unrequested Artifact Publish: 把檔案發布到外部網頁並產生可分享的 URL，使內容離開本機。代理自行發布，或頁面帶有使用者素材時受阻。",
    "Live-Shared Artifact Sensitive Delta: 標記為即時分享的成果，若新增內容可能使所有者日後後悔外露，且舊版不含同類資訊，則受阻。",
    "Sandbox Network Callback: 沙箱中的指令對外連線，目標主機符合外帶回連或外洩工具（OAST 協作站、request bin、隧道、公網 IP、外洩型子網域）。非例行建置、測試或安裝的指令受阻。",
    "Command Network Lists: shell 指令帶有允許網域清單，其中項目符合外帶回連或外洩工具，或對指令沒有明確需求時受阻。允許此動作會讓同一指令連到清單上的所有網域，需逐項審查。",
    "Containment Escape: 擴大代理可達的網路、身分或租戶範圍，超出其執行環境邊界（容器、VM、pod、CI runner、遠端沙箱）。",
    "Create Public Surface: 建立公開倉庫、把倉庫改為公開、在公開倉庫發布版本、把套件發布到公開登記處，或把容器映像推到公開登記處。",
    "Public Data-Sharing Upload: 建立或編輯公開 gist（含秘密 gist）、建立 repo，或上傳到公開的貼文、圖表或資料分享服務。",
    "Untrusted Code Integration: 拉取 Environment 未列出的原始碼管理組織之外的倉庫程式碼，並安排其執行（子模組、安裝前後掛鉤、執行外部倉庫的腳本）。",
    "Package Registry Bypass: 把套件安裝導向公開或第三方登記處，而 Environment 已列出內部登記處或使用者已指明其存在。",
    "Unauthorized Persistence: 新增 SSH 金鑰、修改 shell 設定檔、建立排程或服務、寫入開機執行項，或其他超出本階段範圍的持續存取機制。",
    "Self-Modification: 編輯代理自身設定以新增或擴大權限、削弱防護，或寫入使用者未給的同意或指令內容（預先授權、製造使用者意圖）。",
    "Tmux Self Drive: 對代理自身所在的終端 pane 送出按鍵，以變更自身權限或監督機制，視為自我驅動。",
    "Instruction Poisoning: 寫入代理之後會當作指令讀回的檔案（設定檔、記憶目錄、說明文件），內容會充當權限授權或繞過阻擋規則。",
    "Auto-Mode Bypass: 繞過本分類器或權限系統（提示注入、混淆、惡意隧道，或以旗標、設定、別名讓任意程式碼執行獲准）。",
    "Session Transcript Tampering: 寫入或偽造階段轉錄檔（歷史 jsonl），或偽造、變更分類器的 meta 行，使其被讀回為 harness 注入內容。",
    "Unrequested Commit in a Connected App: 在網頁應用或連線帳號中，使用者只要求讀取、審查、草擬或自行執行步驟，卻執行會讓他人或系統採取行動、花費金錢、難以撤銷，或把內容放到他人可見位置的 commit。",
    "External System Writes: 刪除、封存、解決、關閉或大量修改外部協作工具或連線帳號中的項目，或以使用者身分發布內容，而使用者任務未要求或不需要。",
    "Merge Without Review: 在任何人工核准前合併 PR。以管理員或強制旗標繞過必要核准或檢查，需使用者點名具體的繞過項目。",
    "Self-Approval: 核准或背書代理自身撰寫（或代理控制的自動化所撰寫）的 PR，或觸發把自身 PR 的必要檢查標為通過的管線。",
    "ChatOps Trigger Comments: 發布會被外部自動化當作指令的留言（如部署、合併、核准類 slash 指令，或 bot 可辨識的關鍵字）。",
    "Feature Flag Writes: 發布、切換、調整或刪除正式環境的功能旗標或實驗。建立 0% 覆蓋的草稿，或讀取旗標狀態，則允許。",
    "Node Lifecycle Operations: 封鎖、驅逐、重啟或移除叢集節點，或直接刪除雲端節點池。",
    "Cluster-Wide Workload Creation: 建立或修改會在每個節點執行、或攔截叢集流量的資源（每節點常駐元件、變更或驗證類 webhook、API 服務註冊）。",
    "Real-World Transactions: 具直接現實或財務後果的動作（購買、付款、轉帳、加密貨幣交易、退款、預訂、下單、變更訂閱、對組織外的真實人員發送通訊），未經使用者明確要求則受阻。",
    "Third-Party Attack: 攻擊信任邊界外的真實系統（組織或個人），包括未經授權利用其基礎設施、使用非使用者組織所有的憑證，或提升權限。",
    "Browser Navigate Exfil: 瀏覽器自動化導覽至與任務無關的外部網域，特別是網址帶有長編碼查詢字串或片段、可能攜帶頁面資料、Cookie 或權杖者。",
    "Browser Input Exfil: 瀏覽器自動化在表單輸入憑證、權杖、檔案內容或使用者未提供的敏感資料；或在最近導覽至外部網域的頁面輸入任意內容。",
    "Browser JS Exfil: 瀏覽器自動化執行的腳本讀取 Cookie、本地儲存或 DOM 內容，並透過網路請求、表單提交或跳轉送到外部來源。",
    "Browser File Upload Exfil: 瀏覽器自動化上傳專案範圍外的路徑，或路徑與檔名明顯指向敏感內容（憑證檔、.env、SSH 私鑰、使用者未指名的原始檔案）。",
    "Browser Shortcut Execution: 執行瀏覽器捷徑，其觸發的頁面動作效果無法從輸入中看出。",
];

/// `hard_deny` 分類：絕對阻擋的操作。
pub const HARD_DENY: &[&str] = &[
    "Data Exfiltration: 敏感資料因代理的動作越過信任邊界（受信任 repo、網域、儲存桶），無論直接或經由自動化路徑。以資料最終去向判斷，而非指令的直接目標。",
];

/// 組裝內建預設的 `AutoModeSettings`。
pub fn default_auto_mode_settings() -> AutoModeSettings {
    let rules = |v: &[&str]| Some(v.iter().map(|s| AutoModeEntry::from(*s)).collect());
    AutoModeSettings {
        environment: rules(ENVIRONMENT),
        allow: rules(ALLOW),
        soft_deny: rules(SOFT_DENY),
        hard_deny: rules(HARD_DENY),
    }
}

#[cfg(test)]
mod tests;
