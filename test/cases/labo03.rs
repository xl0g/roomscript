// ============================== LABO 0.3 ==============================
// Une room pour essayer les nouveautés : sprites, clic sur le sol, sauvegarde, dictionnaires, panneaux, effets.
// Map : maps/labo03.txt (14 × 12, porte à gauche).
//
//   !labo       → le panneau des essais (il s'ouvre aussi en entrant)
//   !planter    → chaque clic sur le sol plante un arbre (sauvé : ton total revient la prochaine fois)
//   !commander  → tu ne marches plus au clic : tes clics envoient ton général 🛡 (sprite) sur la case
//   !marcher    → tu remarches normalement
//   !secret     → un diamant 💎 que toi seul vois
//   !nuit / !jour · !classement · !raz (efface tes arbres)
// Le soldat ⚔ se promène : clique dessus pour le frapper.

ZONE_JEU = zone(1, 1, 14, 12)
MAX_ARBRES = 40
ARBRES = ["🌲", "🌳", "🌴", "🌵", "🍄"]

arbres = []                    // [sprite, nom du planteur]
soldat = rien
general = {}                   // id du joueur → son sprite général
secrets = {}                   // id du joueur → son diamant

// ---------- les essais (dans un panneau) ----------
fonction ouvrir_labo(j)
  local total = charger(j, "arbres", 0)
  panneau j, "labo", "🧪 Labo 0.3", [
    ligne("Les nouveautés de RoomScript 0.3", "grand"),
    ligne("Tu as planté {total} arbre(s) en tout (c'est sauvé).", "petit", "#c7d2ff"),
    rangee([bouton(carte("Planter", "🌳", "Tes clics sur le sol plantent des arbres", "#2ecc71")),
            bouton(carte("Commander", "🛡", "Tes clics envoient ton général", "#5dade2")),
            bouton(carte("Secret", "💎", "Un diamant que toi seul vois", "#a66bdc"))]),
    rangee([bouton("🌙 Nuit", "#3b3f8f"), bouton("☀️ Jour", "#c99a12"), bouton("🏆 Classement", "#8e44ad"), bouton("🔊 Son", "#16a085")]),
    ligne("Clique aussi sur le soldat ⚔ qui se promène.", "petit", "#d6d8e6")
  ], "large"
fin

quand choisit "labo"
  si choix = 1 alors mode_planter(moi)
  si choix = 2 alors mode_commander(moi)
  si choix = 3 alors montrer_secret(moi)
  si choix = 4 alors nuit()
  si choix = 5 alors jour()
  si choix = 6 alors montrer_classement(moi)
  si choix = 7 alors son_test()
fin

// ---------- planter : un clic sur le sol = un arbre ----------
fonction mode_planter(j)
  j.mode = "planter"
  marcher_au_clic j, vrai
  dire j, "🌳 Clique sur le sol pour planter (tu marches aussi). !labo pour le menu."
fin

fonction planter(j, c)
  si longueur(arbres) >= MAX_ARBRES alors
    // le plus vieil arbre disparaît
    local vieux = defiler(arbres)
    supprimer vieux[1]
  fin
  local s = sprite(hasard(ARBRES), c, 1.2)
  ajouter(arbres, [s, j.nom])
  local total = charger(j, "arbres", 0) + 1
  sauver(j, "arbres", total)
  si total % 10 = 0 alors banniere "🌳 {j.nom} : {total} arbres !", 2, "#9dff9d"
fin

// ---------- commander : le clic n'est plus un pas, il envoie le général ----------
fonction mode_commander(j)
  j.mode = "commander"
  marcher_au_clic j, faux
  si general[j.id] = rien alors
    local depart = j.case
    si depart = rien alors depart = case(7, 6)
    local g = sprite("🛡", depart, 1.1)
    etiquette g, "Général de {j.nom}", "#9ecbff"
    general[j.id] = g
  fin
  dire j, "🛡 Clique sur le sol : ton général y va. Tu ne marches plus au clic (!marcher pour revenir)."
fin

fonction envoyer_general(j, c)
  local g = general[j.id]
  si g = rien alors retour rien
  local d = distance(g.case, c)
  deplacer g, c, max(0.2, d * 0.25)
fin

// ---------- un secret pour un seul joueur ----------
fonction montrer_secret(j)
  si secrets[j.id] != rien alors supprimer secrets[j.id]
  local s = sprite("💎", case(hasard(2, 13), hasard(2, 11)), 1.3)
  s.pour = [j]
  s.cliquable = vrai
  s.hauteur = 0.5
  s.trouve_par = j.nom
  secrets[j.id] = s
  dire j, "💎 Un diamant est apparu quelque part : toi seul le vois. Clique dessus !"
fin

// ---------- le soldat cliquable ----------
fonction nouveau_soldat()
  soldat = sprite("⚔", case(7, 6), 1.2)
  soldat.cliquable = vrai
  soldat.stats = {pv: 5, max: 5}
  barre soldat, 5, 5, "Soldat"
fin

quand clique sprites()
  si cible = soldat alors
    local st = soldat.stats
    st.pv -= 1
    barre soldat, st.pv, st.max, "Soldat"
    projectile moi, soldat, "#ffd54a", 8
    si st.pv <= 0 alors
      projectile moi, soldat, "#ff7a00", 14, vrai
      banniere "⚔ {moi.nom} a battu le soldat !", 2
      supprimer soldat
      attendre 3
      nouveau_soldat()
    fin
  sinon si cible.trouve_par != rien alors
    dire "💎 Bravo {moi.nom}, tu as trouvé ton diamant !"
    flash "#c39bff", 0.5
    supprimer cible
    secrets[moi.id] = rien
  fin
fin

// ---------- effets ----------
fonction nuit()
  voile "#060a28", 0.65, 2
  banniere "🌙 LA NUIT TOMBE", 2, "#b8c7ff"
  si existe_media("son:lg_nuit") alors musique "son:lg_nuit", 35
fin

fonction jour()
  voile rien, 2
  banniere "☀️ LE JOUR SE LÈVE", 2, "#ffe27a"
  musique rien
fin

fonction son_test()
  si existe_media("son:lg_cloche") alors
    son "son:lg_cloche", 80
  sinon
    annoncer "(pas de son dans la bibliothèque : « :script son lg_cloche https://… »)"
  fin
fin

fonction montrer_classement(j)
  local top = classement("arbres", 5)
  local lignes = [ligne("Les meilleurs planteurs", "grand")]
  local rang = 1
  pour chaque t dans top
    ajouter(lignes, ligne("{rang}. {t[1]} : {t[2]} arbres"))
    rang += 1
  fin
  si longueur(top) = 0 alors ajouter(lignes, ligne("Personne n'a encore planté."))
  ajouter(lignes, bouton("OK"))
  panneau j, "classement", "🏆 Classement", lignes
fin

// ---------- événements ----------
au demarrage
  hud "🧪 LABO 0.3   ·   !labo pour le menu   ·   clique sur le soldat ⚔"
  nouveau_soldat()
  tant que vrai
    // le soldat se promène
    si soldat != rien et soldat.existe et hasard(1, 3) = 1 alors
      local c = soldat.case
      local nx = max(2, min(13, c.x + hasard(-2, 2)))
      local ny = max(2, min(11, c.y + hasard(-2, 2)))
      deplacer soldat, case(nx, ny), 0.8
    fin
    attendre 1
  fin
fin

quand entre
  attendre 1
  ouvrir_labo(moi)
fin

quand sort
  marcher_au_clic moi, vrai
  si general[moi.id] != rien alors supprimer general[moi.id]
  general[moi.id] = rien
  si secrets[moi.id] != rien alors supprimer secrets[moi.id]
  secrets[moi.id] = rien
fin

quand clique case
  si moi.mode = "planter" alors planter(moi, cible)
  si moi.mode = "commander" alors envoyer_general(moi, cible)
fin

quand dit
  local m = minuscules(message)
  si m = "!labo" alors ouvrir_labo(moi)
  si m = "!planter" alors mode_planter(moi)
  si m = "!commander" alors mode_commander(moi)
  si m = "!marcher" alors
    moi.mode = rien
    marcher_au_clic moi, vrai
    dire "🚶 Tu remarches au clic."
  fin
  si m = "!secret" alors montrer_secret(moi)
  si m = "!nuit" alors nuit()
  si m = "!jour" alors jour()
  si m = "!classement" alors montrer_classement(moi)
  si m = "!raz" alors
    effacer(moi, "arbres")
    dire "Ton total d'arbres est remis à zéro."
  fin
fin

// ---------- tests ----------
test "planter et compter"
  arbres = []
  planter(moi, case(3, 3))
  planter(moi, case(4, 3))
  verifier longueur(arbres) = 2 et charger(moi, "arbres") = 2, "2 arbres, total sauvé"
  repeter MAX_ARBRES fois
    planter(moi, case(5, 5))
  fin
  verifier longueur(arbres) = MAX_ARBRES, "pas plus de {MAX_ARBRES} arbres à la fois"
  verifier classement("arbres", 3)[1][2] = MAX_ARBRES + 2, "classement"
fin

test "le soldat"
  nouveau_soldat()
  verifier soldat.stats.pv = 5 et soldat.cliquable, "soldat prêt"
fin

test "le général et le secret"
  mode_commander(moi)
  envoyer_general(moi, case(9, 9))
  verifier general[moi.id].case = case(9, 9), "le général va sur la case"
  montrer_secret(moi)
  verifier secrets[moi.id].pour = [moi], "le diamant n'est que pour moi"
  ouvrir_labo(moi)
  montrer_classement(moi)
fin
