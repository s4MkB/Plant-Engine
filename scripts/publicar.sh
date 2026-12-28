#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[[ $# == 1 && "$1" =~ ^[A-Za-z0-9-]+/[A-Za-z0-9_.-]+$ ]] || { echo 'Uso: bash scripts/publicar.sh PROPRIETARIO/planta-engine'; exit 2; }
command -v gh >/dev/null || { echo 'Instale GitHub CLI (gh) e autentique-se na conta pretendida.'; exit 2; }
gh auth status
owner=${1%%/*}
actual=$(gh api user --jq .login)
[[ "$owner" == "$actual" ]] || { echo "Conta activa: $actual; destino: $owner. Confirme o proprietário e mude a conta, se necessário."; exit 2; }
[[ -d .git ]] || { git init -b main; git add .; git commit -m 'PLANTA Engine: base e geração autónoma'; }
if git remote get-url origin >/dev/null 2>&1; then echo 'Já existe origin; não será substituído.'; exit 2; fi
gh repo create "$1" --private --source=. --remote=origin --push
