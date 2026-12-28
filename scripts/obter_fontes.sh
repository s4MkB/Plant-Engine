#!/usr/bin/env bash
# Aquisição somente para revisão. Não compila, não instala, não executa fontes.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ $# -gt 0 ]] || { echo 'Uso: bash scripts/obter_fontes.sh planscript geo ioverlay rstar dxf'; exit 2; }
mkdir -p upstream
lock=upstream/fontes.lock.tsv
[[ -e "$lock" ]] || printf 'id\turl\tcommit\n' > "$lock"
for id in "$@"; do
  [[ "$id" =~ ^[a-z0-9_]+$ ]] || { echo 'ID inválido'; exit 2; }
  url=$(awk -F '\t' -v id="$id" '$1==id {print $2}' evolucao/FONTES.tsv)
  [[ "$url" =~ ^https://github\.com/[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+\.git$ ]] || { echo "Fonte desconhecida: $id"; exit 2; }
  pin=$(awk -F '\t' -v id="$id" '$1==id {print $3}' "$lock")
  target="upstream/$id"
  if [[ -e "$target" ]]; then
    echo "Pasta já existe: $target. Não será alterada." >&2
    [[ -n "$pin" && $(git -C "$target" rev-parse HEAD) == "$pin" ]] || exit 3
    continue
  fi
  git clone --no-recurse-submodules --no-checkout "$url" "$target"
  if [[ -z "$pin" ]]; then
    pin=$(git -C "$target" rev-parse HEAD)
  fi
  [[ "$pin" =~ ^[a-f0-9]{40}$ ]] || exit 3
  git -C "$target" -c advice.detachedHead=false checkout --detach "$pin"
  if ! awk -F '\t' -v id="$id" '$1==id {found=1} END {exit !found}' "$lock"; then
    printf '%s\t%s\t%s\n' "$id" "$url" "$pin" >> "$lock"
  fi
  echo "$id $pin — rever licenças e dependências antes de integrar."
done
