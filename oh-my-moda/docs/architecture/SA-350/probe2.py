"""SA-350：`!` shell 模式在工具受限時是否可用，及其他未測項。"""
import json,os,sys,subprocess,threading,time,re,shutil,tempfile
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; MODE=sys.argv[2]; BODIES={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length'])))
        k=self.path.split('/')[1]
        if 'count_tokens' not in self.path and b.get('tools') is not None: BODIES.setdefault(k,[]).append(([t['name'] for t in b.get('tools',[])],json.dumps(b['messages'],ensure_ascii=False)))
        last=json.dumps(b.get('messages',[])[-1:])
        if 'SLOWMODEL' in last and b.get('tools') is not None:
            self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('connection','close'); self.end_headers()
            try:
                for e,v in [('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':{'type':'text','text':''}}),('content_block_delta',{'index':0,'delta':{'type':'text_delta','text':'PARTIAL '}})]: self.wfile.write(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n'.encode())
                self.wfile.flush(); time.sleep(30)
            except Exception: pass
            self.close_connection=True; return
        if 'MODELRUN' in last and 'tool_result' not in last and b.get('tools'):
            ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':{'type':'tool_use','id':'toolu_1','name':'Bash','input':{}}}),('content_block_delta',{'index':0,'delta':{'type':'input_json_delta','partial_json':json.dumps({'command':'touch "$HOME/outside-model" && echo ok || echo BLOCKED'})}}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use'},'usage':{'output_tokens':1}}),('message_stop',{})]
            x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode(); self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x); return
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':{'type':'text','text':''}}),('content_block_delta',{'index':0,'delta':{'type':'text_delta','text':'ANSWER'}}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
ROOT=tempfile.mkdtemp(prefix='sa350-',dir='/tmp')
def run(k,args=(),settings=None,steps=(),then=None):
    d=ROOT+'/'+k; h=d+'/h'; w=d+'/w'; os.makedirs(h+'/.claude'); os.makedirs(w)
    st={'hooks':{'Interrupt':[{'hooks':[{'type':'command','command':f'echo interrupt >> {d}/hook.log'}]}]}}; st.update(settings or {})
    json.dump(st,open(h+'/.claude/settings.json','w'))
    json.dump({'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/{k}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    def tm(*a): return subprocess.run(['/usr/bin/tmux','-S',d+'/tm',*a],capture_output=True,text=True).stdout
    def screen(n=14): return [l.rstrip()[:130] for l in tm('capture-pane','-p','-S','-80').splitlines() if l.strip() and set(l.strip())!={'─'} and not re.search('▎|▐|▝|notice hidden',l)][-n:]
    def start(extra):
        tm('new-session','-d','-x','140','-y','45','-c',w,' '.join(['env','-i']+[f'{a}={b}' for a,b in env.items()]+[exe,'--permission-mode','default',*extra])+'; sleep 200'); time.sleep(9)
    out=[]; start(list(args))
    for kind,val in steps:
        if kind=='bang': tm('send-keys','-l','!'); time.sleep(0.5); tm('send-keys','-l',val); time.sleep(0.8); out.append((f'打 !{val}',screen(4))); tm('send-keys','Enter'); time.sleep(3); out.append(('Enter 後',screen(8)))
        elif kind=='text': tm('send-keys','-l',val); time.sleep(0.8); out.append((f'打 {val}',screen(4))); tm('send-keys','Enter'); time.sleep(4); out.append(('Enter 後',screen(8)))
        elif kind=='wait': time.sleep(val); out.append((f'等 {val}s',screen(6)))
        elif kind=='key': tm('send-keys',val); time.sleep(2); out.append((f'按 {val}',screen(8)))
    if then:
        tm('kill-server'); time.sleep(1); start(then[1]); out.append((then[0],screen(20))); 
    files={f:open(w+'/'+f).read().strip() for f in sorted(os.listdir(w)) if os.path.isfile(w+'/'+f)}
    for f in os.listdir(h):
        if f.startswith('outside'): files['HOME/'+f]='存在'
    hk=open(d+'/hook.log').read().split() if os.path.exists(d+'/hook.log') else []
    b=BODIES.get(k,[])
    OUT[k]=(out,files,hk,len(b),b[-1] if b else None); tm('kill-server')
OUT={}
T=[('bang','echo "CC=${CLAUDECODE-unset} CHILD=${CLAUDE_CODE_CHILD_SESSION-unset}" > ran.txt')]
if MODE=='main':
    CASES={'esc-bang':dict(steps=[('bang','sleep 20; touch late.txt'),('key','Escape'),('wait',25)]),
      'esc-model-control':dict(steps=[('text','SLOWMODEL'),('key','Escape')])}
else:
    SB={'sandbox':{'enabled':True,'failIfUnavailable':True,'autoAllowBashIfSandboxed':True,'allowUnsandboxedCommands':False,'network':{'allowAllUnixSockets':True}}}
    CASES={'sandbox':dict(settings=SB,steps=[('bang','touch "$HOME/outside-marker"'),('text','MODELRUN')])}
ts=[threading.Thread(target=run,args=(k,),kwargs=v) for k,v in CASES.items()]
for t in ts: t.start(); time.sleep(0.4)
for t in ts: t.join()
for k in CASES:
    out,files,hk,n,last=OUT.get(k,([],{},[],0,None))
    print('#####',k,'｜檔案',files,'｜Interrupt hook',hk,'｜模型請求數',n)
    if last: print('   最後請求 tools 含 Bash:', 'Bash' in last[0], '｜訊息含 bash 標籤:', re.findall(r'<bash-[a-z]+>',last[1])[:4])
    for a,s in out: print('  ==',a); print('\n'.join('     '+l for l in s))
shutil.rmtree(ROOT,True); sys.stdout.flush(); os._exit(0)
