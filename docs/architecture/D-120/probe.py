"""D-120 原型：由另一個行程持有 PTY 與畫面模擬，ommd 原樣執行互動模式。bwrap（斷網、隔離 HOME、假金鑰）內執行，用法見 run.sh。argv: <情境> <輸出檔>。"""
import sys; sys.path.insert(0, '/site')
import fcntl, glob, http.server, json, os, pty, signal, struct, termios, threading, time
import pyte
sc, out = sys.argv[1:3]; W = '/work/proj'; H = '/work/home'; KEY = 'fake-key-for-local-stub'
for d in (W, H + '/.ommd', '/work/s', '/work/t', '/work/m', '/work/i'): os.makedirs(d)
log = []; note = lambda s: log.append(str(s)); reqs = []; open('/work/managed.json', 'w').write('{}')
class S(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self): self.send_response(404); self.send_header('content-length', '2'); self.end_headers(); self.wfile.write(b'{}')
    def do_POST(self):
        q = json.loads(self.rfile.read(int(self.headers['content-length']))); reqs.append(q); n = len(reqs)
        c = [{'type': 'tool_use', 'id': f't{n}', 'name': 'write', 'input': {'path': f'{W}/marker{n}', 'content': 'x'}}] if n == 1 or (sc == 'two' and n == 2) else [{'type': 'text', 'text': f'ANSWER{n}'}]
        b = json.dumps({'id': 'm', 'type': 'message', 'role': 'assistant', 'model': 'stub', 'content': c, 'stop_reason': 'tool_use' if c[0]['type'] == 'tool_use' else 'end_turn', 'usage': {'input_tokens': 1, 'output_tokens': 1}}).encode()
        self.send_response(200); self.send_header('content-type', 'application/json'); self.send_header('content-length', str(len(b))); self.end_headers(); self.wfile.write(b)
srv = http.server.ThreadingHTTPServer(('127.0.0.1', 0), S); threading.Thread(target=srv.serve_forever, daemon=True).start()
env = {'PATH': '/usr/bin', 'HOME': H, 'TERM': 'xterm-256color', 'LC_ALL': 'C.UTF-8', 'NO_PROXY': '127.0.0.1', 'OMMD_BASE_URL': f'http://127.0.0.1:{srv.server_port}', 'OMMD_AUTH_TOKEN': KEY, 'OMMD_MODEL': 'stub', 'OMMD_TRUST_WORKSPACE': '1', 'OMMD_SESSIONS_DIR': '/work/s', 'OMMD_TMPDIR': '/work/t', 'OMMD_MEMORY_DIR': '/work/m', 'OMMD_INTERRUPT_DIR': '/work/i', 'OMMD_MANAGED_SETTINGS_FILE': '/work/managed.json'}
class Host:
    """監督行程的角色：持有 PTY、把輸出餵給模擬器；輸出超過 20 MB 就終止。"""
    def __init__(s, *args, cols=120, rows=40):
        s.pid, s.fd = pty.fork()
        if s.pid == 0: os.chdir(W); os.execve('/ommd', ['ommd', *args], env)
        s.screen = pyte.HistoryScreen(cols, rows, history=5000, ratio=.001); s.stream = pyte.ByteStream(s.screen); s.bytes = 0; s.lock = threading.Lock(); s.size(cols, rows)
        threading.Thread(target=s.pump, daemon=True).start()
    def pump(s):
        while True:
            try: b = os.read(s.fd, 65536)
            except OSError: return
            if not b: return
            s.bytes += len(b)
            if s.bytes > 20 << 20: os.kill(s.pid, signal.SIGKILL); return
            with s.lock: s.stream.feed(b)
    def size(s, cols, rows):
        with s.lock:
            cut = s.screen.lines - rows  # pyte 縮小時直接丟掉頂端的列；真正的終端機會放進捲動紀錄
            for y in range(max(cut, 0)): s.screen.history.top.append(s.screen.buffer[y].copy())
            s.screen.resize(rows, cols)
        fcntl.ioctl(s.fd, termios.TIOCSWINSZ, struct.pack('HHHH', rows, cols, 0, 0))
    def send(s, b, wait=1.5): os.write(s.fd, b); time.sleep(wait)
    def show(s, t):
        with s.lock:
            rows = [r.rstrip() for r in s.screen.display]; hist = [''.join(l[x].data if x in l else ' ' for x in range(120)).rstrip() for l in s.screen.history.top]
        s.hist = hist; note(f'## {t}（{s.screen.columns}x{s.screen.lines}，捲出 {len(hist)} 列，marker={sorted(os.listdir(W))}，請求 {len(reqs)}，行程 {s.state()}）'); note('\n'.join('  | ' + r for r in rows if r))
    def state(s):
        try: p, st = os.waitpid(s.pid, os.WNOHANG)
        except ChildProcessError: return '已結束'
        return '執行中' if p == 0 else f'結束 {os.waitstatus_to_exitcode(st)}'
    def cpu(s, t, sec=10):
        f = lambda: sum(map(int, open(f'/proc/{s.pid}/stat').read().rsplit(')', 1)[1].split()[11:13]))
        a, b0 = f(), s.bytes; time.sleep(sec); note(f'## CPU {t}：{sec} 秒用 {(f() - a) / os.sysconf("SC_CLK_TCK") / sec:.2%}，輸出 {s.bytes - b0} bytes')
    def kill(s): os.kill(s.pid, signal.SIGKILL); time.sleep(.5)
def last(): return json.dumps(reqs[-1]['messages'], ensure_ascii=False)[-900:]
if sc == 'wait':
    h = Host('run it'); time.sleep(6); h.show('沒有任何終端機接著，等待核准'); h.cpu('等待核准')
    h.size(80, 24); time.sleep(1.5); h.show('接回：改成 80x24'); h.size(40, 15); time.sleep(1.5); h.show('縮到 40x15'); h.size(120, 40); time.sleep(1.5); h.show('放大回 120x40')
    h.send(b'\r', 3); h.show('按 Enter 核准'); note('捲出的列：\n' + '\n'.join('  < ' + r for r in h.hist if r)); h.cpu('閒置'); h.send(b'second\r', 3); h.show('第二個 prompt')
elif sc == 'small':
    h = Host('run it'); time.sleep(5); h.size(30, 9); time.sleep(1.5); h.show('縮到 30x9'); h.size(120, 40); time.sleep(1.5); h.show('放大回 120x40'); h.send(b'\r', 2); h.show('按 Enter')
elif sc == 'leave':
    for name, ks in (('/exit', [b'/exit\r']), ('Ctrl+C 兩次', [b'\x03', b'\x03']), ('Ctrl+D 兩次', [b'\x04', b'\x04']), ('Ctrl+Z', [b'\x1a'])):
        reqs.append({}); h = Host(); time.sleep(4)
        for k in ks: h.send(k, .5)
        time.sleep(1); h.show(name); note('狀態 ' + open(f'/proc/{h.pid}/stat').read().rsplit(')', 1)[1][:3] if os.path.exists(f'/proc/{h.pid}') else '行程不在')
        try: h.kill()
        except ProcessLookupError: pass
elif sc == 'kill':
    for sig in ('KILL', 'TERM'):
        reqs.clear(); h = Host('run it'); time.sleep(5); note(f'## 等待中送 SIG{sig}'); os.kill(h.pid, getattr(signal, 'SIG' + sig)); time.sleep(1)
        f = max(glob.glob('/work/s/*.messages.jsonl'), key=os.path.getmtime); note(open(f).read()[-1500:]); sid = os.path.basename(f).split('.')[0]
        h = Host('--resume', sid); time.sleep(4); h.show('--resume 之後'); h.send(b'next\r', 3); note('下一個請求的 messages：' + last()); h.kill()
elif sc == 'two':
    h = Host('run it'); time.sleep(5); h.send(b'\r\r', 3); h.show('一次送出兩個 Enter：第二個不應核准第二個請求'); h.send(b'\r', 2); h.show('再按 Enter')
open(out, 'w').write(f'情境 {sc}，{os.popen("/ommd --version </dev/null 2>&1 | head -1").read()}' + '\n'.join(log).replace(KEY, '<假金鑰>') + '\n'); os._exit(0)
