# Monta o release do SHEREXXX (da 3.0.28 em diante). Regra do usuario (22/12/2026): o pacote leva SO o essencial
# (motor, launcher, Kerosene + ViceHook, VISE + Lafy) e tudo o que as funcoes do proprio launcher pedem; co-op, Uno
# e os outros mods sao baixados pela loja.
#
#   python -I ferramentas\montar-pacote-sherex.py <versao> <pasta do pacote de teste> [pasta de saida]
#   python -I ferramentas\montar-pacote-sherex.py <versao> <pasta do pacote de teste> --listar   (so confere)
#   python -I ferramentas\montar-pacote-sherex.py <versao> <pasta do pacote de teste> <pasta nova> --so-pasta   (sem o zip: um pacote de teste)
#
# As pastas PASTAS vem do pacote de teste (o que foi jogado). O que o launcher nao toca (nucleo NVIDIA, configs de
# fabrica, licencas) vem do release 2.5.28. Nada de saves, logs, simbolos, .bak nem .disabled do jogador.
import hashlib, os, re, shutil, sys, zipfile

RAIZ = r'C:\Dev\VIctory8GB'
ANTES = os.path.join(RAIZ, r'publicar\release\sherex-2.5.28\Sherex-AMD-2.5.28-win64.zip')
VICELUA = os.path.join(RAIZ, r'ref-vicehook-020\build\Release\ViceLua.asi')
PATCH_LAFY = os.path.join(RAIZ, r'patches\lafy-1.3.5-sherex-20261222g.patch')
TEXTOS = r'C:\DevNeo4\Sherex-2.7.28-coop\pacote-textos'   # LEIA-ME, teclas e creditos: valem por cima do pacote de teste
SOLTOS = ['vodka.exe', 'sherex-launcher.exe', 'SDL3.dll', 'sherex-076.marker']
PASTAS = ['D3D12', 'D3D12-AMD', 'fsr', 'xess', 'mfg', 'optiscaler', 'dlss', 'dlss-int8', 'streamline', 'kerosene', 'lafy',
          'truekeys', 'pipeline-list', 'shader-replace', 'shader-replace-amd-wide', 'shader-replace-nvidia',
          'shader-replace-own-lighting', 'licencas']
FONTE = r'C:\DevNeo4\Sherex-2.7.28-coop'
COMPILADOS = {   # os nossos, direto de onde compilam (valem por cima do pacote de teste)
    'vodka.exe': os.path.join(FONTE, r'motor\target-pgo-use\release\vodka.exe'),
    'sherex-launcher.exe': os.path.join(FONTE, r'sherex\launcher\src-tauri\target\release\sherex-launcher.exe'),
    'lafy/plugins/lafy-custom-radio.asi': os.path.join(RAIZ, r'ref-lafy-git\build\modules\Release\lafy-custom-radio.asi'),
}
DE_ANTES = [r'^vodka-nvidia\.exe$', r'^LICENSE\.txt$', r'^bindings\.ini$', r'^licencas/', r'^licenses/',
            ]   # sem o data/ da 2.5.28: o settings.ini e o menu_style.ini (card_budget 8192) de la eram de uma placa so; quem grava a config e o launcher
FORA = [r'\.(log|pdb|bak|dmp|diff|patch-old)$', r'antes-', r'/state\.ini$', r'/(cache|music)/.*\.(mp3|flac|wav|ogg|m4a|aac|wma|webm)$',
        r'^licencas/Lafy-Music-1\.3\.4-', r'^optiscaler/OptiScaler/']
TEM_QUE_TER = SOLTOS + ['LEIA-ME.txt', 'TECLAS-DOS-MODS.txt'] + [p + '/' for p in PASTAS] + ['kerosene/lua/ViceLua.asi', 'kerosene/mods/ViceHook.dll', 'mfg/MFGUnlocker.dll',
               'optiscaler/OptiScaler.asi', 'lafy/plugins/lafy-custom-radio.asi', 'lafy/plugins/phone-kit.asi', 'truekeys/truekeys.dll',
               'vodka-nvidia.exe', 'lafy/scripts/lib/menu_bridge.luau', 'lafy/scripts/lib/ui_kit.luau', 'lafy/scripts/lib/game_ui.luau']
NAO_PODE = ['coop/', 'trocas/', 'mods/', 'plugins/', 'scripts/', 'data/', 'mods-baixados/', 'mods-originais/']


def fora(rel):
    return any(re.search(p, rel, re.I) for p in FORA)


def main():
    versao, teste = sys.argv[1], sys.argv[2]
    listar, so_pasta = '--listar' in sys.argv, '--so-pasta' in sys.argv
    resto = [a for a in sys.argv[3:] if not a.startswith('--')]
    saida = resto[0] if resto else os.path.join(RAIZ, r'publicar\release', 'sherex-' + versao)
    nome = 'Sherex-AMD-' + versao   # o launcher de quem ja tem o Sherex procura o zip por este nome
    arqs = {}
    antes = zipfile.ZipFile(ANTES)
    for i in antes.infolist():
        rel = i.filename.split('/', 1)[1] if '/' in i.filename else ''
        if rel and not i.is_dir() and any(re.search(p, rel, re.I) for p in DE_ANTES) and not fora(rel):
            arqs[rel] = i
    for d in PASTAS:
        for r, _, fs in os.walk(os.path.join(teste, d)):
            for f in fs:
                p = os.path.join(r, f)
                rel = os.path.relpath(p, teste).replace(os.sep, '/')
                if not fora(rel):
                    arqs[rel] = p
    for f in SOLTOS:
        arqs[f] = os.path.join(teste, f)
    arqs.update(COMPILADOS)
    for r, _, fs in os.walk(TEXTOS):
        for f in fs:
            arqs[os.path.relpath(os.path.join(r, f), TEXTOS).replace(os.sep, '/')] = os.path.join(r, f)
    arqs['kerosene/lua/ViceLua.asi'] = VICELUA
    arqs['licencas/Lafy-Music-1.3.5-mudancas-do-Sherex.patch'] = PATCH_LAFY
    falta = [n for n in TEM_QUE_TER if not any(r == n or r.startswith(n) for r in arqs)]
    falta += [p for p in arqs.values() if isinstance(p, str) and not os.path.isfile(p)]
    sobra = [r for r in arqs if any(r.startswith(n) for n in NAO_PODE)]
    if falta or sobra:
        sys.exit('FALTA: %s\nNAO PODE IR: %s' % (falta, sobra[:10]))
    tam = {r: (os.path.getsize(s) if isinstance(s, str) else s.file_size) for r, s in arqs.items()}
    por = {}
    for r, t in tam.items():
        k = r.split('/')[0]
        por[k] = por.get(k, 0) + t
    print('%d arquivos, %.0f MB:' % (len(arqs), sum(tam.values()) / 1e6), ', '.join('%s %.0f' % (k, v / 1e6) for k, v in sorted(por.items(), key=lambda x: -x[1])))
    if listar:
        return
    pkg = saida if so_pasta else os.path.join(saida, nome)
    if os.path.exists(pkg):
        sys.exit(pkg + ' ja existe: apague ou use outra pasta.')
    for rel, src in sorted(arqs.items()):
        dst = os.path.join(pkg, rel.replace('/', os.sep))
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        if isinstance(src, str):
            shutil.copy2(src, dst)
        else:
            with antes.open(src) as a, open(dst, 'wb') as b:
                shutil.copyfileobj(a, b)
    with open(os.path.join(pkg, 'sherex-files.txt'), 'w', encoding='utf-8', newline='\r\n') as m:
        m.write('# SHEREXXX %s: os arquivos deste pacote (o launcher apaga das pastas do pacote o que nao estiver aqui).\n' % versao)
        m.writelines(r + '\n' for r in sorted(set(arqs) | {'sherex-files.txt'}, key=str.lower))
    if so_pasta:
        print('pasta pronta:', pkg)
        return
    zp = os.path.join(saida, nome + '-win64.zip')
    with zipfile.ZipFile(zp, 'w', zipfile.ZIP_DEFLATED, compresslevel=6) as z:
        for r, _, fs in os.walk(pkg):
            for f in sorted(fs):
                p = os.path.join(r, f)
                z.write(p, nome + '/' + os.path.relpath(p, pkg).replace(os.sep, '/'))
    h = hashlib.sha256()
    with open(zp, 'rb') as f:
        for b in iter(lambda: f.read(1 << 20), b''):
            h.update(b)
    with open(os.path.join(saida, 'SHA256SUMS.txt'), 'w', encoding='utf-8', newline='\n') as s:
        s.write('%s  %s\n' % (h.hexdigest(), os.path.basename(zp)))
    print(zp, round(os.path.getsize(zp) / 1e6, 1), 'MB', h.hexdigest())


if __name__ == '__main__':
    main()
