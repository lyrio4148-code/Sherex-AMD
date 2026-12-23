# Mods que vão no pacote e a loja

## Consertos do Sherex (`patches/`)

Cada um se aplica com `git apply` em cima do commit indicado do autor.

| Mod | Repositório do autor | Commit | O que muda |
|---|---|---|---|
| Lafy Music 1.3.5 | https://github.com/dukezaummm/Lafy-Music | 8b2ce73 | Equalizador, paredão, controle remoto (Y), tremor, vento, eco, galera, vizinhos e polícia; teclas novas |
| Kerosene 0.14.0-alpha | https://github.com/ACDevkit/Kerosene | 3b33474 | As teclas do menu não chegam ao jogo pelo TrueKeys |
| phone-kit 0.3.0 | https://github.com/dazacode/phone-kit | 8ded167 | O teclado funciona nos apps com a geração de quadros ligada |
| VISE 0.9.1 | https://github.com/letilav0/VISE | 9fea479 | 64 vagas de imagem para os mods, em vez de 16 |

`vise-prompt_helpers.luau` é a biblioteca `scripts/lib/prompt_helpers.luau` do VISE com o E funcionando pelo TrueKeys.
O ViceHook 0.20.0 (https://github.com/0x000NULL/vicehook, commit b6b2535) vai sem mudança.

## Loja (`loja/`)

`catalogo.py` é a lista escrita à mão; `indices.json` guarda versão, tamanho e SHA-256 de cada arquivo. `ferramentas/montar-loja-de-mods.py` junta os dois no `modstore.json` do launcher. `conferir-links.py` testa os links e `requer.py` diz quais bibliotecas do VISE cada mod pede. O launcher baixa cada mod direto do GitHub do autor.

## Pacote (`ferramentas/`)

`montar-pacote-sherex.py` monta a pasta, o zip e o SHA256SUMS da release; `montar-mods-proprios.py`, o zip do co-op da loja. Os caminhos no começo de cada um são do PC onde o pacote é montado.
