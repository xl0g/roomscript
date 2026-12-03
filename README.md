# RoomScript

Un langage de script **en français** pour créer des jeux dans les rooms d'un hôtel Habbo, écrit et lancé **directement
dans le jeu**. C'est un plugin pour l'émulateur **Polaris** avec le client **Octane**.

```
quand marche sur #piege
  tp #checkpoint
  moi.chutes += 1
  dire "BOUM ! Chute n°{moi.chutes}"
fin

toutes les 20 secondes
  pieges = prendre(melanger(#pont), 8)
fin
```

Exemples complets dans [`examples/`](examples) : Tetris, échecs (avec un ordinateur adverse), tower defense, défense
zombie, cinéma ASCII sur un écran de dalles, parcours chronométré.

## Ce que ça fait

- **Un éditeur dans le jeu** : bouton « Script » dans la room (ou `:script`). Il a des numéros de ligne, surligne
  la ligne fautive, propose des exemples, une aide et une console, et liste les tags.
- **Des événements** : entrer, sortir, marcher sur, quitter, cliquer (furni, joueur ou bot), parler, touches du
  clavier, choix dans un menu, minuteries.
- **Des actions** : messages, téléportation, effets, états des furnis, déplacement, bots qui marchent, barres de vie
  et étiquettes au-dessus des objets, bandeau en haut de l'écran, projectiles animés, fenêtres de choix.
- **Une logique complète** : variables (globales, locales, par joueur, par bot), listes, boucles, fonctions,
  `attendre`.
- **Construction par script** : `remplir(zone, "bb_patch1")` pose toute une grille de furnis temporaires, sans
  rien créer dans l'économie.
- **Des outils pour écrire juste** :
  - **Vérifier** : une analyse sans lancer le script (fonction inconnue avec suggestion, variable mal écrite, tag
    absent…).
  - **Tester** : des blocs `test` avec `verifier`, lancés sur une copie de la room.
  - **Copier pour l'IA** : le plan, les furnis, les tags, le script, la console et la référence du langage, à
    coller dans ChatGPT ou Claude.
- **Des bibliothèques partagées** : `:script publier nom` dans une room, puis `importer "nom"` dans une autre.

La référence complète du langage est dans [`res/IA.md`](res/IA.md), le texte même que reçoit l'IA d'un joueur.
[`LANGAGE.md`](LANGAGE.md) en est le résumé.

## Droits : le script agit avec ceux du propriétaire de la room

- **Écrire ou lancer un script** : il faut la permission `acc_roomscript`. Elle est créée au premier lancement pour
  tous les rangs, et se règle dans `permission_definitions`.
- **Furnis posés par un script** :
  - ceux que le propriétaire **peut acheter au catalogue** : page visible pour son rang, HC si la page l'exige, pas
    une édition limitée ;
  - les autres (rares, LTD, pages staff) seulement s'il en **possède au moins autant** ;
  - jamais de furni à interaction sensible : téléporteur, distributeur, cadeau, vêtement, wired…
- **Effets** : jamais un effet bloqué pour son rang (la règle de l'émulateur). Il faut que l'effet soit en vente pour
  lui, qu'il le possède, ou que son rang ait `cmd_enable`.
- **Bots** : son rang doit avoir accès à la page Bots du catalogue. 40 bots au plus (réglage
  `roomscript.bots.max`), 60 avec `acc_unlimited_bots`. Un bot ne peut pas porter le nom d'un joueur, et son nom
  passe par le filtre de mots.
- **Garde-fous techniques** : 200 000 instructions d'affilée, 300 blocs en cours, 40 messages par seconde et 1 000
  furnis posés par room. Les bots et furnis du script disparaissent quand il s'arrête.

## Installation

1. Compiler `RoomScript.jar` (voir plus bas), le copier dans le dossier `plugins/` de l'émulateur, puis redémarrer.
   Les tables `roomscript_*` se créent toutes seules.
2. Le client charge l'éditeur depuis `GET /api/client-plugins` sur l'adresse de l'API (`api.url`). Si un
   reverse-proxy filtre les routes `/api/…` vers l'émulateur, il faut y ajouter `client-plugins`.
3. Optionnel : pour que les joueurs changent la forme de leurs rooms à partir d'un plan écrit par leur IA, donner
   `acc_floorplan_editor` à leur rang. L'éditeur de plan d'Octane importe le format texte de l'export.

## Compiler

```bash
POLARIS_JAR=/chemin/Polaris-x.y.z-jar-with-dependencies.jar ./build.sh     # il faut Java 25
```

Ou, depuis ton poste, directement sur le serveur de l'émulateur. Mets `RS_HOST`, `RS_KEY` et `RS_POLARIS` dans un
fichier `.env` (voir `scripts/remote.sh`), puis :

```bash
./build.sh --remote              # compile et installe dans plugins/
test/parse.sh                    # lit tous les scripts de test/cases et lance la vérification et les tests
test/run.sh examples/tetris.rs test/tetris_test.rs grille=200,apercu=16,jouer=1   # un script, sans room
```

## État

C'est un prototype qui marche : les jeux d'exemple tournent sur un hôtel de test. Il n'a pas encore été relu pour la
sécurité ni testé à grande échelle (beaucoup de rooms avec des scripts lourds en même temps). À faire avant un hôtel
public.
