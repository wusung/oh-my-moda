#!/usr/bin/env -S python3 -I
"""正式版安裝：promote 之後把本機主執行檔換成 GitHub Release 的正式版 asset（只用標準庫）。

背景（使用者 2026-12-09：「為什麼 swe-ommd 都裝 rc1 版本，能不能調整為 release 版」）：release.sh --promote 只打 tag、不重新部署，
主執行檔 ~/.cargo/bin/ommd 仍是 rc 建置（--version 顯示 X.Y.Z-rc.N）。tag 推上去後 .github/workflows/release.yml 從同一個 commit
以 OMMD_VERSION=X.Y.Z 建出 ommd-vX.Y.Z-x86_64-unknown-linux-gnu.tar.gz（附 .sha256 與 build provenance attestation）。

用法：install_release.py [--root <repo>] [--tag vX.Y.Z] [--verify-only] [--no-reload]
  呼叫端：推進器規則 1g（pump.sh 每輪一次，直到 OK）；--verify-only 供人工唯讀實測（下載＋驗證，不安裝、不寫狀態與 log）。

目標版號：--tag，否則本機最新的主線正式版 tag（vX.Y.Z，扣除 hotfix 帳本 ~/.local/state/oh-my-moda/release/hotfix-lines 的版號，
  與 lib-release.sh latest_mainline_final 相同）。只處理主執行檔；並行槽 lines/v*/ 不在範圍。

是否覆蓋（主執行檔目前的版號＝~/.local/state/oh-my-moda/deployed.json 的 semver，且主執行檔 sha256 須與紀錄的 sha256 相符）：
  semver 解析為 (X, Y, Z, 正式版=1／rc=0, N)，依 semver 優先序比較（X.Y.Z-rc.N < X.Y.Z）：
  - 目前 < 目標（例：0.4.0-rc.1 < 0.4.0、0.3.0 < 0.4.0）→ 安裝；
  - 目前 = 目標 → 已是正式版，記 installed；
  - 目前 > 目標（例：下一版 0.5.0-rc.1 已部署到主執行檔）→ 不覆蓋，記 kept；
  - semver 空（手動部署 main，不是出版部署）→ 不覆蓋，記 kept；
  - deployed.json 不存在或壞、semver 格式不明、主執行檔不存在或 sha256 與紀錄不符（被手動換過）→ FAIL，不覆蓋。
  安裝前在 release.sh 的出版鎖（docs/coordination/.release.lock，flock -n）內重新判斷一次；鎖被占用 → WAIT。

驗證（任一不過 → FAIL，現有執行檔不動；全部在 mktemp 暫存目錄）：
  1. gh release view v<X.Y.Z>：Release 不存在、draft、asset（tar.gz 與 .sha256）未上傳完成 → WAIT（release workflow 需要幾分鐘）；
     Release 標成 prerelease、asset 超過 200 MiB → FAIL。
  2. Release 的 tag 在 GitHub 上指向的 commit（gh api repos/<repo>/commits/refs/tags/v<X.Y.Z>）＝本機 tag v<X.Y.Z>^{commit}。
  3. 下載（gh release download）→ sha256 與 .sha256 檔（恰一行、檔名相符）相同，GitHub 提供 asset digest 時也須相同。
  4. gh attestation verify <tar> --repo wusung/oh-my-moda --cert-identity-regex（簽署者＝本 repo release.yml，
     ref＝refs/tags/v<X.Y.Z> 或 workflow_dispatch 補建時的 refs/heads/main）--deny-self-hosted-runners，結束碼 0。
  5. tar 內恰好一個一般檔 ommd（≤ 200 MiB），解到暫存目錄；只在暫存目錄執行 `ommd --version`（有 bwrap 時在隔離環境：
     --unshare-all、唯讀 /usr、無 HOME），輸出以 ommd_version.py 解析出的版號須完全等於 X.Y.Z
     （「oh-my-moda-cli <X.Y.Z>」或「<X.Y.Z> (oh my jet)」，REBRAND-version-check 2026-12-22）。不執行任何其他 ommd 指令。

安裝（沿用 deploy-ommd.sh 的回滾機制，替換後 `deploy-ommd.sh --rollback` 退回 rc）：
  ~/.cargo/bin/ommd → ommd.prev、deployed.json → deployed.json.prev（各以暫存檔＋rename 寫入）；
  新執行檔寫到同目錄暫存檔、0755、再驗 sha256 → os.replace（原子）；deployed.json 以暫存檔＋os.replace 寫入：
  hash 沿用（同一 commit；推進器回歸／changelog 規則以 hash 為鍵，不重跑）、semver=X.Y.Z、version、sha256（64 碼）、
  source=github-release-v<X.Y.Z>、release_asset、promoted_from=<原 semver>。
  之後背景執行 scripts/swe-ommd-reload.sh（SWE_OMMD_RELOAD_FORCE=1：hash 相同也讓 swe-ommd 換上正式版）；--no-reload 不執行。

狀態檔 ~/.local/state/oh-my-moda/release-install.json：{"version","result":installed|kept|wait|fail,"detail","time"}。
  同一版號已 installed／kept → 直接 OK（不連網）；FAIL 後 FAIL_COOLDOWN（1800）秒內不重試（印 FAIL 冷卻中）。
  使用者 --rollback 之後狀態仍是 installed，不會再自動裝回（尊重手動回滾）；下一個正式版照常處理。
log：docs/coordination/patrol.log 一行「<時間> [release] 正式版安裝 v<X.Y.Z>：…」（OK、kept、FAIL 每次；WAIT 只在同版號第一次）。

最後一行：`INSTALL OK v<X.Y.Z> <說明>`（exit 0）｜`INSTALL WAIT v<X.Y.Z> <原因>`（exit 0）｜`INSTALL FAIL [v<X.Y.Z>] <原因>`（exit 1）。
測試：scripts/tests/test_install_release.py（假 gh；涵蓋 sha 不符、attestation 失敗、版號不符、WAIT、本機較新 rc 不覆蓋、替換後可回滾）。
"""
import argparse
import fcntl
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
import ommd_version  # noqa: E402

ROOT = "/home/ubuntu/Workspace/oh-my-moda"
REPO = "wusung/oh-my-moda"
PKG = ommd_version.PKG
TRIPLE = "x86_64-unknown-linux-gnu"
BIN = "ommd"
MAX_BYTES = 200 * 1024 * 1024
FAIL_COOLDOWN = 1800
GH_TIMEOUT = 120
DL_TIMEOUT = 600
VER_RE = re.compile(r"^(\d+)\.(\d+)\.(\d+)(?:-rc\.(\d+))?$")
FINAL_TAG_RE = re.compile(r"^v(\d+\.\d+\.\d+)$")
SHA_RE = re.compile(r"^[0-9a-f]{64}$")


class Wait(Exception):
    pass


class Fail(Exception):
    pass


def parse_ver(s):
    """'X.Y.Z' → (X, Y, Z, 1, 0)；'X.Y.Z-rc.N' → (X, Y, Z, 0, N)；其他 → None（semver 優先序：rc < 正式版）。"""
    m = VER_RE.match(s or "")
    if not m:
        return None
    x, y, z, rc = m.groups()
    return (int(x), int(y), int(z), 0 if rc is not None else 1, int(rc or 0))


def decide(current, target):
    """主執行檔目前的 semver（deployed.json）vs 目標正式版 → install｜installed｜kept：<原因>｜fail：<原因>。"""
    t = parse_ver(target)
    if current == "":
        return "kept", "主執行檔是手動部署（deployed.json semver 空，非出版部署），不覆蓋"
    c = parse_ver(current)
    if c is None:
        return "fail", f"deployed.json semver 格式不明（{current[:40]!r}），不覆蓋"
    if c == t:
        return "installed", f"主執行檔已是正式版 {target}"
    if c > t:
        return "kept", f"主執行檔 {current} 比正式版 {target} 新，不覆蓋"
    return "install", f"主執行檔 {current} 比正式版 {target} 舊"


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def run(argv, timeout=GH_TIMEOUT, **kw):
    try:
        return subprocess.run(argv, capture_output=True, text=True, errors="replace", timeout=timeout, check=False,
                              stdin=subprocess.DEVNULL, **kw)
    except subprocess.TimeoutExpired as e:
        raise Wait(f"{os.path.basename(argv[0])} {argv[1] if len(argv) > 1 else ''} 逾時 {timeout}s") from e
    except OSError as e:
        raise Fail(f"無法執行 {argv[0]}：{e}") from e


def first_line(s, n=160):
    s = (s or "").strip().splitlines()
    return re.sub(r"[\x00-\x1f\x7f`]", "", s[0])[:n] if s else ""


def git(root, *args):
    r = run(["git", "-C", root, *args], timeout=60)
    return r.stdout.strip() if r.returncode == 0 else None


class Paths:
    def __init__(self, root):
        home = os.path.expanduser("~")
        self.root = root
        self.state = os.path.join(home, ".local", "state", "oh-my-moda")
        self.stamp = os.path.join(self.state, "deployed.json")
        self.status = os.path.join(self.state, "release-install.json")
        self.hotfix = os.path.join(self.state, "release", "hotfix-lines")
        self.bindir = os.path.join(home, ".cargo", "bin")
        self.binpath = os.path.join(self.bindir, BIN)
        self.coord = os.path.join(root, "docs", "coordination")
        self.log = os.path.join(self.coord, "patrol.log")
        self.lock = os.path.join(self.coord, ".release.lock")
        self.reload = os.path.join(root, "scripts", "swe-ommd-reload.sh")


def latest_mainline_final(p):
    out = git(p.root, "tag", "-l", "v*")
    if out is None:
        raise Fail(f"讀不到 {p.root} 的 tag")
    try:
        with open(p.hotfix, encoding="utf-8") as f:
            hot = {ln.strip() for ln in f if ln.strip()}
    except OSError:
        hot = set()
    finals = [m.group(1) for m in map(FINAL_TAG_RE.match, out.split()) if m and m.group(1) not in hot]
    return max(finals, key=parse_ver) if finals else None


def write_atomic(path, data, mode=0o644):
    d = os.path.dirname(path)
    fd, tmp = tempfile.mkstemp(prefix=f".{os.path.basename(path)}.", dir=d)
    try:
        with os.fdopen(fd, "wb") as f:
            f.write(data)
        os.chmod(tmp, mode)
        os.replace(tmp, path)
    except BaseException:
        if os.path.exists(tmp):
            os.unlink(tmp)
        raise


def copy_atomic(src, dst):
    d = os.path.dirname(dst)
    fd, tmp = tempfile.mkstemp(prefix=f".{os.path.basename(dst)}.", dir=d)
    os.close(fd)
    try:
        shutil.copy2(src, tmp)
        os.replace(tmp, dst)
    except BaseException:
        if os.path.exists(tmp):
            os.unlink(tmp)
        raise


def read_json(path):
    with open(path, encoding="utf-8") as f:
        d = json.load(f)
    if not isinstance(d, dict):
        raise ValueError("不是 JSON 物件")
    return d


def current_main(p):
    """→ (deployed.json 內容, semver)；紀錄壞或主執行檔與紀錄不符 → Fail。"""
    try:
        d = read_json(p.stamp)
    except FileNotFoundError as e:
        raise Fail(f"沒有部署紀錄 {p.stamp}，無法判定主執行檔版本，不覆蓋") from e
    except (OSError, ValueError) as e:
        raise Fail(f"部署紀錄 {p.stamp} 讀取失敗（{e}），不覆蓋") from e
    if str(d.get("bin") or BIN) != BIN:
        raise Fail(f"部署紀錄的執行檔名 {str(d.get('bin'))[:20]!r} 不是 {BIN}，不覆蓋")
    if not os.path.isfile(p.binpath):
        raise Fail(f"主執行檔 {p.binpath} 不存在，不覆蓋")
    want = str(d.get("sha256") or "")
    if not re.fullmatch(r"[0-9a-f]{16,64}", want) or not sha256_file(p.binpath).startswith(want):
        raise Fail(f"主執行檔 {p.binpath} 的 sha256 與部署紀錄不符（可能被手動替換），無法判定版本，不覆蓋")
    return d, str(d.get("semver") or "")


# ── 下載與驗證 ─────────────────────────────────────────────────────────────
def gh_json(args, what):
    r = run(["gh", *args])
    if r.returncode != 0:
        raise Wait(f"{what}：{first_line(r.stderr) or f'gh exit {r.returncode}'}")
    try:
        return json.loads(r.stdout)
    except ValueError as e:
        raise Wait(f"{what}：輸出不是 JSON") from e


def sandbox_version(exe, workdir):
    """只在暫存目錄執行 `<exe> --version`（有 bwrap 就隔離：無網路、無 HOME、唯讀 /usr）。"""
    env = {"PATH": "/usr/bin:/bin"}
    bw = shutil.which("bwrap", path="/usr/bin:/bin")
    if bw:
        argv = [bw, "--unshare-all", "--die-with-parent"]
        for d in ("/usr", "/bin", "/lib", "/lib64"):   # 同 deploy-ommd.sh：唯讀系統目錄（merged-usr 的 symlink 由 bwrap 解析）
            if os.path.exists(d):
                argv += ["--ro-bind", d, d]
        argv += ["--ro-bind", exe, "/ommd", "--tmpfs", "/tmp", "--chdir", "/tmp", "/ommd", "--version"]
    else:
        argv, env["HOME"] = [exe, "--version"], workdir
    try:
        r = run(argv, timeout=30, env=env, cwd=workdir)
    except Wait as e:   # 卡住的執行檔不是暫時性問題
        raise Fail(f"暫存目錄內 ommd --version 逾時（{e}）") from e
    if r.returncode != 0:
        raise Fail(f"暫存目錄內 ommd --version 失敗（exit {r.returncode}：{first_line(r.stderr or r.stdout, 80)}）")
    return r.stdout.strip()


def fetch_verify(p, ver, commit, work):
    """下載 v<ver> 的 asset 到 work 並驗證 → dict(exe, sha256, asset, version)。"""
    tag = f"v{ver}"
    asset = f"ommd-{tag}-{TRIPLE}.tar.gz"
    if not shutil.which("gh"):
        raise Fail("沒有 gh")
    rel = gh_json(["release", "view", tag, "--repo", REPO, "--json", "tagName,isDraft,isPrerelease,assets"],
                  f"GitHub Release {tag} 尚未可用")
    if rel.get("tagName") != tag:
        raise Fail(f"GitHub Release tagName {str(rel.get('tagName'))[:40]!r} 不是 {tag}")
    if rel.get("isDraft"):
        raise Wait(f"GitHub Release {tag} 仍是 draft")
    if rel.get("isPrerelease"):
        raise Fail(f"GitHub Release {tag} 標成 prerelease（正式版不應是）")
    assets = {a.get("name"): a for a in rel.get("assets") or [] if isinstance(a, dict)}
    for n in (asset, asset + ".sha256"):
        if n not in assets or assets[n].get("state", "uploaded") != "uploaded":
            raise Wait(f"GitHub Release {tag} 的 asset {n} 尚未上傳完成（release workflow 建置中）")
    size = assets[asset].get("size")
    if not isinstance(size, int) or size > MAX_BYTES:
        raise Fail(f"asset {asset} 大小 {size!r} 超過上限 {MAX_BYTES}")
    r = run(["gh", "api", f"repos/{REPO}/commits/refs/tags/{tag}", "--jq", ".sha"])
    if r.returncode != 0:
        raise Wait(f"查 GitHub tag {tag} 的 commit 失敗：{first_line(r.stderr)}")
    remote = r.stdout.strip()
    if remote != commit:
        raise Fail(f"GitHub Release {tag} 指向 commit {remote[:12] or '?'}，本機正式版 tag 是 {commit[:12]}")
    dl = os.path.join(work, "dl")
    os.mkdir(dl)
    r = run(["gh", "release", "download", tag, "--repo", REPO, "--pattern", asset, "--pattern", asset + ".sha256",
             "--dir", dl], timeout=DL_TIMEOUT)
    if r.returncode != 0:
        raise Wait(f"gh release download {tag} 失敗：{first_line(r.stderr)}")
    if sorted(os.listdir(dl)) != sorted([asset, asset + ".sha256"]):
        raise Fail(f"下載內容不符（預期 {asset} 與 .sha256）")
    tar, sumf = os.path.join(dl, asset), os.path.join(dl, asset + ".sha256")
    if os.path.getsize(tar) > MAX_BYTES or os.path.getsize(sumf) > 4096:
        raise Fail("下載檔超過大小上限")
    with open(sumf, encoding="utf-8", errors="replace") as f:
        lines = [ln for ln in f.read().splitlines() if ln.strip()]
    m = re.fullmatch(r"([0-9a-f]{64}) [ *](\S+)", lines[0]) if len(lines) == 1 else None
    if not m or m.group(2) != asset:
        raise Fail(f"{asset}.sha256 格式不符（須恰一行「<sha256>  {asset}」）")
    got = sha256_file(tar)
    if got != m.group(1):
        raise Fail(f"sha256 不符：{asset} 實得 {got[:16]}，.sha256 記 {m.group(1)[:16]}")
    digest = str(assets[asset].get("digest") or "")
    if digest and digest != f"sha256:{got}":
        raise Fail(f"sha256 不符：GitHub asset digest {digest[:23]} 與下載檔 {got[:16]} 不同")
    ident = rf"^https://github\.com/{re.escape(REPO)}/\.github/workflows/release\.yml@refs/(tags/{re.escape(tag)}|heads/main)$"
    r = run(["gh", "attestation", "verify", tar, "--repo", REPO, "--cert-identity-regex", ident,
             "--deny-self-hosted-runners"])
    if r.returncode != 0:
        raise Fail(f"attestation 驗證失敗（gh attestation verify exit {r.returncode}：{first_line(r.stderr or r.stdout, 120)}）")
    xdir = os.path.join(work, "x")
    os.mkdir(xdir)
    exe = os.path.join(xdir, BIN)
    try:
        with tarfile.open(tar, "r:gz") as tf:
            members = tf.getmembers()
            if len(members) != 1 or members[0].name not in (BIN, f"./{BIN}") or not members[0].isfile() \
                    or members[0].size > MAX_BYTES:
                raise Fail(f"{asset} 內容不符（須恰好一個一般檔 {BIN}，≤ {MAX_BYTES} 位元組）")
            src = tf.extractfile(members[0])
            with open(exe, "wb") as out:
                shutil.copyfileobj(src, out)
    except (tarfile.TarError, OSError, EOFError) as e:
        raise Fail(f"解開 {asset} 失敗：{e}") from e
    os.chmod(exe, 0o755)
    v = sandbox_version(exe, xdir)
    if not ommd_version.matches(v, ver):
        raise Fail(f"版號不符：asset 內 ommd --version 為「{first_line(v, 60)}」，預期{ommd_version.expected(ver)}")
    return {"exe": exe, "sha256": sha256_file(exe), "asset": asset, "version": v}


# ── 安裝 ────────────────────────────────────────────────────────────────────
def install(p, ver, commit, got, old):
    """沿用 deploy-ommd.sh 的 .prev 機制；原子替換主執行檔與 deployed.json。回傳新紀錄。"""
    try:
        copy_atomic(p.binpath, p.binpath + ".prev")
        copy_atomic(p.stamp, p.stamp + ".prev")
    except OSError as e:
        raise Fail(f"備份 .prev 失敗（{e}），主執行檔未變動") from e
    fd, tmp = tempfile.mkstemp(prefix=f".{BIN}.new.", dir=p.bindir)
    os.close(fd)
    try:
        shutil.copyfile(got["exe"], tmp)
        os.chmod(tmp, 0o755)
        if sha256_file(tmp) != got["sha256"]:
            raise Fail("寫入暫存檔後 sha256 改變，未替換")
        os.replace(tmp, p.binpath)
    except OSError as e:
        raise Fail(f"替換 {p.binpath} 失敗（{e}），主執行檔未變動") from e
    finally:
        if os.path.exists(tmp):
            os.unlink(tmp)
    oh = str(old.get("hash") or "")
    same = re.fullmatch(r"[0-9a-f]{7,40}", oh) and git(p.root, "rev-parse", "-q", "--verify", f"{oh}^{{commit}}") == commit
    rec = {"hash": oh if same else (git(p.root, "rev-parse", "--short", commit) or commit[:8]),
           "time": time.strftime("%F %T"), "bin": BIN, "path": p.binpath, "sha256": got["sha256"],
           "version": got["version"], "semver": ver, "tasks": str(old.get("tasks") or f"RELEASE-v{ver}"),
           "source": f"github-release-v{ver}", "ci_run": "", "ci_why": "", "release_asset": got["asset"],
           "promoted_from": str(old.get("semver") or "")}
    try:
        write_atomic(p.stamp, (json.dumps(rec, ensure_ascii=False, separators=(",", ":")) + "\n").encode("utf-8"))
    except OSError as e:   # 執行檔與紀錄不一致會讓之後每輪都判定「被手動替換」→ 還原執行檔
        copy_atomic(p.binpath + ".prev", p.binpath)
        raise Fail(f"寫入 {p.stamp} 失敗（{e}），已還原主執行檔") from e
    return rec


# ── 狀態、log ──────────────────────────────────────────────────────────────
def log(p, ver, msg):
    os.makedirs(p.coord, exist_ok=True)
    with open(p.log, "a", encoding="utf-8") as f:
        f.write(f"{time.strftime('%F %T')} [release] 正式版安裝 v{ver}：{msg}\n")


def read_status(p):
    try:
        return read_json(p.status)
    except (OSError, ValueError):
        return {}


def save_status(p, ver, result, detail):
    os.makedirs(p.state, exist_ok=True)
    rec = {"version": ver, "result": result, "detail": detail, "time": int(time.time())}
    write_atomic(p.status, (json.dumps(rec, ensure_ascii=False) + "\n").encode("utf-8"))


def reload_swe_ommd(p):
    if not os.path.isfile(p.reload):
        return
    env = dict(os.environ, SWE_OMMD_RELOAD_FORCE="1")
    subprocess.Popen(["bash", p.reload], env=env, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                     stderr=subprocess.DEVNULL, start_new_session=True)


def target(a, p):
    ver = a.tag[1:] if a.tag else latest_mainline_final(p)
    if ver is None:
        return None, None
    commit = git(p.root, "rev-parse", "-q", "--verify", f"refs/tags/v{ver}^{{commit}}")
    if not commit:
        raise Fail(f"本機沒有正式版 tag v{ver}")
    return ver, commit


def attempt(a, p, ver, commit, st):
    """→ (OK, 說明)；Wait／Fail 以例外回報。"""
    if not a.verify_only and st.get("version") == ver and st.get("result") == "fail":
        left = FAIL_COOLDOWN - (int(time.time()) - int(st.get("time") or 0))
        if left > 0:
            raise Fail(f"冷卻中（{left}s 後重試；上次：{st.get('detail', '')}）")
    old, cur = current_main(p)
    kind, why = decide(cur, ver)
    if kind == "fail":
        raise Fail(why)
    if not a.verify_only and kind != "install":
        return kind, why
    with tempfile.TemporaryDirectory(prefix="ommd-release-") as work:
        got = fetch_verify(p, ver, commit, work)
        if a.verify_only:
            return "verify", (f"verify-only：{got['asset']} 執行檔 sha256 {got['sha256'][:16]}、attestation、--version「{got['version']}」、"
                              f"commit {commit[:12]} 皆通過；主執行檔目前 {cur or '（手動部署）'}，判定 {kind}（未安裝）")
        os.makedirs(p.coord, exist_ok=True)
        with open(p.lock, "a", encoding="utf-8") as lk:
            try:
                fcntl.flock(lk, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except OSError as e:
                raise Wait("出版進行中（release.sh 持有 .release.lock），下一輪再裝") from e
            old, cur = current_main(p)          # 鎖內重判：rc 可能剛部署到主執行檔
            kind, why = decide(cur, ver)
            if kind == "fail":
                raise Fail(why)
            if kind != "install":
                return kind, why
            rec = install(p, ver, commit, got, old)
    if not a.no_reload:
        reload_swe_ommd(p)
    return "installed", (f"已安裝 {p.binpath}（{rec['version']}；sha256 {rec['sha256'][:16]}；來源 GitHub Release v{ver} "
                         f"{rec['release_asset']}）；上一版 {rec['promoted_from'] or '?'} 在 {p.binpath}.prev，可 deploy-ommd.sh --rollback")


def main_flow(a, p):
    """→ (OK|WAIT|FAIL, 版號或 None, 說明)；非 --verify-only 時寫狀態檔與 log。"""
    ver, commit = target(a, p)
    if ver is None:
        return "OK", None, "沒有主線正式版 tag，不需安裝"
    st = {} if a.verify_only else read_status(p)
    if st.get("version") == ver and st.get("result") in ("installed", "kept"):
        return "OK", ver, f"已處理（{st['result']}：{st.get('detail', '')}）"
    try:
        kind, why = attempt(a, p, ver, commit, st)
    except Wait as e:
        if not a.verify_only:
            if not (st.get("version") == ver and st.get("result") == "wait"):
                log(p, ver, f"等待：{e}")
            save_status(p, ver, "wait", str(e))
        return "WAIT", ver, str(e)
    except Fail as e:
        if not a.verify_only and not str(e).startswith("冷卻中"):
            save_status(p, ver, "fail", str(e))
            log(p, ver, f"FAIL {e}")
        return "FAIL", ver, str(e)
    if not a.verify_only:
        save_status(p, ver, kind, why)
        log(p, ver, why)
    return "OK", ver, why


class Parser(argparse.ArgumentParser):
    def error(self, message):
        raise Fail(f"用法：install_release.py [--root <repo>] [--tag vX.Y.Z] [--verify-only] [--no-reload]（{message}）")


def main(argv):
    ap = Parser(prog="install_release.py", add_help=False)
    ap.add_argument("--root", default=ROOT)
    ap.add_argument("--tag")
    ap.add_argument("--verify-only", action="store_true")
    ap.add_argument("--no-reload", action="store_true")
    ver = None
    try:
        a = ap.parse_args(argv)
        if a.tag and not FINAL_TAG_RE.match(a.tag):
            raise Fail(f"--tag 須為正式版 vX.Y.Z：{a.tag!r}")
        status, ver, msg = main_flow(a, Paths(os.path.abspath(a.root)))
    except (Wait, Fail) as e:
        status, msg = "FAIL", str(e)
    label = f" v{ver}" if ver else ""
    print(f"INSTALL {status}{label} {msg}")
    return 1 if status == "FAIL" else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
