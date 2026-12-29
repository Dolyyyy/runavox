# Crédits

Runavox est distribué sous licence [GPL-3.0 ou ultérieure](LICENSE). Il s'appuie sur le travail de :

## Micro virtuel

**VB-CABLE**, de VB-Audio (Vincent Burel), distribué tel quel dans l'exe. C'est un donationware : si
Runavox te sert, soutiens son auteur sur [www.vb-cable.com](https://www.vb-cable.com). VB-CABLE
n'est pas couvert par la licence de Runavox.

## Sons

Tous sont dans le domaine public, puis découpés, nettoyés et parfois superposés.
[sons/SOURCES.md](sons/SOURCES.md) donne l'enregistrement d'origine de chaque bruitage.

La plupart viennent de la [USC Optical Sound Effects Library](https://archive.org/details/sound-effect-libraries-red-gold-sunset-editorial) :
des bruitages de cinéma enregistrés à Hollywood dès les années 1930, sauvés et offerts à tous (CC0)
par l'université de Californie du Sud et l'Internet Archive.

La boîte à musique (stephan) et l'orgue (TwoScarsUp) viennent de
[Wikimedia Commons](https://commons.wikimedia.org), domaine public.

Les cris de bêtes, les rires de monstres et trois ambiances viennent
d'[OpenGameArt.org](https://opengameart.org) (CC0) :

| Paquet | Auteur |
| --- | --- |
| [80 CC0 creature SFX](https://opengameart.org/content/80-cc0-creature-sfx), [suite](https://opengameart.org/content/80-cc0-creture-sfx-2), [80 CC0 RPG SFX](https://opengameart.org/content/80-cc0-rpg-sfx), [100 CC0 SFX](https://opengameart.org/content/100-cc0-sfx), [suite](https://opengameart.org/content/100-cc0-sfx-2), [100 CC0 metal and wood SFX](https://opengameart.org/content/100-cc0-metal-and-wood-sfx), [30 CC0 SFX loops](https://opengameart.org/content/30-cc0-sfx-loops) | rubberduck |
| [16 monster growls](https://opengameart.org/content/16-monster-growls) | starninjas |
| [Ghost/monster sounds](https://opengameart.org/content/ghostmonster-sounds) | iletzy |
| [Big scary troll sounds](https://opengameart.org/content/big-scary-troll-sounds), [Monster snarls](https://opengameart.org/content/monster-snarls) | darsycho |
| [Wolf monster sound](https://opengameart.org/content/wolf-monster-sound) | caveboytup |
| [Monster or beast sounds](https://opengameart.org/content/monster-or-beast-sounds) | pauliuw |
| [Breathing tired](https://opengameart.org/content/breathing-tired) | mikeask |
| [Ghost breath](https://opengameart.org/content/ghost-breath), [4 atmospheric ghostly loops](https://opengameart.org/content/4-atmospheric-ghostly-loops), [Ghost monster voice](https://opengameart.org/content/ghost-monster-voice-moaning-growling) | qubodup |
| [CC0 deep monster roar](https://opengameart.org/content/cc0-deep-monster-roar) | trazzz123 |
| [Witch cackle](https://opengameart.org/content/witch-cackle), [Evil laugh](https://opengameart.org/content/evil-laugh) | antumdeluge |
| [Evil cackle laugh 1](https://opengameart.org/content/evil-cackle-laugh-1), [2](https://opengameart.org/content/evil-cackle-laugh-2), [Ghostly cackle laugh](https://opengameart.org/content/ghostly-cackle-laugh-1) | nocturnalvanguard |
| [Horror breathing](https://opengameart.org/content/horror-breathing) | primbal |
| [Monster sound pack 1](https://opengameart.org/content/monster-sound-pack-volume-1), [Ghost](https://opengameart.org/content/ghost) | ogrebane |

## Images et polices

- Icônes : [game-icons.net](https://game-icons.net), par Lorc, Delapouite, Skoll et d'autres, licence
  [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/), recolorées.
- Polices : Cinzel (Natanael Gama) et Alegreya Sans (Juan Pablo del Peral), licence
  [OFL](assets/polices/OFL.txt).

## Voix des tests

Extraits de lectures de [LibriVox](https://librivox.org), domaine public.

## Méthodes

La hauteur de la voix est suivie selon RAPT (David Talkin, *A Robust Algorithm for Pitch Tracking*,
1995), réécrit pour Runavox. Le changement de hauteur a été mesuré contre
[WORLD](https://github.com/mmorise/World), [Rubber Band](https://breakfastquay.com/rubberband/) et
[Signalsmith Stretch](https://github.com/Signalsmith-Audio/signalsmith-stretch), dont aucun code
n'est repris.

## Bibliothèques

egui, cpal, nnnoiseless (RNNoise), symphonia, resvg, ureq et les autres paquets Rust listés dans
[Cargo.toml](Cargo.toml) et `Cargo.lock`.
