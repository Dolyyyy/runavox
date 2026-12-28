# Contribuer à Runavox

Merci de venir aider. Pas besoin de savoir programmer : une bonne voix vaut un bon morceau de code.

## Proposer une voix, sans rien installer de plus

1. Dans Runavox, compose ta voix dans le **Labo** et enregistre-la.
2. Dans sa fiche, clique sur **Proposer à tous**. Un ticket GitHub s'ouvre, déjà rempli.
3. Envoie-le. Une fois acceptée, ta voix arrive chez tout le monde dans l'heure, avec ton pseudo.

On accepte une voix si elle reste compréhensible, si elle apporte quelque chose de nouveau et si
elle n'imite pas une personne réelle.

## Signaler un problème, proposer une idée

Par un [ticket](https://github.com/Dolyyyy/runavox/issues/new/choose). Dis ce que tu faisais et ce
que tu entendais : c'est souvent plus utile que le nom du problème.

## Toucher au code

Il faut [Rust](https://rustup.rs). Sous Linux ou WSL, tout marche sans carte son : l'appli s'ouvre
avec de faux appareils.

```sh
git clone https://github.com/Dolyyyy/runavox
cd runavox
cargo run -p runavox            # ouvre l'appli
cargo test --workspace          # tous les tests
```

Pour entendre une voix sans ouvrir l'appli, à partir d'un enregistrement WAV à 48 kHz en mono :

```sh
cargo run --release -p runavox-outils -- --rendre moi.wav rendus/
```

L'architecture, le style et les règles du son en temps réel sont dans [AGENTS.md](AGENTS.md). Le
format d'une voix est dans [voix/README.md](voix/README.md).

### Envoyer une PR

1. Une branche par sujet, une PR par sujet.
2. Un titre en [Conventional Commits](https://www.conventionalcommits.org/fr/) : `feat` et `fix`
   publient une version, donc c'est ce titre que les gens liront dans les nouveautés.
3. Avant d'envoyer :

   ```sh
   cargo fmt --all
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```

4. GitHub refait ces contrôles et compile un exe Windows, à télécharger en bas de la page des
   contrôles pour essayer la PR avant de la fusionner.

Une PR faite avec l'aide d'une IA est la bienvenue si tu l'as relue, essayée et que tu peux
l'expliquer.

## Sons et icônes

Les sons doivent être CC0 (domaine public) ou enregistrés par toi. Les icônes viennent de
[game-icons.net](https://game-icons.net). Ajoute la source dans [CREDITS.md](CREDITS.md). Rien ne
doit venir d'un autre changeur de voix, d'un jeu ou d'un film.

## Licence

En contribuant, tu acceptes que ton travail soit publié sous la licence du projet, la
[GPL-3.0 ou ultérieure](LICENSE) : Runavox et ses dérivés restent libres.
