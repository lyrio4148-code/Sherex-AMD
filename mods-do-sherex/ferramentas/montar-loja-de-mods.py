# Gera o catalogo embutido no launcher (modstore.json) a partir de loja-de-mods\catalogo.py (a mao) e loja-de-mods\indices.json (levantamento).
# Uso: python -I montar-loja-de-mods.py [--ver] [destino.json]
import datetime, json, os, re, sys, urllib.parse
sys.stdout.reconfigure(encoding='utf-8')
aqui = os.path.dirname(os.path.abspath(__file__)); pasta = os.path.join(aqui, 'loja-de-mods')
ns = {}; exec(open(os.path.join(pasta, 'catalogo.py'), encoding='utf-8').read(), ns)
IDX = json.load(open(os.path.join(pasta, 'indices.json'), encoding='utf-8'))
DEST = next((a for a in sys.argv[1:] if a.endswith('.json')), r'C:\DevNeo4\Sherex-2.7.28-coop\sherex\launcher\src-tauri\src\modstore.json')
SAVES_COMMIT = '9979657bd7d9046566deabe03ee2cba6ac1fcf92'
# o mesmo filtro do modstore.rs (fn skipped): instaladores, textos de licenca, codigo-fonte e os hooks que ja vem no Sherex
SKIP_EXT = ('.bat', '.cmd', '.ps1', '.sh', '.msi', '.md', '.pdb', '.lib', '.exp', '.h', '.hpp', '.cpp', '.c', '.rs', '.patch', '.sha256', '.url', '.py')
def pula(f):
    n = f.replace('\\', '/').lower(); b = n.rsplit('/', 1)[-1]; partes = n.split('/')
    if b.endswith(SKIP_EXT) or b in ('xinput1_4.dll', 'vicehook.dll', 'vicehook.ini', 'vise_core.dll', 'vise.ini', 'vise-luau.asi', 'winmm.dll', 'phone_kit_runtime.luau', 'sha256sums.txt', 'mods.json', 'vicemod.json', '.gitignore'): return True
    if re.match(r'(readme|licen[sc]e|copying|changelog|leia|leeme|lisezmoi|credits|notice|third[-_. ]?party|install|uninstall)', b) and b.endswith(('.txt', '')) and '.' not in b.replace('.txt', '').replace('.port', ''): return True
    if re.search(r'licen[sc]e', b) and not b.endswith(('.luau', '.asi', '.dll', '.png', '.json')): return True
    if any(re.match(r'licen[sc]es?$|licences$', p) for p in partes[:-1]): return True
    if re.search(r'(setup|install|update)[^/]*\.exe$', b): return True
    return False
def auto(fs, usa):
    achados = []   # (profundidade, pasta, destino): so as mais rasas valem (mods/scripts/ fica dentro de mods/)
    for f in fs:
        p = f.split('/')
        for i, c in enumerate(p[:-1]):
            if c.lower() in ('mods', 'plugins', 'scripts'):
                if not any(pula(x) for x in (f,)): achados.append((i, '/'.join(p[:i + 1]) + '/', c.lower() + '/'))
                break
    raso = min((a[0] for a in achados), default=0)
    r = [[d, n] for d, n in dict.fromkeys((d, n) for i, d, n in achados if i == raso)]
    if r: return r
    pastas = sorted({'/'.join(f.split('/')[:-1]) for f in fs if f.lower().endswith(('.asi', '.dll')) and not pula(f)} or {'/'.join(f.split('/')[:-1]) for f in fs if f.lower().endswith('.luau')}, key=len)
    base = pastas[0] + '/' if pastas and pastas[0] else ''
    asi = any(f.lower().endswith(('.asi', '.dll')) and not pula(f) for f in fs)
    return [[base, 'scripts/' if not asi else 'plugins/' if 'vise' in usa and 'vicehook' not in usa else 'mods/']]
def casa(prefixo, f):
    if prefixo.startswith('*/'):
        i = f.find('/'); 
        return None if i < 0 or not f[i + 1:].lower().startswith(prefixo[2:].lower()) else f[i + 1 + len(prefixo) - 2:]
    return f[len(prefixo):] if f.lower().startswith(prefixo.lower()) else None
def aplica(fs, mapa):
    out = []
    for f in fs:
        if f.endswith('/') or pula(f): continue
        for p, d in mapa:
            r = casa(p, f)
            if r is not None:
                if d is not None: out.append((f, d + r if d.endswith('/') else d))
                break
    return out
def chave(dst):
    d = dst.lower(); p = d.split('/')
    if p[0] in ('mods', 'plugins') and len(p) == 2 and d.endswith('.asi'): return True
    if p[0] == 'mods' and len(p) == 2 and d.endswith('.dll'): return True
    if p[0] == 'scripts' and len(p) == 2 and d.endswith('.luau'): return True
    if p[:2] == ['mods', 'scripts'] and len(p) == 4 and p[3] == 'main.lua': return True
    if p[0] == 'scripts' and p[1:3] == ['phone_kit', 'apps'] and len(p) > 4: return True
    return p[0] == 'trocas' and d.endswith('.pack')
itens = []; erros = []; ENT = {}; DST = {}
for m in ns['L']:
    if m.get('pagina'):   # fora do GitHub: so o cartao com a pagina do autor
        it = dict(id=m['id'], name=m['nome'], cat=m['cat'], desc=m['desc'], repo=m['repo'], stars=0, license='', version=m['versao'], date=m['data'], page=m['pagina'])
        for a, b in (('tecla', 'keys'), ('comeco', 'start'), ('nota', 'note'), ('trava', 'blocked'), ('junto', 'needs'), ('briga', 'clash')):
            if m.get(a): it[b] = m[a]
        if m.get('br'): it['br'] = True
        if not m.get('trava'): it['main'] = m['principal']
        itens.append(it); continue
    r = IDX.get(m['repo'])
    if not r: erros.append('sem indice: ' + m['repo']); continue
    ident = m.get('id') or m['repo'].split('/')[1]
    it = dict(id=ident, name=m['nome'], cat=m['cat'], desc=m['desc'], repo=r['repo'].split('#')[0], stars=r['estrelas'], license=r['licenca'] if r['licenca'] not in ('NOASSERTION',) else '', version=r['versao'], date=r['data'])
    ok = sum(v[0] for v in r['confirma'].values()); tot = sum(v[1] for v in r['confirma'].values())
    if tot: it['works'] = [ok, tot]
    for a, b in (('tecla', 'keys'), ('teclanova', 'keysNew'), ('comeco', 'start'), ('nota', 'note'), ('trava', 'blocked'), ('junto', 'needs'), ('briga', 'clash'), ('especial', 'special')):
        if m.get(a): it[b] = m[a]
    if m.get('br'): it['br'] = True
    if m.get('ajuste'): it['preset'] = m['ajuste']
    if m.get('trava'): itens.append(it); continue
    if m.get('solto'):
        it['files'] = []; dst = []
        for nome, d in m['solto']:
            a = next((a for a in r['anexos'] if a['nome'] == nome), None)
            if not a: erros.append(f'{ident}: anexo {nome} nao achado'); continue
            it['files'].append(dict(name=a['nome'], size=a['tam'], sha256=a['sha'], url=a['url'], map=[['', d + nome]], single=True)); dst.append(d + nome)
    else:
        z = [z for z in r['zips'] if not m.get('zip') or re.search(m['zip'], z['nome'])]
        if not z:
            a = [a for a in r['anexos'] if a['nome'].lower().endswith('.zip') and (not m.get('zip') or re.search(m['zip'], a['nome']))]
            if not a: erros.append(f'{ident}: sem zip'); continue
            z = [dict(a[0], arquivos=None)]
        z = max(z, key=lambda z: (not re.search(r'(?i)pengvin|darner|linux|source|debug|sdk|loader', z['nome']), z['tam'])) if not m.get('zip') else z[0]
        fs = [f.replace('\\', '/') for f in (z['arquivos'] or [])]
        mapa = m.get('mapa') or ([['mods/', 'mods/']] if m.get('especial') == 's21' else [['', None]] if m.get('especial') else auto(fs, r['usa']))
        o = aplica(fs, mapa); dst = [d for _, d in o]
        if fs and not m.get('especial'): ENT[ident] = z['arquivos']; DST[ident] = dst
        it['files'] = [dict(name=z['nome'], size=z['tam'], sha256=z['sha'], url=z['url'], map=mapa)]
        if m.get('dentro'): it['files'][0]['inside'] = m['dentro']
        if '--ver' in sys.argv: print(f"{ident:34} {z['nome'][:44]:44} {len(o):5}/{len(fs):<5} {mapa} {[d for d in dst if chave(d)][:5]}")
        if fs and not m.get('especial') and len(set(dst)) != len(dst): erros.append(f'{ident}: destino repetido')
    it['main'] = sorted({d for d in dst if chave(d)})[:12]
    if m.get('especial') == 'logos': it['main'] = ['mods/carswap.dll']
    if m.get('principal'): it['main'] = m['principal']; dst = m['principal']
    if not it['main']: erros.append(f'{ident}: nada que ligue ({dst[:3]})')
    if any(not f['sha256'] for f in it['files']): erros.append(f'{ident}: sem sha256')
    if any(d.startswith(('plugins/', 'scripts/')) for d in dst): it['vise'] = True
    itens.append(it)
ids = [i['id'] for i in itens]
for i in itens:
    for x in i.get('needs', []) + i.get('clash', []):
        if x not in ids and x not in ('kerosene', 'lafy'): erros.append(f"{i['id']}: aponta para {x}, que nao existe")
if len(set(ids)) != len(ids): erros.append('ids repetidos: ' + str({i for i in ids if ids.count(i) > 1}))
UNO = 'c7a52958ac997ba592a0b361bda30d0b2f735ee9'
itens.insert(0, dict(id='uno', name='Uno com Escada', cat='carros', desc='O Fiat Uno com escada no teto rodando em Leonida, no lugar de um carro do jogo.', repo='PedroRBC/Uno-VI', stars=0, license='', version='c7a5295', date='2026-12-21', br=True, main=['trocas/uno.pack'], files=[dict(name='uno.pack', size=26365105, sha256='b0ec8ebf22ccbf39782637fe687560fac13ea32197fd11bc3b9cd0a233987b0a', url=f'https://raw.githubusercontent.com/PedroRBC/Uno-VI/{UNO}/uno.pack', map=[['', 'trocas/uno.pack']], single=True)]))
# O co-op local (4PlayersCoop + ScriptHook VI, compilados aqui): nao vai mais no pacote, so na loja. Zip feito por montar-mods-proprios.py.
coop = os.path.join(pasta, 'coop.json')
if os.path.exists(coop):
    c = json.load(open(coop, encoding='utf-8'))
    itens.insert(0, dict(id='coop', name='Co-op local (até 4 jogadores)', cat='modos', desc='Até 4 pessoas no mesmo PC, cada uma no seu controle, na mesma tela.', repo='lyrio4148-code/Sherex-AMD', stars=0, license='GPL-3.0', version=c['versao'], date=c['data'], keys='LB + seta para a esquerda ou F8 abre o menu do co-op', special='coop', main=['coop/shvi/shvi_core.dll'], files=[dict(name=c['nome'], size=c['tam'], sha256=c['sha'], url=c['url'], map=[['coop/', 'coop/']])]))
if '--destinos' in sys.argv:   # para o teste de paridade do launcher (modstore.rs, the_zips_go_where_the_generator_said)
    json.dump({i['id']: dict(entradas=ENT[i['id']], destinos=sorted(DST[i['id']])) for i in itens if i['id'] in ENT}, open(os.path.join(pasta, 'destinos.json'), 'w', encoding='utf-8'), ensure_ascii=False)
usados = {s[1] for s in ns['S']}
packs = {k: dict(name=n, size=t, sha256=h, url=f"https://raw.githubusercontent.com/{ns['SAVES_REPO']}/{SAVES_COMMIT}/saves/" + urllib.parse.quote(n)) for k, (n, t, h) in ns['PACOTES'].items() if k in usados}
saves = [dict(id=i, pack=p, slot=s or '', chapter=c, name=n, mission=q, percent=round(q * 100 / 91), next=x) for i, p, s, c, n, q, x in ns['S']]
# `revision`: o launcher troca o catalogo dele por este (release `mods-1`) quando este numero e maior. `format`: so sobe se um launcher antigo nao souber instalar.
out = dict(format=1, revision=int(datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%d%H%M')), categories=[dict(id=a, name=b) for a, b in ns['CATEGORIAS']], mods=itens, packs=packs, saves=saves, savesRepo=ns['SAVES_REPO'])
json.dump(out, open(DEST, 'w', encoding='utf-8', newline='\n'), ensure_ascii=False, indent=1)
print(len(itens), 'mods,', sum(1 for i in itens if i.get('blocked')), 'travados,', len(saves), 'saves ->', DEST, os.path.getsize(DEST) // 1024, 'KB')
print('ERROS:', *erros, sep='\n  ') if erros else print('sem erros')
