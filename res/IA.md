## Référence RoomScript (pour l'IA)

RoomScript est un langage de script en français exécuté par l'émulateur de l'hôtel. Un script appartient à une room.
Chaque bloc d'événement tourne dans son propre fil : plusieurs blocs peuvent s'exécuter en même temps.

### Syntaxe
- Un bloc se termine par `fin`. Commentaires : `// …`. Une instruction par ligne (ou séparées par `;`).
- Mots-clés et fonctions intégrées : majuscules et accents ignorés (`si`, `SI`, `répéter` = `repeter`).
- **Noms de variables : les majuscules comptent** (`PV_MAX` ≠ `pv_max`). Accents ignorés.
- Textes : `"…"` avec valeurs intégrées `"Salut {moi.nom}, score {score * 2}"` (`\{` pour une accolade).
- Nombres décimaux `1.5`. Listes `[1, 2, 3]`, **le premier élément est `l[1]`**, `l[-1]` le dernier ; listes imbriquées `g[y][x]`.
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
| `quand clique CIBLE` | clic simple sur un furni, un joueur ou un bot | `moi`, `cible` (+ `furni`) |
| `quand dit "texte"` / `quand dit` | message dans le chat (exact, sans majuscules) | `moi`, `message` |
| `quand touche "gauche"` / `quand touche` | flèches ← → ↑ ↓ et espace du joueur (gauche, droite, haut, bas, espace) | `moi`, `touche` |
| `quand choisit "id"` | réponse à une fenêtre `menu` | `moi`, `choix` (numéro dès 1), `choix_texte` |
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
| `verifier condition, "message"` | dans un test : compte une vérification |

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
Joueur : `.nom .x .y .case .present` + variables libres. Furni : `.x .y .z .rot .type .etat .case`.
**Ces noms sont réservés** (lecture seule) : `nom id x y case present la vivant bouge` — pour tes propres
variables de joueur ou de bot, choisis d'autres noms (`moi.en_vie`, pas `moi.vivant`).

### Plan, coordonnées, couleurs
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
de temps en temps ; 300 blocs en cours ; 40 messages par seconde ; script de 100 000 caractères ; une touche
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
`:script stop` / `:script start`. L'éditeur a : Enregistrer et lancer, Vérifier, Tester, Copier pour l'IA.
