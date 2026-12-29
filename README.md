<div align="center">

<img src="docs/logo.png" width="112" alt="">

# Runavox

**Le changeur de voix libre, gratuit et fait par ses joueurs.**

Démon, vieille sorcière, Dame du lac, troll, narrateur… en direct dans ton jeu, sur Discord, partout.

[![Télécharger](https://img.shields.io/badge/T%C3%A9l%C3%A9charger-Runavox.exe-d9b566?style=for-the-badge)](https://github.com/Dolyyyy/runavox/releases/latest/download/Runavox.exe)

[![Version](https://img.shields.io/github/v/release/Dolyyyy/runavox?label=version&color=24293a)](https://github.com/Dolyyyy/runavox/releases/latest)
[![Contrôles](https://github.com/Dolyyyy/runavox/actions/workflows/publier.yml/badge.svg)](https://github.com/Dolyyyy/runavox/actions/workflows/publier.yml)
[![Licence](https://img.shields.io/badge/licence-GPL--3.0-24293a)](LICENSE)

<img src="docs/voix.png" alt="La page des voix de Runavox" width="860">

</div>

## Installer, en 30 secondes

1. **[Télécharge Runavox.exe](https://github.com/Dolyyyy/runavox/releases/latest/download/Runavox.exe)** et double-clique dessus. Il n'y a rien d'autre à installer.
2. Clique sur **Installer le micro virtuel** et accepte la demande de Windows.
3. Dans ton jeu ou sur Discord, choisis le micro **CABLE Output**.

Clique sur une voix et parle. Les mises à jour se font toutes seules.

> **Windows affiche « Windows a protégé votre ordinateur » ?** Clique sur *Informations complémentaires*, puis *Exécuter quand même*. Runavox n'a pas de signature payante, c'est tout. Le code est ici, et [chaque exe est compilé par GitHub](SECURITY.md#vérifier-lexe).

## Ce qu'on peut faire

- **Des voix prêtes à jouer**, réglables d'un curseur, avec un raccourci clavier pour chacune.
- **La phrase témoin** : enregistre une phrase une fois, puis clique sur les voix. Chacune te la rejoue. Fini de répéter la même chose quarante fois dans ton micro.
- **Le Labo** : branche les effets les uns derrière les autres et tourne les boutons pour fabriquer ta voix.
- **Plus de cent bruitages et ambiances**, tous de vrais enregistrements : rires d'enfants, cris, portes, cloches, orage. Un clic lance, un autre arrête en douceur. Tu peux enregistrer les tiens ou ajouter tes fichiers (mp3, wav, ogg, flac, m4a).
- **Les voix de la communauté** : un bouton pour proposer la tienne, et tout le monde la reçoit. Une voix se partage aussi par un simple code à coller.
- **Léger et privé** : un seul exe, environ 40 ms de retard, et ta voix ne quitte jamais ton PC.

<div align="center">
<img src="docs/labo.png" alt="Le Labo : une chaîne d'effets" width="860">
</div>

## Un souci ?

| Problème | Solution |
| --- | --- |
| Personne ne m'entend | Dans le jeu ou Discord, le micro doit être **CABLE Output**, pas ton vrai micro. Relance Discord s'il était déjà ouvert quand tu as installé Runavox. |
| Le micro virtuel n'apparaît pas | Redémarre le PC une fois après son installation. |
| Ça siffle quand je m'écoute | Mets un casque : tes haut-parleurs repassent dans ton micro. |
| Ma voix est hachée sur Discord | Dans Discord › Voix et vidéo, mets la suppression du bruit sur **Aucune** et coupe la sensibilité automatique. Runavox enlève déjà le bruit. |
| Je n'entends plus mon jeu | Windows a pris le câble comme sortie : remets ton casque dans les paramètres de son. |

Autre chose ? [Ouvre un ticket](https://github.com/Dolyyyy/runavox/issues/new/choose).

## Participer

Une voix, une idée, un bruitage, du code : tout est bienvenu, et la plupart des contributions ne demandent pas de savoir programmer. Tout est dans [CONTRIBUTING.md](CONTRIBUTING.md).

```sh
git clone https://github.com/Dolyyyy/runavox && cd runavox && cargo run -p runavox
```

## Merci

Le micro virtuel est **VB-CABLE**, de VB-Audio, distribué tel quel. C'est un donationware : [soutiens son auteur](https://www.vb-cable.com). Les sons, icônes et polices viennent d'artistes généreux, tous cités dans [CREDITS.md](CREDITS.md).

Runavox est sous licence [GPL-3.0 ou ultérieure](LICENSE) : tu peux l'utiliser, le modifier et le partager, à condition que ça reste libre. Merci de ne pas t'en servir pour te faire passer pour quelqu'un.
