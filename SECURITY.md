# Sécurité

## Signaler une faille

Passe par [un signalement privé](https://github.com/Dolyyyy/runavox/security/advisories/new) plutôt
que par un ticket public. Seule la dernière version est suivie.

## Ce que fait Runavox

- Ta voix et tes enregistrements restent sur ton PC. Il n'y a ni compte, ni statistiques.
- L'appli ne contacte que GitHub, pour les mises à jour et les voix de la communauté.
- Une mise à jour n'est installée que si sa taille et son empreinte SHA-256 sont celles annoncées
  par la version publiée.
- Les voix reçues, par code ou par le catalogue, sont de simples réglages : elles sont bornées et
  ne contiennent jamais de programme.

## Vérifier l'exe

L'exe est compilé par GitHub à partir de ce code, et chaque version porte une preuve de provenance :

```sh
gh attestation verify Runavox.exe --repo Dolyyyy/runavox
```

Le seul endroit officiel est <https://github.com/Dolyyyy/runavox/releases>. Un « Runavox » trouvé
ailleurs, surtout s'il faut coller une commande pour l'installer, n'est pas le nôtre.
