#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p upstream
lock=upstream/fontes.lock.tsv
[[ -e "$lock" ]] || printf 'id\turl\tcommit\n' > "$lock"
[[ $# -gt 0 ]] || { echo 'Indicar IDs do catálogo'; exit 2; }
for id in "$@"; do
  [[ "$id" =~ ^[a-z0-9_]+$ ]] || exit 2
  url=$(awk -F '\t' -v id="$id" '$1==id {print $2}' evolucao/FONTES.tsv)
  [[ "$url" =~ ^https://github\.com/[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+\.git$ ]] || exit 2
  target="upstream/$id"
  pin=$(awk -F '\t' -v id="$id" '$1==id {print $3}' "$lock")
  if [[ -e "$target" ]]; then
    [[ -n "$pin" && $(git -C "$target" rev-parse HEAD) == "$pin" ]] || exit 3
    continue
  fi
  git clone --depth 1 --no-recurse-submodules --no-checkout "$url" "$target"
  if [[ -z "$pin" ]]; then pin=$(git -C "$target" rev-parse HEAD); else git -C "$target" fetch --depth 1 origin "$pin"; fi
  [[ "$pin" =~ ^[a-f0-9]{40}$ ]] || exit 3
  git -C "$target" -c advice.detachedHead=false checkout --detach "$pin"
  if ! awk -F '\t' -v id="$id" '$1==id {found=1} END {exit !found}' "$lock"; then printf '%s\t%s\t%s\n' "$id" "$url" "$pin" >> "$lock"; fi
done
