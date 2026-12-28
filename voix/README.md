# Les voix livrées avec Runavox

Chaque fichier de ce dossier est une voix. Tu peux les lire, les copier et t'en inspirer.

Pas besoin d'écrire un fichier pour créer une voix : le Labo de Runavox fait la même chose à la
souris, et tu entends le résultat tout de suite. Cette page est pour ceux qui veulent comprendre
comment une voix est faite, ou en proposer une par une pull request. Pour partager une voix à toi,
lis plutôt [communaute/README.md](../communaute/README.md).

## Un fichier de voix

Voici `troll.json` :

```json
{
  "nom": "Troll",
  "categorie": "Créatures",
  "description": "Pâteuse, rauque, pas très maligne",
  "icone": "troll",
  "auteur": "Runavox",
  "volume": -3.3,
  "effets": [
    "ogre h=-6 t=-4 e=1.4",
    "rauque f=0.55",
    "b-troll f=0.4 h=-2 a=0.92",
    "cinema f=0.75 c=0.4",
    "egal g=3 b=-2 p=4",
    "r-grogne f=0.4 d=1.2"
  ]
}
```

| Champ | Ce qu'on y met |
| --- | --- |
| `nom` | Le nom affiché, 32 caractères au plus |
| `categorie` | `Sorciers`, `Créatures`, `Esprits`, `Narration`, `Objets enchantés` ou `Classiques` |
| `description` | Une phrase courte, 90 caractères au plus |
| `icone` | Le nom d'un fichier de [assets/icones](../assets/icones), sans `.svg` |
| `auteur` | Ton pseudo |
| `volume` | De -24 à 24. Baisse la voix si elle est trop forte, monte-la si elle est trop faible |
| `effets` | Les effets, un par ligne. Il en faut au moins un, et 16 au plus |

Le fichier s'appelle comme la voix, en minuscules, sans accent, avec des tirets à la place des
espaces : `vieux-sorcier.json`.

## Écrire un effet

Une ligne commence par le nom d'un effet, puis les réglages que tu veux changer :

```text
ogre h=-6 e=1.4
```

Ici, on prend l'effet `ogre`, on met la hauteur `h` à -6 et l'expression `e` à 1.4. Ce que tu
n'écris pas garde la valeur prévue pour cet effet. `ogre` tout seul marche aussi.

- Les nombres s'écrivent avec un point : `1.4`, pas `1,4`.
- Un choix s'écrit par son nom, avec `_` à la place des espaces : `s=Dragon`, `q=Tout_le_temps`.

Trois mots marchent avec tous les effets :

| Mot | Ce qu'il fait |
| --- | --- |
| `mix=0.5` | Mélange le son avec et sans l'effet. 0 : on n'entend pas l'effet. 1 : on n'entend que lui. Seulement pour les effets qui ont un réglage « Dosage » dans le Labo |
| `vol=-3` | Baisse ou monte le volume à la sortie de l'effet, de -24 à 24 dB |
| `coupe` | Garde l'effet dans la liste mais l'éteint |

L'ordre compte : le son passe dans le premier effet, puis dans le deuxième, et ainsi de suite. En
général, on change d'abord la voix (`ogre`), puis on la salit (`rauque`, `b-troll`), puis on la rend
plus dense (`cinema`), et on finit par le lieu (`cachot`).

## Écouter et vérifier

Il faut [Rust](https://www.rust-lang.org/fr/learn/get-started). Enregistre-toi quelques secondes,
puis lance ces commandes depuis la racine du projet :

```sh
# écrit ta phrase avec la voix du troll dans essai/troll.wav
cargo run --release -p runavox-outils -- --rendre ma-phrase.wav essai troll

# dit ce qu'il faut corriger dans les fichiers de voix
cargo run --release -p runavox-outils -- --verifier

# règle le champ « volume » de toutes les voix d'après ta phrase
cargo run --release -p runavox-outils -- --niveaux ma-phrase.wav
```

À la place de `troll`, tu peux donner le chemin d'un fichier : `communaute/ogre-des-caves.json`.
Sans rien, toutes les voix et tous les bruitages sont écrits.

## Tous les effets

Pour chaque sorte d'effet, le premier tableau donne les effets prêts à l'emploi, le deuxième donne
les réglages qu'ils ont tous en commun. Quand rien n'est écrit dans « Déjà réglé sur », l'effet
commence avec les valeurs « Au départ ».

« À gauche » et « bas » veulent dire une petite valeur, « à droite » et « haut » une grande : ce sont
les deux bouts du bouton dans le Labo.

<!-- effets : cette partie est faite par runavox-outils --documentation -->

### Hauteur

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `geant` | Géant | Un corps énorme : tout est plus grave et plus lent | `h=-7 t=-5.5 e=0.8 a=0.8` |
| `ogre` | Ogre | Large et bourru | `h=-5 t=-4 e=1.2 a=0.8` |
| `seigneur` | Seigneur | Posé, sûr de lui | `h=-3 t=-1.8 e=0.7 a=0.7` |
| `vieillard` | Vieillard | Une voix d'homme qui a vécu | `h=1.5 t=-0.6 e=1.1 a=0.6` |
| `adulte` | Voix d'homme | Ramène n'importe quelle voix vers celle d'un homme | `t=-0.4 a=1` |
| `dame` | Voix de femme | Ramène n'importe quelle voix vers celle d'une femme | `h=8.5 t=2.6 e=1.15 a=1` |
| `enfant` | Enfant | Petite voix claire | `h=13 t=4.6 e=1.3 a=1` |
| `gnome` | Gobelin | Petit, nerveux, qui monte dans les aigus | `h=6 t=4.2 e=1.7 a=0.8` |
| `elfe` | Elfe | Minuscule et craintif | `h=11 t=5.5 e=1.5 a=0.8` |
| `lutin` | Lutin | Tient dans une poche | `h=15 t=7.5 e=1.8 a=0.8` |
| `sorciere` | Sorcière | Aigre, qui part dans les hauteurs | `h=7 t=1.6 e=1.6 a=0.9` |
| `spectral` | Voix glacée | Haute et presque sans émotion | `h=2 t=-1 e=0.45 a=0.6` |
| `hauteur` | Hauteur | Change la hauteur et la taille de la voix |  |
| `grave` | Plus grave | Descend la voix | `h=-4 t=-1.5` |
| `aigu` | Plus aigu | Monte la voix | `h=4 t=1.5` |
| `expression` | Théâtral | Exagère tes intonations | `e=1.7` |
| `froid` | Sans émotion | Écrase tes intonations | `e=0.3` |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `h` | Hauteur. Plus grave ou plus aigu | de -24 à 24 demi-tons | `0` |
| `t` | Taille du personnage. Géant à gauche, lutin à droite | de -12 à 12 demi-tons | `0` |
| `e` | Expression. Bas : voix froide et plate. Haut : voix qui s'agite. | de 0 à 2.5 | `1` |
| `a` | S'adapte à ta voix. Donne le même personnage que ta voix soit grave ou aiguë | de 0 à 1 | `0` |

### Tremblement

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `tremble` | Tremblement | Voix chevrotante |  |
| `frisson` | Frisson | Petit tremblement rapide, de peur ou de froid | `f=0.35 v=9` |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Tremblement. Voix chevrotante | de 0 à 4 demi-tons | `0.5` |
| `v` | Vitesse | de 0.1 à 14 Hz | `5.5` |

### Rauque

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `rauque` | Rauque | Une gorge qui racle |  |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Rauque. Gorge qui racle | de 0 à 1 | `0.4` |

### Souffle

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `souffle` | Souffle | De l'air dans la voix |  |
| `murmure` | Murmure | Chuchote à ta place | `f=1` |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Souffle. Jusqu'au murmure complet | de 0 à 1 | `0.3` |

### Une seule note

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `note` | Une seule note | Ne monte et ne descend plus |  |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Une seule note. La voix ne monte et ne descend plus | de 0 à 1 | `1` |
| `n` | Note | de 50 à 500 Hz | `110` |

### Voix chantée

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `chant` | Voix chantée | Accroche ta voix à une gamme |  |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Voix chantée. Accroche ta voix à une gamme | de 0 à 1 | `1` |
| `g` | Gamme | `Toutes_les_notes`, `Majeure`, `Mineure`, `Cinq_notes` | `Mineure` |
| `k` | Ton | `Do`, `Do#`, `Ré`, `Ré#`, `Mi`, `Fa`, `Fa#`, `Sol`, `Sol#`, `La`, `La#`, `Si` | `Ré` |

### Double

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `double` | Double | Une deuxième voix parle avec toi |  |
| `octave` | Ombre grave | Ton double, une octave plus bas | `f=0.5 t=-3 r=12` |
| `ange` | Ombre aiguë | Ton double, une octave plus haut | `f=0.3 h=12 t=1 r=25` |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Volume du double | de 0 à 1 | `0.6` |
| `h` | Hauteur. Par rapport à ta voix transformée | de -24 à 24 demi-tons | `-12` |
| `t` | Taille | de -12 à 12 demi-tons | `-2` |
| `r` | Retard | de 0 à 150 millisecondes | `10` |

### Foule

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `foule` | Foule | Plusieurs personnes disent la même chose |  |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Volume de la foule | de 0 à 1 | `0.6` |
| `n` | Nombre de voix | de 1 à 5 | `4` |
| `e` | Écart entre les voix. Personne n'a tout à fait la même voix | de 0 à 7 demi-tons | `1.5` |
| `r` | Décalage. Personne ne parle tout à fait en même temps | de 0 à 150 millisecondes | `80` |

### Bête

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `b-troll` | Troll | De vrais grognements de troll articulent tes mots |  |
| `b-fauve` | Fauve | Feulements et crocs | `f=0.7 s=Fauve` |
| `b-loup` | Loup | La bête gronde sous chaque mot | `f=0.7 s=Loup` |
| `b-dragon` | Dragon | Un grondement immense | `f=0.8 s=Dragon h=-3 a=0.55` |
| `b-bete` | Bête | Grosse bête indéfinissable | `s=Bête` |
| `b-monstre` | Monstre | Gueule pleine de dents | `f=0.7 s=Monstre` |
| `b-spectre` | Spectre | Des plaintes de fantômes disent tes mots | `f=0.7 s=Spectre a=0.8` |
| `b-insecte` | Insecte | Cliquetis et mandibules | `s=Insecte a=0.6` |
| `b-vase` | Vase | Ça gargouille | `f=0.7 s=Vase a=0.6` |
| `b-gnome` | Petite bête | Un petit animal bavard | `f=0.5 s=Gnome` |
| `b-souffle` | Souffle froid | Un souffle dit tes mots | `f=0.8 s=Souffle a=0.9 v=0.5` |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Présence de la bête. De vrais cris d'animaux articulent tes mots | de 0 à 1 | `0.6` |
| `s` | Bête | `Troll`, `Fauve`, `Loup`, `Dragon`, `Bête`, `Spectre`, `Insecte`, `Vase`, `Souffle`, `Gnome`, `Monstre` | `Troll` |
| `h` | Hauteur. Bête énorme ou minuscule | de -18 à 18 demi-tons | `0` |
| `a` | Articulation. Bas : un grondement sous ta voix. Haut : la bête parle. | de 0 à 1 | `0.7` |
| `v` | Ta voix. Ce qui reste de ta voix à côté de la bête | de 0 à 1 | `1` |

### Bruits de bête quand tu te tais

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `r-souffle` | Respiration | On t'entend respirer après tes phrases |  |
| `r-grogne` | Grognements | Grogne quand tu te tais | `s=Troll` |
| `r-fauve` | Feulements | Gronde quand tu te tais | `f=0.45 s=Fauve` |
| `r-plainte` | Plaintes | Gémit quand tu te tais | `f=0.4 s=Spectre d=2.4` |
| `r-cliquete` | Cliquetis | Cliquette quand tu te tais | `f=0.4 s=Insecte d=0.8` |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Volume. Grogne ou respire quand tu te tais | de 0 à 1 | `0.5` |
| `s` | Bête | `Troll`, `Fauve`, `Loup`, `Dragon`, `Bête`, `Spectre`, `Insecte`, `Vase`, `Souffle`, `Gnome`, `Monstre` | `Souffle` |
| `h` | Hauteur | de -18 à 18 demi-tons | `0` |
| `q` | Quand | `Après_tes_phrases`, `Tout_le_temps` | `Après_tes_phrases` |
| `d` | Durée | de 0.3 à 3 secondes | `1.2` |

### Voix de cinéma

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `cinema` | Voix de cinéma | Dense, proche, puissante |  |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Force. Rend la voix dense et proche, comme au cinéma | de 0 à 1 | `0.5` |
| `c` | Chaleur | de 0 à 1 | `0.3` |

### Saturation

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `sature` | Saturation | Voix qui crache |  |
| `enfer` | Feu d'enfer | Voix brûlée | `f=0.7 t=3500` |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Saturation. Voix qui crache | de 0 à 1 | `0.4` |
| `t` | Brillance | de 800 à 12000 Hz | `6000` |

### Métal

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `metal` | Métal | Vibration métallique |  |
| `cristal` | Cristal | Tinte comme du verre | `f=0.35 n=740` |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Métal. Résonance métallique | de 0 à 1 | `0.4` |
| `n` | Note | de 5 à 1500 Hz | `60` |

### Son abîmé

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `abime` | Son abîmé | Vieille machine cassée |  |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Son abîmé. Vieille machine | de 0 à 1 | `0.4` |

### Dédoublement

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `choeur` | Dédoublement | Large et flottant |  |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Dédoublement. Voix large et flottante | de 0 à 1 | `0.6` |
| `v` | Vitesse | de 0.05 à 6 Hz | `0.7` |

### Tourbillon

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `tourbillon` | Tourbillon | Balayage magique |  |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Tourbillon. Balayage qui monte et descend | de 0 à 1 | `0.6` |
| `v` | Vitesse | de 0.05 à 6 Hz | `0.3` |
| `r` | Résonance | de 0 à 0.9 | `0.55` |

### Battement

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `battement` | Battement | Le volume palpite |  |
| `ailes` | Battement d'ailes | Hache la voix très vite | `f=0.7 v=22` |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Battement. Le volume palpite | de 0 à 1 | `0.5` |
| `v` | Vitesse | de 0.1 à 40 Hz | `6` |

### Égaliseur

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `egal` | Égaliseur | Cinq réglages de tonalité |  |
| `profond` | Profond | Du coffre sans perdre les mots | `g=6 b=2 m=-2 p=1 a=2` |
| `brillant` | Brillant | Clair et tranchant | `g=-3 p=3 a=6` |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `g` | Graves | de -18 à 18 dB | `0` |
| `b` | Bas-médiums. Boîte, chaleur | de -18 à 18 dB | `0` |
| `m` | Médiums. Nez, présence | de -18 à 18 dB | `0` |
| `p` | Présence. Netteté des mots | de -18 à 18 dB | `0` |
| `a` | Aigus. Air, sifflantes | de -18 à 18 dB | `0` |

### Filtre

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `filtre` | Filtre | Coupe les graves et les aigus |  |
| `radio` | Radio | Petit haut-parleur | `h=3000 b=420` |
| `etouffe` | Derrière la porte | De l'autre côté du mur | `h=750 b=20` |
| `sous-leau` | Sous l'eau | La tête dans le lac | `h=520 b=20` |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `h` | Couper au-dessus. Voix étouffée | de 300 à 20000 Hz | `3500` |
| `b` | Couper en dessous. Petit haut-parleur | de 20 à 2000 Hz | `300` |
| `p` | Pente. Franche : on entend la coupure. Douce : la voix s'allège. | `Franche`, `Douce` | `Franche` |

### Résonance

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `nez` | Nasillard | Parle du nez | `f=11 n=1250` |
| `gorge` | Gorge | Parle du fond de la gorge | `f=8 n=420` |
| `dents` | Sifflant | Fait siffler les s | `f=10 n=5200` |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Résonance | de -18 à 18 dB | `9` |
| `n` | Endroit. Bas : gorge. Milieu : nez. Haut : dents. | de 200 à 6000 Hz | `1200` |

### Salle

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `salle` | Salle | Une pièce ordinaire |  |
| `placard` | Placard | Tout petit et étouffé | `f=0.35 t=0.03 c=0.2 d=0` |
| `bain` | Salle de bain | Carrelage partout | `f=0.4 t=0.18 c=0.95 d=2` |
| `couloir` | Couloir | Un long couloir de pierre | `f=0.35 t=0.4 c=0.7 d=8` |
| `cachot` | Cachot | Humide et sombre | `f=0.42 t=0.45 c=0.35 d=10` |
| `escalier` | Tour | Dans l'escalier d'une tour | `f=0.45 t=0.6 c=0.75 d=18` |
| `grande-salle` | Grande salle | Un banquet sous un haut plafond | `f=0.38 t=0.72 d=28` |
| `grotte` | Grotte | Au fond d'une caverne | `f=0.5 t=0.8 c=0.4 d=35` |
| `cathedrale` | Cathédrale | Une nef immense | `f=0.5 t=0.97 c=0.6 d=45` |
| `au-dela` | Au-delà | Plus aucun mur | `f=0.8 t=1 c=0.3 d=80` |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Force. Près ou loin de toi | de 0 à 1 | `0.3` |
| `t` | Taille du lieu. Du placard à la cathédrale | de 0 à 1 | `0.5` |
| `c` | Clarté. Tapis et tentures à gauche, pierre nue à droite | de 0 à 1 | `0.5` |
| `d` | Distance des murs | de 0 à 120 millisecondes | `12` |
| `g` | Couper les graves. La voix garde ses graves, le lieu n'en renvoie pas : c'est ce qui le rend net | de 20 à 600 Hz | `220` |
| `e` | S'efface quand tu parles. Le lieu laisse passer tes mots et résonne dans les silences | de 0 à 1 | `0.5` |

### Écho

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `foret` | Forêt | Les troncs renvoient un peu ta voix | `f=0.18 d=140 r=0.3` |
| `echo` | Écho | Se répète |  |
| `montagne` | Montagne | Se répète au loin | `f=0.45 d=520 r=0.45` |
| `ricochet` | Ricochet | Rebondit très vite | `f=0.45 d=95 r=0.55` |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Force | de 0 à 1 | `0.35` |
| `d` | Délai | de 20 à 1000 millisecondes | `300` |
| `r` | Répétitions | de 0 à 0.85 | `0.35` |
| `e` | S'efface quand tu parles. Les répétitions laissent passer tes mots et reviennent dans les silences | de 0 à 1 | `0.5` |

### Inverser

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `inverse` | Inverser | Ta voix revient à l'envers, comme un sortilège |  |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Force. Mélange avec ta voix à l'endroit | de 0 à 1 | `0.5` |
| `d` | Longueur. Court : magie. Long : rêve. | de 200 à 1200 millisecondes | `560` |
| `c` | Couleur. Sombre à gauche, cristallin à droite | de 0 à 1 | `0.5` |
| `r` | Répétitions | de 0 à 0.8 | `0.28` |
| `e` | S'efface quand tu parles. L'esprit laisse passer tes mots et remonte dans les silences | de 0 à 1 | `0.6` |
| `b` | Brume. Fond les syllabes à l'envers en un souffle | de 0 à 1 | `0.4` |

### Miroitement

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `miroitement` | Miroitement | Ta voix laisse une traînée de lumière |  |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Force. Une traînée de lumière derrière la voix | de 0 à 1 | `0.4` |
| `t` | Taille du lieu | de 0 à 1 | `0.8` |
| `e` | Éclat. Ce qui monte à l'octave à chaque tour | de 0 à 1 | `0.5` |
| `c` | Clarté | de 0 à 1 | `0.6` |
| `p` | S'efface quand tu parles. La traînée laisse passer tes mots et brille dans les silences | de 0 à 1 | `0.5` |

### Tuyau

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `tuyau` | Tuyau | Parle dans un tuyau |  |
| `armure` | Armure | Résonne dans le métal | `f=0.6 n=260` |
| `bouteille` | Bouteille | Enfermé dans une fiole | `f=0.65 n=520` |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Résonance. Comme enfermé dans un objet | de 0 à 1 | `0.5` |
| `n` | Taille du tuyau. Long à gauche, court à droite | de 40 à 900 Hz | `180` |

### Fond sonore

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `f-vent` | Vent | Le vent souffle derrière toi |  |
| `f-feu` | Feu | La cheminée craque | `f=0.45 s=Feu` |
| `f-pluie` | Pluie | Il pleut | `s=Pluie` |
| `f-riviere` | Rivière | L'eau coule à côté | `s=Rivière` |
| `f-chaudron` | Chaudron | Ça bout | `s=Chaudron` |
| `f-grotte` | Gouttes | Des gouttes tombent au loin | `s=Grotte` |
| `f-souterrain` | Souterrain | Grondement sous la terre | `s=Souterrain` |
| `f-inquiet` | Inquiétant | Quelque chose approche | `f=0.25 s=Inquiétant` |
| `f-spectres` | Spectres | Des présences autour de toi | `s=Spectres` |
| `f-tombe` | Outre-tombe | Le vide | `f=0.4 s=Outre-tombe` |
| `f-magie` | Magie | Scintille doucement | `f=0.2 s=Magie` |
| `f-radio` | Grésillement | Vieux poste | `f=0.35 s=Grésillement` |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Volume. S'entend dès que ton micro est ouvert | de 0 à 1 | `0.3` |
| `s` | Fond | `Vent`, `Feu`, `Averse`, `Grotte`, `Magie`, `Grésillement`, `Outre-tombe`, `Pluie`, `Chaudron`, `Rivière`, `Souterrain`, `Inquiétant`, `Spectres` | `Vent` |

### Volume

| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |
| --- | --- | --- | --- |
| `volume` | Volume | Plus fort ou moins fort |  |

| Réglage | Ce qu'il change | Valeurs | Au départ |
| --- | --- | --- | --- |
| `f` | Volume | de -24 à 24 dB | `0` |

<!-- fin des effets -->
