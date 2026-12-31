"""SA-441：Bash 詢問含 accept edits 項、游標在 No、背景子代理時的 Shift+Tab。"""
import json,os,sys,subprocess,threading,time,re
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; REQ={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None
        k=self.path.split('/')[1]; cmd='mkdir newdir' if not k.startswith('plain') else 'python3 -c "open(\'f\',\'w\')"'
        if 'count_tokens' not in self.path and b.get('tools'):
            users=[m for m in b['messages'] if m['role']=='user']; first=json.dumps(users[0]['content'])
            sub='SUBTASKRUN' in first and 'MAINPROMPT' not in first
            res=[c for m in users if isinstance(m['content'],list) for c in m['content'] if c.get('type')=='tool_result']
            REQ.setdefault(k,[]).append(('sub' if sub else 'main',json.dumps([m['content'] for m in b['messages'] if m['role']=='user'][-1],ensure_ascii=False)[:600]))
            if not res:
                if sub or not k.startswith('bg'): call=('Bash',{'command':cmd,'description':'d'})
                else: call=('Agent',{'description':'sub job','prompt':'SUBTASKRUN','subagent_type':'general-purpose','run_in_background':True})
        blk={'type':'tool_use','id':'toolu_sub1' if call and call[0]=='Bash' else 'toolu_main1','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
OUT={}
def run(k,downs):
    d='/tmp/c/'+k; h=d+'/h'; w=d+'/w'; os.makedirs(h+'/.claude'); os.makedirs(w)
    json.dump({'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/{k}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    def tm(*a): return subprocess.run(['tmux','-S',d+'/tm',*a],capture_output=True,text=True).stdout
    def screen(n=14): return [l.rstrip()[:140] for l in tm('capture-pane','-p').splitlines() if l.strip() and set(l.strip())!={'─'} and not re.search('▎|▐|▝|notice hidden',l)][-n:]
    tm('new-session','-d','-x','150','-y','45','-c',w,' '.join(['env','-i']+[f'{a}={b}' for a,b in env.items()]+[exe,'--permission-mode','default'])+'; sleep 100'); time.sleep(9)
    tm('send-keys','-l','MAINPROMPT'); time.sleep(0.8); tm('send-keys','Enter'); time.sleep(5)
    out=[('詢問畫面',screen(16))]
    for i in range(downs): tm('send-keys','Down'); time.sleep(0.4)
    if downs: out.append((f'Down×{downs}',screen(7)))
    tm('send-keys','BTab'); time.sleep(2.5); out.append(('Shift+Tab 後',screen(14)))
    made=os.path.exists(w+'/newdir') or os.path.exists(w+'/f')
    tm('send-keys','-l','EXTRA'); time.sleep(0.6); tm('send-keys','Enter'); time.sleep(4); out.append(('打 EXTRA＋Enter 後',screen(12)))
    OUT[k]=(out,made,os.path.exists(w+'/newdir') or os.path.exists(w+'/f'),REQ.get(k,[])); tm('kill-server')
C={'fg-first':0,'fg-second':1,'fg-no':2,'plain-first':0,'bg-first':0,'bg-second':1,'bg-no':2}
ts=[threading.Thread(target=run,args=(k,v)) for k,v in C.items()]
for t in ts: t.start(); time.sleep(0.4)
for t in ts: t.join()
for k in C:
    out,m1,m2,rq=OUT.get(k,([],None,None,[]))
    print('#####',k,'｜Shift+Tab 後命令已執行',m1,'｜最終已執行',m2)
    for a,s in out: print('  ==',a); print('\n'.join('     '+l for l in s))
    for who,last in rq[1:]: print('   req',who,last[:400])
sys.stdout.flush(); os._exit(0)
