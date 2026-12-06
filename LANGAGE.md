# RoomScript

> La référence complète (celle que reçoit l'IA d'un joueur) est `res/IA.md`, embarquée dans le plugin.

Langage de script des rooms, en français. On l'écrit dans le jeu (bouton **Script** dans les outils de la
room, ou `:script`), l'émulateur l'exécute. Seuls le propriétaire et ceux qui ont des droits le modifient.

## Nommer des furnis (tags)
`:tag piege` puis double-clic sur les furnis (re-double-clic = retirer), `:tag` pour finir.
`:untag` retire les tags d'un furni, `:tags` les liste, `:coords` donne ta case.
Dans le script : `#piege` = la liste des furnis nommés piege.

## Événements (un bloc par événement, terminé par `fin`)
| | |
|---|---|
| `quand entre` / `quand sort` | un joueur arrive / part |
| `quand marche sur CIBLE` | il arrive sur la cible (`furni` = le furni) |
| `quand quitte CIBLE` | il en sort |
| `quand clique CIBLE` | clic sur un furni, un joueur ou un bot (`cible`, et `furni` pour un furni) |
| `quand dit "texte"` / `quand dit` | chat (`message` = le texte) |
| `quand touche "gauche"` / `quand touche` | flèches et espace du joueur (`touche` = gauche, droite, haut, bas, espace) |
| `toutes les 5 secondes` | minuterie (pas de `moi`) |
| `au demarrage` | quand le script se lance |
| `fonction nom(a, b) … fin` | fonction (`retour valeur`) |

Cibles : `#tag`, `case(x, y)`, `zone(x1, y1, x2, y2)`, `"type_de_furni"`, une liste `[ … ]`, une variable.

## Actions
`dire "…"` (bulle pour le joueur, ou `dire j, "…"`), `annoncer "…"` (toute la room), `parler "…"` (à voix haute),
`tp CIBLE`, `effet N` (0 = aucun), `geler`, `liberer`, `expulser`, `basculer CIBLE`, `etat CIBLE, N`,
`deplacer FURNI, x, y [, rot]`, `log valeur` (console de l'éditeur).
Le joueur visé est `moi` par défaut ; on peut en donner un autre (ou une liste, ex. `tp joueurs, #depart`).

## Majuscules
Les mots-clés et fonctions s'écrivent comme on veut (`si`, `SI`, `Si`), mais les **noms de variables tiennent
compte des majuscules** : `PV_MAX` et `pv_max` sont deux variables différentes. Les accents sont ignorés partout.

## Bots, barres, bandeau
`z = creer_bot("Zombie", "hd-180-1361.ch-215-1218", case(3, 1))` · `marcher z, case(5, 9)` · `supprimer z` · `bots()`
(supprimés quand le script s'arrête). Un bot a `.nom .x .y .case .bouge .vivant` et ses propres variables (`z.pv`).
`barre CIBLE, valeur, max [, "nom"]` : barre de vie au-dessus d'un furni, joueur ou bot (`barre CIBLE, rien` l'enlève).
`hud "texte"` : bandeau en haut de l'écran pour toute la room (`hud rien` l'enlève).

## Panneaux, images, sons, effets
`panneau j, "id", "Titre", [éléments] [, "options"]` : un panneau privé ; `panneau j, "id", rien` le ferme. Un clic sur
un bouton lance `quand choisit "id"` (`choix` = numéro du bouton, 0 si fermé par ×).
Éléments : `carte("Titre", image, "texte", "#couleur")` · `image("img:nom")` · `ligne("texte", "grand")` ·
`bouton("OK")` ou `bouton(carte(…))` / `bouton(avatar(j))` · `rangee([…])` · `jauge(v, max, "PV")` · `minuteur(30)` ·
`avatar(j, "légende")`. Options : `fixe`, `garder`, `large`, `etroit`, `modal`, `retourner`, `haut`, `bas`.
Une image : `"img:nom"` (bibliothèque de l'hôtel, `:script media`), un emoji `"🐺"`, ou `"https://…"` (rangs avec
`acc_roomscript_media`). `existe_media("img:nom")`.
Effets (toute la room, ou un joueur en premier) : `voile "#0a0a30", 0.7, 2` / `voile rien` · `flash "#ff0000"` ·
`obscurite 0.9` / `obscurite rien` · `lumiere moi, 3, "#cfe8ff"` · `sprite("spectre", case)` (créatures dessinées :
spectre slime demon gardien torche brasier portail orbe boule_feu cle potion coffre levier) · `son "kit:tir"` ·
`secouer` · `particules golem, "explosion"` (etincelles, fumee, feu, confettis, coeurs, bulles, etoiles, magie,
eclaboussures) · `meteo "neige"` / `meteo rien` · `banniere "LA NUIT TOMBE", 3` · `son "son:hurlement", 80` · `musique "son:nuit", 40` / `musique rien`.

## Sprites, clic sur le sol, sauvegarde, dictionnaires
`s = sprite("img:soldat", case(5, 5))` (ou un emoji) · `deplacer s, case(8, 5), 0.6` · `supprimer s` · `sprites()` ·
`s.image` `s.taille` `s.hauteur` `s.visible` `s.pour = [moi]` `s.cliquable = vrai` → `quand clique s`.
`quand clique case` (cible = la case) · `marcher_au_clic faux`.
`sauver(moi, "niveau", 3)` · `charger(moi, "niveau", 1)` · `sauver("record", 42)` · `effacer(moi, "niveau")` ·
`classement("score", 10)`.
`d = {pv: 10, nom: "Rex"}` · `d.pv -= 1` · `d["nom"]` · `cles(d)` `valeurs(d)` `copie(d)` · `"pv" dans d`.

## DOOM sur la télé
Une télé : `ecran3d furnis("ads_mtv_bigtv")` (marges : `{haut: 0.1, bas: 0.1, gauche: 0.08, droite: 0.08}`) ·
`ecran3d rien` · `j.assis` · `j.en3d` (il joue) · `quand quitte vue3d` (il s'est levé avec Échap).
Le jeu : `doom vrai` · `doom j, {carte: "E1M1", niveau: 3}` · `doom rien`. Exemple : `examples/salon_doom.rs`.

## Looks et costumes
`j.look` (aussi pour un bot) · `creer_bot("Clone", j.look, case)` · `costume j, "hd-180-1361.ch-215-1218"` ou
`costume j, autre.look` · `costume j, rien` (son vrai look). Jamais enregistré sur le compte.

## Logique et valeurs
`si … alors … sinon si … sinon … fin` · `si cond alors instruction` (une ligne) · `tant que … fin` ·
`repeter N fois … fin` · `pour i de 1 a 10 … fin` (ne tourne pas si le début dépasse la fin ; `pour i de 10 a 1 pas -1` pour descendre) · `pour chaque j dans liste … fin` · `attendre 2` (s, ms, minutes) ·
`stop` · `sortir` · `retour`.
`x = 1` (globale) · `local x = 1` · `moi.score += 1` (variable par joueur) · `"Salut {moi.nom}"` ·
`et ou non` · `= != < > <= >=` · `dans` / `pas dans` · `+ - * / %` · listes `[1, 2]`, `l[1]` = premier, `l[-1]` = dernier.
Joueur : `.nom .x .y .case .present` + ses variables. Furni : `.x .y .z .rot .type .etat .case`.

## Fonctions
`hasard(1, 6)` `hasard(liste)` `melanger` `prendre(l, n)` `trier` `inverser` `liste(5)` `longueur` `ajouter`
`retirer` `position` `contient` `commence` `minuscules` `majuscules` `texte` `nombre` `arrondi` `plancher` `abs`
`min` `max` `maintenant()` `chrono(s)` `joueurs` `joueur("pseudo")` `sur(j, cible)` `furnis("type")`
`furnis_en(x, y)` `tag("nom")` `case` `zone` `creer_bot` `bots` `distance(a, b)` `defiler(liste)` (retire et renvoie le premier).

## Limites
200 000 instructions sans `attendre` (sinon arrêt : boucle sans fin), 300 blocs en cours par room,
40 messages par seconde, minuterie de 0,5 s minimum, script de 100 000 caractères.

## Outils de l'éditeur
- **Vérifier** : analyse sans lancer (fonctions/commandes inconnues avec suggestion, variables jamais définies, tags
  absents, nombre d'arguments, variables d'événement au mauvais endroit, fonction qui porte le nom d'une commande).
  Fait aussi automatiquement à chaque enregistrement.
- **Tester** : lance les blocs `test "nom" … fin` (avec `verifier condition, "message"`) sans toucher à la room.
- **Copier pour l'IA** : plan, furnis (position, état, tags), script, console, bibliothèques et référence complète.
- Bibliothèques : `:script publier nom`, `:script libs`, `importer "nom"`.
- Construction par script : `poser(...)`, `remplir(zone, "type" [, etat])` (furnis temporaires, 1000 max).

## Monde ouvert et fresque (dans le chat, sans script)
- `:monde lien` debout tout au bord d'une room, puis pareil au bord de la room voisine : on passe de l'une à l'autre
  en marchant jusqu'au bord. `:monde` (liste), `:monde retirer` (sur le bord), `:monde retirer tout`.
- `:fresque creer 64x40` puis double-clic sur un furni : une toile où chacun pose un pixel. `:fresque delai 15`,
  `:fresque cadre 0.12 0.08 0.12 0.08`, `:fresque annuler Pseudo`, `:fresque effacer`, `:fresque retirer`.

## Fichiers
- `src/roomscript/` : le plugin (Java). `res/client/roomscript.js` : l'éditeur et l'affichage dans le jeu.
- `res/IA.md` : la référence complète, embarquée dans le jar (envoyée par « Copier pour l'IA »).
- `./build.sh` (ou `./build.sh --remote`) compile le plugin, voir le README.
- `test/parse.sh` vérifie les scripts de `test/cases/` ; `test/run.sh script.rs test.rs tags…` lance un script sans room.
- `examples/` : les jeux d'exemple.
