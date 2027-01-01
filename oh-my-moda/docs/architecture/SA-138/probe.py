"""SA-138 心跳、SA-170 接續提示。"""
import json,os,shlex,subprocess,sys,threading,time,re,concurrent.futures as F
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; C={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length'])))
        tag=self.path.split('/')[2] if self.path.startswith('/t/') else ''
        c=C.get(tag,{}); call=None
        if 'count_tokens' not in self.path and b.get('tools') and c:
            m=json.dumps(b['messages']); sub='CHILDGO' in json.dumps(b['messages'][0]) and 'GOMAIN' not in m
            done='tool_result' in m
            if c['kind'] in('bash','fail') and not done: call=('Bash',{'command':'echo hi' if c['kind']=='bash' else 'false'})
            elif c['kind']=='perm' and not done: call=('Bash',{'command':'touch zz'})
            elif c['kind']=='sub':
                if not sub and not done: call=('Agent',{'description':'d','prompt':'CHILDGO','subagent_type':'general-purpose'})
                elif sub and not done: call=('Bash',{'command':'echo hi'})
        blk={'type':'tool_use','id':'t_sub' if call and call[0]=='Bash' and c['kind']=='sub' else 't1','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ok'}
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
def base(tag):
    h=f'/tmp/{tag}/h'; w=f'/tmp/{tag}/w'; os.makedirs(h+'/.claude'); os.makedirs(w)
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/t/{tag}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    json.dump({'hasCompletedOnboarding':True,'theme':'dark','customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]],'rejected':[]},'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
    return h,w,env
def hb(tag,event,kind,extra={},n=1,secs=35):
    h,w,env=base(tag); C[tag]={'kind':kind}
    hook={'type':'command','command':f'echo HOOKCANARY >/dev/null; sleep {secs}',**extra}
    json.dump({'hooks':{event:[{'hooks':[hook]*1}]}},open(h+'/.claude/settings.json','w'))
    args=[exe,'-p','GOMAIN','--output-format','stream-json','--verbose','--include-hook-events']+(['--allowedTools','Bash(echo:*)','Bash(false)'] if kind!='perm' else [])
    r=subprocess.run(args,cwd=w,env=env,capture_output=True,timeout=150,stdin=subprocess.DEVNULL,text=True)
    seq=[]
    for l in r.stdout.splitlines():
        j=json.loads(l); t=j['type']+(':'+j['subtype'] if j.get('subtype') else '')
        if t.startswith('system:hook'): t+=':'+j.get('hook_event','')
        if j['type']=='tool_progress': t+=' '+json.dumps({k:v for k,v in j.items() if k not in('uuid','session_id','type')})
        seq.append(t)
    return f'## {tag} rc={r.returncode} canary_in_progress={any("HOOKCANARY" in s for s in seq if "tool_progress" in s)}\n  '+' > '.join(seq)
def two(tag):
    h,w,env=base(tag); C[tag]={'kind':'bash'}
    json.dump({'hooks':{'PreToolUse':[{'hooks':[{'type':'command','command':'sleep 20'},{'type':'command','command':'sleep 21'}]}]}},open(h+'/.claude/settings.json','w'))
    r=subprocess.run([exe,'-p','GOMAIN','--output-format','stream-json','--verbose','--allowedTools','Bash(echo:*)'],cwd=w,env=env,capture_output=True,timeout=150,stdin=subprocess.DEVNULL,text=True)
    return f'## {tag} (平行 20s+21s) '+' ; '.join(l[:250] for l in r.stdout.splitlines() if 'tool_progress' in l)
def tui(tag,keys,extra_env={},cmd=None,turn=True,args=[]):
    h,w,env=base(tag); C[tag]={'kind':'text'}; env.update(extra_env)
    def tm(*a): return subprocess.run(['tmux','-u','-S',h+'/t.sock','-f','/dev/null',*a],env=env,capture_output=True,text=True).stdout
    inner=shlex.join(['env','-i',*[f'{k}={v}' for k,v in env.items()],exe,*args])
    tm('new-session','-d','-x','150','-y','40','-c',w,'bash -c '+shlex.quote((cmd or '{}').replace('{}',inner)+'; echo EXIT=$?; sleep 30'))
    time.sleep(7)
    if turn: tm('send-keys','-l','go'); time.sleep(1); tm('send-keys','Enter'); time.sleep(5)
    for k in keys:
        if k.startswith('='): tm('send-keys','-l',k[1:])
        else: tm('send-keys',k)
        time.sleep(1.2 if not k.startswith('C-') else 0.3)
    time.sleep(5); L=[l.strip() for l in tm('capture-pane','-p','-S','-60').split('\n') if l.strip()]
    if cmd and '>' in cmd: L+=['FILE:']+[l for l in open(w+'/out.txt',errors='replace').read()[-400:].split('\n') if 'esume' in l or '--resume' in l]
    hint=[l for l in L if 'esume' in l or l.startswith('EXIT=') or l=='FILE:']
    tm('kill-server'); return f'## {tag}: {hint}'
E=['=/exit','Enter']
with F.ThreadPoolExecutor(6) as ex:
    jobs=[ex.submit(hb,*a) for a in [('pre','PreToolUse','bash'),('post','PostToolUse','bash'),('postfail','PostToolUseFailure','fail'),('permreq','PermissionRequest','perm'),('stop','Stop','text'),('ups','UserPromptSubmit','text'),('start','SessionStart','text'),('sstop','SubagentStop','sub'),('sstart','SubagentStart','sub'),('subpre','PreToolUse','sub')]]
    jobs+=[ex.submit(hb,'async','PreToolUse','bash',{'async':True}),ex.submit(hb,'short','PreToolUse','bash',{},1,3),ex.submit(hb,'long65','PreToolUse','bash',{},1,65),ex.submit(two,'two')]
    for j in jobs:
        try: print(j.result(),flush=True)
        except Exception as e: print('ERR',repr(e)[:300],flush=True)
    R='CLAUDE_CODE_RESUME_HINT_COMMAND'
    T=[('x-exit',E),('x-quit',['=/quit','Enter']),('x-bare-exit',['=exit','Enter']),('x-bare-quit',['=quit','Enter']),('x-ctrlc2',['C-c','C-c']),('x-ctrld2',['C-d','C-d'])]
    jobs=[ex.submit(tui,*t) for t in T]+[ex.submit(tui,'x-empty',E,{},None,False),ex.submit(tui,'x-pipe',E,{},'echo piped | {}',False),ex.submit(tui,'x-stdout-file',E,{},'{} > out.txt')]
    for i,v in enumerate(['mytool','my_tool-2','my tool','my;rm','-tool','a/b','','工具','mytöol','abc\n']): jobs.append(ex.submit(tui,f'env{i}',E,{R:v}))
    for n,j in enumerate(jobs):
        try: print(j.result(),flush=True)
        except Exception as e: print('ERR',repr(e)[:300],flush=True)
os._exit(0)
