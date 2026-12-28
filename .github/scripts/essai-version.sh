#!/usr/bin/env bash
# Vérifie version.sh sur un petit dépôt jetable.
set -euo pipefail
script=$(cd "$(dirname "$0")" && pwd)/version.sh
export GITHUB_REPOSITORY=essai/essai
d=$(mktemp -d)
trap 'rm -rf "$d"' EXIT
cd "$d"
git init -q -b main
git config user.name essai
git config user.email essai@example.invalid
git config commit.gpgsign false

commit() { git commit -q --allow-empty -m "$@"; }
attend() { # description, attendu
  local r
  r=$(bash "$script" prochaine)
  if [ "$r" != "$2" ]; then
    echo "RATÉ $1 : « $r » au lieu de « $2 »" >&2
    exit 1
  fi
  echo "ok  $1"
}

commit "chore: début"
attend "première version" 0.3.0
git tag v0.3.0
attend "rien de neuf" ""
commit "docs: explique mieux"
commit "chore(deps): met à jour"
attend "rien à publier" ""
commit "fix(cable): attend le pilote"
attend "correctif" 0.3.1
commit "feat(labo): ajoute les flèches"
attend "nouveauté" 0.4.0
git tag v0.4.0
commit "perf: allège la réverbération"
attend "plus rapide" 0.4.1
commit "refactor!: change le format des codes"
attend "rupture avant la 1.0" 0.5.0
git tag v1.9.9
commit "fix: une chose"
attend "retenue" 1.9.10
commit "feat: autre" -m "BREAKING CHANGE: les codes changent"
attend "rupture après la 1.0" 2.0.0
commit "fix: aide" --author "Une Amie <amie@example.invalid>"
commit "chore(deps): robot" --author "dependabot[bot] <robot@example.invalid>"
notes=$(bash "$script" notes 2.0.0)
grep -q '^- Autre$' <<<"$notes" && grep -q '^- Une chose$' <<<"$notes" || { echo "RATÉ notes : $notes" >&2; exit 1; }
echo "ok  notes"
grep -q '^- Une Amie$' <<<"$notes" || { echo "RATÉ merci : $notes" >&2; exit 1; }
if grep -qE '^- (dependabot|.*\[bot\])' <<<"$notes"; then echo "RATÉ robot remercié : $notes" >&2; exit 1; fi
echo "ok  remerciements"

titre() { # titre, attendu (0 accepté, 1 refusé)
  local r=0
  bash "$script" titre "$1" >/dev/null 2>&1 || r=1
  [ "$r" = "$2" ] || { echo "RATÉ titre « $1 »" >&2; exit 1; }
}
titre "feat(labo): ajoute les flèches" 0
titre "fix!: change le format" 0
titre "chore(deps): met à jour" 0
titre "Ajoute les flèches" 1
titre "feat : ajoute les flèches" 1
titre "truc: ajoute les flèches" 1
echo "ok  titres"
