# Les voix de la communauté

Ce dossier contient les voix faites par les joueurs. Chaque fichier est une voix. Tout le monde les
reçoit dans Runavox, dans la catégorie « Communauté », sans attendre une nouvelle version.

## Proposer ta voix depuis Runavox

C'est le plus simple, il n'y a rien à écrire.

1. Crée ta voix dans le Labo, ou modifie une voix qui existe déjà.
2. Ouvre-la dans tes voix et clique sur « Proposer à tous ».
3. Donne ton pseudo et choisis une catégorie. Une page GitHub s'ouvre, déjà remplie.
4. Relis la page et envoie-la. Il faut un compte GitHub, c'est gratuit.

Quelqu'un du projet écoute ta voix. Si elle est acceptée, elle est ajoutée ici et arrive chez tout
le monde. Sinon, on te répond sur la même page.

## Proposer ta voix avec un fichier

Si tu as l'habitude de GitHub, tu peux aussi ouvrir une pull request qui ajoute un fichier dans ce
dossier. Le plus rapide est de copier une voix de [voix/](../voix) et de la modifier. Le format et
la liste de tous les effets sont expliqués dans [voix/README.md](../voix/README.md).

Le nom du fichier est le nom de la voix en minuscules, sans accent, avec des tirets à la place des
espaces : `ogre-des-caves.json`.

Si tu as Rust, vérifie ton fichier avant de l'envoyer :

```sh
cargo run --release -p runavox-outils -- --verifier
```

Sinon, envoie-le quand même : GitHub fait la même vérification et te dit ce qu'il faut corriger.

## Ce qui est accepté

- Une voix qu'on comprend. Demande à un ami de t'écouter sans lui dire ce que tu vas dire.
- Un personnage inventé. Pas d'imitation d'une vraie personne, ni d'un acteur.
- Pas de réglages copiés d'un autre logiciel.
- Un nom et une description corrects, sans lien et sans publicité. Le nom fait 32 caractères au
  plus, la description 90.

En proposant une voix, tu acceptes qu'elle soit partagée avec Runavox, sous la même licence que lui.
