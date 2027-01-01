"""SA-363：CC Read 讀圖與 PDF。"""
import base64,json,os,struct,subprocess,sys,threading,zlib,re,hashlib
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; C={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        raw=self.rfile.read(int(self.headers['content-length'])); b=json.loads(raw); call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            res=[x for m in b['messages'] if isinstance(m['content'],list) for x in m['content'] if x.get('type')=='tool_result']
            C['last']=b['messages']
            if len(res)<len(C['calls']): call=C['calls'][len(res)]
        blk={'type':'tool_use','id':f't{len(res)}','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ok'}
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
w='/tmp/w'; h='/tmp/h'; os.makedirs(w); os.makedirs(h+'/.claude')
def chunk(t,d): return struct.pack('>I',len(d))+t+d+struct.pack('>I',zlib.crc32(t+d))
def png(p,W,H,noise=False):
    rows=b''.join(b'\0'+(os.urandom(W*3) if noise else b'\xff\0\0'*W) for _ in range(H))
    open(p,'wb').write(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',W,H,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(rows,1 if noise else 9))+chunk(b'IEND',b''))
def dims(data):
    if data[:4]==b'\x89PNG': return struct.unpack('>II',data[16:24])
    if data[:3]==b'GIF': return struct.unpack('<HH',data[6:10])
    i=2
    while i<len(data)-9:
        if data[i]==0xff and data[i+1] in (0xc0,0xc2): H,W=struct.unpack('>HH',data[i+5:i+9]); return (W,H)
        i+=2+struct.unpack('>H',data[i+2:i+4])[0]
def pdf(p,n):
    objs=['<</Type/Catalog/Pages 2 0 R>>','<</Type/Pages/Count %d/Kids[%s]>>'%(n,' '.join(f'{3+i} 0 R' for i in range(n)))]+['<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 200]>>']*n
    out=b'%PDF-1.4\n'; off=[]
    for i,o in enumerate(objs): off.append(len(out)); out+=f'{i+1} 0 obj{o}endobj\n'.encode()
    x=len(out); out+=f'xref\n0 {len(objs)+1}\n0000000000 65535 f \n'.encode()+b''.join(f'{o:010} 00000 n \n'.encode() for o in off)+f'trailer<</Size {len(objs)+1}/Root 1 0 R>>\nstartxref\n{x}\n%%EOF\n'.encode()
    open(p,'wb').write(out)
png(w+'/small.png',20,10); png(w+'/wide.png',4000,100); png(w+'/huge-dim.png',9000,9000); png(w+'/noise.png',1900,1900,True)
g=b'GIF89a'+struct.pack('<HH',2,2)+b'\x80\0\0'+b'\xff\0\0\0\0\xff'
frame=lambda c:b'\x21\xf9\x04\x00\x0a\x00\x00\x00,'+struct.pack('<HHHH',0,0,2,2)+b'\x00\x02\x03'+bytes([0x04 if c==0 else 0x4c,0x12 if c==0 else 0x52,0x05])+b'\x00'
open(w+'/anim.gif','wb').write(g+frame(0)+frame(1)+b';')
png(w+'/secret.png',20,10); open(w+'/.env.png','wb').write(open(w+'/small.png','rb').read())
for name,size in (('mib128.png',128*2**20+1),('mb128.png',128*10**6+1),('mb20.png',20*10**6)):
    png(w+'/'+name,2,2); os.truncate(w+'/'+name,size)
for n in (3,10,11,25,101): pdf(f'{w}/p{n}.pdf',n)
def run(tag,calls,args=(),settings=None,extra={}):
    C.clear(); C.update(calls=calls,last=None)
    json.dump(settings or {},open(h+'/.claude/settings.json','w'))
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0',**extra}
    r=subprocess.run([exe,'-p','go','--permission-mode','acceptEdits',*args],cwd=w,env=env,capture_output=True,timeout=120,stdin=subprocess.DEVNULL,text=True)
    out=[]
    for m in C['last'] or []:
        for x in (m['content'] if isinstance(m['content'],list) else []):
            def media(c):
                d=base64.b64decode(c['source']['data']); return f"{c['type']}:{c['source'].get('media_type')} {len(d)}B {dims(d) if c['type']=='image' else ''}"
            if x.get('type')=='tool_result':
                c=x.get('content'); parts=c if isinstance(c,list) else [{'type':'text','text':str(c)}]
                out.append(('ERR ' if x.get('is_error') else 'res ')+' + '.join(media(p) if p['type'] in('image','document') else p.get('text','')[:260].replace('\n',' ⏎ ') for p in parts))
            elif x.get('type') in('image','document'): out.append('msg '+media(x))
    b64=len(re.findall(r'[A-Za-z0-9+/]{200,}',r.stdout))
    print(f'## {tag} rc={r.returncode} stdout_base64_runs={b64}'+''.join('\n   '+o[:420] for o in out[:14])+(f'\n   (共 {len(out)} 段)' if len(out)>14 else '')+(f'\n   err={r.stderr[:200]}' if r.stderr.strip() else ''),flush=True)
    return r
R=lambda p,**k:('Read',{'file_path':f'{w}/{p}',**k})
print('anim.gif 原始',os.path.getsize(w+'/anim.gif'),flush=True)
for W,Hh,noise in ((2000,2000,False),(2001,2001,False),(2400,100,False),(100,2400,False),(1000,1000,True),(1100,1100,True),(1400,1400,True),(2000,2000,True)):
    n=f'd{W}x{Hh}{"n" if noise else ""}.png'; png(f'{w}/{n}',W,Hh,noise); run(f'{n} 原始 {os.path.getsize(w+"/"+n)}B',[R(n)])
run('sandbox.denyRead',[R('secret.png')],settings={'sandbox':{'enabled':True,'filesystem':{'denyRead':[w+'/secret.png']}}})
run('outside-cwd',[('Read',{'file_path':'/tmp/h/out.png'})] if not png(h+'/out.png',5,5) else [],args=('--permission-mode','default'))
W3=('Write',{'file_path':w+'/p3.pdf','content':'x'})
run('write-unread-pdf',[W3]); pdf(w+'/p3.pdf',3); run('read-then-write-pdf',[R('p3.pdf'),W3])
os.makedirs(w+'/bin'); open(w+'/bin/pdftoppm','w').write("#!/bin/sh\n{ echo \"args: $*\"; printf 'parent: '; tr '\\0' ' ' </proc/$PPID/cmdline; echo; echo \"key_in_env: ${ANTHROPIC_API_KEY:+yes}\"; } >>/tmp/w/ppm.log\nexec /usr/bin/pdftoppm \"$@\"\n"); os.chmod(w+'/bin/pdftoppm',0o755)
pdf(w+'/p25.pdf',25); run('pdftoppm-wrapper',[R('p25.pdf',pages='1-2')],settings={'sandbox':{'enabled':True}},extra={'PATH':w+'/bin:/usr/bin:/bin'})
print(open(w+'/ppm.log').read()[:800] if os.path.exists(w+'/ppm.log') else 'ppm.log 無')
os._exit(0)
