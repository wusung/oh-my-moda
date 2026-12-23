#!/usr/bin/env -S python3 -I
"""驗收回歸的 HOME 設定防護與略過清單（INCIDENT-claude-json-purge，2026-12-20）。

起因：regress-acceptance.sh 跑 tests/acceptance/SA-089.sh 未隔離 HOME，第 42 行 `purge --all -y` 清掉使用者真實
`~/.claude.json` 的 projects（含 Claude Code 信任旗標），2026-12-20 03:13、05:32、06:52 共 3 次。

用法：
  regress_home_guard.py run [--log <patrol.log>] [--accdir <驗收腳本目錄>] [--tag <TaskID>] -- <指令> [參數…]
    工作目錄＝沙盒（regress-acceptance.sh 先 cd 沙盒）；--tag 可帶 `base:<腳本檔名>`（基準執行檔重跑），TaskID 由此推得。
    **隔離 HOME（預設）**：建空的假 HOME（mkdtemp，0700，不放任何複本），以 `MODA_ENV_CHILD_HOME=<假 HOME>` 傳給指令鏈中的
      moda_env.py（金鑰仍以真 HOME 讀，子行程 HOME 換成假 HOME）；結束後刪掉假 HOME（只刪本程式建的暫存目錄）。
      例外：<accdir>/.regress-realhome 列的 TaskID（每行 `<TaskID> <原因>`）用真 HOME。
    執行前把下列 HOME 設定檔各複製一份到私有暫存目錄（目錄 0700、檔案 0600）並記 sha256，執行後比對：
      ~/.claude.json、~/.claude/settings.json、~/.claude/settings.local.json、~/.ommd/settings.json（ommd 使用者設定，
      oh-my-moda-config permission_rules.rs／settings.rs）。不存在的檔案記為「不存在」。
    憑證檔一律不碰（不雜湊、不讀、不複製）：~/.config/litellm-moda/*、~/.config/claude-oauth/*、~/.config/nvidia/*、
      ~/Workspace/.env、~/.ommd/token.json 與任何檔名含 token／key／secret／credential 的檔案（FORBIDDEN、is_forbidden）。
    有改動 → 每個檔印一行 `FAIL HOME-GUARD 改動使用者 HOME 設定 <檔> …`（真 HOME 執行）；
      **隔離 HOME 執行時**（REGRESS-c840e208b，2026-12-23：使用者在 Claude Code 執行 /model 改了 ~/.claude/settings.json，
      假 HOME 下的 D-033 被判 exit 86、中止整輪）：測試子行程碰不到真 HOME，設定改動無法歸因於測試 →
      改印 `HOME-GUARD NOTE 改動使用者 HOME 設定 <檔>（…；無法歸因（假 HOME 下發生，可能是使用者操作），mtime HH:MM:SS；…）`、
      patrol.log 記 `HOME-GUARD <TaskID> NOTE …`；不判 FAIL、不 exit 86、不改指令的 exit code（呼叫端把 NOTE 列進報告
      `## HOME 改動（未歸因）`）。守門本身出錯（另存副本或還原失敗）仍判 FAIL。下列「命中 → exit 86」只適用真 HOME 執行。
    Claude Code 自己的設定（~/.claude.json、~/.claude/settings*.json）只偵測、不寫（coordinator 2026-12-20 裁決：恢復信任旗標屬使用者決定）：
      不還原、不改寫、不搬移 ~/.claude* 底下任何東西；命中 → exit 86（STOP_RC，覆蓋指令的 exit code），呼叫端中止整輪回歸。
      ~/.claude/settings*.json 以 sha256 比對；~/.claude.json 只在「破壞性改動」時命中（真實 Claude Code 工作階段隨時會寫它）——
      檔案消失／不是 JSON 物件、執行前的 projects 條目消失、hasTrustDialogAccepted 由 true 變成非 true；其餘雜湊差異視為並行寫入。
    ommd 自己的 ~/.ommd/settings.json → 真 HOME 執行時以執行前複本覆寫還原（執行前不存在、執行後出現 → 不刪不搬，只判 FAIL）；
      只有它改動時 exit 1（指令本身非 0 時沿用其 exit code）。
      副本一律放 ~/.local/state/oh-my-moda/home-guard/<YYYYmmdd-HHMMSS>-<TaskID>-<檔名>[.before]（目錄 0700、檔案 0600，
      repo 外；不印內容，只在輸出與 patrol.log 寫路徑；HOOK-onfailure-migrate，2026-12-23：07:58 回歸期間 coordinator
      合法改 ~/.ommd/settings.json 被還原且沒留副本）。
      **假 HOME 執行**（rel-triage 2026-12-23 10:44）：無法歸因 → **不還原、保留現值**，只另存「執行前」內容（.before），
      NOTE 寫副本路徑；另存失敗 → FAIL（現值仍保留）。
      **真 HOME 執行**：還原前先另存「改動後」內容；另存失敗 → 不還原（保留改動、判 FAIL）。
      歸因：隔離 HOME 下 → NOTE 行標「無法歸因」、不判 FAIL、不還原；真 HOME 執行（.regress-realhome）→ FAIL 行標
      「可能為測試寫入」、還原（改這個檔的人應先持有 docs/coordination/.regress.lock）。
    **新增路徑（只列路徑、不讀內容）**：執行前後列出 ~/.claude/projects 第一層、~/.moda 與 ~/.ommd 整棵（不跟隨符號連結）的路徑，
      取新增者。可歸因於測試的 → 印 `FAIL HOME-GUARD 測試寫入使用者 HOME ~/<路徑>（…中止本輪回歸）`、exit 86：
        ~/.claude/projects 新增第一層項目名稱不以 `-` 開頭（不是編碼後的絕對路徑），或名稱含沙盒目錄名；
        ~/.moda、~/.ommd 新增路徑含沙盒目錄名或沙盒絕對路徑。
      其餘新增（真實 Claude Code／ommd 工作階段並行寫入）只記 patrol.log `[regress] HOME-GUARD 新增（未判失敗）<TaskID> …`。
      真 HOME 裡的東西一律不刪、不搬。
    無改動 → exit＝指令的 exit code，本程式不印任何東西。
    --log：每個改動在 patrol.log 加一行 `<時間> [regress] HOME-GUARD <TaskID> …`。
    正常結束後刪掉暫存目錄；還原失敗時保留並在輸出寫明路徑（內容只有使用者自己的設定檔複本）。
    **停止（REGRESS-verdict-gate 第 4 點；PR-670 review）**：收到 SIGTERM／SIGINT／SIGHUP（regress_ctl.py stop／supersede 對
      regress-acceptance.sh 的行程群組送 SIGTERM，本程式同群組）不直接結束：把訊號轉送給指令（呼叫端的 `timeout` 未帶
      --foreground、自成行程群組，群組訊號送不到它與其下的驗收腳本）及其行程群組，等指令結束（REGRESS_GUARD_GRACE 秒、預設 10，
      逾時改送 SIGKILL 給該群組），再照上述比對／還原／清理收尾；印 `STOP HOME-GUARD 收到 <訊號>，已停止指令並完成比對`，
      exit＝128＋訊號編號（命中 Claude Code 設定時仍為 86）。指令尚未啟動時收到 → 不啟動，直接收尾。
  regress_home_guard.py skip <驗收腳本目錄> <TaskID>
    讀 <目錄>/.regress-skip（每行 `<TaskID> <原因>`；# 起頭與空行忽略）：列在其中 → 印原因、exit 0；沒列 → exit 1（不印）。
輸出：用法錯 → stderr `HOME-GUARD ERROR <原因>`，exit 2。
"""
import argparse
import hashlib
import json
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

GUARDED = (".claude.json", ".claude/settings.json", ".claude/settings.local.json", ".ommd/settings.json")
CLAUDE_JSON = ".claude.json"
DETECT_ONLY = (".claude.json", ".claude/settings.json", ".claude/settings.local.json")   # Claude Code 的設定：只偵測
STOP_RC = 86
FORBIDDEN_DIRS = (".config/litellm-moda", ".config/claude-oauth", ".config/nvidia")
FORBIDDEN_FILES = ("Workspace/.env", ".ommd/token.json")
FORBIDDEN_WORDS = ("token", "key", "secret", "credential")
SKIP_FILE = ".regress-skip"
REALHOME_FILE = ".regress-realhome"
WATCH_TOP = ".claude/projects"          # 只看第一層
WATCH_TREES = (".moda", ".ommd")        # 整棵
MAX_SHOWN = 5
STOP_SIGNALS = (signal.SIGTERM, signal.SIGINT, signal.SIGHUP)
KEEP_DIR = ".local/state/oh-my-moda/home-guard"   # 還原前另存改動後內容（HOME 相對）


def is_forbidden(rel):
    """rel：HOME 相對路徑。憑證目錄、憑證檔、檔名含憑證字樣 → True（防護絕不碰）。"""
    rel = rel.strip("/")
    name = rel.rsplit("/", 1)[-1].lower()
    return (any(rel == d or rel.startswith(d + "/") for d in FORBIDDEN_DIRS) or rel in FORBIDDEN_FILES
            or any(w in name for w in FORBIDDEN_WORDS))


def guarded_files(home):
    return [(rel, home / rel) for rel in GUARDED if not is_forbidden(rel)]


def sha(p):
    try:
        return hashlib.sha256(p.read_bytes()).hexdigest()
    except FileNotFoundError:
        return None


def snapshot(home, tmp):
    """→ {rel: (sha256|None, 複本路徑|None, mode)}；複本 0600（只讀不還原的 Claude Code 設定檔不複製，~/.claude.json 除外）。"""
    snap = {}
    for i, (rel, p) in enumerate(guarded_files(home)):
        h = sha(p)
        copy = None
        mode = 0o600
        if h is not None and (rel not in DETECT_ONLY or rel == CLAUDE_JSON):   # ~/.claude/settings*.json 只記雜湊；~/.claude.json 複本只供比對條目
            mode = p.stat().st_mode & 0o777
            copy = tmp / f"f{i}"
            fd = os.open(copy, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
            with os.fdopen(fd, "wb") as f:
                f.write(p.read_bytes())
        snap[rel] = (h, copy, mode)
    return snap


def load_obj(path):
    try:
        v = json.loads(Path(path).read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return None
    return v if isinstance(v, dict) else None


def claude_json_damage(before, after):
    """回傳破壞性改動的說明清單（空＝非破壞性）。before／after：dict 或 None。"""
    if before is None:
        return []   # 執行前就不是合法 JSON：無從判斷條目，交給雜湊（不判破壞）
    if after is None:
        return ["檔案消失或不是 JSON 物件"]
    bp, ap = before.get("projects"), after.get("projects")
    bp = bp if isinstance(bp, dict) else {}
    ap = ap if isinstance(ap, dict) else {}
    lost = [k for k in bp if k not in ap]
    trust = [k for k in bp if k in ap and isinstance(bp[k], dict) and bp[k].get("hasTrustDialogAccepted") is True
             and not (isinstance(ap[k], dict) and ap[k].get("hasTrustDialogAccepted") is True)]
    out = []
    if lost:
        out.append(f"projects 少了 {len(lost)} 筆")
    if trust:
        out.append(f"{len(trust)} 筆專案的信任旗標被取消")
    return out


def write_atomic(p, data, mode):
    p.parent.mkdir(parents=True, exist_ok=True)
    fd, tmp = tempfile.mkstemp(dir=p.parent, prefix=f".{p.name}.regress-")
    try:
        with os.fdopen(fd, "wb") as f:
            f.write(data)
        os.chmod(tmp, mode)
        os.replace(tmp, p)
    except BaseException:
        Path(tmp).unlink(missing_ok=True)
        raise


def keep_copy(home, rel, data, tag, suffix=""):
    """把 data（真 HOME：改動後內容；假 HOME：執行前內容，suffix=".before"）另存到 ~/KEEP_DIR
    （目錄 0700、檔案 0600，不印內容）→ 副本路徑。失敗丟 OSError。"""
    d = home / KEEP_DIR
    d.mkdir(parents=True, exist_ok=True)
    os.chmod(d, 0o700)
    tid = "".join(c if c.isalnum() or c in "._-" else "_" for c in task_id(tag))[:60] or "-"
    base = f"{time.strftime('%Y%m%d-%H%M%S')}-{tid}-{rel.replace('/', '_').lstrip('.')}{suffix}"
    for n in range(100):
        dst = d / (base if n == 0 else f"{base}.{n}")
        try:
            fd = os.open(dst, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
        except FileExistsError:
            continue
        with os.fdopen(fd, "wb") as f:
            f.write(data)
        return dst
    raise FileExistsError(str(d / base))


def attribution(p, isolated):
    """改動的歸因說明（只看 mtime，不讀內容）。隔離 HOME：測試子行程 HOME 是假 HOME，無法歸因於測試。"""
    try:
        at = time.strftime("%H:%M:%S", time.localtime(p.stat().st_mtime))
    except OSError:
        at = "?"
    return (f"無法歸因（假 HOME 下發生，可能是使用者操作），mtime {at}" if isolated
            else f"可能為測試寫入：真 HOME 執行，mtime {at}")


def check(home, snap, tag="-", isolated=True):
    """比對；只還原 ~/.ommd 底下的檔（還原前另存改動後內容）。
    隔離 HOME（假 HOME 執行）：設定改動無法歸因於測試 → 記 NOTE（不判 FAIL、不中止）；守門本身出錯（另存／還原失敗）仍 FAIL。
    → (FAIL 說明行清單, NOTE 說明行清單, 還原是否全部成功, 是否命中 Claude Code 設定且須中止)。"""
    fails, notes, ok, stop = [], [], True, False

    def emit(body):
        if isolated:
            notes.append(f"HOME-GUARD NOTE 改動使用者 HOME 設定 {body}")
        else:
            fails.append(f"FAIL HOME-GUARD 改動使用者 HOME 設定 {body}")

    for rel, p in guarded_files(home):
        h0, copy, mode = snap[rel]
        h1 = sha(p)
        if h0 == h1:
            continue
        shown = f"~/{rel}"
        why_src = attribution(p, isolated)
        if rel in DETECT_ONLY:
            if rel == CLAUDE_JSON:
                if h0 is None:
                    continue   # 執行前不存在：無條目可失去
                dmg = claude_json_damage(load_obj(copy), load_obj(p) if h1 is not None else None)
                if not dmg:
                    continue   # 並行的 Claude Code 正常寫入
                why = "、".join(dmg)
            else:
                why = "執行中新建" if h0 is None else ("被刪除" if h1 is None else "內容改變")
            if isolated:
                emit(f"{shown}（{why}；{why_src}；未還原）")
            else:
                stop = True
                emit(f"{shown}（{why}；未還原，交使用者處理；中止本輪回歸）")
            continue
        try:
            if h0 is None:
                emit(f"{shown}（執行中新建；未刪除未搬移，交使用者處理；{why_src}）")
                continue
            what = "被刪除" if h1 is None else "內容改變"
            if isolated:   # 無法歸因：不還原（避免撤銷使用者／其他角色的正常修改），只另存執行前內容
                try:
                    kept = keep_copy(home, rel, Path(copy).read_bytes(), tag, ".before")
                except OSError as e:
                    ok = False   # 保留暫存目錄（內有執行前複本）
                    fails.append(f"FAIL HOME-GUARD 改動使用者 HOME 設定 {shown}（{what}；另存執行前內容失敗："
                                 f"{type(e).__name__}，未還原，保留現值；{why_src}）")
                    continue
                emit(f"{shown}（{what}；未還原，保留現值；執行前內容副本 {kept}；{why_src}）")
            elif h1 is None:
                write_atomic(p, Path(copy).read_bytes(), mode)
                emit(f"{shown}（被刪除；已還原；{why_src}）")
            else:
                try:
                    kept = keep_copy(home, rel, p.read_bytes(), tag)
                except OSError as e:
                    ok = False
                    fails.append(f"FAIL HOME-GUARD 改動使用者 HOME 設定 {shown}（內容改變；另存改動後內容失敗："
                                 f"{type(e).__name__}，未還原，保留改動；{why_src}）")
                    continue
                write_atomic(p, Path(copy).read_bytes(), mode)
                emit(f"{shown}（內容改變；已還原；改動後內容副本 {kept}；{why_src}）")
        except OSError as e:
            ok = False
            fails.append(f"FAIL HOME-GUARD 改動使用者 HOME 設定 {shown}（還原失敗：{type(e).__name__}）")
    return fails, notes, ok, stop


def list_paths(home):
    """→ 路徑集合（HOME 相對）：~/.claude/projects 第一層＋~/.moda、~/.ommd 整棵。只列名稱，不讀內容、不跟隨符號連結。"""
    out = set()
    try:
        out.update(f"{WATCH_TOP}/{n}" for n in os.listdir(home / WATCH_TOP))
    except OSError:
        pass
    for t in WATCH_TREES:
        for d, dirs, files in os.walk(home / t, onerror=lambda e: None):
            rd = os.path.relpath(d, home)
            out.update(f"{rd}/{n}" for n in dirs + files)
    return out


def attributable(rel, sandbox):
    """新增路徑是否可歸因於測試（見檔頭）。sandbox：沙盒絕對路徑（工作目錄）。"""
    name = Path(sandbox).name if sandbox not in ("", "/") else ""
    if rel.startswith(WATCH_TOP + "/"):
        top = rel[len(WATCH_TOP) + 1:]
        return not top.startswith("-") or (bool(name) and name in top)
    return bool(name) and (name in rel or sandbox in rel)


def new_paths(before, after, sandbox):
    """→ (可歸因清單, 其他清單)，皆排序；排除 GUARDED（由 check 處理）。"""
    new = sorted(after - before - set(GUARDED))
    hit = [r for r in new if attributable(r, sandbox)]
    return hit, [r for r in new if r not in hit]


def listed(d, fname, tid):
    """<d>/<fname> 每行 `<TaskID> <原因>`：列到 → 原因字串；沒列或檔案不存在 → None。"""
    if not d:
        return None
    try:
        lines = (Path(d) / fname).read_text(encoding="utf-8").splitlines()
    except OSError:
        return None
    for ln in lines:
        ln = ln.strip()
        if not ln or ln.startswith("#"):
            continue
        t, _, why = ln.partition(" ")
        if t == tid:
            return why.strip() or "（未寫原因）"
    return None


def task_id(tag):
    t = tag.removeprefix("base:")
    for suf in (".sh", ".py"):
        t = t.removesuffix(suf)
    return t


def log_line(logf, msg):
    if not logf:
        return
    try:
        with open(logf, "a", encoding="utf-8") as f:
            f.write(f"{time.strftime('%F %T')} [regress] HOME-GUARD {msg}\n")
    except OSError:
        pass


def send(pid, sig):
    """訊號送給指令本身，再送它的行程群組（`timeout` 自成群組，pgid＝pid）；行程已不在就略過。"""
    for f in (os.kill, os.killpg):
        try:
            f(pid, sig)
        except OSError:
            pass


class Stopper:
    """攔停止訊號：記下訊號並轉送給正在跑的指令；run() 等指令結束（逾時 SIGKILL 該群組）後交回 exit code。"""

    def __init__(self):
        self.sig = None
        self.proc = None
        self.t0 = 0.0
        for s in STOP_SIGNALS:
            signal.signal(s, self.handle)

    def handle(self, sig, _frame):
        if self.sig is None:
            self.sig, self.t0 = sig, time.monotonic()
        if self.proc is not None and self.proc.poll() is None:
            send(self.proc.pid, sig)

    def run(self, cmd, env):
        if self.sig is not None:
            return 128 + self.sig   # 啟動前就收到：不啟動
        self.proc = subprocess.Popen(cmd, env=env)
        if self.sig is not None:    # 啟動與登記之間收到
            send(self.proc.pid, self.sig)
        grace = float(os.environ.get("REGRESS_GUARD_GRACE") or 10)
        while True:
            try:
                return self.proc.wait(timeout=0.5)
            except subprocess.TimeoutExpired:
                if self.sig is not None and time.monotonic() - self.t0 > grace:
                    send(self.proc.pid, signal.SIGKILL)


def cmd_run(a):
    if not a.cmd:
        print("HOME-GUARD ERROR 缺少指令", file=sys.stderr)
        return 2
    home = Path.home()
    sandbox = os.getcwd()
    tid = task_id(a.tag)
    stopper = Stopper()   # 快照前就攔：停止訊號不會讓本程式跳過比對／清理
    tmp = Path(tempfile.mkdtemp(prefix="regress-home-"))   # mkdtemp 建立 0700
    try:
        snap = snapshot(home, tmp)
        before = list_paths(home)
    except OSError as e:
        shutil.rmtree(tmp, ignore_errors=True)
        print(f"FAIL HOME-GUARD 快照失敗（{type(e).__name__}），未執行")
        log_line(a.log, f"{a.tag} 快照失敗 {type(e).__name__}，未執行")
        return 1
    env = dict(os.environ)
    fake = None
    if listed(a.accdir, REALHOME_FILE, tid) is None:
        fake = Path(tempfile.mkdtemp(prefix=f"regress-fakehome-{tid[:40]}-"))   # 空目錄，不放任何複本
        env["MODA_ENV_CHILD_HOME"] = str(fake)
    try:
        rc = stopper.run(a.cmd, env)
    except OSError as e:
        print(f"HOME-GUARD ERROR 無法執行指令：{type(e).__name__}", file=sys.stderr)
        rc = 127
    finally:
        if fake:
            shutil.rmtree(fake, ignore_errors=True)
    sys.stdout.flush()
    hit, other = new_paths(before, list_paths(home), sandbox)
    fails, notes, ok, stop = check(home, snap, a.tag, isolated=fake is not None)
    if not ok:
        fails.append(f"FAIL HOME-GUARD 執行前複本保留在 {tmp}")
    else:
        shutil.rmtree(tmp, ignore_errors=True)
    for r in hit[:MAX_SHOWN]:
        fails.append(f"FAIL HOME-GUARD 測試寫入使用者 HOME ~/{r}（新增；未刪除未搬移，交使用者處理；中止本輪回歸）")
    if len(hit) > MAX_SHOWN:
        fails.append(f"FAIL HOME-GUARD 測試寫入使用者 HOME 另 {len(hit) - MAX_SHOWN} 筆（中止本輪回歸）")
    stop = stop or bool(hit)
    if stopper.sig is not None:
        name = signal.Signals(stopper.sig).name
        print(f"STOP HOME-GUARD 收到 {name}，已停止指令並完成比對")
        log_line(a.log, f"{a.tag} 收到 {name}，已停止指令並完成比對")
        rc = 128 + stopper.sig
    for line in fails:
        print(line)
        log_line(a.log, f"{a.tag} " + line.removeprefix("FAIL HOME-GUARD "))
    for line in notes:
        print(line)
        log_line(a.log, f"{a.tag} NOTE " + line.removeprefix("HOME-GUARD NOTE "))
    if other:
        log_line(a.log, f"新增（未判失敗）{a.tag} " + "、".join(f"~/{r}" for r in other[:MAX_SHOWN])
                 + (f" 等 {len(other)} 筆" if len(other) > MAX_SHOWN else ""))
    if stop:
        return STOP_RC
    if fails and rc == 0:
        return 1
    return rc


def cmd_skip(a):
    why = listed(a.dir, SKIP_FILE, a.id)
    if why is None:
        return 1
    print(why)
    return 0


def main(argv=None):
    ap = argparse.ArgumentParser(add_help=False)
    sub = ap.add_subparsers(dest="op")
    r = sub.add_parser("run", add_help=False)
    r.add_argument("--log")
    r.add_argument("--tag", default="-")
    r.add_argument("--accdir")
    r.add_argument("cmd", nargs=argparse.REMAINDER)
    s = sub.add_parser("skip", add_help=False)
    s.add_argument("dir")
    s.add_argument("id")
    try:
        a = ap.parse_args(argv)
    except SystemExit:
        print("HOME-GUARD ERROR 用法：run [--log f] [--accdir d] [--tag id] -- <指令…> | skip <目錄> <TaskID>", file=sys.stderr)
        return 2
    if a.op == "run":
        if a.cmd and a.cmd[0] == "--":
            a.cmd = a.cmd[1:]
        return cmd_run(a)
    if a.op == "skip":
        return cmd_skip(a)
    print("HOME-GUARD ERROR 用法：run [--log f] [--accdir d] [--tag id] -- <指令…> | skip <目錄> <TaskID>", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main())
