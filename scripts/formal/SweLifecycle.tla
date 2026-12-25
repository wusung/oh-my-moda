---------------------------- MODULE SweLifecycle ----------------------------
(* swe tab 派工／停放／關閉生命週期。說明與程式對照見 README.md。 *)
EXTENDS Naturals, FiniteSets, TLC

CONSTANTS
  Tasks,          \* 任務
  Tabs,           \* tab 槽位（大於 Cap 才看得出超額）
  Cap,            \* swe 名額上限（lib-roles.sh）
  DepTasks,       \* 可能出現「前置 PR」的任務
  RedoTasks,      \* backlog 為 Redo 的任務
  FailedTasks,    \* 初始即「PR 已開且被退回」的任務（自動派修的對象）
  EnableCode,     \* swe 是否改碼（名額模型關閉以縮小狀態空間）
  EnableReassign, EnableBg, EnableAsk, EnableFail, EnableLeadSpawn,
  \* ---- 現行程式的防護（拿掉一個＝mutation，驗證性質非空真）----
  G_Cap,          \* swe_slot.py；swe-fix-start.sh、swe-redo-start.sh、herdr-prompt-guard.sh check_cap
  G_AtomicCap,    \* swe_slot.py：名額檢查與預約在同一把鎖內，預約也佔名額
  G_LeadReserve,  \* herdr-prompt-guard.sh check_cap：有 Redo 待派時 lead 不能用最後一個名額
  G_Dedupe,       \* pump.sh ACTIVE_IDS、swe-fix-start.sh
  G_DedupeSeesJob,\* 派工去重會看改派中的任務
  G_Busy,         \* swe_close.py busy()；park_wait.py close_guard
  G_Reassign,     \* swe_close.py reassigned()；park_wait.py close_guard
  G_Status,       \* pump.sh is_idle；park_wait.py evaluate 的 agent_status
  G_FreshStatus,  \* swe_close.py tab_working()：關 tab 前重新查一次 agent_status
  G_DecideGuarded,\* decide 逾時關 tab 也查 busy／reassigned
  G_Dirty,        \* park_wait.py evaluate dirty()
  G_ParkHold,     \* pump.sh park HOLD／CLOSE 後 continue（不催）
  G_DispatchParkAware,  \* 自動派修會看 **等前置 PR：**
  G_Scan,         \* pump.sh 規則 2b 通知 lead
  G_ScanHeadAware,      \* 2b 的「已開 PR」比對 head，不只看紀錄指向本 worktree
  G_ResumeAfterClose,   \* 前置 PR 關閉但原 tab 仍開：通知要求先由原 swe 收尾，lead 不另派
  \* ---- 已知並接受的限制（TRUE／FALSE 對照）----
  F_AtomicClose,        \* 推進器「檢查 → tab close」之間沒有其他人插入；實際上有很短的窗口
  DeferCapExpires       \* 現行：延後超過 BUSY_MAX／REASSIGN_MAX 照關（swe_close.py decide()）

None == "none"

VARIABLES
  tab,      \* [Tabs -> 記錄]
  T,        \* [Tasks -> 記錄]：worktree／PR／派工單狀態
  pump,     \* 推進器：單一行程，讀狀態與動作分兩步
  lead,     \* lead：決定派工 → hook 檢查 → 建 tab
  bad       \* 違規紀錄（history variable）

vars == <<tab, T, pump, lead, bad>>

Closed == [open |-> FALSE, own |-> None, job |-> None, busy |-> FALSE, bg |-> FALSE]
Idle0  == [op |-> "idle", x |-> None, snapIdle |-> FALSE]
LIdle  == [op |-> "idle", t |-> None, x |-> None]

Task0(t) ==
  [dispatched |-> t \in RedoTasks \cup FailedTasks,
   wt |-> "zero",      \* zero（0 commit 乾淨）｜dirty｜commit
   rec |-> IF t \in FailedTasks THEN "cur" ELSE "none",     \* PR 紀錄：none｜cur（Head＝分支）｜old（指向本 worktree，Head 落後）
   pr |-> IF t \in FailedTasks THEN "open" ELSE "none",      \* none｜open｜merged
   vf |-> t \in FailedTasks,       \* verify-fail 比 PR 紀錄新
   failed |-> t \in FailedTasks,   \* 已退回過一次（限制狀態數）
   dep |-> "none",     \* 前置 PR：none｜open｜merged｜closed
   marker |-> FALSE,   \* 最新派工單有 **等前置 PR：**
   declared |-> FALSE, \* ghost：lead 曾宣告本任務要等前置 PR（換派工單也不消失）
   tnew |-> FALSE,     \* 最新派工單比 PR 紀錄新
   asks |-> FALSE,     \* swe 回報無變更請 lead 裁決
   stopped |-> FALSE,  \* lead 裁決停止
   todo |-> FALSE,     \* 2b 已通知 lead、尚未處理
   redoMark |-> FALSE] \* .redo-<ID>

Init ==
  /\ tab = [x \in Tabs |-> Closed]
  /\ T = [t \in Tasks |-> Task0(t)]
  /\ pump = Idle0
  /\ lead = LIdle
  /\ bad = {}

OpenTabs == {x \in Tabs : tab[x].open}
NOpen == Cardinality(OpenTabs)
(* lead 通過 hook 檢查後、tab 建立前，預約佔一個名額 *)
Reserved == IF G_AtomicCap /\ lead.op = "create" THEN 1 ELSE 0
HasCap == ~G_Cap \/ NOpen + Reserved < Cap
Holders(t) == {x \in OpenTabs : tab[x].job = t}
Owners(t) == {x \in OpenTabs : tab[x].own = t}
Parked(t) == T[t].declared /\ T[t].dep = "open"
RedoActive == \E x \in OpenTabs : tab[x].own \in RedoTasks
RedoWaiting == \E t \in RedoTasks : ~T[t].redoMark /\ T[t].pr = "none"
(* 最後一個名額，而且有 Redo 等著派 *)
TakesReserve(t) == RedoWaiting /\ ~RedoActive /\ NOpen + 1 >= Cap /\ t \notin RedoTasks
Reserve == IF RedoActive \/ RedoWaiting THEN 1 ELSE 0      \* lead_slots.py

(* swe_facts.py facts() 的階段判定（簡化） *)
Stage(t) ==
  LET s == T[t] IN
  CASE s.pr = "merged"                           -> "done"
    [] s.rec = "cur" /\ s.vf                     -> "fix"
    [] s.rec = "cur"                             -> "wait"
    [] s.wt = "dirty"                            -> "dev"
    [] s.wt = "zero" /\ s.asks                   -> "decide"
    [] s.wt = "zero"                             -> "dev"
    [] s.rec = "old" /\ ~s.tnew                  -> "wait"      \* handed()：紀錄比派工單新
    [] OTHER                                     -> "handoff"

Finished(t) == Stage(t) \in {"wait", "done"}
Reassigned(x) == tab[x].job # tab[x].own /\ ~Finished(tab[x].job)

NewTab(t) == [open |-> TRUE, own |-> t, job |-> t, busy |-> TRUE, bg |-> FALSE]
(* 開新派工單：舊單的標記不帶過去（swe-fix-start.sh 的範本沒有 **等前置 PR：**） *)
NewTicket(s) == [s EXCEPT !.dispatched = TRUE, !.marker = FALSE, !.tnew = TRUE, !.asks = FALSE, !.todo = FALSE]

DispatchBad(t) == IF Parked(t) THEN {"redispatch"} ELSE {}

(* ---------------- swe agent（行為不受推進器控制） ---------------- *)
SweEdit(x) == /\ EnableCode /\ tab[x].open /\ tab[x].busy
              /\ LET t == tab[x].job IN
                 /\ T[t].pr # "merged" /\ T[t].wt # "dirty"
                 /\ T' = [T EXCEPT ![t].wt = "dirty", ![t].asks = FALSE]
              /\ UNCHANGED <<tab, pump, lead, bad>>

SweCommit(x) == /\ tab[x].open /\ tab[x].busy
                /\ LET t == tab[x].job IN
                   /\ T[t].wt = "dirty"
                   /\ T' = [T EXCEPT ![t].wt = "commit", ![t].rec = IF @ = "cur" THEN "old" ELSE @]
                /\ UNCHANGED <<tab, pump, lead, bad>>

(* task_pr.py open；有前置 PR 未合時 swe 依裁決不開 *)
SweOpenPR(x) == /\ tab[x].open /\ tab[x].busy
                /\ LET t == tab[x].job IN
                   /\ T[t].wt = "commit" /\ T[t].rec # "cur" /\ T[t].dep # "open" /\ T[t].pr # "merged"
                   /\ T' = [T EXCEPT ![t].rec = "cur", ![t].pr = "open", ![t].vf = FALSE, ![t].tnew = FALSE]
                /\ UNCHANGED <<tab, pump, lead, bad>>

SweAsk(x) == /\ EnableAsk /\ tab[x].open /\ tab[x].busy
             /\ LET t == tab[x].job IN
                /\ T[t].wt = "zero" /\ ~T[t].asks /\ T[t].pr = "none"
                /\ T' = [T EXCEPT ![t].asks = TRUE]
             /\ tab' = [tab EXCEPT ![x].busy = FALSE]
             /\ UNCHANGED <<pump, lead, bad>>

SweStop(x) == /\ tab[x].open /\ tab[x].busy
              /\ tab' = [tab EXCEPT ![x].busy = FALSE]
              /\ UNCHANGED <<T, pump, lead, bad>>

(* 被背景工作完成通知等喚醒 *)
SweWake(x) == /\ tab[x].open /\ ~tab[x].busy /\ tab[x].bg
              /\ tab' = [tab EXCEPT ![x].busy = TRUE]
              /\ UNCHANGED <<T, pump, lead, bad>>

BgStart(x) == /\ EnableBg /\ tab[x].open /\ tab[x].busy /\ ~tab[x].bg
              /\ tab' = [tab EXCEPT ![x].bg = TRUE]
              /\ UNCHANGED <<T, pump, lead, bad>>

BgEnd(x) == /\ tab[x].open /\ tab[x].bg
            /\ tab' = [tab EXCEPT ![x].bg = FALSE]
            /\ UNCHANGED <<T, pump, lead, bad>>

(* ---------------- PR / 前置 PR（外部） ---------------- *)
PrMerge(t) == /\ T[t].pr = "open" /\ T[t].rec = "cur" /\ ~T[t].vf /\ T[t].dep # "open"
              /\ T' = [T EXCEPT ![t].pr = "merged"]
              /\ UNCHANGED <<tab, pump, lead, bad>>

PrFail(t) == /\ EnableFail /\ T[t].pr = "open" /\ T[t].rec = "cur" /\ ~T[t].vf /\ ~T[t].failed
             /\ T' = [T EXCEPT ![t].vf = TRUE, ![t].failed = TRUE, ![t].tnew = FALSE]
             /\ UNCHANGED <<tab, pump, lead, bad>>

DepResolve(t) == /\ T[t].dep = "open"
                 /\ \E r \in {"merged", "closed"} : T' = [T EXCEPT ![t].dep = r]
                 /\ UNCHANGED <<tab, pump, lead, bad>>

(* ---------------- 推進器 pump.sh ---------------- *)
Unchanged0 == UNCHANGED <<lead>>

(* pump.sh 一次取得 tab／pane 清單，:76 swe_facts；之後才動作 *)
PumpRead(x) ==
  /\ pump.op = "idle" /\ tab[x].open
  /\ LET t == tab[x].own  st == Stage(t)  idle == ~tab[x].busy IN
     \/ /\ st = "handoff"                                   \* pump.sh
        /\ pump' = [op |-> "park", x |-> x, snapIdle |-> idle]
        /\ UNCHANGED <<tab, T, bad>>
     \/ /\ st \in {"wait", "done"} /\ (G_Status => idle)    \* pump.sh
        /\ (~DeferCapExpires => /\ G_Busy => ~tab[x].bg     \* swe_close.py decide()
                                /\ G_Reassign => ~Reassigned(x))
        /\ pump' = [op |-> "close", x |-> x, snapIdle |-> idle]
        /\ UNCHANGED <<tab, T, bad>>
     \/ /\ st = "decide" /\ (G_Status => idle)              \* pump.sh（逾 SWE_DECIDE_ESC）
        /\ (G_DecideGuarded => ~tab[x].bg /\ ~Reassigned(x))
        /\ pump' = [op |-> "close", x |-> x, snapIdle |-> idle]
        /\ UNCHANGED <<tab, T, bad>>
  /\ Unchanged0

CloseBad(x) ==
  (IF tab[x].bg THEN {"close-bg"} ELSE {}) \cup
  (IF tab[x].busy THEN {"close-working"} ELSE {}) \cup
  (IF Reassigned(x) THEN {"close-reassigned"} ELSE {})

(* herdr tab close（swe_close.py main／pump.sh） *)
PumpDoClose ==
  /\ pump.op = "close"
  /\ pump' = Idle0
  /\ IF tab[pump.x].open /\ (G_FreshStatus => ~tab[pump.x].busy)
       THEN /\ tab' = [tab EXCEPT ![pump.x] = Closed]
            /\ bad' = bad \cup CloseBad(pump.x)
       ELSE UNCHANGED <<tab, bad>>
  /\ UNCHANGED <<T, lead>>

(* park_wait.py evaluate＋close_guard；不是停放 → 照舊催開 PR（pump.sh） *)
PumpPark ==
  /\ pump.op = "park"
  /\ pump' = Idle0
  /\ LET x == pump.x IN
     IF ~tab[x].open THEN UNCHANGED <<tab, T, bad>>
     ELSE LET t == tab[x].own
              parkable == T[t].marker /\ T[t].dep = "open"          \* evaluate: marker＋pr_state
              seenIdle == IF G_FreshStatus \/ F_AtomicClose THEN ~tab[x].busy ELSE pump.snapIdle
              canClose == /\ G_Dirty  => T[t].wt # "dirty"
                          /\ G_Status => seenIdle                    \* 沒有 G_FreshStatus 時用本輪開頭的快照
                          /\ G_Busy     => ~tab[x].bg
                          /\ G_Reassign => ~Reassigned(x)
          IN
          IF parkable /\ canClose
            THEN /\ tab' = [tab EXCEPT ![x] = Closed]
                 /\ bad' = bad \cup CloseBad(x)
                 /\ UNCHANGED T
            ELSE IF (parkable /\ G_ParkHold) \/ tab[x].busy
                   THEN UNCHANGED <<tab, T, bad>>
                   ELSE /\ tab' = [tab EXCEPT ![x].busy = TRUE]      \* push「開 task PR」
                        /\ bad' = bad \cup (IF Parked(t) THEN {"repush"} ELSE {})
                        /\ UNCHANGED T
  /\ UNCHANGED lead

(* 催 dev／fix 階段的閒置 swe（pump.sh） *)
PumpPush(x) ==
  /\ pump.op = "idle" /\ tab[x].open /\ ~tab[x].busy /\ tab[x].job = tab[x].own
  /\ Stage(tab[x].own) \in {"dev", "fix"}
  /\ ~T[tab[x].own].stopped
  /\ tab' = [tab EXCEPT ![x].busy = TRUE]     \* 催 dev／fix 不算「催停放任務」（停放＝已全部提交、只差開 PR）
  /\ UNCHANGED <<T, pump, lead, bad>>

(* pump.sh 規則 10 → swe-fix-start.sh（flock 內檢查＋建立） *)
FixDispatch(t, x) ==
  /\ pump.op = "idle" /\ ~tab[x].open
  /\ T[t].pr = "open" /\ T[t].vf /\ ~T[t].stopped
  /\ G_Dedupe => Owners(t) = {}
  /\ G_DedupeSeesJob => Holders(t) = {}
  /\ G_DispatchParkAware => ~(T[t].marker /\ T[t].dep = "open")
  /\ HasCap
  /\ tab' = [tab EXCEPT ![x] = NewTab(t)]
  /\ T' = [T EXCEPT ![t] = NewTicket(@)]
  /\ bad' = bad \cup DispatchBad(t)
  /\ UNCHANGED <<pump, lead>>

(* pump.sh → swe-redo-start.sh *)
RedoDispatch(t, x) ==
  /\ pump.op = "idle" /\ ~tab[x].open /\ t \in RedoTasks
  /\ ~T[t].redoMark /\ T[t].pr = "none" /\ ~RedoActive /\ HasCap
  /\ tab' = [tab EXCEPT ![x] = NewTab(t)]
  /\ T' = [T EXCEPT ![t] = [NewTicket(@) EXCEPT !.redoMark = TRUE]]
  /\ bad' = bad \cup DispatchBad(t)
  /\ UNCHANGED <<pump, lead>>

(* park_wait.py scan()：MERGED 要原 tab 已關；pr_opened() 只看紀錄指向本 worktree／分支 *)
PrOpened(t) == IF G_ScanHeadAware
                 THEN T[t].rec = "cur" /\ ~T[t].vf
                 ELSE T[t].rec # "none"
PumpScan(t) ==
  /\ G_Scan /\ pump.op = "idle"
  /\ T[t].marker /\ T[t].dep \in {"merged", "closed"}
  /\ ~T[t].todo /\ ~T[t].stopped /\ T[t].pr # "merged"
  /\ T[t].dep = "merged" => Owners(t) = {}   \* CLOSED 不論原 tab 是否開著都通知（PR #778 裁決）
  /\ ~PrOpened(t)
  /\ T' = [T EXCEPT ![t].todo = TRUE]
  /\ UNCHANGED <<tab, pump, lead, bad>>

(* ---------------- lead ---------------- *)
(* lead_msg（lib-roles.sh）：讀到 Pending 可派數之後才開工 *)
LeadRead(t) ==
  /\ EnableLeadSpawn /\ lead.op = "idle" /\ ~T[t].dispatched /\ NOpen < Cap - Reserve
  /\ lead' = [op |-> "check", t |-> t, x |-> None]
  /\ UNCHANGED <<tab, T, pump, bad>>

(* herdr-prompt-guard.sh check_cap：PreToolUse；建 tab 在之後，所以檢查時一併預約 *)
LeadMay == HasCap /\ (G_LeadReserve => ~TakesReserve(lead.t))
LeadCheck ==
  /\ lead.op = "check" /\ LeadMay
  /\ lead' = [lead EXCEPT !.op = "create"]
  /\ bad' = bad \cup (IF TakesReserve(lead.t) THEN {"reserve"} ELSE {})
  /\ UNCHANGED <<tab, T, pump>>

LeadCreate(x) ==
  /\ lead.op = "create" /\ ~tab[x].open
  /\ tab' = [tab EXCEPT ![x] = NewTab(lead.t)]
  /\ T' = [T EXCEPT ![lead.t] = NewTicket(@)]
  /\ lead' = LIdle
  /\ UNCHANGED <<pump, bad>>

LeadGiveUp ==
  /\ lead.op = "check" /\ ~LeadMay
  /\ lead' = LIdle
  /\ UNCHANGED <<tab, T, pump, bad>>

(* 前置 PR 依賴出現，lead 在派工單寫標記（roles.md；park_wait.py marker()） *)
LeadMark(x) ==
  /\ tab[x].open /\ tab[x].job = tab[x].own
  /\ LET t == tab[x].own IN
     /\ t \in DepTasks /\ T[t].dep = "none" /\ T[t].pr # "merged" /\ T[t].rec # "cur"
     /\ T[t].wt = "commit"                       \* 實作已全部提交，只差開 PR
     /\ T' = [T EXCEPT ![t].dep = "open", ![t].marker = TRUE, ![t].declared = TRUE]
  /\ UNCHANGED <<tab, pump, lead, bad>>

(* 以 prompt 改派閒置的 swe（事件 2026-12-23 D-224 → D-217；swe_close.py 檔頭） *)
LeadReassign(x, t2) ==
  /\ EnableReassign /\ tab[x].open /\ ~tab[x].busy /\ Finished(tab[x].own) /\ tab[x].job = tab[x].own
  /\ t2 # tab[x].own /\ T[t2].dispatched /\ T[t2].pr # "merged" /\ ~Finished(t2) /\ Holders(t2) = {}
  /\ tab' = [tab EXCEPT ![x].job = t2, ![x].busy = TRUE]
  /\ UNCHANGED <<T, pump, lead, bad>>

(* lead 處理 2b 通知：合入 → 派新單接續；關閉 → 停止或改做法接續 *)
LeadResume(t, x) ==
  /\ T[t].todo /\ ~tab[x].open /\ HasCap
  /\ G_ResumeAfterClose => Owners(t) = {}
  /\ tab' = [tab EXCEPT ![x] = NewTab(t)]
  /\ T' = [T EXCEPT ![t] = NewTicket(@)]
  /\ UNCHANGED <<pump, lead, bad>>

LeadStop(t) ==
  /\ T[t].todo /\ T[t].dep = "closed"
  /\ T' = [T EXCEPT ![t].todo = FALSE, ![t].stopped = TRUE]
  /\ UNCHANGED <<tab, pump, lead, bad>>

(* ---------------- 規格 ---------------- *)
PumpAct == PumpDoClose \/ PumpPark
Others ==
  \/ \E x \in Tabs : SweEdit(x) \/ SweCommit(x) \/ SweOpenPR(x) \/ SweAsk(x) \/ SweStop(x)
                     \/ SweWake(x) \/ BgStart(x) \/ BgEnd(x) \/ LeadMark(x) \/ LeadCreate(x)
  \/ \E x \in Tabs, t \in Tasks : LeadReassign(x, t) \/ LeadResume(t, x)
  \/ \E t \in Tasks : PrMerge(t) \/ PrFail(t) \/ DepResolve(t) \/ LeadRead(t) \/ LeadStop(t)
  \/ LeadCheck \/ LeadGiveUp

PumpStart ==
  \/ \E x \in Tabs : PumpRead(x) \/ PumpPush(x)
  \/ \E t \in Tasks, x \in Tabs : FixDispatch(t, x) \/ RedoDispatch(t, x)
  \/ \E t \in Tasks : PumpScan(t)

(* F_AtomicClose：推進器動作進行中時，其他角色不得插入 *)
Next ==
  \/ PumpAct
  \/ (F_AtomicClose => pump.op = "idle") /\ (Others \/ PumpStart)

(* 公平性（活性的假設）：推進器已開始的動作會完成；2b 掃描不會永遠輪不到；
   lead 收到通知且有名額時終會處理。swe、PR、前置 PR 沒有公平性假設。 *)
Fairness ==
  /\ WF_vars(PumpAct)
  /\ \A t \in Tasks : SF_vars(PumpScan(t))
  /\ \A t \in Tasks : SF_vars((\E x \in Tabs : LeadResume(t, x)) \/ LeadStop(t))

Spec == Init /\ [][Next]_vars /\ Fairness

(* ---------------- 性質 ---------------- *)
TypeOK == /\ \A x \in Tabs : tab[x].open \in BOOLEAN
          /\ \A t \in Tasks : T[t].wt \in {"zero", "dirty", "commit"}
NoDoubleHold   == \A t \in Tasks : Cardinality(Holders(t)) <= 1
CapRespected   == NOpen <= Cap
NoCloseBg         == "close-bg" \notin bad
NoCloseWorking    == "close-working" \notin bad
NoCloseReassigned == "close-reassigned" \notin bad
NoRedispatchParked == "redispatch" \notin bad
NoRepushParked     == "repush" \notin bad
ReserveKept        == "reserve" \notin bad

(* 停放任務的前置 PR 有結果後，終會：有 swe 接手、或已開出目前版本的 PR、或 lead 明確停止 *)
Waiting(t) == T[t].marker /\ T[t].dep \in {"merged", "closed"} /\ T[t].pr # "merged"
Resolved(t) == Holders(t) # {} \/ T[t].stopped \/ (T[t].rec = "cur" /\ ~T[t].vf) \/ T[t].pr = "merged"
ParkedResumes == \A t \in Tasks : Waiting(t) ~> Resolved(t)

Symm == Permutations(Tabs) \cup Permutations(Tasks \ (RedoTasks \cup FailedTasks))
=============================================================================
