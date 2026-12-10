# Sherex AMD

**O motor da VODKA 0.4.14 rodando em placa AMD.** A VODKA ([skuza-oss/vodka](https://github.com/skuza-oss/vodka)) é um fork do
larp feito só para NVIDIA; em placa AMD ela cai. O Sherex AMD junta o **motor da VODKA** (a parte de processador, de onde vêm os
ganhos dela) com o **tradutor de shaders do canal AMD do larp** e corrige a trava que a VODKA tem em placa AMD.

Feito e jogado numa **RX 6600 8 GB** (Ryzen 5 5600G, 16 GB de RAM, Windows 11, sem SAM/ReBAR), console Series S, 1080p com FSR 4.

**Este repositório não tem nenhum arquivo do jogo** (nem código, nem dados, nem saves, nem caches). Use a sua própria cópia.

## O que mudou em relação à VODKA, e por quê

1. **Tradutor de shaders trocado** (`crates/larp-shader`): é o do canal AMD do larp (larp 1.2.3-amd.2, `dfb8574`, com o patch do
   [port-gellhorn](https://github.com/luannzin/port-gellhorn) v0.10.0), mais `emit/vodka_compat.rs`, que dá ao motor da VODKA os nomes
   que ele pede (nada ali muda uma tradução). O tradutor da própria VODKA gera uma família inteira de shaders grandes de compute que
   derruba o compilador de shaders do driver AMD (`amdxc64.dll+0xd5aab0`, ainda no menu); o do larp AMD compila os mesmos.
2. **Shaders de substituição para a tabela de descritores da AMD** (`shaders/replace-amd/` + `apps/larp/build.rs`): **esta era a trava
   na entrada do mundo.** Na AMD o motor faz a tabela de descritores com 2.097.152 posições (na NVIDIA, 1.000.000), e os shaders de
   substituição acham as posições reservadas por um tamanho fixo na hora de compilar (`LARP_VIEW_HEAP_SIZE`). A VODKA carrega uma versão
   só, a de 1.000.000: numa RX 6600 o `CS_FormulaOperation` (`0aa7934094794dbf`) lia descritores errados, ficava em laço e a placa
   travava ~5 s depois de entrar no mundo (achado com DRED). O build agora gera `target/shader-replace-amd-wide/`, os shaders do larp
   AMD compilados para 2.097.152, que é o que o atalho usa.
3. **Proteções AMD do canal AMD do larp no motor**: detecção de placa AMD (`set_host_amd`), ray tracing segurado nos primeiros quadros
   que traçam (`LARP_RT_HOLD_FRAMES`, 60 por padrão na AMD), estruturas de ray tracing em memória inteira (`LARP_WHOLE`), no máximo 8
   compiladores de pipeline ao mesmo tempo (`LARP_PRELOAD_THREADS`), o pipeline do vidro que derruba o compilador AMD deixado de fora
   (`LARP_AMD_GLASS_PREPASS=1` devolve), FSR forçado por versão (`LARP_FSR_VERSION`), Agility SDK 1.621 (`apps/larp/src/agility.rs`).
4. Dois shaders de substituição da VODKA (`d3c330847c597f3c`, `ecbdc68c0c21db6f`) com a variável `matrix` renomeada: o `dxc` do Windows
   SDK 22621 não aceita esse nome.
5. `prepare-shaders` com opções de diagnóstico (`LARP_PREPARE_CS_ONLY`, `_TRACE`, `_ONLY`, `_DUMP`, `_SKIP`): foi assim que os shaders
   que derrubavam o compilador foram achados sem abrir o jogo.
6. **Tirados**: o launcher da VODKA (`launcher/`, que se atualiza sozinho pelo GitHub dela e trocaria tudo pela versão NVIDIA), os
   `scripts/` (baixam DLSS, Streamline, MFG-Unlocker) e o `.github/` dela.

O primeiro commit deste repositório é a VODKA como veio do zip; o segundo é tudo isto, para dar para ver exatamente o que mudou.

**Não tem**: DLSS, Streamline e geração de quadros da NVIDIA; os efeitos de tela desligáveis da VODKA (vinheta, desfoque, bordas
escuras, distorção de calor), que dependem do tradutor dela. Geração de quadros: a do FSR (F11) ou o Lossless Scaling por cima.

**Medido** (RX 6600, com o DRED ligado, que custa uns 4–5 fps): 25,2 / 18,1 / 16,9 fps com <4 / 4–6 / 6–8 mil desenhos por quadro.
Conhecido: o motor da VODKA ocupa quase toda a memória da placa (7,2 GB numa de 8) e joga o resto para a RAM; com OBS e outros
programas abertos, `--card-budget=6144` na linha do `vodka.exe run` (ainda em teste) faz ele mirar em ~5,8 GB.

## Baixar e jogar (release)

Na página **Releases** deste repositório, baixe o `Sherex-AMD-<versão>-win64.zip` e o `SHA256SUMS.txt`, e confira:
`Get-FileHash -Algorithm SHA256 .\Sherex-AMD-<versão>-win64.zip`. O zip já traz o `vodka.exe` compilado deste repositório, os shaders
da tabela AMD, o Agility SDK 1.621.0 (Microsoft) e o FidelityFX SDK 2.4.0 (AMD). Extraia numa pasta fora da do jogo e dê dois
cliques em **`JOGAR-Sherex-AMD.cmd`**: o launcher (`Sherex-AMD.ps1`, dá para ler no Bloco de Notas) **acha o jogo sozinho** (a pasta
que tem o `MicrosoftGame.Config` do GTA VI, TitleId 7952987A; procura no seu usuário e nos discos), ou abre uma janela para você
escolher o executável; guarda a escolha, confere os arquivos do motor, avisa navegador/Discord abertos e abre o jogo com o log.
`JOGAR-Sherex-AMD.cmd -Escolher` escolhe o jogo de novo; `-SoProcurar` só confere, sem abrir.

## Compilar

Precisa de: Rust (o `rust-toolchain.toml` pede o 1.98.1), Visual Studio Build Tools com C++ e o Windows SDK (o `dxc.exe` dele compila
os shaders de substituição; outro `dxc` pode ser apontado em `DXC`).

```powershell
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo build --release --locked -p larp -j 4
```

Sai `target\release\vodka.exe`, `target\shader-replace\` (os shaders da VODKA, não usados pelo atalho) e
`target\shader-replace-amd-wide\` (os do larp AMD para a tabela da AMD). A CPU precisa de AVX2 (x86-64-v3).

## Arquivos de runtime (não vêm no repositório)

Ao lado do `vodka.exe` (`target\release\`):

- `D3D12\D3D12Core.dll` e `D3D12\d3d12SDKLayers.dll`: **Microsoft Direct3D 12 Agility SDK 1.621.0** (pacote NuGet
  `Microsoft.Direct3D.D3D12` 1.621.0, pasta `build/native/bin/x64`). Tem que ser a 1.621: o exe pede essa versão.
- `fsr\amd_fidelityfx_loader_dx12.dll`, `fsr\amd_fidelityfx_upscaler_dx12.dll`, `fsr\amd_fidelityfx_framegeneration_dx12.dll`:
  **AMD FidelityFX SDK 2.4.0** (pasta `signedbin`).

## Jogar (compilado do repositório)

O mesmo launcher funciona aqui (acha `target\release\vodka.exe` e `target\shader-replace-amd-wide`):

```
JOGAR-Sherex-AMD.cmd
```

Save, cache e log ficam em `%LOCALAPPDATA%\sherex-amd` (o motor não grava dado do jogo dentro da pasta do código). **F10** é o menu
(resolução, FSR, detalhe; o que muda lá fica salvo), **F9** o painel de desempenho. A primeira abertura compila os pipelines no menu
(pode passar de meia hora): espere, feche pelo X e abra de novo. Se a placa cair ("device removed"), reinicie o PC antes de abrir de
novo. Feche navegador e Discord antes de jogar: numa placa de 8 GB cada MB conta.

## English

Sherex AMD is the VODKA 0.4.14 engine (an NVIDIA-only fork of larp) running on AMD cards: VODKA's engine with the larp AMD channel's
shader translator (VODKA's own translator emits compute shaders that crash `amdxc64.dll`), the larp AMD replacement shaders built for
AMD's 2,097,152-descriptor view heap (VODKA loads builds made for 1,000,000, which read the wrong descriptors and hung the GPU on
entering the world), and the larp AMD channel's AMD safeguards in the engine. Tested on an RX 6600 8 GB. No game files are included.
Build with `cargo build --release --locked -p larp` (Rust 1.98.1, MSVC, Windows SDK `dxc`); put the Agility SDK 1.621.0 and FidelityFX
SDK 2.4.0 runtimes beside `vodka.exe`; run `JOGAR-Sherex-AMD.cmd`. Or download the release zip (Releases page), which has all of
that: its launcher finds the game by itself (the folder with GTA VI's `MicrosoftGame.Config`) or asks for the executable.

## Licença e créditos

**GPL-3.0-or-later** (`LICENSE`), como tudo de onde ele vem. Modificado em dezembro de 2026 a partir de:

- **VODKA** 0.4.14, por **skuza** e quem ela credita (`README-VODKA.md`, `CHANGELOG.md`): [skuza-oss/vodka](https://github.com/skuza-oss/vodka).
- **larp** e o canal AMD do **LarpCity** ([larpcity/larp](https://github.com/larpcity/larp)), via [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp)
  (`dfb8574`, larp 1.2.3-amd.2): o tradutor de shaders e os shaders de substituição AMD.
- **port-gellhorn**, por **luannzin** ([luannzin/port-gellhorn](https://github.com/luannzin/port-gellhorn)) v0.10.0: o patch sobre o larp.
- **VIctory** e todos os projetos que esses créditam.

O código-fonte completo do que este repositório gera é ele mesmo.
