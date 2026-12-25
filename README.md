# Notara

Bibliothèque de morceaux MIDI qui joue sur un piano numérique USB MIDI (appareil de référence :
ORLA Stage-Starter), avec une place pour les maqâms et les quarts de ton. Application de bureau
Tauri 2 (cœur Rust, interface React + TypeScript), pour macOS et Windows.

## Lancer

```sh
npm start
```

Cette seule commande installe les dépendances au premier lancement, compile le cœur Rust et ouvre
la fenêtre Notara. Il faut Node.js 22 (22.12 au moins), 24 ou 26 et plus,
et Rust (cargo).

## Ce que montre l'app

- **Bibliothèque** : la liste des morceaux, chacun avec son **instrument** (les 19 sons du
  Stage-Starter, program change 0 à 18 dans l'ordre General MIDI : le piano reste muet au-delà), sa **vitesse** (de 25 % à 200 % du tempo d'origine) et sa **hauteur** (de −24 à +24
  demi-tons). Les réglages sont enregistrés par morceau ; ceux du morceau
  joué sont bloqués jusqu'à la fin de la lecture. « Ajouter des morceaux… » copie des
  fichiers `.mid` dans la bibliothèque, et « Retirer » les enlève.
- **Importer ~/Music/Orgue** : ajoute toutes les pièces de ce dossier avec le son de
  piano (son 1). Les orgues restent parfois muets sur le Stage-Starter : la cause est à trouver.
  Relancer l'import n'ajoute pas de doublons. On change ensuite l'instrument morceau par morceau.
- **Lecture vers le piano** : choisissez la sortie MIDI (le piano branché en USB, ou
  « Actualiser » après l'avoir branché), un morceau, puis **▶ Jouer**. Notara envoie d'abord le
  program change de l'instrument choisi, puis les notes à la vitesse et à la hauteur du morceau.
  Les pitch bends sont transmis tels quels, si bien que les quarts de ton des gammes de maqâm
  (Rast, Bayati, Saba) arrivent au piano. **■ Arrêter** coupe le son et relâche toutes les notes.
- **Clavier dessiné** : un clavier de 88 touches qui s'allume pendant la lecture.

## Données

Le catalogue (SQLite) et les copies des fichiers `.mid` sont rangés dans le dossier de données de
l'app (sur macOS : `~/Library/Application Support/com.notara.app/`). Aucun secret n'est
nécessaire. Le seul réglage, facultatif, est décrit dans `.env.example` : `NOTARA_IMPORT_DIR`
change le dossier à importer.

## Démo sur le Mac

```sh
npm run dmg
```

Cette commande produit `src-tauri/target/release/bundle/dmg/Notara_0.1.0_x64.dmg`, à ouvrir d'un
double-clic.

## Tests

```sh
./scripts/test.sh   # tests Rust (cargo test) puis interface (vitest)
./scripts/lint.sh   # types TypeScript et clippy
```
