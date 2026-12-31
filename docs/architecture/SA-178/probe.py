"""SA-178：Claude Code 帶入 MEMORY.md 的格式與界線。probe.py <claude> <情境>；假 Messages API。"""
import json,os,re,subprocess,sys,threading
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe,sc=sys.argv[1],sys.argv[2]; REQ=[]
class H(BaseHTTPRequestHandler):
    protocol_version='HTTP/1.1'
    def log_message(self,*a): pass
    def do_GET(self): self.send_response(404); self.send_header('content-length','0'); self.end_headers()
    do_HEAD=do_GET
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers.get('content-length',0))) or b'{}')
        if 'messages' not in b or 'count_tokens' in self.path: return self.do_GET()
        REQ.append(b); self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('connection','close'); self.end_headers()
        def ev(k,d): self.wfile.write(f'event: {k}\ndata: {json.dumps(dict(type=k,**d))}\n\n'.encode())
        ev('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b['model'],'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}})
        ev('content_block_start',{'index':0,'content_block':{'type':'text','text':''}}); ev('content_block_delta',{'index':0,'delta':{'type':'text_delta','text':'END'}}); ev('content_block_stop',{'index':0})
        ev('message_delta',{'delta':{'stop_reason':'end_turn','stop_sequence':None},'usage':{'output_tokens':1}}); ev('message_stop',{})
srv=ThreadingHTTPServer(('127.0.0.1',0),H); threading.Thread(target=srv.serve_forever,daemon=True).start()
h=f'/tmp/lead-178/home-{sc}'; w=h+'/w'; cfg=h+'/.claude'; os.makedirs(w+'/sub',exist_ok=True); os.makedirs(w+'/.git',exist_ok=True); open(w+'/.git/HEAD','w').write('ref: refs/heads/main\n'); os.makedirs(w+'/.git/objects',exist_ok=True); os.makedirs(w+'/.git/refs',exist_ok=True)
mem=cfg+'/projects/'+re.sub(r'[^A-Za-z0-9]','-',w)+'/memory'; os.makedirs(mem,exist_ok=True)
body={'short':'- [甲](a.md) — 說明甲\n- [乙](b.md) — 說明乙\n','lines':''.join(f'- L{i:04d}\n' for i in range(1,251)),'bytes':''.join(f'- K{i:04d} '+'x'*392+'\n' for i in range(1,100)),'one':'z'*30000+'\n','wide':''.join(f'- K{i:04d} '+'字'*131+'\n' for i in range(1,100)),'empty':'\n','off':'- [甲](a.md)\n','env':'- [甲](a.md)\n','sub':'- [甲](a.md)\n'}[sc]
open(mem+'/MEMORY.md','w').write(body); open(w+'/CLAUDE.md','w').write('PROJECT-MD\n')
if sc=='off': os.makedirs(w+'/.claude',exist_ok=True); json.dump({'autoMemoryEnabled':False},open(cfg+'/settings.json','w'))
json.dump({'hasCompletedOnboarding':True,'projects':{w:{'hasTrustDialogAccepted':True}}},open(cfg+'/.claude.json','w'))
env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','CLAUDE_CONFIG_DIR':cfg,'ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','ANTHROPIC_MODEL':'claude-sonnet-4-5','CLAUDE_CODE_MAX_RETRIES':'0'}
if sc=='env': env['CLAUDE_CODE_DISABLE_AUTO_MEMORY']='1'
r=subprocess.run([exe,'-p','go'],cwd=w+('/sub' if sc=='sub' else ''),env=env,stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=45)
b=next(x for x in REQ if x.get('tools')); sysm=b['system'] if isinstance(b['system'],str) else '\n'.join(x['text'] for x in b['system'])
um=b['messages'][0]['content']; um=um if isinstance(um,str) else '\n=====\n'.join(x.get('text','') for x in um)
o=open(f'/tmp/lead-178/out/{sc}.txt','w'); o.write('### SYSTEM\n'+sysm+'\n### USER\n'+um+'\n### ERR\n'+r.stderr); o.close(); os._exit(0)
