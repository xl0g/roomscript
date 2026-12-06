# Jeux d'exemple

## Jeux prêts à l'emploi (ils construisent leur décor eux-mêmes)

Chacun a un script et une map (dans [`../maps`](../maps)). Tous partagent le même **hall à gauche** (x 4-8) avec la
**porte en (3, 5)** ; le terrain de jeu est à droite, entouré de vide.

**Installer un jeu dans une room :**
1. **■ Arrêter** le script de la room (s'il y en a un).
2. Ouvrir l'**éditeur de plan** → **Importer** → coller la map → enregistrer (il faut `acc_floorplan_editor`).
3. Ouvrir l'éditeur **Script** → coller le script → **▶ Enregistrer et lancer**.
4. **🧪 Tester** lance les tests intégrés du jeu, sans toucher à la room.

Ils utilisent tous la dalle Banzai `bb_patch1` (le propriétaire doit pouvoir l'acheter au catalogue, ou en posséder
assez). Si une couleur s'affiche mal sur ton hôtel, change les nombres de couleur en haut du script.

| Jeu | Script | Map | Comment on joue | Joueurs |
|---|---|---|---|---|
| 🏰 Tower defense | [`towerdef_magie.rs`](towerdef_magie.rs) | [`towerdef_magie.txt`](../maps/towerdef_magie.txt) | dalle « ▶ Jouer », clic sur les emplacements gris → fenêtre des 4 tours ; vagues, boss, projectiles | 1+ |
| ♟ Échecs | [`echecs_magie.rs`](echecs_magie.rs) | [`echecs_magie.txt`](../maps/echecs_magie.txt) | dalles « Blancs » / « Noirs » / « Contre l'ordi », clic pièce puis case, ou `e2e4` au chat ; pièces = bots | 1-2 |
| 🧱 Tetris | [`tetris_magie.rs`](tetris_magie.rs) | [`tetris_magie.txt`](../maps/tetris_magie.txt) | dalle « ▶ Tetris », flèches + espace ; pièce fantôme, enseigne qui défile | 1 |
| 🏇 Course de bots avec paris | [`course_paris.rs`](course_paris.rs) | [`course_paris.txt`](../maps/course_paris.txt) | `!pari 3 20`, `!jetons`, `!paris` ; `!start` / `!reset` (organisateurs) | 1+ |
| 🐺 Loup-garou | [`loup_garou.rs`](loup_garou.rs) | [`loup_garou.txt`](../maps/loup_garou.txt) | `!lg` pour s'inscrire, `!start` ; carte de rôle qui se retourne, votes et choix de la nuit en cliquant sur les portraits, nuit qui tombe (voile, bannières), la carte des morts révélée à tous ; images et sons facultatifs (`img:lg_loup`…) ; RoomScript 0.2 | 4-18 |
| 🔢 2048 | [`jeu_2048.rs`](jeu_2048.rs) | [`jeu_2048.txt`](../maps/jeu_2048.txt) | dalle « ▶ 2048 », flèches ; `!reset` pour abandonner | 1 |
| 🎬 Cinéma ASCII | [`cinema_magie.rs`](cinema_magie.rs) | [`cinema_magie.txt`](../maps/cinema_magie.txt) | séance en boucle de 13 scènes dès qu'il y a quelqu'un (fusée, aquarium, ville la nuit, canard, bonhomme de neige, alien, smiley, compte à rebours, cœur, balle, plasma, feux d'artifice, ton film) ; `!film` relance ; dessins générés par [`../scripts/ascii_cinema.py`](../scripts/ascii_cinema.py) | — |
| 🏓 Pong 1 contre 1 | [`pong.rs`](pong.rs) | [`pong.txt`](../maps/pong.txt) | dalles « Joueur 1 » / « Joueur 2 » (ou « Contre l'ordi »), flèches ↑ ↓ ; premier à 5 ; `!reset` | 2 (ou 1 contre l'ordi) |
| 🃏 UNO | [`uno.rs`](uno.rs) | aucune (n'importe quelle room ; les furnis `mel_uno_*` servent de cartes sur la table) | `!uno` pour s'inscrire, `!start` ; cartes jouées dans une fenêtre privée, `!main`, dire `uno` | 2-10 |
| 🧭 Labyrinthe 3D | [`labyrinthe_3d.rs`](labyrinthe_3d.rs) | [`labyrinthe_3d.txt`](../maps/labyrinthe_3d.txt) | vraie vue 3D à la première personne (raycaster) sur un écran tourné de 560 dalles + mini-carte ; dalle « ▶ 3D », ↑ ↓ avancer, ← → tourner | 1 |
| 🕯 Ombres 3D | [`ombres_3d.rs`](ombres_3d.rs) | [`labyrinthe_3d.txt`](../maps/labyrinthe_3d.txt) | jeu de tir 3D : Ombres qui te poursuivent, Espace pour tirer, soin, munitions, clé et porte, 2 niveaux ; dalle « ▶ Ombres » | 1 |
| 💣 Bataille de bombes | [`bombes.rs`](bombes.rs) | [`bombes.txt`](../maps/bombes.txt) | `!bombe` pour s'inscrire, `!start` ; vrais avatars, Espace pour poser une bombe, caisses et bonus ; bots IA qui esquivent | 1-4 (+ bots) |
| 🐍 Snake multijoueur | [`snake.rs`](snake.rs) | [`snake.txt`](../maps/snake.txt) | 1 à 6 serpents aux flèches, fruits, bonus ⚡ et ✂, le corps d'un éliminé devient des fruits ; `!snake`, `!start` | 1-6 |
| 🎭 Salon des costumes | [`costumes.rs`](costumes.rs) | (n'importe quelle room) | `!clone` (un clone qui te suit), `!statue`, `!echange Pseudo`, `!zombie` `!fantome` `!chevalier`, `!normal` ; RoomScript 0.3.1 | — |
| ⚔ Les Profondeurs | [`profondeurs.rs`](profondeurs.rs) | [`profondeurs.txt`](../maps/profondeurs.txt) | **la vitrine** : une aventure en coopératif dans la room plongée dans le noir — 3 zones (catacombes, forge et sa lave, sanctuaire), créatures dessinées et animées qui chassent, éclairs au clic, clé, coffre, leviers, boss qui lance des boules de feu ; les spectateurs suivent depuis le hall ; statues des vainqueurs sur le podium ; RoomScript 0.4.1 | 1+ |
| 📺 Le Salon Télé | [`salon_tele.rs`](salon_tele.rs) | une télé (grand écran MTV `ads_mtv_bigtv`) + des sièges | assieds-toi : le jeu 3D s'affiche sur l'écran de la télé, tu restes assis et tu joues aux flèches ; toute la room regarde ; RoomScript 0.4.2 | 1 (+ spectateurs) |
| 👹 Le Salon DOOM | [`salon_doom.rs`](salon_doom.rs) | une télé (grand écran MTV) + des sièges ; le jeu hébergé par l'hôtel ([`res/doom`](../res/doom/README.md)) | le vrai DOOM (Chocolate Doom + Freedoom) sur la télé : assieds-toi et joue aux flèches, toute la room regarde la même partie ; RoomScript 0.4.3 | 1 (+ spectateurs) |
| 🗡 La Crypte (3D) | [`crypte.rs`](crypte.rs) | (n'importe quelle room) | un donjon en vraie 3D, en coopératif : `!crypte`, ZQSD/souris, chasse les Ombres, trouve la clé, ouvre le caveau, atteins le portail ; meilleur temps sauvé ; RoomScript 0.4 | 1+ |
| 🏰 Le Palais des Merveilles | [`palais.rs`](palais.rs) | [`palais.txt`](../maps/palais.txt) | la vitrine : accueil avec ton portrait et tes visites, spectacle (nuit, musique, feux d'artifice en sprites), cabine (costumes, clone, échange de tenues), arène (golem à abattre, record), oracle (quiz en cartes, classement), jardin (clic sur le sol), trésor visible par toi seul, badges sauvés, écran géant en plasma ; RoomScript 0.3.1 | 1+ |
| 🎆 La démo | [`demo.rs`](demo.rs) | [`labyrinthe_3d.txt`](../maps/labyrinthe_3d.txt) | spectacle calculé en direct sur l'écran droit : étoiles, cube 3D, tunnel, feu, plasma, rotozoom, texte ondulant + vumètre ; `!demo` relance | — |
| 🏰 Le village d'Eldor (RPG) | [`rpg.rs`](rpg.rs) | [`rpg.txt`](../maps/rpg.txt) | 6 personnages (dalles 💬 = dialogues), 4 quêtes, boutique, temple, monstres en forêt (combat au tour par tour), Roi gobelin dans la grotte, niveaux/XP/or ; **progression sauvée** (0.3) ; `!stats` `!quetes` `!sac` `!recommencer` | — |
| 💡 Panneau défilant | [`panneau.rs`](panneau.rs) | [`panneau.txt`](../maps/panneau.txt) | messages en lettres pixel ; `!texte ton message`, `!vitesse 1-3` | — |

Les jeux avec des commandes d'organisateur (`!start`, `!reset`…) ont une liste `ADMINS = ["…"]` en haut du script :
mets-y les pseudos qui ont le droit, ou `[]` pour tout le monde.

Les plans sont générés par [`../scripts/plans.py`](../scripts/plans.py) (`python3 scripts/plans.py`) : change-le pour
déplacer un terrain, puis adapte les coordonnées en haut du script correspondant.

## Premiers exemples (hôtel de test)

Ces scripts ont été écrits pour des rooms préparées à part : leurs furnis sont déjà posés et **nommés avec des tags**
(`:tag`), indiqués en tête de chaque fichier. Ils montrent le langage mais ne construisent pas leur décor.

| Jeu | Script | Tags attendus |
|---|---|---|
| Parcours chronométré + pont piégé | [`labo.rs`](labo.rs) | `#depart #checkpoint #pont #bouton #porte #arrivee` |
| Défense zombie | [`zombie.rs`](zombie.rs) | `#spawn #front #barriere #arme #start #zone_joueurs` |
| Tetris | [`tetris.rs`](tetris.rs) | `#grille` (200 dalles) `#apercu` (16) `#jouer` |
| Échecs | [`echecs.rs`](echecs.rs) | `#cases` (64) `#blanc #noir #ordi #reset` |
| Cinéma ASCII | [`cinema.rs`](cinema.rs) | `#ecran` (288 dalles, 24 x 12) |
| Tower defense | [`towerdef.rs`](towerdef.rs) | `#chemin #depart #base #socle #lancer` |
