# Runavox : guide pour les agents et les contributeurs

Runavox est un changeur de voix libre et gratuit pour Windows. On parle dans son micro, la voix
transformée ressort par un micro virtuel (VB-CABLE) que le jeu écoute. Les voix sont des chaînes
d'effets que chacun peut modifier dans le Labo et proposer aux autres.

## Où se trouve quoi

| Dossier | Contenu |
| --- | --- |
| `crates/moteur` | Le son, et rien d'autre : effets, voix, bruitages. Ni carte son, ni fenêtre, ni réseau. |
| `crates/appli` | L'application : cartes son, réglages, raccourcis, mises à jour, interface. |
| `crates/outils` | `runavox-outils` : rendre, mesurer et ranger les voix sans ouvrir l'appli. |
| `voix/` | Les voix livrées, un fichier JSON par voix. |
| `communaute/` | Les voix proposées par les joueurs, publiées sans nouvelle version. |
| `sons/` | Les enregistrements embarqués (domaine public CC0 uniquement). |
| `assets/` | Icônes, polices, ressources Windows, paquet VB-CABLE d'origine. |

Le trajet du son, dans `crates/appli/src/coeur/` :
micro → anti-bruit → porte → chaîne d'effets → bruitages → limiteur → micro virtuel et casque.

## Commandes

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p runavox-outils -- --rendre ma-voix.wav dossier/   # écouter toutes les voix
cargo run -p runavox-outils -- --niveaux ma-voix.wav           # recaler le volume des voix
cargo run -p runavox-outils -- --verifier                      # contrôler voix/ et communaute/
cargo run -p runavox-outils -- --documentation                 # refaire voix/README.md
```

Tout doit passer avant une PR ; l'intégration continue refait les mêmes contrôles, puis compile
l'exe Windows. Hors Windows, l'appli s'ouvre avec de fausses cartes son : pratique pour l'interface.

## Règles du fil audio

Le code appelé par `Coeur::traiter` tourne toutes les 10 ms et n'a pas le droit d'être en retard.

- Pas d'allocation, pas de verrou bloquant, pas de fichier, pas de réseau, pas de `println!`.
- Ce qui coûte cher se prépare dehors (`Chaine::new`) puis s'envoie par un `Ordre`.
- Un réglage ne saute jamais : on lisse, ou on fond l'ancienne chaîne dans la nouvelle.
- La sortie est toujours un nombre fini. `NaN` dans un filtre, c'est un micro muet jusqu'au
  redémarrage.

## Style

- Le code, les commentaires et les messages sont en français, avec des mots entiers
  (`position`, pas `pos` ni `p`). Une lettre seule est réservée aux boucles et aux formules courtes.
- Les grandeurs portent leur unité dans leur type : `Hertz`, `Decibels`, `DemiTons`,
  `Millisecondes`, `Part` (voir `unites.rs`). Pas de `f32` nu dans une signature publique du moteur
  quand une unité existe.
- Un choix est un `enum`, pas un nombre ni un texte. Les `match` sont exhaustifs, sans `_` quand
  ajouter un cas doit obliger à revenir ici.
- Une erreur attendue est un `Result` avec une phrase compréhensible. `unwrap` et `expect` sont
  réservés aux tests et aux données embarquées, vérifiées par un test.
- Un fichier, un sujet, en dessous de 400 lignes environ. Une fonction tient sur un écran.
- Un commentaire dit pourquoi, pas ce que la ligne fait déjà voir.
- `unsafe` seulement pour appeler Windows (et compter les allocations dans les tests), avec un
  commentaire `// SAFETY:`.
- Pas de nouvelle dépendance sans bonne raison, écrite dans la PR.

## Tests

Chaque effet a un test qui vérifie ce qu'il promet (un passe-haut coupe les graves, une note monte
d'une octave), pas seulement qu'il tourne. Toute voix livrée est rendue sur un extrait et doit rester
finie, sans saturer, et assez légère pour le temps réel. Un bug corrigé vient avec son test.

Les extraits de voix des tests sont dans `crates/moteur/essais/` (LibriVox, domaine public).

## Commits et versions

[Conventional Commits](https://www.conventionalcommits.org/fr/), en français, à l'impératif présent
ou au présent : `feat(labo): ajoute les flèches pour changer d'effet`.

- `feat` donne une version mineure, `fix` et `perf` un correctif. `docs`, `test`, `refactor`, `ci`
  et `chore` ne publient rien.
- Un push sur `main` publie tout seul la version, et l'appli de tout le monde se met à jour. Ne pas
  toucher au numéro dans `Cargo.toml` : il est posé par GitHub Actions.
- `publier.yml` fait tout : contrôles, exe, preuve de fabrication, page de version, puis il retélécharge
  l'exe en ligne pour le comparer. Le titre d'une PR est contrôlé, car il devient une nouveauté.
- Pas de ligne de signature d'outil dans les commits ni dans les PR.

## Interdits

- Aucun son, icône, nom ou réglage venant d'un logiciel concurrent, et aucune imitation d'une
  personne réelle.
- Aucun son qui ne soit pas CC0, aucune icône sans licence compatible (voir `CREDITS.md`).
- Le paquet VB-CABLE reste tel que VB-Audio le distribue, avec leur nom et leur site bien visibles.
- Rien ne part sur Internet en dehors de GitHub. Le micro et les enregistrements restent sur le PC.
