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
        last=[m for m in b.get('messages',[]) if m['role']=='user'][-1:]
        if 'SLOW' in json.dumps(last) and b.get('tools'):
            self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('connection','close'); self.end_headers()
            try:
                for e,v in [('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':{'type':'text','text':''}}),('content_block_delta',{'index':0,'delta':{'type':'text_delta','text':'PARTIAL-OUTPUT\\n'}})]: self.wfile.write(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n'.encode())
                self.wfile.flush(); time.sleep(40)
            except Exception: pass
            self.close_connection=True; return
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
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1',**extra_env}
    return d,w,env
def interrupt(k,acts):
    d,w,env=setup(k)
    def tm(*a): return subprocess.run(['tmux','-S',d+'/tm',*a],capture_output=True,text=True).stdout
    def lines(): return [l.strip()[:100] for l in tm('capture-pane','-p','-S','-200').splitlines() if l.strip()]
    def hl():
        return [l for l in open(d+'/hook.log').read().split('\n') if l] if os.path.exists(d+'/hook.log') else []
    tm('new-session','-d','-x','150','-y','40','-c',w,' '.join(['env','-i']+[f'{a}={b}' for a,b in env.items()]+[exe,'--debug-file',d+'/dbg'])+f'; echo exited $(date +%s) >> {d}/hook.log; sleep 100')
    time.sleep(8); trace=[]; T0=int(time.time())
    for what in acts:
        if isinstance(what,(int,float)): time.sleep(what)
        elif what=='wait':
            for i in range(60):
                if sum('PARTIAL' in l for l in lines())>=1: break
                time.sleep(0.5)
            time.sleep(1); trace.append(('看到部分輸出',int(time.time())-T0, i))
        elif what.startswith('type:'): tm('send-keys','-l',what[5:]); time.sleep(0.8); tm('send-keys','Enter'); trace.append((what,int(time.time())-T0))
        elif what=='ESC!':
            for n in range(1,5):
                tm('send-keys','Escape'); time.sleep(1.5)
                if any('Interrupted' in l for l in lines()): break
            trace.append(('Escape×%d'%n,int(time.time())-T0,'中斷訊息' if any('Interrupted' in l for l in lines()) else '-', lines()[-6:]))
        else: tm('send-keys',what); time.sleep(0.3); trace.append((what,int(time.time())-T0,'中斷訊息' if any('Interrupted' in l for l in lines()) else '-'))
    time.sleep(13)
    norm=[re.sub(r'\d{10}',lambda m:'+'+str(int(m.group())-T0),l) for l in hl()]
    OUT[k]=(norm,trace); tm('kill-server')
OUT={}
I=['type:SLOW one','wait','ESC!',1]
CASES={'control 中斷後不動':I,
 'exit 中斷後 2 秒打 /exit':I+['type:/exit'],
 'ctrld 中斷後按兩次 Ctrl+D':I+['C-d',0.4,'C-d'],
 'ctrlc 中斷後按兩次 Ctrl+C':I+['C-c',0.4,'C-c'],
 'twice 第一個 hook 未完又中斷一次':I+['type:SLOW two',2,'ESC!'],
 'during 回應中直接 /exit（未先中斷）':['type:SLOW one','wait','type:/exit']}
ts=[threading.Thread(target=interrupt,args=(f'k{i}',a)) for i,a in enumerate(CASES.values())]
for i,(l,t) in enumerate(zip(CASES,ts)):
    t.start(); t.join(); log,trace=OUT.get(f'k{i}',([],[])); print('##',l,'\n   hook.log',log,'\n   步驟',trace,flush=True)
os._exit(0)
