#!/bin/bash
# Compila o motor do Sherex com o PC inteiro (pedido do usuario, 22/12). O larp-gpu vai em 16 partes: com uma so ele
# levava 10 dos 11 minutos num nucleo. O lto "fat" do Cargo.toml continua. PARTES=1 volta ao jeito antigo.
# Uso: bash compilar-motor.sh [nome do log]
B=/c/DevNeo4/Sherex-2.7.28-coop/motor; LOG=/c/Dev/VIctory8GB/logs/build-motor-${1:-$(date +%Y%m%d-%H%M)}.log
if tasklist | grep -qi "^vodka.exe\|^larp.exe\|^UnrealEditor"; then echo "jogo ou Unreal aberto: nao compilo"; exit 1; fi
cd $B || exit 1
export PATH="$USERPROFILE/.cargo/bin:$PATH" CARGO_TARGET_DIR='C:\DevNeo4\Sherex-2.7.28-coop\motor\target-pgo-use'
export RUSTFLAGS='-C target-cpu=x86-64-v3 -Cprofile-use=C:\DevNeo4\Sherex-2.7.28-v081\pgo-data\merged.profdata'
s=$(date +%s)
cargo +1.98.1-x86_64-pc-windows-msvc build --release --locked -p larp -j 12 \
  --config "profile.release.package.larp-gpu.codegen-units=${PARTES:-16}" > "$LOG" 2>&1; r=$?
echo "saida $r em $(( $(date +%s)-s )) s, larp-gpu em ${PARTES:-16} parte(s)"; grep -E "^error" "$LOG" | head; tail -1 "$LOG"
sha256sum target-pgo-use/release/vodka.exe; exit $r
