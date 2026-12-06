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

Jeux complets, avec leur map à coller dans l'éditeur de plan : voir [`examples/`](examples/README.md) et [`maps/`](maps) —
Tower defense, échecs (contre l'ordinateur), Tetris, course de bots avec paris, loup-garou, UNO, 2048, pong 1 contre 1, bataille de bombes, cinéma ASCII, panneau défilant.
zombie, cinéma ASCII sur un écran de dalles, parcours chronométré.

## Ce que ça fait

- **Un éditeur dans le jeu** : bouton « Script » dans la room (ou `:script`). Il a des numéros de ligne, surligne
  la ligne fautive, propose des exemples, une aide et une console, et liste les tags.
- **Des événements** : entrer, sortir, marcher sur, quitter, cliquer (furni, joueur ou bot), parler, touches du
  clavier, choix dans un menu, minuteries.
- **Des actions** : messages, téléportation, effets, états des furnis, déplacement, bots qui marchent, barres de vie
  et étiquettes au-dessus des objets, bandeau en haut de l'écran, projectiles animés, fenêtres de choix.
- **Une vraie interface de jeu** : panneaux privés avec cartes illustrées (qui peuvent se retourner), images,
  portraits d'avatars cliquables, boutons, jauges, comptes à rebours ; voile sur l'écran (la nuit), flash, secousse,
  grands titres, sons et musique. Les joueurs n'écrivent **ni HTML ni JavaScript** : le script décrit, le client dessine
  avec ses propres composants.
- **Le monde ouvert et la fresque collective** (sans script, voir plus bas).
- **Le vrai DOOM sur une télé de la room** : assis sur le canapé, un joueur joue, toute la room regarde la même partie
  (moteur libre Chocolate Doom et niveaux Freedoom, hébergés par l'hôtel : voir `res/doom/README.md`).
- **L'obscurité et la lumière** : la room plonge dans le noir, percé par les halos des joueurs et des torches.
- **Des créatures et objets dessinés et animés** (spectre, démon, boss, torche, portail, coffre…) et des **sons intégrés**.
- **Des particules** : explosions, étincelles, fumée, feu, confettis, cœurs, magie… et la météo (neige, pluie,
  feuilles), calculées par le navigateur : le script n'envoie qu'une ligne (« tel effet, à tel endroit »).
- **Des sprites** : des images (ou emoji) que le client dessine sur les cases et fait glisser, jusqu'à 500 par room,
  cliquables, visibles par tout le monde ou par certains joueurs seulement. Pour les unités, les pions, les décors.
- **Le clic sur le sol** (`quand clique case`), avec ou sans déplacement de l'avatar.
- **Looks et costumes** : lire le look d'un joueur (`j.look`) pour créer un bot à son image, ou l'habiller d'un costume
  le temps d'une partie (`costume j, "…"`), sans rien changer à son compte.
- **La sauvegarde** : progression des joueurs, records, classements, gardés en base d'une fois sur l'autre.
- **Une logique complète** (avec des dictionnaires) : variables (globales, locales, par joueur, par bot), listes, boucles, fonctions,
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

## Monde ouvert et fresque (sans script)

Deux outils pour les propriétaires de rooms (ou ceux qui ont les droits, avec la permission RoomScript), sans écrire
de script :

- **Le monde ouvert** : des rooms collées les unes aux autres. On marche jusqu'au bord d'une room (la dernière case
  avant le vide) et on arrive dans la room voisine, au même endroit de son bord. Des flèches et un panneau avec le nom
  de la voisine montrent les sorties. Pour relier : se mettre tout au bord de la room A, taper `:monde lien`, puis
  faire pareil au bord de la room B (il faut les droits dans les deux ; les deux endroits se correspondent).
  `:monde` liste les bords reliés, `:monde retirer` (debout sur le bord) ou `:monde retirer tout` les détache.
  L'entrée dans la voisine suit ses règles habituelles (bannis, room fermée ou pleine). Astuce : masquer les murs des
  rooms du quartier (réglages de la room) pour qu'elles ressemblent à des rues.
- **La fresque collective** : un furni (mural ou au sol) devient une toile de pixels. Chacun clique dessus, choisit
  une couleur et pose un pixel, puis attend avant le suivant. Au survol, on voit qui a posé chaque pixel ; un bouton
  rejoue toute la fresque en accéléré (timelapse). `:fresque creer 64x40` puis double-clic sur le furni ;
  `:fresque delai 15` (secondes entre deux pixels) ; `:fresque cadre 0.12 0.08 0.12 0.08` (marges haut, droite, bas,
  gauche, pour tomber pile sur l'écran du furni) ; `:fresque annuler Pseudo` (retire tous ses pixels) ;
  `:fresque effacer` ; `:fresque retirer`. Tout est gardé en base (128 × 128 au plus, 4 fresques par room,
  200 000 pixels par fresque).

## Permissions

Un script agit toujours avec les droits du **propriétaire de la room** (son rang, son HC, ce qu'il possède), même
quand c'est un joueur avec des droits dans la room qui l'écrit. Personne ne peut donc obtenir par un script plus que
ce que son rang lui permet ailleurs dans l'hôtel.

### Les clés de permission utilisées

| Clé | Effet sur RoomScript | Valeur par défaut |
|---|---|---|
| `acc_roomscript` | Écrire, enregistrer et lancer des scripts. Il faut l'avoir **et** être propriétaire de la room (ou avoir des droits dedans). Le script d'une room ne se lance pas si le rang du propriétaire ne l'a pas. | créée au premier lancement, **tous les rangs** |
| `acc_roomscript_media` | Ajouter des images et des sons à la bibliothèque de l'hôtel (`:script image nom https://…`, `:script son nom https://…`, `:script media supprimer img:nom`), et utiliser des adresses `https://…` directement dans les scripts de ses rooms. Sans elle, un script n'utilise que la bibliothèque (`"img:nom"`, `"son:nom"`) ou des emoji. | créée au premier lancement, **mêmes rangs que `acc_ads_background`** (les fonds de room à image externe), sinon le rang le plus haut seulement |
| `cmd_enable` | Le script peut donner n'importe quel effet non bloqué, comme le ferait `:enable`. | celle de l'hôtel |
| `acc_unlimited_bots` | Jusqu'à 60 bots par script au lieu de `roomscript.bots.max`. | celle de l'hôtel |
| `acc_floorplan_editor` | Pas utilisée par le plugin, mais nécessaire pour coller dans l'éditeur de plan un plan écrit par une IA. | staff seulement en général |

Les permissions se règlent comme les autres, par rang, dans `permission_definitions`. Exemple : réserver RoomScript
au rang 2 (HC) et plus.

```sql
UPDATE permission_definitions SET rank_1 = 0 WHERE permission_key = 'acc_roomscript';
```

Le plugin relit ces valeurs à chaque démarrage de l'émulateur.

### Les règles liées au catalogue

| Le script veut… | Autorisé si… |
|---|---|
| poser un furni (`poser`, `remplir`) | le propriétaire **peut l'acheter au catalogue** : la page et ses dossiers parents sont visibles, son rang atteint le `min_rank` de la page, il est HC si la page ou l'offre est HC, et ce n'est pas une édition limitée. Sinon, il doit **en posséder au moins autant** (inventaire et rooms) que le script en pose. |
| poser un furni à interaction sensible (téléporteur, distributeur, cadeau, vêtement, trophée, wired…) | **jamais**. Sont acceptées seulement les interactions de base : `default`, `multiheight`, `gate`, `pressureplate`, `dice`, `game_upcounter`, `battlebanzai_tile`, `freeze_tile`, `colorwheel`, `obstacle`, `roller`, `bed`, `water`, `water_item`, `recolorable`, `football`. |
| donner un effet (`effet`) | l'effet n'est **pas bloqué pour son rang** (la règle de l'émulateur), **et** son rang a `cmd_enable`, ou l'effet (`avatar_effectN`) est en vente pour lui, ou il le possède. |
| créer un bot (`creer_bot`) | son rang a accès à une page **Bots** du catalogue, il reste sous la limite de bots, et le nom n'est pas celui d'un joueur existant. Le nom passe aussi par le filtre de mots. |

Le catalogue est relu toutes les 5 minutes : ouvrir une page à un rang rend ses furnis utilisables par les scripts de
ce rang. Les furnis posés par un script sont **temporaires**. Ils n'ont pas de ligne en base, ne se ramassent pas, ne
s'échangent pas et disparaissent quand le script s'arrête : rien n'est créé dans l'économie.

### Réglages

| Réglage (`emulator_settings`) | Rôle | Défaut |
|---|---|---|
| `roomscript.bots.max` | bots au plus par script (sans `acc_unlimited_bots`) | 40 |

### Images et sons : comment ils arrivent aux joueurs

Le navigateur des joueurs ne contacte **jamais** le site d'origine d'une image ou d'un son :

- le **serveur** télécharge le fichier une fois (http/https, ports 80 et 443, 3 redirections au plus) et refuse toute
  adresse du réseau interne ou de la machine (127.0.0.1, 10.x, 172.16-31.x, 192.168.x, 169.254.x, IPv6 locales…),
  à l'aller comme après chaque redirection ;
- une **image** (PNG, JPG ou GIF) est décodée, sa taille lue avant (8000 px et 25 Mpx au plus), puis **réencodée** au
  plus en 512 px de côté : ce qui arrive au client est une image propre, sans rien d'autre dedans. Un GIF animé de
  moins de 1 Mo et 512 px garde son animation ;
- un **son** (MP3, OGG, WAV ou M4A, 2 Mo au plus) est reconnu à ses premiers octets ;
- le fichier est gardé en base (`roomscript_media`) : il reste affiché même si le lien d'origine disparaît (lien
  Discord expiré…). Un staff le retire avec `:script media supprimer img:nom`, il disparaît alors de tous les scripts ;
- il passe par le canal du plugin, en morceaux, et le navigateur le garde en cache (IndexedDB) : il n'est envoyé
  qu'une fois par joueur. Au plus 24 Mo par minute et par joueur ;
- un client ne peut demander que les médias de la bibliothèque et les adresses que le script de **sa** room affiche.

Tout ce qu'affiche un panneau est du texte (jamais du HTML) ; les couleurs sont vérifiées (`#rrggbb` ou un nom) ; les
images ne viennent que du serveur.

### Sprites, clics et sauvegarde

- **Sprites** : 500 par room. Le serveur n'envoie à chaque joueur que les sprites qu'il a le droit de voir (`s.pour`) :
  un sprite caché n'arrive jamais dans le navigateur des autres. Leurs images suivent les règles des images ci-dessus.
  Un clic sur un sprite n'est accepté que s'il existe, s'il est cliquable et si ce joueur le voit.
- **Clic sur le sol** : lu sur le serveur dans la demande de marche du client (coordonnées vérifiées, un clic par 80 ms
  par joueur au plus). `marcher_au_clic faux` empêche la marche au clic dans la room du script, comme `geler` ; le
  joueur peut toujours quitter la room par le navigateur, et tout redevient normal quand le script s'arrête.
- **Sauvegarde** (`roomscript_data`) : les données appartiennent à **une room** ; un script ne lit et n'écrit que celles
  de sa room. 100 clés par joueur, 300 pour la room, 16 000 caractères par valeur, 20 000 données par room au plus.
  Seulement des nombres, textes, vrai/faux, listes et dictionnaires (pas de code). Écritures groupées toutes les 2 s.
  Les tests (bouton Tester) n'écrivent jamais en base. Le propriétaire voit et efface les données de sa room avec
  `:script donnees` et `:script donnees effacer`.

### Costumes

`costume` n'écrit **rien** sur le compte du joueur : le serveur envoie seulement aux joueurs de la room le paquet
d'apparence avec un autre look. Le look est vérifié (codes de vêtements seulement, 400 caractères au plus). Le costume
disparaît quand le joueur sort de la room ou que le script s'arrête ; un nouveau venu voit les costumes en cours.

### Garde-fous techniques (pour tout le monde, staff compris)

200 000 instructions d'affilée sans `attendre`, 300 blocs en cours par room, 40 messages par seconde, 120 panneaux ou
effets par seconde (un panneau fait 15 000 caractères et 80 éléments au plus), 1 000 furnis
posés par room, une touche de clavier par 0,1 s par joueur, et des scripts de 100 000 caractères au plus. Les bots et
furnis d'un script sont retirés quand il s'arrête ou que la room se décharge.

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
