#!/usr/bin/env bash
# Calcule la prochaine version d'après les Conventional Commits depuis la dernière étiquette,
# et écrit les notes de version. N'affiche rien s'il n'y a rien à publier.
#   version.sh prochaine            -> 0.4.0
#   version.sh notes 0.4.0          -> texte des notes
#   version.sh poser 0.4.0          -> met le numéro dans les fichiers à compiler
#   version.sh titre "feat: ..."    -> refuse un titre de PR hors convention
set -euo pipefail

PREMIERE=0.3.0

derniere() { git describe --tags --abbrev=0 --match 'v[0-9]*' 2>/dev/null || true; }

plage() {
  local d
  d=$(derniere)
  if [ -n "$d" ]; then echo "$d..HEAD"; else echo HEAD; fi
}

prochaine() {
  local d sujets textes majeur mineur correctif
  d=$(derniere)
  if [ -z "$d" ]; then
    echo "$PREMIERE"
    return
  fi
  sujets=$(git log --no-merges --format=%s "$(plage)")
  textes=$(git log --no-merges --format=%b "$(plage)")
  IFS=. read -r majeur mineur correctif <<<"${d#v}"
  if grep -qE '^[a-z]+(\([^)]*\))?!: ' <<<"$sujets" || grep -qE '^BREAKING CHANGE: ' <<<"$textes"; then
    # Avant la 1.0, une rupture reste une version mineure. Le passage à 1.0 se décide à la main.
    if [ "$majeur" = 0 ]; then echo "0.$((mineur + 1)).0"; else echo "$((majeur + 1)).0.0"; fi
  elif grep -qE '^feat(\([^)]*\))?: ' <<<"$sujets"; then
    echo "$majeur.$((mineur + 1)).0"
  elif grep -qE '^(fix|perf)(\([^)]*\))?: ' <<<"$sujets"; then
    echo "$majeur.$mineur.$((correctif + 1))"
  fi
}

rubrique() { # titre, types
  local l
  l=$(git log --no-merges --format=%s "$(plage)" |
    grep -E "^($2)(\([^)]*\))?!?: " |
    sed -E 's/^[a-z]+(\([^)]*\))?!?: (.)/\2/; s/^(.)/- \U\1/' || true)
  if [ -n "$l" ]; then printf '\n### %s\n\n%s\n' "$1" "$l"; fi
}

merci() { # remercie les autres : ni le propriétaire du dépôt, ni les robots
  local l
  l=$(git log --no-merges --format=%aN "$(plage)" |
    grep -vixF "${GITHUB_REPOSITORY%%/*}" | grep -v '\[bot\]$' | sort -u | sed 's/^/- /' || true)
  if [ -n "$l" ]; then printf '\n### Merci à\n\n%s\n' "$l"; fi
}

notes() {
  local v=$1 d page=https://github.com/$GITHUB_REPOSITORY
  d=$(derniere)
  cat <<TEXTE
**[Télécharger Runavox.exe]($page/releases/download/v$v/Runavox.exe)**, puis double-clique dessus. Si tu l'as déjà, il se met à jour tout seul au prochain démarrage.
TEXTE
  if [ -n "$d" ]; then
    rubrique "Nouveautés" feat
    rubrique "Corrections" fix
    rubrique "Plus rapide" perf
    merci
  else
    printf '\nPremière version publique. La présentation est sur la [page du projet](%s).\n' "$page"
  fi
  cat <<TEXTE

<details>
<summary>Windows affiche un avertissement, ou tu veux vérifier le fichier</summary>

Runavox n'a pas de signature payante : clique sur *Informations complémentaires*, puis *Exécuter quand même*.

L'exe est compilé par GitHub à partir du code public. Pour en avoir la preuve, avec [l'outil de GitHub](https://cli.github.com) :

\`\`\`sh
gh attestation verify Runavox.exe --repo $GITHUB_REPOSITORY
\`\`\`

</details>
TEXTE
  if [ -n "$d" ]; then printf '\n[Tous les changements](%s/compare/%s...v%s)\n' "$page" "$d" "$v"; fi
}

poser() {
  local v=$1
  [[ $v =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "numéro de version invalide : $v" >&2; exit 1; }
  sed -i "s/^version = \"0\.0\.0\"$/version = \"$v\"/" Cargo.toml
  sed -i "s/0\.0\.0/$v/; s/0,0,0,0/${v//./,},0/" assets/app.rc
  grep -q "^version = \"$v\"$" Cargo.toml || { echo "Cargo.toml n'a pas changé" >&2; exit 1; }
}

titre() {
  grep -qE '^(feat|fix|perf|docs|test|refactor|style|build|ci|chore|revert)(\([^)]+\))?!?: [^ ]' <<<"$1" && return
  cat >&2 <<TEXTE
Ce titre ne suit pas la convention : « $1 »
Exemples : « feat(labo): ajoute les flèches », « fix(cable): attend le pilote ».
TEXTE
  return 1
}

case ${1:-} in
prochaine) prochaine ;;
notes) notes "$2" ;;
poser) poser "$2" ;;
titre) titre "$2" ;;
*) echo "version.sh prochaine | notes <version> | poser <version> | titre <titre>" >&2; exit 2 ;;
esac
