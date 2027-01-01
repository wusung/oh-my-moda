#!/usr/bin/env python3
"""Replay d095 l3_actions_in_every_mode (default, stream-json) against the deployed ommd.
usage: repro.py N [--jobs J] [--inject-404-at K] [--notools-at K]"""
import argparse, json, os, shutil, socketserver, subprocess, tempfile, threading, collections
from concurrent.futures import ThreadPoolExecutor
ap = argparse.ArgumentParser(); ap.add_argument('n', type=int); ap.add_argument('--jobs', type=int, default=1)
ap.add_argument('--inject404', type=int); ap.add_argument('--keep', action='store_true'); A = ap.parse_args()
OMMD = os.path.expanduser('~/.cargo/bin/ommd')
OUT = os.path.dirname(os.path.abspath(__file__))

def once(it):
    root = os.path.realpath(tempfile.mkdtemp(prefix='d095-', dir=OUT))
    P = lambda r: os.path.join(root, r)
    for d in ['home/.ommd', 'tmp', 'mem']: os.makedirs(P(d))
    open(P('managed.json'), 'w').write('{}')
    base = {'PATH': os.environ['PATH'], 'HOME': P('home')}
    def git(d, *a):
        subprocess.run(['git', '-c', 'user.name=t', '-c', 'user.email=t@example.invalid', '-c', 'core.fsmonitor=false', *a],
                       cwd=P(d), env=base, check=True, capture_output=True, timeout=30)
    for r in ['proj', 'other']:
        os.makedirs(P(r)); open(P(r + '/a.txt'), 'w').write('one\n')
        git(r, 'init', '-q', '-b', 'main'); git(r, 'add', 'a.txt'); git(r, 'commit', '-q', '-m', 'init')
    for r, n in [('proj', 'w1'), ('proj', 'w2'), ('other', 'ow')]:
        git(r, 'worktree', 'add', '-q', '-b', n, '.claude/worktrees/' + n)
    git('proj', 'worktree', 'add', '-q', '-b', 'out1', P('out1'))
    EN, EX = 'EnterWorktreeTool', 'ExitWorktreeTool'
    pwd = ('bash', {'command': 'pwd'}); rm = (EX, {'action': 'remove'}); keep = (EX, {'action': 'keep'})
    calls = [(EN, {'name': 'n1'}), pwd, rm, pwd, (EN, {'name': 'n2'}), ('bash', {'command': 'touch new.txt'}), rm, pwd, keep, pwd,
             (EN, {'path': '.claude/worktrees/w1'}), pwd, keep, (EN, {'path': P('out1')}), pwd]
    log, state = [], {'i': 0, 'results': []}
    class H(socketserver.BaseRequestHandler):
        def handle(s):
            buf = b''
            while True:
                b = s.request.recv(65536)
                if not b: log.append(('EOF', len(buf))); return
                buf += b
                end = buf.find(b'\r\n\r\n')
                if end < 0: continue
                head = buf[:end].decode().lower()
                ln = next((int(l.split(':')[1]) for l in head.split('\r\n') if l.startswith('content-length:')), 0)
                if len(buf) >= end + 4 + ln: break
            line = head.split('\r\n')[0]
            req = json.loads(buf[end + 4:]) if line.startswith('post') else None
            prefix = 'toolu_x_'
            tools = bool(req and req.get('tools'))
            res = [x for m in (req or {}).get('messages', []) if isinstance(m.get('content'), list)
                   for x in m['content'] if str(x.get('tool_use_id', '')).startswith(prefix)]
            log.append((line, tools, len(res)))
            if req is None or len(log) == A.inject404:
                s.request.sendall(b'HTTP/1.1 404 X\r\ncontent-length: 0\r\nconnection: close\r\n\r\n'); return
            call = None
            if tools:
                state['results'] = res
                if state['i'] < len(calls): call = (state['i'], calls[state['i']]); state['i'] += 1
            if call:
                i, (name, inp) = call
                block, stop = {'type': 'tool_use', 'id': f'{prefix}{i}', 'name': name, 'input': inp}, 'tool_use'
            else:
                block, stop = {'type': 'text', 'text': 'done'}, 'end_turn'
            body = json.dumps({'id': 'm', 'type': 'message', 'role': 'assistant', 'model': 'moda', 'content': [block],
                               'stop_reason': stop, 'usage': {'input_tokens': 1, 'output_tokens': 1}}).encode()
            s.request.sendall(b'HTTP/1.1 200 OK\r\ncontent-type: application/json\r\nconnection: close\r\ncontent-length: %d\r\n\r\n' % len(body) + body)
    class Srv(socketserver.ThreadingTCPServer): daemon_threads = True
    srv = Srv(('127.0.0.1', 0), H); threading.Thread(target=srv.serve_forever, daemon=True).start()
    url = f'http://127.0.0.1:{srv.server_address[1]}'
    env = dict(base, OMMD_MEMORY_DIR=P('mem'), OMMD_MANAGED_SETTINGS_FILE=P('managed.json'), OMMD_BASE_URL=url,
               ANTHROPIC_BASE_URL=url, OMMD_AUTH_TOKEN='sk-fake-d114', ANTHROPIC_API_KEY='sk-fake-d114', OMMD_MODEL='moda',
               CLAUDE_CODE_MAX_RETRIES='1', OMMD_TMPDIR=P('tmp'), OMMD_TRUST_WORKSPACE='1')
    cmd = ['timeout', '60', OMMD, '-p', 'go', '--permission-mode', 'default', '--allowedTools', 'Bash(pwd),Bash(touch *),Bash(git *)',
           '--output-format', 'stream-json', '--verbose']
    r = subprocess.run(cmd, cwd=P('proj'), env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=65)
    srv.shutdown(); srv.server_close()
    n = len(state['results']); bad = n != 15 or r.returncode != 0
    if bad or A.keep:
        tag = f'{"inj" if A.inject404 else "run"}{it}'
        open(f'{OUT}/{tag}.stdout', 'w').write(r.stdout); open(f'{OUT}/{tag}.stderr', 'w').write(r.stderr)
        open(f'{OUT}/{tag}.requests', 'w').write('\n'.join(map(str, log)))
    shutil.rmtree(root, ignore_errors=True)
    return (n, r.returncode, len(log))

with ThreadPoolExecutor(A.jobs) as ex: res = list(ex.map(once, range(A.n)))
print('runs', A.n, 'jobs', A.jobs, '(results, exit, requests) histogram:', collections.Counter(res))
