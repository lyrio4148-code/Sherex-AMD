# Sherex AMD — guia para quem for atualizar esta versão

**Foco do projeto, nesta ordem: desempenho (fps e frame time estável) → qualidade da imagem → estabilidade mantida.**
Toda mudança tem que ganhar fps ou tirar travadinha sem estragar a imagem nem derrubar a estabilidade que já existe.
Se não der para medir o ganho, não entra como padrão: entra desligada, atrás de uma variável `LARP_...`.

PC de referência: RX 6600 8 GB, Ryzen 5 5600G, 32 GB de RAM, Windows 11, sem SAM/ReBAR.

## Regras que não mudam

1. **O "28" do fim da versão nunca muda** (1.11.28, 1.12.28...). Use `.sherex\version.ps1 -Next -VodkaBase <base>`.
2. **Nunca estourar a VRAM.** Uma placa acima do orçamento derruba o fps para 10–13 (o Windows tira memória da placa).
   Confira com `LARP_MEM_LOG=1` (linha "the card's budget") ou com o overlay do F9: `VRAM usado / alvo / orçamento`.
3. **Nada de bug de textura em troca de fps.** Exemplo real: `LARP_ALIAS_OVERLAP_LIMIT=0` economiza ~800 MB numa placa
   de 8 GB, mas traz brilhos coloridos em vidros, carros e na beira da água quando a tela muda. Por isso ele é só uma opção
   ("Economia de VRAM"), desligada por padrão.
4. **Não invalidar o cache de shaders de todo mundo à toa.** O hash do tradutor (`crates/larp-gpu/src/shader_cache.rs`,
   `build()`) cobre todo o código de `crates/larp-shader` e o próprio `shader_cache.rs`: qualquer edição ali faz todo
   jogador traduzir todos os shaders de novo. Conserto de um programa só:
   - escreva o código entre linhas `// sherex-key-skip: begin` e `// sherex-key-skip: end` (essas regiões ficam fora do hash);
   - ponha a chave do conserto por programa em `by_hash::rules_for` (só o programa afetado é traduzido de novo);
   - confira que o arquivo sem essas regiões é igual ao do commit anterior.
5. **Variável nova que não muda pipeline** (memória, ritmo, filas) vai para `RUNTIME_ONLY` em
   `crates/larp-gpu/src/pipeline/manifest.rs`, senão o manifesto de pipelines é jogado fora quando ela muda.
6. **Nada de executável pronto de terceiros** (nem "MFG Unlocker"). Código baixado de outro projeto é lido antes de compilar.
7. **Antes de publicar: zip de teste** (`.sherex\package.ps1 ... -Out <pasta-de-teste>`). Commit, push e release só com o
   OK do dono do repositório. Toda versão sai também como Sherex RDNA de teste (`-Edition rdna`, tag `rdna-X.Y.28`).
   Sem release no GitHub o launcher não acha a versão.

## Presets gráficos (launcher, `launcher/src-tauri/src/presets.rs`)

- **Ultra** (16 GB ou mais), **Alto** (10–12 GB), **Médio** (8 GB, medido na RX 6600), **Baixo** (menos de 8 GB ou placas
  antigas: RX 5000, RX 400/500, Vega).
- O preset recomendado para a placa preenche as opções do F10 que o jogador nunca escolheu. Um preset escolhido no
  launcher grava todas as opções dele.
- Ao mexer num preset: mantenha a imagem bonita (texturas e sombras do sol são o que mais aparece), corte primeiro o que
  custa muito e quase não se vê (reflexos, espelhos, partículas, volumetria, desfoque de profundidade).
- O teste `every_preset_uses_known_options_with_known_values` garante que toda opção e todo valor existem.

## O que já está no motor para AMD (não remova sem medir)

| O quê | Variável | Ganho |
|---|---|---|
| Cópias pequenas de buffers em heaps de 256 KiB | `LARP_PACK_COPIES` | ~430 MB de VRAM a menos em 8 GB |
| Ritmo de quadros uniforme com FSR FG | `LARP_EVEN_PACING` | pior 1% bem mais estável, sem custo de fps |
| Heaps próprios para tiles de RT/streaming | `LARP_TILE_HEAPS` | menos memória presa na placa |
| Conserto RX 6000 do programa 3e28ebd6128bd351 | `LARP_HEAP_NONUNIFORM` | sem crash na 1ª cutscene / efeitos de dano |
| Commit da memória do console só com folga | `LARP_COMMIT_WHOLE` | sem crash 0x80000003 em +0x19f4f58 |
| Envio enquanto prepara (8 GB) | `LARP_SEND_AS_PREPARED` | +1,5 fps na RX 6600 |
| Streaming de texturas em 2500 MB (8 GB) | `--stream-budget` | a placa não estoura |

## Ideias contra stuttering (travadinhas) para as próximas versões

Medir antes e depois com o overlay do F9 (1% low / 0,1% low / longest) e a linha "times between presents" do log.

1. **Pipelines montados na hora** (a causa nº 1 de travadinha ao mirar, entrar num carro ou ver um efeito novo):
   - rodar **Preparar shaders** depois de cada atualização e de cada driver novo;
   - portar o `KEEP_DRAWN_PIPELINES` do clancy-larp (guarda os pipelines que o jogo realmente desenhou), com um teto
     baixo em placas de 8 GB (cada pipeline guardado custa ~70 KB de VRAM);
   - ver no log "dropped per frame: N without a host pipeline" durante a travadinha.
2. **Desfoque de profundidade ao mirar**: a mira liga o depth of field; desligado (`depth_of_field = off`, já nos presets
   Médio e Baixo) some o custo e a primeira travadinha da mira.
3. **Texturas subindo de qualidade ao dar zoom/mirar**: o streamer troca muitas texturas de uma vez. Testar
   `max_tex_upgrades_per_frame` menor (opção "não testada" do F10) e medir.
4. **VRAM perto do limite**: quando passa do orçamento o Windows move memória e trava. Manter o uso abaixo do alvo
   (presets, `--stream-budget`, `LARP_PACK_COPIES`).
5. **Empréstimo do orçamento de streaming durante a pausa de streaming** (`STREAM_LOAN` do clancy-larp): evita o crash e
   a travada longa ao carregar save/cutscene em 8 GB. Risco médio: portar com os testes dele.
6. **SAM/ReBAR ligado na BIOS**: no clancy-larp a preparação de quadros caiu de ~10 ms para 3–6 ms com ReBAR. Testar no
   PC antes de portar o envio direto para a VRAM (`BUFOBJ_MAPPED`).
7. **Frame pacing**: limitar o fps a um valor que a placa segura sempre (ex.: 40 com FSR FG = 80) é mais liso que fps
   solto oscilando.
