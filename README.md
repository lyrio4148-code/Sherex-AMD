# Sherex AMD

**O motor da VODKA 0.5.0 rodando em placa AMD.** A VODKA ([skuza-oss/vodka](https://github.com/skuza-oss/vodka)) é um fork do
larp feito só para NVIDIA; em placa AMD ela cai. O Sherex AMD junta o **motor da VODKA** (a parte de processador, de onde vêm os
ganhos dela) com o **tradutor de shaders do canal AMD do larp** e corrige a trava que a VODKA tem em placa AMD.

**Versão atual: Sherex AMD 0.1.28, base VODKA 0.5.0** (a anterior, 0.28, era sobre a VODKA 0.4.14).

Feito e jogado numa **RX 6600 8 GB** (Ryzen 5 5600G, 16 GB de RAM, Windows 11, sem SAM/ReBAR), console Series S, 1080p com FSR 4.

**Este repositório não tem nenhum arquivo do jogo** (nem código, nem dados, nem saves, nem caches). Use a sua própria cópia.

## Novo na 0.1.28

- **Motor da VODKA 0.5.0**: o pacote de CPU da cidade (listas de comando traduzidas em threads próprias, caminhos sem trava,
  agendador para 6 núcleos), XeSS 3.0.2, o limite de memória de compromisso ao compilar pipelines, a correção da luz do sol vazando em
  interiores, a tela que não apaga com controle, e o resto da 0.5.0 que não depende do tradutor dela.
- **Mantido do Sherex**: o tradutor do larp AMD, os shaders da tabela AMD (os 87 `.dxil` saem iguais byte a byte aos da 0.28) e todas
  as proteções AMD do motor (abaixo).
- **Async compute desligado na AMD** (`crates/larp-gpu/src/queues.rs`): a fila de compute assíncrona é ligada por padrão na VODKA 0.5.0
  e só foi medida em NVIDIA; numa placa AMD ela fica desligada a menos que `LARP_ASYNC_COMPUTE=1`. A detecção da placa AMD passou para
  antes da criação das filas (`crates/larp-gpu/src/host.rs`), para a fila já nascer do tipo certo.
- **Compiladores de pipeline**: `LARP_PIPELINE_WORKERS` (VODKA 0.5.0) e `LARP_PRELOAD_THREADS` (larp AMD) valem os dois; sem nenhum,
  no máximo 8 numa AMD.
- **Fica de fora da 0.5.0**: as mudanças no tradutor da VODKA (`opt.rs`: diamantes, CFG, a correção das cutscenes brancas da RTX 50),
  porque o tradutor é o do larp AMD.
- **Launcher de volta** (`launcher/`): o da VODKA 0.5.0, adaptado para o Sherex:
  - sem atualização automática (as versões da VODKA são de NVIDIA e trocariam o motor AMD);
  - só usa `shader-replace-amd-wide` (nunca os shaders da VODKA nem os do código-fonte);
  - baixa o Agility SDK 1.621.0 (o que o motor pede) em vez do 1.620.2;
  - passa a configuração testada na AMD (a mesma do launcher em script da 0.28: FSR 4, `LARP_RT_HOLD_FRAMES=300`, sem os caminhos
    da VODKA que mudam o trabalho da placa);
  - opções novas: **Teclado e mouse no jogo** (desligado = o controle Xbox/XInput fica com o slot do jogador e funciona no jogo, não só
    no F10), **Listas diferidas**, **Async compute (experimental na AMD)**, **Segurar ray tracing ao entrar no mundo**;
  - esconde o que é só da NVIDIA (DLSS, Ray Reconstruction, MFG-Unlocker, Reflex) e os efeitos de tela que dependem do tradutor da VODKA;
  - marca Sherex (nome, ícone), sem o botão de apoio da VODKA; mostra a versão do Sherex e a base VODKA;
  - se acha sozinho quando a pasta é movida; save, configurações e cache em `%LOCALAPPDATA%\sherex-amd`.

## O que mudou em relação à VODKA, e por quê

1. **Tradutor de shaders trocado** (`crates/larp-shader`): é o do canal AMD do larp (larp 1.2.3-amd.2, `dfb8574`, com o patch do
   [port-gellhorn](https://github.com/luannzin/port-gellhorn) v0.10.0), mais `emit/vodka_compat.rs`, que dá ao motor da VODKA os nomes
   que ele pede (nada ali muda uma tradução). O tradutor da própria VODKA gera uma família inteira de shaders grandes de compute que
   derruba o compilador de shaders do driver AMD (`amdxc64.dll+0xd5aab0`, ainda no menu); o do larp AMD compila os mesmos.
2. **Shaders de substituição para a tabela de descritores da AMD** (`shaders/replace-amd/` + `apps/larp/build.rs`): **esta era a trava
   na entrada do mundo.** Na AMD o motor faz a tabela de descritores com 2.097.152 posições (na NVIDIA, 1.000.000), e os shaders de
   substituição acham as posições reservadas por um tamanho fixo na hora de compilar (`LARP_VIEW_HEAP_SIZE`). A VODKA carrega uma versão
   só, a de 1.000.000: numa RX 6600 o `CS_FormulaOperation` (`0aa7934094794dbf`) lia descritores errados, ficava em laço e a placa
   travava ~5 s depois de entrar no mundo (achado com DRED). O build gera `target/shader-replace-amd-wide/`, os shaders do larp
   AMD compilados para 2.097.152, que é o que o launcher usa.
3. **Proteções AMD do canal AMD do larp no motor**: detecção de placa AMD (`set_host_amd`), ray tracing segurado nos primeiros quadros
   que traçam (`LARP_RT_HOLD_FRAMES`, 60 por padrão na AMD; o launcher usa 300), estruturas de ray tracing em memória inteira
   (`LARP_WHOLE`), no máximo 8 compiladores de pipeline ao mesmo tempo, o pipeline do vidro que derruba o compilador AMD deixado de fora
   (`LARP_AMD_GLASS_PREPASS=1` devolve), FSR forçado por versão (`LARP_FSR_VERSION`), Agility SDK 1.621 (`apps/larp/src/agility.rs`),
   e (0.1.28) async compute desligado na AMD.
4. Dois shaders de substituição da VODKA (`d3c330847c597f3c`, `ecbdc68c0c21db6f`) com a variável `matrix` renomeada: o `dxc` do Windows
   SDK 22621 não aceita esse nome.
5. `prepare-shaders` com opções de diagnóstico (`LARP_PREPARE_CS_ONLY`, `_TRACE`, `_ONLY`, `_DUMP`, `_SKIP`): foi assim que os shaders
   que derrubavam o compilador foram achados sem abrir o jogo.
6. **Tirados**: os `scripts/` da VODKA (empacotam a versão dela e baixam DLSS, Streamline, MFG-Unlocker) e o `.github/` dela.

Os dois primeiros commits deste repositório são a VODKA 0.4.14 como veio do zip e o Sherex 0.28 sobre ela; o da 0.1.28 traz a VODKA
0.5.0 com as mudanças do Sherex por cima (junção de três vias com a 0.4.14 como base).

**Não tem**: DLSS, Streamline e geração de quadros da NVIDIA; os efeitos de tela desligáveis da VODKA (vinheta, desfoque, bordas
escuras, distorção de calor), que dependem do tradutor dela. Geração de quadros: a do FSR (F11), a do XeSS, ou o Lossless Scaling por
cima.

**Medido na 0.28** (RX 6600, com o DRED ligado, que custa uns 4–5 fps): 25,2 / 18,1 / 16,9 fps com <4 / 4–6 / 6–8 mil desenhos por
quadro. Conhecido: o motor da VODKA ocupa quase toda a memória da placa (7,2 GB numa de 8) e joga o resto para a RAM; com OBS e outros
programas abertos, **Card VRAM Budget** = 6144 no launcher (ou `--card-budget=6144` no `vodka.exe run`, ainda em teste) faz ele mirar
em ~5,8 GB.

## Baixar e jogar (release)

Na página **Releases** deste repositório, baixe o `Sherex-AMD-<versão>-win64.zip` e o `SHA256SUMS.txt`, e confira:
`Get-FileHash -Algorithm SHA256 .\Sherex-AMD-<versão>-win64.zip`. O zip já traz o `vodka.exe` compilado deste repositório, o
`sherex-launcher.exe`, os shaders da tabela AMD, o Agility SDK 1.621.0 (Microsoft) e o FidelityFX SDK 2.4.0 (AMD); não precisa da VODKA
nem de mais nada. Extraia numa pasta fora da do jogo e abra o **`sherex-launcher.exe`**: na primeira vez, aponte a pasta do jogo (a que
tem o `game_scarlett_master.exe`), ajuste o que quiser e clique em **Play**. Sem o launcher: `JOGAR-sem-launcher.cmd "<pasta do jogo>"`.

## Compilar

Precisa de: Rust (o `rust-toolchain.toml` pede o 1.98.1), Visual Studio Build Tools com C++ e o Windows SDK (o `dxc.exe` dele compila
os shaders de substituição; outro `dxc` pode ser apontado em `DXC`). Para o launcher: Node.js, pnpm e o WebView2.

```powershell
# motor
$env:DXC = 'C:\Program Files (x86)\Windows Kits\10\bin\10.0.22621.0\x64\dxc.exe'
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo build --release -p larp

# launcher
cd launcher
pnpm install
pnpm tauri build --no-bundle
```

Sai `target\release\vodka.exe`, `target\shader-replace\` (os shaders da VODKA, não usados) e `target\shader-replace-amd-wide\` (os do
larp AMD para a tabela da AMD), e `launcher\src-tauri\target\release\sherex-launcher.exe`. A CPU precisa de AVX2 (x86-64-v3).

## Arquivos de runtime (não vêm no repositório)

Ao lado do `vodka.exe`:

- `D3D12\D3D12Core.dll` e `D3D12\d3d12SDKLayers.dll`: **Microsoft Direct3D 12 Agility SDK 1.621.0** (pacote NuGet
  `Microsoft.Direct3D.D3D12` 1.621.0, pasta `build/native/bin/x64`). Tem que ser a 1.621: o exe pede essa versão. O launcher baixa
  e confere (página Runtimes).
- `fsr\amd_fidelityfx_loader_dx12.dll`, `fsr\amd_fidelityfx_upscaler_dx12.dll`, `fsr\amd_fidelityfx_framegeneration_dx12.dll`:
  **AMD FidelityFX SDK 2.4.0** (pasta `signedbin`). O launcher também baixa e confere.
- `shader-replace-amd-wide\`: copie o `target\shader-replace-amd-wide\` do build.

## Jogar (compilado do repositório)

Ponha o `sherex-launcher.exe`, o `vodka.exe`, o `shader-replace-amd-wide\` e os runtimes numa pasta **fora** do repositório (o motor
não grava nada dentro da árvore do código) e abra o launcher. O launcher em script da 0.28 continua funcionando direto do checkout
(acha `target\release\vodka.exe` e `target\shader-replace-amd-wide`):

```
JOGAR-Sherex-AMD.cmd
```

Save, cache e log ficam em `%LOCALAPPDATA%\sherex-amd`. **F10** é o menu (resolução, FSR, detalhe; o que muda lá fica salvo), **F9** o
painel de desempenho. A primeira abertura compila os pipelines no menu (pode passar de meia hora): espere, feche pelo X e abra de novo.
Se a placa cair ("device removed"), reinicie o PC antes de abrir de novo. Feche navegador e Discord antes de jogar: numa placa de 8 GB
cada MB conta.

## English

Sherex AMD 0.1.28 is the VODKA 0.5.0 engine (an NVIDIA-only fork of larp) running on AMD cards: VODKA's engine with the larp AMD
channel's shader translator (VODKA's own translator emits compute shaders that crash `amdxc64.dll`), the larp AMD replacement shaders
built for AMD's 2,097,152-descriptor view heap (VODKA loads builds made for 1,000,000, which read the wrong descriptors and hung the GPU
on entering the world), and the larp AMD channel's AMD safeguards in the engine; VODKA 0.5.0's new async compute queue is off on AMD
unless `LARP_ASYNC_COMPUTE=1`. It ships VODKA 0.5.0's launcher adapted for Sherex (no auto-update, AMD shaders only, Agility SDK 1.621,
the tested AMD settings, a keyboard/controller switch). Tested on an RX 6600 8 GB. No game files are included. Download the release zip
(Releases page), extract it and open `sherex-launcher.exe`; or build with `cargo build --release -p larp` (Rust 1.98.1, MSVC, Windows
SDK `dxc`) and `pnpm tauri build` in `launcher/`.

## Licença e créditos

**GPL-3.0-or-later** (`LICENSE`), como tudo de onde ele vem. Modificado em dezembro de 2026 a partir de:

- **VODKA** 0.5.0 (0.1.28) e 0.4.14 (0.28), por **skuza** e quem ela credita (`README-VODKA.md`, `CHANGELOG.md`):
  [skuza-oss/vodka](https://github.com/skuza-oss/vodka). O launcher (`launcher/`) é o da VODKA 0.5.0, modificado.
- **larp** e o canal AMD do **LarpCity** ([larpcity/larp](https://github.com/larpcity/larp)), via [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp)
  (`dfb8574`, larp 1.2.3-amd.2): o tradutor de shaders e os shaders de substituição AMD.
- **port-gellhorn**, por **luannzin** ([luannzin/port-gellhorn](https://github.com/luannzin/port-gellhorn)) v0.10.0: o patch sobre o larp.
- **VIctory** e todos os projetos que esses créditam.

O código-fonte completo do que este repositório gera é ele mesmo.
