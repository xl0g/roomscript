## Référence RoomScript (pour l'IA)

RoomScript est un langage de script en français exécuté par l'émulateur de l'hôtel. Un script appartient à une room.
Chaque bloc d'événement tourne dans son propre fil : plusieurs blocs peuvent s'exécuter en même temps.

### Syntaxe
- Un bloc se termine par `fin`. Commentaires : `// …`. Une instruction par ligne (ou séparées par `;`).
- Mots-clés et fonctions intégrées : majuscules et accents ignorés (`si`, `SI`, `répéter` = `repeter`).
- **Noms de variables : les majuscules comptent** (`PV_MAX` ≠ `pv_max`). Accents ignorés.
- Textes : `"…"` avec valeurs intégrées `"Salut {moi.nom}, score {score * 2}"` (`\{` pour une accolade).
- Nombres décimaux `1.5`. Listes `[1, 2, 3]`, **le premier élément est `l[1]`**, `l[-1]` le dernier ; listes imbriquées `g[y][x]`.
- Dictionnaires `{pv: 10, nom: "Rex"}` : `d.pv`, `d["pv"]`, `d.pv -= 1`, `d.mana = 5` (ajoute), `d.mana = rien` (enlève),
  `"pv" dans d`, `pour chaque cle dans d`, `cles(d)`, `valeurs(d)`, `copie(d)`, `d + {x: 1}` (nouveau dictionnaire). Clés
  retrouvées sans majuscules ni accents. **Préfère-les aux listes « magiques »** (`m[3]` = les PV) : `{pv: 10, atk: 3}`.
  `j["niveau"]` = `j.niveau` (pratique pour parcourir une liste de noms).
- Opérateurs : `+ - * / %`, `= == != < > <= >=` (`=` compare dans une condition), `et ou non`, `x dans liste`, `pas dans`.
  `+` concatène textes et listes. `rien` = absence de valeur (vaut 0 en calcul, « » en texte). `vrai` / `faux`.

### Variables
- `x = 1` : **globale** à la room (partagée par tous les blocs). `local x = 1` : seulement dans le bloc/la fonction.
- `moi.score = 0` : variable **par joueur** (marche avec n'importe quel joueur `j.score`) ; idem pour les bots (`z.pv`).
- Instructions hors de tout bloc (en haut du script) : exécutées au lancement, sans `attendre` possible.

### Événements
| Bloc | Quand | Variables fournies |
|---|---|---|
| `quand entre` / `quand sort` | un joueur arrive / part | `moi` |
| `quand marche sur CIBLE` | un joueur arrive sur la cible | `moi`, `furni` |
| `quand quitte CIBLE` | il en sort | `moi`, `furni` |
| `quand clique CIBLE` | clic simple sur un furni, un joueur, un bot ou un sprite cliquable | `moi`, `cible` (+ `furni`) |
| `quand clique case` | clic sur **n'importe quelle case du sol** (le joueur y marche, sauf `marcher_au_clic faux`) | `moi`, `cible` (la case) |
| `quand dit "texte"` / `quand dit` | message dans le chat (exact, sans majuscules) | `moi`, `message` |
| `quand touche "gauche"` / `quand touche` | flèches ← → ↑ ↓ et espace du joueur (gauche, droite, haut, bas, espace) | `moi`, `touche` |
| `quand choisit "id"` | réponse à une fenêtre `menu` ou à un `panneau` | `moi`, `choix` (numéro dès 1 ; 0 = panneau fermé par ×), `choix_texte` |
| `toutes les 2 secondes` | minuterie (0,5 s minimum) | aucun `moi` |
| `au demarrage` | au lancement du script | aucun `moi` |
| `fonction nom(a, b) … fin` | fonction (`retour valeur`) | reçoit `moi`, `furni`, `cible`… de l'appelant |
| `test "nom" … fin` | lancé seulement par le bouton Tester (voir Tests) | `moi` = le testeur |

CIBLE : `#tag` (furnis nommés), `case(x, y)`, `zone(x1, y1, x2, y2)`, `"type_de_furni"`, un furni/bot/joueur,
une liste de tout ça, ou une variable (réévaluée à chaque fois : `quand marche sur pieges` suit la liste `pieges`).

### Instructions
`si … alors … sinon si … alors … sinon … fin` · `si cond alors une_instruction` (sur une ligne, sans `fin`, sans sinon) ·
`tant que cond … fin` · `repeter n fois … fin` · `pour i de 1 a 10 … fin` (ne tourne pas si le début dépasse la fin ; `pour i de 10 a 1 pas -1` pour descendre) · `pour chaque x dans liste … fin` ·
`attendre 0.5` (aussi `500 ms`, `2 secondes`, `1 minute`) · `stop` (quitte le bloc entier, même depuis une fonction) ·
`sortir` (quitte la boucle) · `retour valeur`.

### Commandes (le joueur visé est `moi` par défaut ; sinon le donner en premier : `dire j, "…"`, `tp joueurs, #depart`)
| Commande | Effet |
|---|---|
| `dire "texte"` | bulle visible par le joueur seul (sans `moi` : toute la room) |
| `annoncer "texte"` | bulle pour toute la room |
| `parler "texte"` | le joueur ou le bot le dit à voix haute |
| `tp CIBLE` / `marcher CIBLE` | téléporter / faire marcher un joueur ou un bot |
| `effet n` | effet d'avatar (0 = aucun) |
| `geler` / `liberer` / `expulser` | joueurs uniquement |
| `basculer CIBLE` / `etat CIBLE, n` | état suivant / état précis d'un ou plusieurs furnis |
| `deplacer FURNI, x, y [, rot]` | déplacer un furni |
| `supprimer x` | enlève un bot ou un furni créé par le script |
| `barre CIBLE, valeur, max [, "nom"]` / `barre CIBLE, rien` | barre de vie au-dessus |
| `etiquette CIBLE, "texte" [, "#couleur"]` / `etiquette CIBLE, rien` | texte au-dessus (emoji et ♔♕♖ marchent) |
| `hud "texte"` / `hud rien` | bandeau en haut de l'écran de tous les joueurs de la room |
| `projectile DE, VERS [, "#couleur" [, taille [, vrai]]]` | tir animé (vrai = explosion) |
| `menu j, "id", "Titre", ["choix 1", "choix 2"]` | fenêtre de choix → `quand choisit "id"` |
| `log valeur` | écrit dans la console de l'éditeur |
| `costume j, "look"` / `costume j, rien` | habille un joueur d'un autre look le temps du script, dans cette room seulement (jamais enregistré sur son compte) ; ex. `costume moi, autre.look` |
| `marcher_au_clic faux` / `vrai` (ou `marcher_au_clic j, faux`) | un clic sur le sol ne fait plus marcher l'avatar (le script reçoit quand même `quand clique case`) ; penser à remettre `vrai` en fin de partie |
| `verifier condition, "message"` | dans un test : compte une vérification |

| `panneau j, "id", "Titre", [éléments] [, "options"]` | panneau privé riche (cartes, images, boutons…), voir plus bas |
| `voile "#couleur", opacité [, secondes]` / `voile rien` | assombrit / colore l'écran (nuit…) |
| `flash ["#couleur" [, secondes]]` · `secouer [force 1-3]` | éclair de couleur · l'écran tremble |
| `banniere "texte" [, secondes [, "#couleur"]]` | grand titre au milieu de l'écran |
| `son "son:nom" [, volume 0-100]` · `musique "son:nom" [, volume]` / `musique rien` | son ponctuel · musique en boucle |

| `particules CIBLE, "effet" [, "#couleur" [, nombre [, secondes]]]` | des particules calculées par le navigateur, sur une case, un joueur, un bot, un sprite ou un furni (elles le suivent) : explosion, etincelles, fumee, feu, confettis, coeurs, bulles, etoiles, magie, eclaboussures ; avec « secondes », elles sortent pendant ce temps |
| `obscurite 0.9 [, "#couleur"]` / `obscurite rien` | plonge la room dans le noir (pour toute la room) ; seules les lumières la percent |
| `lumiere CIBLE, rayon [, "#couleur"]` / `lumiere CIBLE, rien` | un halo de lumière (rayon en cases) autour d'un joueur, d'un bot, d'un sprite, d'un furni ou d'une case ; il suit sa cible |
| `meteo "neige"` (ou pluie, feuilles, petales) `[, intensité 1-3]` / `meteo rien` | la météo sur toute la room |

`voile`, `flash`, `secouer`, `banniere`, `son` et `musique` visent **toute la room** (même dans un bloc qui a un `moi`) ;
mettre un joueur ou une liste en premier pour eux seuls : `voile j, "#000", 0.5`. Le voile et la musique de toute la room
sont aussi donnés aux joueurs qui arrivent après. Tout disparaît quand le script s'arrête.

**Ne nomme jamais une fonction comme une commande** (`afficher` est déjà `log`, `etat`, `dire`, `menu`… sont pris) : elle ne
serait jamais appelée. La vérification le signale.

### Fonctions intégrées
Hasard et listes : `hasard(1, 6)` `hasard(liste)` `melanger(l)` `prendre(l, n)` `trier(l)` `inverser(l)` `liste(5)` → [1..5]
`longueur(x)` `ajouter(l, x)` (modifie l) `retirer(l, x)` (toutes les occurrences) `defiler(l)` (enlève et renvoie le
premier) `position(l ou texte, x)` (0 si absent) `contient(l ou texte, x)` `compter(l)`.
Nombres et textes : `arrondi(x [, décimales])` `plancher` `abs` `min` `max` `sin` `cos` `racine` `pi()` `texte(x)`
`nombre(t)` `majuscules` `minuscules` `commence(t, debut)`. Temps : `maintenant()` (secondes) `chrono(s)` → « 1:05.3 ».
Room : `joueurs` (liste) `joueur("pseudo")` `case(x, y)` `zone(x1, y1, x2, y2)` `distance(a, b)` (en cases)
`sur(j, cible)` `furnis("type")` `furnis_en(x, y)` `tag("nom")`.
Construction : `poser("type", case [, rot])` → furni temporaire ; `remplir(zone, "type" [, etat [, rot]])` → liste
des furnis posés **rangée par rangée** (`l[(y - y1) * largeur + (x - x1) + 1]`). Ils disparaissent quand le script
s'arrête : un jeu reconstruit son plateau dans `au demarrage`. 1000 furnis posés maximum.
Bots : `z = creer_bot("Nom", "look", case)` (look Habbo, ex. `"hd-180-1361.ch-215-1218.lg-275-110.sh-290-110"`),
`bots()` ; propriétés `z.x z.y z.case z.bouge z.vivant z.nom` + variables libres. Supprimés à l'arrêt du script. 60 max.
Joueur : `.nom .x .y .case .present .look` (son vrai look) `.costume` + variables libres. Bot : `.look` aussi. Furni : `.x .y .z .rot .type .etat .case`.
**Ces noms sont réservés** (lecture seule) : `nom id x y case present la vivant bouge` — pour tes propres
variables de joueur ou de bot, choisis d'autres noms (`moi.en_vie`, pas `moi.vivant`).

### Panneaux (interface des jeux)
`panneau j, "id", "Titre", [éléments] [, "options"]` ouvre un panneau chez le joueur j (ou une liste) ; le même id le
remplace, `panneau j, "id", rien` le ferme. Un clic sur un bouton → `quand choisit "id"` avec `choix` = numéro du bouton
dans l'ordre du panneau (1, 2…) et `choix_texte` ; le panneau se ferme alors (sauf option `garder`). Fermé par × :
`choix` = 0 (toujours vérifier `si choix < 1 alors stop` avant `liste[choix]`).
Éléments (fonctions qui renvoient un élément ; un texte seul devient une ligne, une liste devient une rangée) :
- `carte("Titre", image, "description", "#couleur")` : une carte illustrée (rôle, objet, sort…) ;
- `image("img:nom" [, largeur])` · `ligne("texte" [, "petit"/"normal"/"grand"/"titre" ou px [, "#couleur"]])` ;
- `bouton("texte" [, "#couleur"])` ou `bouton(carte(…))` / `bouton(avatar(j))` : carte ou portrait cliquable ;
- `rangee([éléments])` : côte à côte (cartes, portraits) · `jauge(valeur, max [, "texte" [, "#couleur"]])` ;
- `minuteur(secondes [, "texte"])` : compte à rebours affiché · `avatar(joueur ou bot ou "look" [, "légende"])` : portrait.
Options (mots dans un texte) : `fixe` (pas de ×), `garder` (reste ouvert après un clic : on peut changer d'avis),
`large`, `etroit`, `modal` (assombrit et bloque la room derrière), `retourner` (les cartes apparaissent face cachée puis
se retournent), `haut`, `bas`. 80 éléments au plus.
```
panneau moi, "role", "Ton rôle", [carte("Voyante", "img:voyante", "Chaque nuit, découvre un rôle.", "#a66bdc"), bouton("OK")], "retourner"
local portraits = []
pour chaque c dans cibles
  ajouter(portraits, bouton(avatar(c, c.nom)))
fin
panneau moi, "vote", "Qui éliminer ?", [rangee(portraits), minuteur(30), bouton("Ne pas voter", "#555")], "fixe garder large"
```

### Sprites : des images sur les cases (unités, arbres, pions, flèches…)
`s = sprite(image, case [, taille])` (image : `"img:nom"`, un emoji `"🌲"`, ou `"https://…"`) ; le client la dessine
debout sur la case. **Mieux que des bots ou des furnis** pour les jeux visuels : 500 par room, déplacements fluides.
`deplacer s, case(x, y) [, secondes]` (glisse ; la position du script change tout de suite) · `supprimer s` · `sprites()`.
Propriétés : `s.x s.y s.case` (lecture), `s.image`, `s.taille` (0,2 à 4), `s.hauteur` (en cases, pour voler),
`s.visible`, `s.pour = [j1, j2]` (seuls eux le voient ; `rien` : tout le monde), `s.cliquable = vrai` (→ `quand clique s`)
+ variables libres (`s.pv`). `barre s, …`, `etiquette s, …`, `projectile s, cible` marchent. Un sprite non cliquable
laisse passer le clic : c'est alors `quand clique case` qui part. Ils disparaissent quand le script s'arrête.

### La 3D (raycasting, comme les jeux de tir des années 90)
`monde3d {carte: ["#####", "#...#", "#####"], murs: {"#": "pierre:#7a7a86", "P": "porte:#7a4a22"}, sol: "dalles:#5a5048", plafond: "poutres:#4a3424", sols: {"~": "lave:#ff5a1a"}, lumiere: 0.3}`
définit le niveau (motifs : brique, pierre, mousse, runes, bois, poutres, porte, metal, grille, dalles, lave, eau, uni ;
`sols` : des caractères où l'on marche avec un autre sol ; `lumiere` : la lumière ambiante, 0 = le noir, éclairé par les
torches et le bâton) ; la vue 3D s'ouvre dans une fenêtre (la room et le chat restent visibles) (64 × 64 au plus ; `.` = vide, tout autre caractère = mur). Murs : motifs dessinés par le client
`"brique:#couleur"`, `"pierre:…"`, `"bois:…"`, `"metal:…"`, `"porte:…"`, `"uni:…"`, ou une image `"img:nom"`.
`vue3d j, vrai, x, y [, angle]` fait entrer un joueur dans la vue 3D (`vue3d j, faux` l'en sort) ; il se déplace au
clavier (ZQSD/WASD/flèches) et vise à la souris ; le serveur vérifie chaque position (murs, vitesse).
`o = objet3d("👻", x, y [, taille])` (ou une image) : un objet/ennemi ; `deplacer3d o, x, y [, secondes]` (glisse),
`o.image`, `o.taille`, `o.hauteur`, `o.visible` + variables libres ; `supprimer o` ; `objets3d()`.
`quand tire` … `fin` : un joueur tire (clic ou Espace) ; `cible` = l'objet 3D ou le joueur touché (rien si raté),
`distance_tir` ; la visée est calculée par le serveur (ligne de vue comprise).
`j.en3d`, `j.x3d`, `j.y3d`, `j.angle3d` · `distance3d(a, b)` · `ligne_de_vue(a, b)` (objets, joueurs ou [x, y]) ·
`mur3d_en(x, y)` → le caractère · `mur3d x, y, "."` (ouvrir une porte) · `deplacer3d j, x, y` (téléporter un joueur).
Les coordonnées : x vers la droite de la carte, y vers le bas, le centre d'une case vide = x + 0,5.
**La 3D sur une télé de la room** : `ecran3d furnis("ads_mtv_bigtv")` (n'importe quel furni, mural ou au sol) dessine
le jeu sur l'écran de ce furni, dans la room, au lieu d'une fenêtre. Toute la room regarde : la télé montre la partie du
joueur en 3D (ou le donjon qui tourne s'il n'y a personne). Le joueur en `vue3d` joue aux flèches (⬆⬇ avancer, ⬅➡
tourner), Espace tire, Échap le fait sortir. Réglages : `ecran3d tele, {haut: 0.12, bas: 0.12, gauche: 0.08, droite: 0.08}`
(marges en part de la taille du furni ; `pente: "g"|"d"|"aucune"` pour l'inclinaison, sinon celle du mur) ; `ecran3d rien`.
`j.assis` : vrai si le joueur est assis (canapé, chaise…). `marcher_au_clic j, faux` le fige pendant la partie.
`quand quitte vue3d` … `fin` : le joueur est sorti lui-même de la 3D (Échap ou ✖). Exemple : `examples/salon_tele.rs`.
**Le vrai DOOM sur la télé** (si l'hôtel héberge le jeu, voir `res/doom/README.md`) : `doom vrai` (la télé passe les démos),
`doom j` ou `doom j, {carte: "E1M1", niveau: 3}` (j joue ; toute la room regarde la même partie), `doom rien` (éteint).
Il faut d'abord `ecran3d`. Pendant sa partie `j.en3d` est vrai ; Échap le fait sortir (`quand quitte vue3d`). Touches :
flèches, Espace tirer, Maj ouvrir, 1-7 armes. Exemple : `examples/salon_doom.rs`.

### Looks, clones, costumes
`j.look` : le look d'un joueur (ou d'un bot). `creer_bot("Clone de {j.nom}", j.look, case)` : un bot habillé comme lui
(clones, statues de gagnants, sosies). `costume j, "hd-180-1361.ch-215-1218.lg-275-110"` (ou `costume j, autre.look`) :
le joueur apparaît avec ce look aux yeux de toute la room ; `costume j, rien` le lui rend. Le costume s'enlève tout seul
quand il sort de la room ou que le script s'arrête. Un look : codes `xx-nombre(-couleur)` séparés par des points.

### Créatures et objets dessinés (sprites et objets 3D)
Au lieu d'un emoji ou d'une image, un sprite (`sprite("spectre", case)`) ou un objet 3D peut être une **créature ou un
objet dessiné et animé par le client** : `spectre`, `slime`, `demon`, `gardien` (un boss), `torche`, `brasier`,
`portail`, `orbe`, `boule_feu`, `cle`, `potion`, `coffre`, `levier`, `levier_on`, `poussiere`, `crane`
(couleur facultative : `"spectre:#ff9b9b"`). Les torches, brasiers, portails, orbes, boules de feu (et un peu la clé,
la potion, le coffre) éclairent tout seuls dans l'`obscurite` et dans la 3D. C'est bien plus beau que des emoji.

### Sons intégrés (sans fichier)
`son "kit:tir"` : un son fabriqué par le navigateur. Le kit : tir, impact, mort, ramasser, porte, degats, victoire,
boss, levier, magie, pas.

### Sauvegarde (gardé même après un redémarrage)
`sauver(j, "cle", valeur)` / `charger(j, "cle" [, défaut])` / `effacer(j, "cle")` : pour un joueur ;
`sauver("cle", valeur)` / `charger("cle" [, défaut])` : pour la room. Valeurs : nombres, textes, vrai/faux, listes,
dictionnaires (pas de joueur : garder `j.nom`). `classement("cle" [, n [, "croissant"]])` → `[[nom, valeur], …]` des
joueurs (valeurs numériques). Clés : lettres, chiffres, `_`. Limites : 100 clés par joueur, 300 pour la room, 16 000
caractères par valeur. Pendant les tests, rien n'est écrit (mémoire). Exemple : progression d'un RPG dans
`sauver(j, "perso", {niveau: j.niveau, or: j.or})`, relue à l'entrée.

### Images et sons
- **Bibliothèque de l'hôtel** : `"img:nom"` (image) et `"son:nom"` (son), ajoutés par un staff. La liste est dans
  « Images et sons de la bibliothèque » plus haut. `existe_media("img:loup")` dit si elle existe : prévoir un emoji de
  secours (`si existe_media("img:loup") alors … sinon "🐺"`). N'invente pas de nom absent de la liste.
- **Emoji** : partout où une image est attendue, un texte court (« 🐺 ») s'affiche en grand. Toujours possible.
- **Adresse directe** `"https://…"` : seulement si le propriétaire en a le droit (indiqué plus haut).


- x vers la droite du plan (à l'écran : vers le bas-droite), y vers le bas du plan (à l'écran : vers le bas-gauche).
- Une zone que les joueurs ne doivent pas atteindre (plateau de jeu, écran) : l'entourer de cases vides `x` dans le plan.
- `wf_colortile` (dalle colorée, 1 case, 7 états) : 0 cyan, 1 jaune, 2 orange, 3 rouge, 4 rose, 5 bleu, 6 vert.
- `bb_patch1` (dalle Banzai, 16 états) : 0 noir, 1 gris, 3 gris à pois violets, 4 magenta, 5 violet-rose, 6 gris à pois
  verts, 7 vert-turquoise, 8 vert, 9 gris à pois bleus, 10 cyan, 11 bleu, 12 gris à pois jaunes, 13 jaune, 14 orange.
  Idéale pour les grilles (Tetris, écran de pixels, échiquier).
- **Tu ne vois pas le catalogue.** Utilise les furnis listés dans « Types de furnis présents » (le nom technique,
  le nombre d'états, s'il bloque le passage) ou ceux ci-dessous. S'il te faut un autre furni, demande au joueur d'en
  poser **un** dans la room puis de refaire « Copier pour l'IA » : tu verras son nom et ses états, et le script pourra
  en poser des copies avec `poser` / `remplir` (dans la limite de ses droits). N'invente jamais un nom de furni.
- Furnis utiles : `army_c15_crate` (caisse, bloque le passage), `army_c15_gate` (portail, 2 états), `tiki_torch`
  (torche, 2 états), `easter_r26_elvenarcher`, `hween13_castleturret1/2/3`, `hween_c15_purecrystal1/2/3`,
  `hween_c15_evilcrystal1/2/3` (tours), `lt_lava` (lave).

### Limites
200 000 instructions sans `attendre` (au-delà : erreur « boucle sans fin ? ») — dans un long calcul, mettre `attendre 0`
de temps en temps ; 300 blocs en cours ; 40 messages par seconde ; 120 panneaux ou effets par seconde ; script de 100 000 caractères ; une touche
par 0,1 s par joueur.

### Bonnes pratiques (testées)
- **Un jeu en temps réel = une seule boucle** dans le bloc qui lance la partie (`tant que en_jeu … attendre 0.2 fin`),
  et les événements (touches, clics) déposent juste leur action dans une liste (`ajouter(actions, touche)`) que la
  boucle vide avec `defiler`. Ça évite que deux fils modifient l'état en même temps.
- Affichage sur une grille : garder ce qui est affiché dans une liste et ne faire `etat` que sur les cases qui changent.
- Copier une liste : `copie = l + []`. Comparer deux cases : `a = b` marche (`case(1, 2) = case(1, 2)`).
- Un bot qui doit suivre un chemin : `marcher` de coin en coin, et vérifier `z.case = coin` à chaque tour de boucle
  (`si non z.bouge alors marcher z, coin` pour le relancer s'il s'est arrêté).
- Les clics sur les bots et furnis du script : `quand clique bots()` / `quand clique ma_liste_de_furnis`.
- Toujours remettre le jeu à zéro dans une fonction (supprimer les bots, vider les listes, remettre les états).

### Tests (bouton Tester de l'éditeur)
```
test "une ligne complète disparaît"
  vider_plateau()
  pour x de 1 a 10
    grille[20][x] = 1
  fin
  effacer_lignes()
  verifier lignes = 1, "une ligne comptée"
  verifier grille[20][1] = 0, "la rangée du bas est vide"
fin
```
Un test lance d'abord les instructions du haut du script, puis son corps, **sans toucher à la room** : les états des
furnis, les tags et les positions sont copiés de la vraie room ; bots et furnis posés sont fictifs ; `attendre` ne
patiente pas ; `dire`/`annoncer`/`log` sont montrés dans la console. Les blocs `quand` ne tournent pas : mettre la
logique dans des fonctions pour pouvoir la tester.

### Bibliothèques
`importer "nom"` (en haut du script) ajoute les fonctions et constantes d'une bibliothèque publiée par un joueur
(`:script publier nom` dans le chat d'une room dont il a le script ; `:script libs` pour la liste).

### Chat et éditeur
`:tag nom` + double-clic : nommer des furnis · `:untag` · `:tags` · `:coords` (sa case) · `:script` (éditeur) ·
`:script stop` / `:script start` · `:script donnees` (combien de données gardées) / `:script donnees effacer` · `:script media` (images et sons de la bibliothèque) · staff : `:script image nom
https://…`, `:script son nom https://…`, `:script media supprimer img:nom`. L'éditeur a : Enregistrer et lancer, Vérifier, Tester, Copier pour l'IA.
