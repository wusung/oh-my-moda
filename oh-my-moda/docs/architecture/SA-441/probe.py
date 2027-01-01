"""SA-169：PreToolUse defer 補測。"""
import json,os,re,subprocess,sys,threading,time,shutil
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; Q=[]; R=[]
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            R.append(b['messages'])
            if Q: call=Q.pop(0)
        blk={'type':'tool_use','id':f'toolu_{len(R)}','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':f'm{len(R)}','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
def tm(*a): return subprocess.run(['tmux','-S','/tmp/tm',*a],capture_output=True,text=True).stdout
def screen(): return [l.rstrip() for l in tm('capture-pane','-p').splitlines() if l.strip()]
def key(*a): tm('send-keys',*a); time.sleep(1.5)
def case(name,call,keys):
    shutil.rmtree('/tmp/c',True); os.makedirs('/tmp/c/h/.claude'); os.makedirs('/tmp/c/w'); open('/tmp/c/w/a.txt','w').write('x\n')
    json.dump({'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'projects':{'/tmp/c/w':{'hasTrustDialogAccepted':True}}},open('/tmp/c/h/.claude.json','w'))
    env={'HOME':'/tmp/c/h','PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    Q[:]=[call]; R.clear()
    tm('new-session','-d','-x','150','-y','45','-c','/tmp/c/w',' '.join(['env','-i']+[f'{k}={v}' for k,v in env.items()]+[exe,'--permission-mode','default'])+'; sleep 60')
    time.sleep(5); tm('send-keys','-l','go'); time.sleep(1); key('Enter'); time.sleep(3)
    print('##',name,'詢問:',screen()[-14:],flush=True)
    for k in keys:
        if k.startswith('text:'): tm('send-keys','-l',k[5:]); time.sleep(1.5)
        else: key(k)
        print('  按',k,'→',screen()[-12:],'ran=',os.path.exists('/tmp/c/w/ran'),flush=True)
    for m in R[1:]:
        for x in m[-2:]:
            for c in (x['content'] if isinstance(x['content'],list) else [{'type':'text','text':x['content']}]):
                if c.get('type')=='tool_result' or x['role']=='user' and 'NOTE' in c.get('text',''): print('  送出',json.dumps(c,ensure_ascii=False)[:500])
    tm('kill-server')
B=('Bash',{'command':'touch /tmp/c/w/ran'})
case('bash shift+tab 後輸入再 Enter',B,['BTab','text:NOTE123','Enter'])
case('bash Tab（對照）',B,['Tab','text:NOTE123','Enter'])
case('bash 移到第2項後 shift+tab',B,['Down','BTab'])
case('edit shift+tab（對照）',('Write',{'file_path':'/tmp/c/w/n.txt','content':'y'}),['BTab'])
os._exit(0)
