"""D-425：手打 /命令 後接折疊貼上，$ARGUMENTS 是否帶標籤。"""
import json,os,sys,subprocess,threading,time,re
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; REQ={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); k=self.path.split('/')[1]
        if 'count_tokens' not in self.path and b.get('tools'):
            t=[]
            for m in b['messages']:
                if m['role']=='user': t+= [m['content']] if isinstance(m['content'],str) else [c.get('text','') for c in m['content'] if c.get('type')=='text']
            REQ.setdefault(k,[]).append([x for x in t if 'ARGS' in x or 'PASTE' in x or 'pasted' in x])
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':{'type':'text','text':''}}),('content_block_delta',{'index':0,'delta':{'type':'text_delta','text':'ANSWER'}}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
LONG='\n'.join(f'PASTE-line{i}' for i in range(1,31)); SHORT='PASTE-short'
OUT={}
def run(k,typed,paste):
    d='/tmp/c/'+k; h=d+'/h'; w=d+'/w'; os.makedirs(h+'/.claude'); os.makedirs(w+'/.claude/commands')
    open(w+'/.claude/commands/echoargs.md','w').write('ARGS-BEGIN[$ARGUMENTS]ARGS-END\nFIRST-ARG[$1]\n')
    json.dump({'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/{k}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    def tm(*a): return subprocess.run(['tmux','-S',d+'/tm',*a],capture_output=True,text=True).stdout
    def screen(): return [l.rstrip()[:120] for l in tm('capture-pane','-p').splitlines() if l.strip() and set(l.strip())!={'─'} and not re.search('▎|▐|▝|notice hidden',l)][-6:]
    tm('new-session','-d','-x','150','-y','45','-c',w,' '.join(['env','-i']+[f'{a}={b}' for a,b in env.items()]+[exe,'--permission-mode','default'])+'; sleep 100'); time.sleep(9)
    if typed: tm('send-keys','-l',typed); time.sleep(0.8)
    open(d+'/p','w').write(paste); tm('load-buffer',d+'/p'); tm('paste-buffer','-p'); time.sleep(1.2)
    before=screen(); tm('send-keys','Enter'); time.sleep(5)
    OUT[k]=(before,REQ.get(k,[])); tm('kill-server')
C={'cmd-fold':('/echoargs ',LONG),'cmd-short':('/echoargs ',SHORT),'plain-fold':('',LONG),'text-fold':('look: ',LONG)}
ts=[threading.Thread(target=run,args=(k,*v)) for k,v in C.items()]
for t in ts: t.start(); time.sleep(0.4)
for t in ts: t.join()
for k in C:
    before,rq=OUT.get(k,([],[])); print('#####',k,'打字',repr(C[k][0]),'貼上行數',C[k][1].count('\n')+1); print('\n'.join('   畫面 '+l for l in before))
    for r in rq[-1:]:
        for x in r: print('   送出 ',repr(x[:260]),'…',repr(x[-160:]) if len(x)>260 else '')
sys.stdout.flush(); os._exit(0)
