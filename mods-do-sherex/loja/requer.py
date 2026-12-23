# Quais bibliotecas de script (scripts/lib) cada mod da loja pede com require() e quem as traz. Uso: python -I requer.py [modstore.json]
import sys, os, re, json, io, zipfile, urllib.request, concurrent.futures as cf
sys.stdout.reconfigure(encoding='utf-8')
LOJA = next((a for a in sys.argv[1:] if a.endswith('.json')), r'C:\DevNeo4\Sherex-2.7.28-coop\sherex\launcher\src-tauri\src\modstore.json')
VISE = {f[:-5] for f in os.listdir(r'C:\Dev\VIctory8GB\ref-vise-git\scripts\lib') if f.endswith('.luau')}
class Remoto(io.RawIOBase):
    def __init__(s, url, tam): s.url, s.tam, s.p, s.c = url, tam, 0, {}
    def seekable(s): return True
    def readable(s): return True
    def tell(s): return s.p
    def seek(s, o, w=0): s.p = o if w == 0 else s.p + o if w == 1 else s.tam + o; return s.p
    def bloco(s, i):
        if i not in s.c:
            B = 1 << 18; r = urllib.request.Request(s.url, headers={'Range': f'bytes={i*B}-{min(s.tam,(i+1)*B)-1}', 'User-Agent': 'loja'})
            s.c[i] = urllib.request.urlopen(r, timeout=25).read()
        return s.c[i]
    def read(s, n=-1):
        n = s.tam - s.p if n is None or n < 0 else min(n, s.tam - s.p); out = b''
        while n > 0:
            i, o = divmod(s.p, 1 << 18); b = s.bloco(i)[o:o + n]
            if not b: break
            out += b; s.p += len(b); n -= len(b)
        return out
def um(m):
    pede, traz = {}, set()
    for f in m['files']:
        if f.get('inside') or not any((d or '').startswith('scripts') for _, d in f['map']): continue
        if f.get('single'):
            arqs = {f['name']: urllib.request.urlopen(urllib.request.Request(f['url'], headers={'User-Agent': 'loja'}), timeout=25).read()}
        else:
            z = zipfile.ZipFile(Remoto(f['url'], f['size'])); arqs = {i.filename: None for i in z.infolist() if i.filename.lower().endswith(('.luau', '.lua')) and i.file_size < 3_000_000}
            arqs = {n: z.read(n) for n in arqs}
        for n, b in arqs.items():
            traz.add(re.sub(r'\.luau?$', '', n.replace('\\', '/').split('/')[-1]))
            t = re.sub(r'--[^\n]*', '', b.decode('utf-8', 'replace'))
            for r in re.finditer(r'(pcall\s*\(\s*(?:function\s*\(\)\s*(?:return\s*)?)?)?\brequire\s*[\(,]?\s*["\']([^"\']+)["\']|pcall\(\s*require\s*,\s*["\']([^"\']+)', t):
                pede.setdefault((r[2] or r[3]).split('/')[-1], set()).add('opcional' if r[1] or r[3] else 'obrigatorio')
    return m['id'], pede, traz
c = json.load(open(LOJA, encoding='utf-8')); alvo = [m for m in c['mods'] if not m.get('blocked') and any(x.startswith('scripts/') for x in m.get('main', []))]
print(len(alvo), 'mods com scripts; o VISE traz', sorted(VISE))
with cf.ThreadPoolExecutor(12) as ex:
    fut = {ex.submit(um, m): m['id'] for m in alvo}
    for f in cf.as_completed(fut):
        try: i, pede, traz = f.result()
        except Exception as e: print('??', fut[f], type(e).__name__, e); continue
        falta = {k: v for k, v in pede.items() if k not in traz}
        if falta or traz & VISE: print(f"{i:28} falta={ {k: '/'.join(v) + ('' if k in VISE else ' NAO E DO VISE') for k, v in falta.items()} }  traz do VISE={sorted(traz & VISE)}")
