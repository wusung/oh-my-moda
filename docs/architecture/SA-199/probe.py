"""SA-199：Claude Code /rewind 的行為。在 bwrap（斷網、隔離 HOME、假金鑰）內執行，用法見 run.sh。
argv: <claude> <情境> <輸出檔>。模型是本機 stub：提示為 `<標籤> [[工具, 參數], …]` 時依序呼叫工具，最後回 `done <標籤>`。"""
import http.server, json, os, re, subprocess, sys, threading, time
exe, sc, out = sys.argv[1:4]
W = '/work/proj'; H = '/work/home'; C = H + '/.claude'
for d in (W, C): os.makedirs(d)
log = []; note = lambda s: log.append(s); lock = threading.Lock(); full = [False]
put = lambda p, v: open(p, 'w').write(v if isinstance(v, str) else json.dumps(v))
def text_of(m):
    c = m['content']; return [c] if isinstance(c, str) else [b.get('text', '') for b in c if b['type'] == 'text']
def brief(m):
    c = m['content']; c = [{'type': 'text', 'text': c}] if isinstance(c, str) else c; r = []
    for b in c:
        if b['type'] == 'text':
            t = b['text']
            if t.startswith('<system-reminder>') or t.startswith('# Environment'): continue
            r.append(t[:260].replace('\n', '⏎') + (f'…({len(t)})' if len(t) > 260 else ''))
        elif b['type'] == 'tool_use': r.append(f"[{b['name']}]")
        elif b['type'] == 'tool_result': r.append('[result]')
        else: r.append(f"[{b['type']}]")
    return m['role'][0] + ': ' + ' | '.join(r)
class S(http.server.BaseHTTPRequestHandler):
    protocol_version = 'HTTP/1.1'
    def log_message(self, *a): pass
    def do_GET(self): self.js({'data': []})
    def js(self, v, code=200):
        b = json.dumps(v).encode(); self.send_response(code); self.send_header('content-type', 'application/json'); self.send_header('content-length', str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_POST(self):
        q = json.loads(self.rfile.read(int(self.headers.get('content-length', 0))) or b'{}')
        if 'messages' not in q or 'count_tokens' in self.path: return self.js({'input_tokens': 10})
        ms = q['messages']; main = bool(q.get('tools')) and len(q['tools']) > 3
        last = max((i for i, m in enumerate(ms) if m['role'] == 'user' and any(re.match(r'\w+ \[\[', t) or t.startswith('say ') for t in text_of(m))), default=None)
        tail = ' '.join(text_of(ms[-1])); content = None
        if 'detailed summary' in tail or 'summary of' in tail[:3000]: kind = 'SUMMARY'; content = [{'type': 'text', 'text': '<analysis>a</analysis><summary>STUB-SUMMARY</summary>'}]
        elif main and last is not None:
            kind = 'MAIN'; t = [t for t in text_of(ms[last]) if re.match(r'\w+ \[\[', t) or t.startswith('say ')][-1]
            if t.startswith('say '): content = [{'type': 'text', 'text': 'done ' + t}]
            else:
                tag, js = t.split(' ', 1); steps = json.JSONDecoder().raw_decode(js)[0]
                n = sum(1 for m in ms[last:] if m['role'] == 'user' and isinstance(m['content'], list) and any(b['type'] == 'tool_result' for b in m['content']))
                content = [{'type': 'text', 'text': 'done ' + tag}] if n >= len(steps) else [{'type': 'tool_use', 'id': f'toolu_{tag}{n}{int(time.time()*1000)%100000}', 'name': steps[n][0], 'input': steps[n][1]}]
        else: kind = 'OTHER'; content = [{'type': 'text', 'text': '{"title":"t","isNewTopic":false}'}]
        with lock:
            note(f'REQUEST {kind} n={len(ms)}')
            if kind == 'SUMMARY' or full[0]: [note('    ' + brief(m)) for m in ms]
        if kind == 'SUMMARY': note('    最後一則結尾：' + tail[-420:].replace('\n', '⏎'))
        stop = 'tool_use' if content[0]['type'] == 'tool_use' else 'end_turn'
        msg = {'id': f'msg_{time.time_ns()}', 'type': 'message', 'role': 'assistant', 'model': q['model'], 'content': [], 'stop_reason': None, 'stop_sequence': None, 'usage': {'input_tokens': 10, 'output_tokens': 1}}
        if not q.get('stream'): return self.js({**msg, 'content': content, 'stop_reason': stop})
        ev = [('message_start', {'message': msg})]
        for i, b in enumerate(content):
            if b['type'] == 'text': ev += [('content_block_start', {'index': i, 'content_block': {'type': 'text', 'text': ''}}), ('content_block_delta', {'index': i, 'delta': {'type': 'text_delta', 'text': b['text']}})]
            else: ev += [('content_block_start', {'index': i, 'content_block': {**b, 'input': {}}}), ('content_block_delta', {'index': i, 'delta': {'type': 'input_json_delta', 'partial_json': json.dumps(b['input'])}})]
            ev += [('content_block_stop', {'index': i})]
        ev += [('message_delta', {'delta': {'stop_reason': stop, 'stop_sequence': None}, 'usage': {'output_tokens': 5}}), ('message_stop', {})]
        b = ''.join(f'event: {k}\ndata: {json.dumps({"type": k, **v})}\n\n' for k, v in ev).encode()
        self.send_response(200); self.send_header('content-type', 'text/event-stream'); self.send_header('content-length', str(len(b))); self.end_headers(); self.wfile.write(b)
srv = http.server.ThreadingHTTPServer(('127.0.0.1', 0), S); threading.Thread(target=srv.serve_forever, daemon=True).start()
KEY = 'fake-key-for-local-stub-0000'
put(H + '/.claude.json', {'hasCompletedOnboarding': True, 'theme': 'dark', 'customApiKeyResponses': {'approved': [KEY[-20:]], 'rejected': []}, 'projects': {W: {'hasTrustDialogAccepted': True}}})
put(C + '/settings.json', {'permissions': {'allow': ['Bash', 'Read', 'Write', 'Edit'], 'defaultMode': 'acceptEdits'}})
env = {'PATH': '/usr/bin', 'HOME': H, 'TERM': 'xterm-256color', 'LANG': 'C.UTF-8', 'ANTHROPIC_API_KEY': KEY, 'ANTHROPIC_BASE_URL': f'http://127.0.0.1:{srv.server_port}', 'CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC': '1', 'DISABLE_AUTOUPDATER': '1'}
tm = lambda *a: subprocess.run(['tmux', '-S', '/tmp/t', *a], env=env, capture_output=True, text=True).stdout
def screen(): return re.sub(r'\n{3,}', '\n\n', tm('capture-pane', '-p', '-t', 'p').rstrip())
def wait(pat, s=20):
    end = time.time() + s
    while time.time() < end:
        t = screen()
        if re.search(pat, t): time.sleep(.6); return True
        time.sleep(.15)
    note(f'!! 等不到 {pat}\n' + screen()); return False
def start(*a):
    tm('kill-server'); tm('new-session', '-d', '-s', 'p', '-x', '130', '-y', '50', '-c', W, exe, *a); return wait(r'❯')
def keys(*k, gap=.35):
    for x in k: tm('send-keys', '-t', 'p', x); time.sleep(gap)
def typed(s): tm('send-keys', '-t', 'p', '-l', s); time.sleep(.5)
def say(s, done=None): typed(s); keys('Enter'); wait(re.escape(done or 'done ' + (s if s.startswith('say ') else s.split(' ')[0])))
def do(tag, *steps): say(tag + ' ' + json.dumps(steps, separators=(',', ':')))
def show(title): note(f'--- 畫面：{title}（最後 26 列）\n' + '\n'.join([l for l in screen().split('\n') if l.strip()][-26:]))
def files(title):
    r = []
    for f in sorted(os.listdir(W)):
        if not f.startswith('.'): p = f'{W}/{f}'; r.append(f"{f}{' -> ' + os.readlink(p) if os.path.islink(p) else ''}={open(p).read().strip()!r} mode={os.stat(p).st_mode & 0o777:o}")
    note(f'--- 檔案：{title}: ' + '; '.join(r))
wr = lambda f, t: ['Write', {'file_path': f'{W}/{f}', 'content': t}]
rd = lambda f: ['Read', {'file_path': f'{W}/{f}'}]
ed = lambda f, a, b: ['Edit', {'file_path': f'{W}/{f}', 'old_string': a, 'new_string': b}]
sh = lambda c: ['Bash', {'command': c, 'description': 'x'}]
def clear(): keys(*['C-u'] * 6, gap=.1); time.sleep(.3)
def menu(): typed('/rewind'); keys('Enter'); time.sleep(1.2)
def history():
    for r, _, fs in os.walk(C + '/file-history'):
        for f in sorted(fs): note(f'file-history: {os.path.relpath(r, C)}/{f} mode={os.stat(r + "/" + f).st_mode & 0o777:o} {open(r + "/" + f).read()[:30]!r}')
def transcript():
    for r, _, fs in os.walk(C + '/projects'):
        for f in fs:
            if f.endswith('.jsonl'):
                for l in open(f'{r}/{f}'):
                    v = json.loads(l); note('jsonl: ' + json.dumps({k: (x if k != 'message' else str(x.get('content'))[:70]) for k, x in v.items() if k in ('type', 'subtype', 'message', 'snapshot', 'isSnapshotUpdate', 'summarizeMetadata', 'isCompactSummary', 'compactMetadata', 'leafUuid')}, ensure_ascii=False)[:700])
def two():
    put(W + '/a.txt', 'A0\n'); os.chmod(W + '/a.txt', 0o640); put(W + '/u.txt', 'U0\n'); start()
    do('p1', rd('a.txt'), ed('a.txt', 'A0', 'A1'), wr('new.txt', 'N1\n')); do('p2', ed('a.txt', 'A1', 'A2'), sh('echo U1 > u.txt; echo shell > b.txt')); say('say three')
def pick(up, action):
    menu(); show('訊息清單'); keys(*['Up'] * up); keys('Enter'); time.sleep(.8); show('動作'); keys(action); time.sleep(2.5); show('動作之後')
def follow(): full[0] = True; clear(); log.append('=== 之後送出 say after'); say('say after'); files('最後')
def run():
    if sc in ('code', 'conversation', 'both', 'from', 'upto', 'never'):
        two(); files('還原前'); pick(2, {'both': '1', 'conversation': '2', 'code': '3', 'from': '4', 'upto': '5', 'never': '6'}[sc]); files('還原後'); history() if sc == 'code' else None; follow(); transcript() if sc in ('conversation', 'from', 'upto') else None
    elif sc == 'esc':
        start(); say('say one'); keys('Escape', 'Escape', gap=.15); time.sleep(1); show('空白時雙 Esc'); keys('Escape'); time.sleep(.5); typed('draft text'); keys('Escape', gap=.2); show('有文字按一次'); keys('Escape'); time.sleep(.6); show('有文字按兩次'); keys('Up'); time.sleep(.5); show('按上'); clear(); keys('Escape'); time.sleep(1.5); keys('Escape'); time.sleep(.8); show('兩次 Esc 相隔 1.8 秒')
    elif sc == 'empty': start(); menu(); show('沒有訊息')
    elif sc == 'bash':
        put(W + '/a.txt', 'A0\n'); start(); do('p1', rd('a.txt'), ed('a.txt', 'A0', 'A1')); do('p2', sh('echo SHELL > a.txt; echo S > s.txt')); put(W + '/a.txt', 'EXTERNAL\n'); pick(1, '3'); files('回到 p2 之前'); pick(2, '3'); files('回到 p1 之前')
    elif sc == 'links':
        put(W + '/real.txt', 'R0\n'); os.symlink('real.txt', W + '/ln.txt'); put(W + '/h1.txt', 'H0\n'); os.link(W + '/h1.txt', W + '/h2.txt'); put(W + '/a.txt', 'A0\n'); start()
        do('p1', rd('ln.txt'), ed('ln.txt', 'R0', 'R1'), rd('h1.txt'), ed('h1.txt', 'H0', 'H1'), rd('a.txt'), ed('a.txt', 'A0', 'A1')); files('還原前'); pick(1, '3'); files('還原後'); history()
    elif sc == 'deleted':
        put(W + '/a.txt', 'A0\n'); start(); do('p1', rd('a.txt'), ed('a.txt', 'A0', 'A1'), sh('rm a.txt')); do('p2', wr('d/e/n.txt', 'N\n')) ; pick(2, '3'); files('還原後') if not os.path.isdir(W + '/d') else note('目錄 d 還在：' + str(list(os.walk(W + '/d')))); note('a.txt 存在：' + str(os.path.exists(W + '/a.txt')))
    elif sc == 'nosnap':
        two(); subprocess.run(['rm', '-rf', C + '/file-history']); pick(2, '1'); files('快照不見後'); follow()
    elif sc in ('resume', 'exit'):
        two()
        if sc == 'exit': pick(2, '2'); files('還原對話後')
        clear(); typed('/exit'); keys('Enter'); time.sleep(2); start('--continue'); show('恢復後'); menu(); show('恢復後的清單'); keys(*['Up'] * 2); keys('Enter'); time.sleep(.8); show('恢復後的動作'); keys('3'); time.sleep(2); files('恢復後還原程式碼') if sc == 'resume' else keys('Escape', 'Escape'); follow()
    elif sc == 'compact':
        two(); typed('/compact'); keys('Enter'); wait('Compacted'); say('say four'); menu(); show('壓縮後的清單'); keys(*['Up'] * 5); show('最上面'); keys('Enter'); time.sleep(.8); show('動作'); keys('2'); time.sleep(2); show('還原對話後'); follow()
    elif sc == 'clear':
        two(); typed('/clear'); keys('Enter'); time.sleep(2); menu(); show('清除後的清單'); keys('Enter'); time.sleep(2); show('選取'); follow()
    elif sc == 'context':
        two(); menu(); keys('Up', 'Up', 'Enter'); time.sleep(.8); keys('Down', 'Down', 'Down'); show('停在 Summarize'); typed('keep the A facts'); show('輸入說明'); keys('Enter'); time.sleep(2.5); show('之後'); follow()
    elif sc == 'midturn':
        put(W + '/a.txt', 'A0\n'); start(); typed('p1 ' + json.dumps([rd('a.txt'), ed('a.txt', 'A0', 'A1'), sh('sleep 4'), sh('sleep 1')], separators=(',', ':'))); keys('Enter'); wait('sleep 4|Running'); say('say queued'); time.sleep(3); menu(); show('清單'); keys('Up', 'Enter'); time.sleep(.8); show('動作')
    elif sc == 'perm':
        put(W + '/a.txt', 'A0\n'); os.chmod(W + '/a.txt', 0o640); put(W + '/m.sh', 'M0\n'); os.chmod(W + '/m.sh', 0o755); put(W + '/z.txt', 'Z0\n'); os.mkdir(W + '/.ro'); put(W + '/.ro/r.txt', 'R0\n'); start()
        do('p1', rd('a.txt'), ed('a.txt', 'A0', 'A1'), rd('m.sh'), ed('m.sh', 'M0', 'M1'), rd('.ro/r.txt'), ed('.ro/r.txt', 'R0', 'R1'), rd('z.txt'), ed('z.txt', 'Z0', 'Z1')); do('p2', sh('chmod 600 a.txt; echo M0 > m.sh; chmod 644 m.sh; chmod 444 z.txt; chmod 444 .ro/r.txt; chmod 555 .ro')); files('還原前'); pick(2, '3'); files('還原後'); note('唯讀目錄內 r.txt=' + open(W + '/.ro/r.txt').read()); history()
    elif sc == 'outside':
        os.mkdir('/work/other'); put('/work/other/o.txt', 'O0\n'); put(W + '/a.txt', 'A0\n'); start('--add-dir', '/work/other'); keys('Down', 'Enter'); time.sleep(2)
        do('p1', ['Read', {'file_path': '/work/other/o.txt'}], ['Edit', {'file_path': '/work/other/o.txt', 'old_string': 'O0', 'new_string': 'O1'}], rd('a.txt'), ed('a.txt', 'A0', 'A1')); pick(1, '3'); files('還原後'); note('目錄外 o.txt=' + open('/work/other/o.txt').read())
    elif sc == 'race':
        put(W + '/a.txt', 'A0\n'); put(W + '/b.txt', 'B0\n'); put('/work/victim', 'V\n'); start(); do('p1', rd('a.txt'), ed('a.txt', 'A0', 'A1'), rd('b.txt'), ed('b.txt', 'B0', 'B1'))
        menu(); keys('Up', 'Enter'); time.sleep(.8); show('動作'); put(W + '/a.txt', 'USER EDIT\n'); os.remove(W + '/b.txt'); os.symlink('/work/victim', W + '/b.txt'); keys('3'); time.sleep(2.5); show('動作之後'); files('還原後'); note('victim=' + open('/work/victim').read())
    elif sc == 'swap':
        os.mkdir(W + '/d'); put(W + '/d/f.txt', 'F0\n'); put(W + '/a.txt', 'A0\n'); os.mkdir('/work/vdir'); put('/work/vdir/f.txt', 'VICTIM\n'); start(); do('p1', rd('d/f.txt'), ed('d/f.txt', 'F0', 'F1'), rd('a.txt'), ed('a.txt', 'A0', 'A1'), wr('d/n.txt', 'N\n'))
        os.rename(W + '/d', '/work/moved'); put('/work/vdir/n.txt', 'VICTIM-N\n'); os.symlink('/work/vdir', W + '/d'); pick(1, '3'); note('vdir: ' + str({f: open('/work/vdir/' + f).read() for f in sorted(os.listdir('/work/vdir'))}) + ' a.txt=' + open(W + '/a.txt').read())
    elif sc == 'agent':
        put(W + '/a.txt', 'A0\n'); start(); k = lambda t, *st: t + ' ' + json.dumps(st, separators=(',', ':'))
        do('p1', rd('a.txt'), ed('a.txt', 'A0', 'A1')); do('p2', ['Agent', {'description': 'd', 'subagent_type': 'general-purpose', 'prompt': k('k1', wr('k.txt', 'K\n'), rd('a.txt'), ed('a.txt', 'A1', 'AGENT'))}]); time.sleep(4); files('還原前'); pick(2, '3'); files('還原後')
    elif sc == 'bgwrite':
        put(W + '/a.txt', 'A0\n'); start(); do('p1', rd('a.txt'), ed('a.txt', 'A0', 'A1'))
        do('p2', ['Agent', {'description': 'd', 'subagent_type': 'general-purpose', 'run_in_background': True, 'prompt': 'k1 ' + json.dumps([rd('a.txt'), sh('sleep 14'), ed('a.txt', 'A1', 'AGENT')], separators=(',', ':'))}]); pick(2, '3'); files('還原後，子代理仍在執行'); time.sleep(14); files('子代理結束後'); show('結束後')
    elif sc == 'fork':
        two(); clear(); typed('/exit'); keys('Enter'); time.sleep(2); start('--continue', '--fork-session'); pick(2, '3'); files('分支會話還原程式碼'); history()
    elif sc == 'many':
        put(W + '/a.txt', 'A0\n'); put(W + '/b.txt', 'B0\n'); start(); do('p1', rd('a.txt'), ed('a.txt', 'A0', 'A1')); do('p2', ed('a.txt', 'A1', 'A2'), rd('b.txt'), ed('b.txt', 'B0', 'B1'))
        for i in range(103):
            tm('send-keys', '-t', 'p', '-l', f'say n{i}'); time.sleep(.12); tm('send-keys', '-t', 'p', 'Enter'); end = time.time() + 6
            while f'done say n{i}' not in screen() and time.time() < end: time.sleep(.05)
            time.sleep(.1)
        history(); menu(); keys(*['Up'] * 105, gap=.03); time.sleep(.5); show('最上面'); keys('Enter'); time.sleep(.8); show('動作'); keys('3'); time.sleep(2); show('之後'); files('還原後')
    elif sc == 'print':
        r = subprocess.run([exe, '-p', '/rewind'], env=env, cwd=W, capture_output=True, text=True, stdin=subprocess.DEVNULL, timeout=60); note(f'-p /rewind rc={r.returncode} out={r.stdout!r} err={r.stderr[:300]!r}')
        r = subprocess.run([exe, '-p', 'p1 ' + json.dumps([wr('x.txt', 'X\n')])], env=env, cwd=W, capture_output=True, text=True, stdin=subprocess.DEVNULL, timeout=60); note(f'-p rc={r.returncode} out={r.stdout!r}'); history(); transcript()
try: run()
except Exception as e: note(f'!! {type(e).__name__}: {e}\n' + screen())
tm('kill-server'); open(out, 'w').write(f'情境 {sc}，Claude Code ' + subprocess.run([exe, '--version'], env=env, capture_output=True, text=True).stdout.split(' ')[0] + '\n' + '\n'.join(log).replace(KEY, '<假金鑰>') + '\n')
