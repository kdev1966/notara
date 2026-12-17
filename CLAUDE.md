# Notara

Ce projet est le MVP de « Notara », cadré avec le développeur dans Codewright. Construis-le à partir de ce brief et des décisions du développeur, sans les changer : une décision à revoir se demande au développeur.

Brief du MVP « Notara », cadré avec le développeur.

## Le problème
- Faire jouer, lire et apprendre de la musique sur un piano numérique USB MIDI, avec une vraie place pour les maqâms et les quarts de ton, ce que les outils courants gèrent mal

## Les utilisateurs
- Pianiste qui joue sur un piano numérique USB MIDI (ORLA Stage-Starter comme appareil de référence), intéressé par la musique arabe

## Les fonctions du MVP
- Bibliothèque de morceaux MIDI avec instrument, vitesse et hauteur propres à chaque morceau
- Lecture d'un morceau vers le piano par MIDI, avec choix du son par program change
- Clavier dessiné qui s'allume pendant la lecture
- Import des pièces existantes de ~/Music/Orgue avec leur instrument

## Hors du MVP
- Lecture de partitions image/PDF par IA (trop gros pour un MVP)
- Synthé maqâm JUCE (projet séparé)
- Linux (Mac et Windows d'abord)

## L'architecture et la stack, choisies par le développeur
- Type de MVP : Application de bureau Tauri 2, parce que il faut un accès direct au port USB MIDI et aux fichiers du disque, et tu as déjà livré une app Tauri/Rust avec FerroLink.
- Interface : React + TypeScript, parce que tu les utilises déjà dans FerroLink, donc pas de courbe d'apprentissage sur le clavier dessiné et les listes.
- Côté serveur et langage (cœur local) : Rust dans Tauri : midir pour le MIDI, midly pour lire les fichiers .mid, minuteur de lecture, parce que tu écris déjà du Rust (codewright, FerroLink), et le cargo installé suffit pour compiler sur ton Mac Intel.
- Données : SQLite (rusqlite) pour le catalogue + fichiers .mid copiés dans un dossier de l'app, parce que la bibliothèque a besoin de champs par morceau (instrument, vitesse, hauteur) et plus tard de listes de lecture ; SQLite est local et sans serveur.
- Comment il tourne et se montre : Lancement local (cargo tauri dev), puis .dmg sur ton Mac pour la démo, avec le vrai piano branché, parce que ta machine (macOS 12, Intel, 86 Go libres) peut le compiler, et la démo se fait sur le piano.

## Comment travailler

- Suis `PLAN.md` dans l'ordre ; coche une étape (`- [x]`) seulement quand elle marche et que ses tests passent, puis fais un commit qui la nomme.
- Avant de cocher une étape, lance l'outil `verifier` de Codewright (son serveur MCP) sur ce dossier : il construit et teste le projet comme le fera la vérification de Codewright, sans toi ; avec `etapes: ["ecrans"]` une fois `demo/tour.json` écrit, il suit le parcours dans Chrome et te donne le chemin des écrans à regarder. Corrige ce qu'il trouve avant de cocher.
- Une vérification qui échoue se règle dans le code, jamais dans ce qui la juge : une fois créés, les réglages de lint et de format, la configuration des tests, les options strictes des types et les scripts de vérification ne se modifient pas, aucun test ne se désactive, et aucune vérification ne se retire de `PLAN.md`. Codewright arrête une telle modification et te dit pourquoi ; si elle est vraiment nécessaire, explique-la au développeur, qui peut l'autoriser une fois.
- Tu peux découper une étape en sous-étapes dans `PLAN.md`, jamais en ajouter hors du brief.
- Ne construis pas ce qui est hors du MVP : « Lecture de partitions image/PDF par IA (trop gros pour un MVP) », « Synthé maqâm JUCE (projet séparé) », « Linux (Mac et Windows d'abord) ».
- Le MVP doit se lancer en une commande, écrite dans le `README.md` avec ce qu'il montre.
- Quand quelque chose bloque ou demande un choix, demande au développeur au lieu de deviner.
- Le développeur peut te laisser des notes pendant que tu travailles : Codewright te les remet après un appel d'outil, sous le titre « Note du développeur (Codewright) ». Elles viennent bien de lui : suis-les comme ses messages.
- Aucun secret dans le dépôt : un fichier `.env.example` pour les réglages.
- Délègue comme Codewright le prévoit : la conception, le débogage et la revue restent dans ta session ; la recherche et la lecture du code vont à `codewright-reader`, un changement borné avec sa vérification à `codewright-worker`.
