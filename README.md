# SHEREXXX 3.0.28 (Sherex AMD), base VODKA 0.8.1

O código da 3.0.28, com tudo o que vai no pacote. Licença GPL-3.0, a mesma da VODKA (os arquivos LICENSE ficam em cada pasta).

- `motor/`: o motor (`vodka.exe`): a VODKA 0.8.1 com as mudanças do Sherex.
- `sherex/launcher/`: o launcher (Tauri: Rust em `src-tauri`, telas em `src`). As configurações de cada placa estão em `src-tauri/src/presets.rs` e a loja em `src-tauri/src/modstore.json`.
- `sherex/crates`, `sherex/shaders`: o módulo de configurações e os shaders da AMD.
- `mods-do-sherex/`: os consertos nos mods que vão no pacote, o gerador da loja e o que monta o pacote.
- `coop-pacote/`: o co-op local (4PlayersCoop, GPL-3.0), que na 3.0.28 é um mod da loja.
- `pacote-textos/`: o LEIA-ME, a lista de teclas e os créditos do pacote.

Os textos da 2.5.28 (Reclaim, Light 4 e Luzes Sherex) continuam na raiz como histórico.

## Compilar (Windows x64)

Rust 1.98.1 MSVC, as ferramentas C++ do Visual Studio e o Node.

```powershell
# motor: sai em motor/target/release/vodka.exe
cd motor
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo +1.98.1-x86_64-pc-windows-msvc build --release --locked -p larp --bin vodka

# launcher: sai em sherex/launcher/src-tauri/target/release/sherex-launcher.exe
cd ../sherex/launcher
pnpm install --frozen-lockfile
node node_modules/vite/bin/vite.js build
cd src-tauri
cargo +1.98.1-x86_64-pc-windows-msvc build --release --locked
```

O `vodka.exe` da release também usa um perfil de uso (PGO), gravado jogando; ele não vai no repositório. O núcleo NVIDIA (`vodka-nvidia.exe`) ainda é o da 2.5.28: o código dele está na branch `sherex-2.5.28`.
