import json,os,sys,subprocess,threading,time,re
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; LOG=[]
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def note(self,body=None):
        h={k.lower():v for k,v in self.headers.items()}
        LOG.append((self.command,self.path,{k:v for k,v in h.items() if 'session' in k or k in('x-app','x-probe')}))
    def do_HEAD(self): self.note(); self.send_response(200); self.end_headers()
    def do_GET(self):
        self.note(); x=json.dumps({'data':[{'type':'model','id':'claude-probe-x','display_name':'Probe X'}],'has_more':False}).encode()
        self.send_response(200); self.send_header('content-type','application/json'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); self.note()
        if 'count_tokens' in self.path: return self.js({'input_tokens':5})
        if 'SLOW' in json.dumps(b.get('messages',[])[-1:]) and b.get('tools'): time.sleep(25)
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':{'type':'text','text':''}}),('content_block_delta',{'index':0,'delta':{'type':'text_delta','text':'ANSWER'}}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'end_turn','stop_sequence':None},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        try: self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
        except Exception: pass
    def js(self,o):
        x=json.dumps(o).encode(); self.send_response(200); self.send_header('content-type','application/json'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
def setup(k,extra_env={}):
    d='/tmp/c/'+k; h=d+'/h'; w=d+'/w'; os.makedirs(h+'/.claude'); os.makedirs(w)
    open(d+'/hk.sh','w').write(f'#!/usr/bin/bash\ncat >/dev/null\necho "start $$ $(date +%s)" >> {d}/hook.log\ntrap \'echo "TERM $$" >> {d}/hook.log\' TERM HUP INT\nsleep 9\necho "end $$ $(date +%s)" >> {d}/hook.log\n'); os.chmod(d+'/hk.sh',0o755)
    json.dump({'hooks':{'Interrupt':[{'hooks':[{'type':'command','command':d+'/hk.sh'}]}]}},open(h+'/.claude/settings.json','w'))
    json.dump({'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0',**extra_env}
    return d,w,env
def interrupt(k,acts):
    d,w,env=setup(k)
    def tm(*a): return subprocess.run(['tmux','-S',d+'/tm',*a],capture_output=True,text=True).stdout
    tm('new-session','-d','-x','150','-y','40','-c',w,' '.join(['env','-i']+[f'{a}={b}' for a,b in env.items()]+[exe,'--debug-file',d+'/dbg'])+f'; echo exited $(date +%s) >> {d}/hook.log; sleep 100')
    time.sleep(7); t0=time.time()
    for what in acts:
        if isinstance(what,(int,float)): time.sleep(what)
        elif what.startswith('type:'): tm('send-keys','-l',what[5:]); time.sleep(0.8); tm('send-keys','Enter')
        else: tm('send-keys',what)
    time.sleep(14)
    log=open(d+'/hook.log').read().split('\n') if os.path.exists(d+'/hook.log') else []
    scr=[l.strip()[:120] for l in tm('capture-pane','-p').splitlines() if l.strip()][-6:]
    OUT[k]=([l for l in log if l],scr); tm('kill-server')
OUT={}
I=['type:SLOW one',3,'Escape',2]
CASES={'control 中斷後不動':I,
 'exit 中斷後 2 秒打 /exit':I+['type:/exit'],
 'ctrld 中斷後按兩次 Ctrl+D':I+['C-d',0.4,'C-d'],
 'ctrlc 中斷後按兩次 Ctrl+C':I+['C-c',0.4,'C-c'],
 'twice 第一個 hook 未完又中斷一次':I+['type:SLOW two',2,'Escape'],
 'during 回應中直接 /exit（未先中斷）':['type:SLOW one',3,'type:/exit']}
ts=[threading.Thread(target=interrupt,args=(f'k{i}',a)) for i,a in enumerate(CASES.values())]
for t in ts: t.start(); time.sleep(0.4)
for t in ts: t.join()
for i,l in enumerate(CASES): 
    log,scr=OUT.get(f'k{i}',([],[])); print('##',l,'\n   hook.log',log,'\n   畫面尾',scr[-4:],flush=True)
# 非 Messages 請求的標頭
for label,env,args,typed in (('-p 基本',{},['-p','hi'],None),('-p 開模型探索',{'CLAUDE_CODE_ENABLE_GATEWAY_MODEL_DISCOVERY':'1'},['-p','hi'],None),('TUI 模型探索＋/model＋/context＋/status',{'CLAUDE_CODE_ENABLE_GATEWAY_MODEL_DISCOVERY':'1','ANTHROPIC_CUSTOM_HEADERS':'x-probe: 1'},[],['hi','/context','/model','Escape','/status'])):
    k='h%d'%len(os.listdir('/tmp/c')); d,w,e=setup(k,env); LOG.clear()
    if typed is None: subprocess.run([exe,*args],cwd=w,env=e,stdin=subprocess.DEVNULL,capture_output=True,timeout=60)
    else:
        def tm(*a): return subprocess.run(['tmux','-S',d+'/tm',*a],capture_output=True,text=True).stdout
        tm('new-session','-d','-x','150','-y','40','-c',w,' '.join(['env','-i']+[f'{a}="{b}"' for a,b in e.items()]+[exe])+'; sleep 100'); time.sleep(8)
        for t in typed:
            if t=='Escape': tm('send-keys','Escape')
            else: tm('send-keys','-l',t); time.sleep(0.8); tm('send-keys','Enter')
            time.sleep(4)
        print('   /status 畫面',[l.strip()[:100] for l in tm('capture-pane','-p').splitlines() if 'ession' in l][:4]); tm('kill-server')
    print('##',label)
    seen=[]
    for m,p,h in LOG:
        row=(m,p.split('?')[0],tuple(sorted((a,b[:8]) for a,b in h.items())))
        if row not in seen: seen.append(row); print('  ',row)
    sys.stdout.flush()
os._exit(0)
