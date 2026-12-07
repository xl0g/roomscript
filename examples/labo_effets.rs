// ============================== LE LABO DES EFFETS (RoomScript 0.5) ==============================
// Un bac à sable pour essayer tous les effets visuels et sonores de RoomScript, dans n'importe quelle room
// (pas de plan à changer). Tape !effets : un menu s'ouvre, chaque catégorie a ses boutons (le panneau reste
// ouvert, clique autant que tu veux). Les effets partent sur toi ou à côté de toi.
//
//   Particules  · explosion, étincelles, fumée, feu, confettis, cœurs, bulles, étoiles, magie, éclaboussures
//   Météo       · neige, pluie, feuilles, pétales (faible, moyenne, forte)
//   Nuit        · obscurité plus ou moins profonde, halos de lumière sur toi, torche et brasier qui éclairent
//   Créatures   · spectre, slime, démon, gardien, portail, orbe, coffre… dessinés et animés par le navigateur
//   Sons        · le kit de sons intégrés (tir, impact, victoire, boss, magie…)
//   Écran       · voile, flash, secousse, bannière, projectiles
//   !effacer    · tout enlever (aussi dans le menu)
//
// Les effets de toute la room (nuit, météo, voile, bannière) se voient par tous les joueurs présents.

ADMINS = []            // qui peut utiliser le labo ; [] = tout le monde

PARTICULES = ["explosion", "etincelles", "fumee", "feu", "confettis", "coeurs", "bulles", "etoiles", "magie", "eclaboussures"]
P_NOMS = ["💥 Explosion", "✨ Étincelles", "💨 Fumée", "🔥 Feu", "🎉 Confettis", "💖 Cœurs", "🫧 Bulles", "⭐ Étoiles", "🔮 Magie", "💦 Éclaboussures"]
CREATURES = ["spectre", "slime", "demon", "gardien", "torche", "brasier", "portail", "orbe", "boule_feu", "cle", "potion", "coffre", "levier", "levier_on", "crane", "poussiere"]
C_NOMS = ["👻 Spectre", "🟢 Slime", "😈 Démon", "👹 Gardien (boss)", "🔥 Torche", "🔥 Brasier", "🌀 Portail", "🔵 Orbe", "☄ Boule de feu", "🗝 Clé", "🧪 Potion", "🧰 Coffre", "🎚 Levier", "🎚 Levier (allumé)", "💀 Crâne", "✨ Poussière"]
SONS = ["tir", "impact", "mort", "ramasser", "porte", "degats", "victoire", "boss", "levier", "magie", "pas"]
S_NOMS = ["🔫 Tir", "💥 Impact", "☠ Mort", "🪙 Ramasser", "🚪 Porte", "🩸 Dégâts", "🏆 Victoire", "👹 Boss", "🎚 Levier", "🔮 Magie", "👣 Pas"]
METEOS = ["neige", "pluie", "feuilles", "petales"]

creatures = []         // les sprites posés par le labo
eclaires = []          // les joueurs qui ont un halo

// ------------------------------ les panneaux ------------------------------
fonction boutons(noms, couleur)
  local l = []
  pour chaque n dans noms
    ajouter(l, bouton(n, couleur))
  fin
  retour l
fin

fonction menu_principal(j)
  panneau j, "labo", "🧪 Le labo des effets", [ligne("Choisis une catégorie : ses boutons restent ouverts, clique autant que tu veux.", "petit", "#d6d8e6"), rangee(boutons(["✨ Particules", "🌨 Météo", "🌙 Nuit et lumières", "👻 Créatures", "🔊 Sons", "🎬 Écran"], "#3d5afe")), bouton("🧽 Tout effacer", "#8e2b2b")], "garder"
fin

fonction ouvrir_categorie(j, n)
  si n = 1 alors
    panneau j, "fx_particules", "✨ Particules (sur toi)", [ligne("Elles sortent de ton avatar et le suivent.", "petit", "#d6d8e6"), rangee(boutons(P_NOMS, "#5c3d99")), rangee(boutons(["🔥 Feu qui dure 5 s", "🎉 Pluie de confettis 5 s"], "#7b5bc4"))], "garder large"
  sinon si n = 2 alors
    panneau j, "fx_meteo", "🌨 Météo (toute la room)", [rangee(boutons(["❄ Neige", "🌧 Pluie", "🍂 Feuilles", "🌸 Pétales"], "#1f6fb2")), rangee(boutons(["Faible", "Moyenne", "Forte"], "#2b8fd6")), bouton("☀ Arrêter la météo", "#555b70")], "garder"
  sinon si n = 3 alors
    panneau j, "fx_nuit", "🌙 Nuit et lumières", [ligne("L'obscurité couvre toute la room ; les halos, la torche et le brasier la percent.", "petit", "#d6d8e6"), rangee(boutons(["🌆 Pénombre", "🌙 Nuit", "⚫ Noir total"], "#1b2a4a")), rangee(boutons(["💡 Un halo sur moi", "🔴 Halo rouge", "🟣 Halo violet"], "#4a3b8f")), rangee(boutons(["🔥 Une torche à côté de moi", "🔥 Un brasier", "🌀 Un portail"], "#8f4a1b")), bouton("☀ Rallumer le jour", "#555b70")], "garder large"
  sinon si n = 4 alors
    panneau j, "fx_creatures", "👻 Créatures et objets dessinés", [ligne("Posés à côté de toi, animés par le navigateur.", "petit", "#d6d8e6"), rangee(boutons(C_NOMS, "#2e7d4f")), rangee(boutons(["🕺 Les faire bouger", "🧽 Les enlever"], "#555b70"))], "garder large"
  sinon si n = 5 alors
    panneau j, "fx_sons", "🔊 Les sons intégrés", [ligne("Fabriqués par le navigateur, sans fichier (clique sur 🔊 en bas à droite s'il est muet).", "petit", "#d6d8e6"), rangee(boutons(S_NOMS, "#9c6b00"))], "garder large"
  sinon si n = 6 alors
    panneau j, "fx_ecran", "🎬 Écran", [rangee(boutons(["🌑 Voile sombre", "🔴 Voile rouge", "🌫 Enlever le voile"], "#37474f")), rangee(boutons(["⚡ Flash blanc", "🩸 Flash rouge", "📳 Secousse", "📳 Grosse secousse"], "#6d4c41")), rangee(boutons(["🏷 Bannière", "🎯 Projectile", "💣 Projectile explosif"], "#455a64"))], "garder large"
  fin
fin

// ------------------------------ les effets ------------------------------
// une case à côté du joueur (dans les tests, sans room : le coin)
fonction pres_de(j, dx, dy)
  si j.case = rien alors retour case(1 + dx, 1 + dy)
  retour case(j.x + dx, j.y + dy)
fin

fonction poser_creature(j, nom)
  si longueur(creatures) >= 40 alors
    dire j, "40 créatures au plus : enlève-les d'abord."
    retour rien
  fin
  local s = sprite(nom, pres_de(j, hasard(-2, 2), hasard(1, 2)))
  ajouter(creatures, s)
  retour s
fin

fonction halo(j, couleur)
  lumiere j, 2, couleur
  si j pas dans eclaires alors ajouter(eclaires, j)
fin

fonction tout_effacer()
  meteo rien
  obscurite rien
  voile rien
  pour chaque s dans creatures
    supprimer s
  fin
  creatures = []
  pour chaque j dans eclaires
    lumiere j, rien
  fin
  eclaires = []
fin

fonction effet_particules(j, n)
  si n >= 1 et n <= longueur(PARTICULES) alors
    particules j, PARTICULES[n]
  sinon si n = longueur(PARTICULES) + 1 alors
    particules j, "feu", rien, 30, 5
  sinon si n = longueur(PARTICULES) + 2 alors
    particules j, "confettis", rien, 40, 5
  fin
fin

intensite = 2
derniere_meteo = "neige"

fonction effet_meteo(n)
  si n >= 1 et n <= 4 alors
    derniere_meteo = METEOS[n]
    meteo derniere_meteo, intensite
  sinon si n >= 5 et n <= 7 alors
    intensite = n - 4
    meteo derniere_meteo, intensite
  sinon si n = 8 alors
    meteo rien
  fin
fin

fonction effet_nuit(j, n)
  si n = 1 alors obscurite 0.6, "#101425"
  si n = 2 alors obscurite 0.88, "#050816"
  si n = 3 alors obscurite 1
  si n = 4 alors halo(j, "#fff3c4")
  si n = 5 alors halo(j, "#ff4d4d")
  si n = 6 alors halo(j, "#b48cff")
  si n = 7 alors poser_creature(j, "torche")
  si n = 8 alors poser_creature(j, "brasier")
  si n = 9 alors poser_creature(j, "portail")
  si n = 10 alors obscurite rien
fin

fonction effet_creature(j, n)
  si n >= 1 et n <= longueur(CREATURES) alors
    poser_creature(j, CREATURES[n])
  sinon si n = longueur(CREATURES) + 1 alors
    pour chaque s dans creatures
      deplacer s, pres_de(j, hasard(-3, 3), hasard(-3, 3)), 0.8
    fin
  sinon si n = longueur(CREATURES) + 2 alors
    pour chaque s dans creatures
      supprimer s
    fin
    creatures = []
  fin
fin

fonction effet_ecran(j, n)
  si n = 1 alors voile "#000000", 0.6, 1
  si n = 2 alors voile "#5a0000", 0.4, 1
  si n = 3 alors voile rien, 1
  si n = 4 alors flash "#ffffff"
  si n = 5 alors flash "#ff2222"
  si n = 6 alors secouer 1
  si n = 7 alors secouer 3
  si n = 8 alors banniere "✨ LE LABO DES EFFETS ✨", 3, "#ffe27a"
  si n = 9 alors projectile pres_de(j, 4, -4), j, "#7fdcff", 8
  si n = 10 alors projectile pres_de(j, -4, 4), j, "#ff8a3c", 10, vrai
fin

// ------------------------------ les clics ------------------------------
fonction peut(j)
  si longueur(ADMINS) = 0 alors retour vrai
  retour j.nom dans ADMINS
fin

quand choisit "labo"
  si choix < 1 ou non peut(moi) alors stop
  si choix = 7 alors
    tout_effacer()
    dire "🧽 Tout est effacé."
  sinon
    ouvrir_categorie(moi, choix)
  fin
fin

quand choisit "fx_particules"
  si choix >= 1 et peut(moi) alors effet_particules(moi, choix)
fin

quand choisit "fx_meteo"
  si choix >= 1 et peut(moi) alors effet_meteo(choix)
fin

quand choisit "fx_nuit"
  si choix >= 1 et peut(moi) alors effet_nuit(moi, choix)
fin

quand choisit "fx_creatures"
  si choix >= 1 et peut(moi) alors effet_creature(moi, choix)
fin

quand choisit "fx_sons"
  si choix >= 1 et choix <= longueur(SONS) et peut(moi) alors son moi, "kit:" + SONS[choix]
fin

quand choisit "fx_ecran"
  si choix >= 1 et peut(moi) alors effet_ecran(moi, choix)
fin

// ------------------------------ le chat ------------------------------
au demarrage
  hud "🧪 LE LABO DES EFFETS   ·   tape !effets pour ouvrir le menu   ·   !effacer pour tout enlever"
fin

quand entre
  attendre 1
  dire "🧪 Bienvenue au labo des effets ! Tape !effets pour tout essayer."
fin

quand sort
  si moi dans eclaires alors retirer(eclaires, moi)
fin

quand dit
  local m = minuscules(message)
  si m = "!effets" ou m = "!labo" alors
    si non peut(moi) alors
      dire "Le labo est réservé aux organisateurs."
      stop
    fin
    menu_principal(moi)
  sinon si m = "!effacer" et peut(moi) alors
    tout_effacer()
    dire "🧽 Tout est effacé."
  fin
fin

// ------------------------------ tests ------------------------------
test "les panneaux se construisent"
  menu_principal(moi)
  pour n de 1 a 6
    ouvrir_categorie(moi, n)
  fin
  verifier longueur(P_NOMS) = longueur(PARTICULES), "un nom par particule"
  verifier longueur(C_NOMS) = longueur(CREATURES), "un nom par créature"
  verifier longueur(S_NOMS) = longueur(SONS), "un nom par son"
fin

test "chaque bouton fait son effet sans erreur"
  pour n de 1 a longueur(PARTICULES) + 2
    effet_particules(moi, n)
  fin
  pour n de 1 a 8
    effet_meteo(n)
  fin
  pour n de 1 a 10
    effet_nuit(moi, n)
  fin
  pour n de 1 a 10
    effet_ecran(moi, n)
  fin
  verifier intensite = 3 et derniere_meteo = "petales", "la météo retient son type et sa force"
  verifier moi dans eclaires, "le halo est noté pour être effacé"
fin

test "les créatures"
  creatures = []
  pour n de 1 a longueur(CREATURES)
    effet_creature(moi, n)
  fin
  verifier longueur(creatures) = longueur(CREATURES), "une de chaque"
  effet_creature(moi, longueur(CREATURES) + 1)
  effet_creature(moi, longueur(CREATURES) + 2)
  verifier longueur(creatures) = 0, "enlevées"
fin

test "tout effacer"
  creatures = []
  poser_creature(moi, "spectre")
  halo(moi, "#ffffff")
  tout_effacer()
  verifier longueur(creatures) = 0 et longueur(eclaires) = 0, "plus rien"
fin
