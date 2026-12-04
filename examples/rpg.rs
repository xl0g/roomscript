// ============================== LE VILLAGE D'ELDOR (RPG) ==============================
// Un petit jeu de rôle : des personnages à qui parler, 4 quêtes, une boutique, un temple, une forêt pleine de
// monstres et une grotte gardée par le Roi gobelin. Niveaux, expérience, or, potions et équipement par joueur.
// Map : maps/rpg.txt — le village à gauche (porte en (0, 12)), un pont, la forêt à droite, la grotte en haut à droite.
//
//   Parler à un personnage : marche sur la dalle 💬 devant lui → une fenêtre de dialogue s'ouvre.
//   Combattre : approche-toi d'un monstre → une fenêtre de combat (⚔ attaquer · 🧪 potion · 🏃 fuir).
//   Dans le chat : !aide · !stats · !quetes · !sac
//
// Quêtes : 📜 La lettre du maire · 🍄 Les champignons de la cuisinière · 🐺 La chasse · 👑 Le Roi gobelin.
// La progression de chaque joueur est sauvée (RoomScript 0.3) : niveau, or, quêtes… on la retrouve en revenant,
// même après un redémarrage. !recommencer repart de zéro.

// ---------- La carte ----------
// la forêt où rôdent les monstres (x 17-29, y 8-21)
FX1 = 17
FX2 = 29
FY1 = 8
FY2 = 21
GROTTE = zone(25, 1, 30, 6)
SORTIE_GROTTE = case(24, 9)
TEMPLE = case(3, 12)            // où l'on se réveille après un K.O.
NIVEAU_GROTTE = 3

// les personnages : [nom, look, case du personnage, case de la dalle 💬]
PNJ = [["Maire Odile", "hd-600-1.ch-635-1408.lg-700-110.sh-725-110.hr-515-1045", case(4, 3), case(4, 5)],
       ["Cuisinière Rosa", "hd-600-1.ch-635-1218.lg-700-1408.sh-725-110.hr-515-1407", case(10, 3), case(10, 5)],
       ["Forgeron Brok", "hd-180-1.ch-215-110.lg-275-110.sh-290-110.hr-115-110", case(4, 20), case(4, 18)],
       ["Marchand Ilias", "hd-180-1.ch-215-1205.lg-275-1198.sh-290-110.hr-115-1060", case(10, 20), case(10, 18)],
       ["Chasseur Varn", "hd-180-1.ch-215-1218.lg-275-110.sh-290-110.hr-115-1045", case(13, 12), case(11, 12)],
       ["Prêtresse Lune", "hd-600-1.ch-635-1408.lg-700-1408.sh-725-1408.hr-515-1407", case(2, 9), case(3, 10)]]

// les monstres : [nom, look, PV, attaque, défense, XP, or]
GOBELIN = ["Gobelin", "hd-180-1361.ch-215-1218.lg-275-110.sh-290-110.hr-115-1045", 10, 3, 0, 8, 5]
LOUP = ["Loup", "hd-180-1362.ch-215-110.lg-275-110.sh-290-110.hr-115-110", 14, 4, 1, 12, 7]
ROI = ["Roi gobelin", "hd-180-1360.ch-215-1408.lg-275-110.sh-290-110.hr-115-1045", 45, 7, 2, 60, 50]
NB_MONSTRES = 6
RESPAWN = 20                    // secondes avant qu'un monstre revienne
NB_CHAMPIGNONS = 4

// ---------- Couleurs (dalles Banzai) ----------
C_DIALOGUE = 13                 // jaune
C_CHAMPI = 5                    // violet

// ---------- État ----------
pnj_bots = []
dalles_pnj = []
monstres = []                   // [bot, type, PV, case d'origine]
champignons = []                // les dalles 🍄
morts = []                      // [type, heure de retour]
roi = rien

// ============================== les règles (testées plus bas) ==============================
fonction xp_pour(niveau)
  retour niveau * 20
fin

// ce qui est sauvé pour chaque joueur
CHAMPS = ["niveau", "xp", "pv_max", "pv_rpg", "atk", "def", "or", "potions", "q_lettre", "q_champi", "champis", "q_chasse",
          "chasse", "q_roi", "titre"]

fonction sauver_perso(j)
  si j.niveau = rien alors retour rien
  local d = {}
  pour chaque c dans CHAMPS
    d[c] = j[c]
  fin
  sauver(j, "perso", d)
fin

fonction preparer_joueur(j)
  si j.niveau != rien alors retour rien
  local d = charger(j, "perso")
  si d != rien alors
    pour chaque c dans CHAMPS
      j[c] = d[c]
    fin
    j.combat = rien
    retour rien
  fin
  j.niveau = 1
  j.xp = 0
  j.pv_max = 25
  j.pv_rpg = 25
  j.atk = 4
  j.def = 1
  j.or = 15
  j.potions = 1
  j.q_lettre = ""
  j.q_champi = ""
  j.champis = 0
  j.q_chasse = ""
  j.chasse = 0
  j.q_roi = ""
  j.titre = ""
  j.combat = rien
fin

// gagne de l'XP ; renvoie le nombre de niveaux gagnés
fonction gagner_xp(j, n)
  j.xp += n
  local gagne = 0
  tant que j.xp >= xp_pour(j.niveau)
    j.xp -= xp_pour(j.niveau)
    j.niveau += 1
    j.pv_max += 6
    j.atk += 1
    j.def += 1
    j.pv_rpg = j.pv_max
    gagne += 1
  fin
  retour gagne
fin

fonction degats(attaque, defense)
  retour max(1, attaque + hasard(-1, 2) - defense)
fin

fonction etiquette_joueur(j)
  local t = "Nv {j.niveau}"
  si j.titre != "" alors t = "{j.titre} · " + t
  etiquette j, t, "#ffe27a"
fin

// ============================== les dialogues ==============================
// ouvre la fenêtre de dialogue du personnage n pour le joueur j ; les actions possibles sont gardées dans j.actions
fonction dialoguer(j, n)
  preparer_joueur(j)
  local nom = PNJ[n][1]
  local texte = ""
  local opts = []
  local actions = []
  si n = 1 alors
    si j.q_lettre = "" alors
      texte = "Bienvenue à Eldor ! Peux-tu porter cette lettre au forgeron Brok ?"
      ajouter(opts, "📜 Prendre la lettre")
      ajouter(actions, "lettre_prendre")
    sinon si j.q_lettre = "en_cours" alors
      texte = "Le forgeron est au sud du village."
    sinon si j.q_roi = "" et j.niveau >= NIVEAU_GROTTE alors
      texte = "Tu es prêt. Le Roi gobelin terrorise la forêt depuis sa grotte. Vaincs-le !"
      ajouter(opts, "👑 Accepter la quête du Roi gobelin")
      ajouter(actions, "roi_prendre")
    sinon si j.q_roi = "" alors
      texte = "Reviens quand tu seras niveau {NIVEAU_GROTTE} : j'aurai une mission pour toi."
    sinon si j.q_roi = "vaincu" alors
      texte = "Tu as vaincu le Roi gobelin ! Voici ta récompense, héros."
      ajouter(opts, "🏆 Recevoir la récompense")
      ajouter(actions, "roi_rendre")
    sinon si j.q_roi = "en_cours" alors
      texte = "La grotte est au nord-est de la forêt. Bonne chance !"
    sinon
      texte = "Merci encore, {j.titre} {j.nom} !"
    fin
  sinon si n = 2 alors
    si j.q_champi = "" alors
      texte = "Il me faut 3 champignons 🍄 de la forêt pour ma soupe !"
      ajouter(opts, "🍄 J'y vais")
      ajouter(actions, "champi_prendre")
    sinon si j.q_champi = "en_cours" et j.champis >= 3 alors
      texte = "Tu as mes champignons ? Merveilleux !"
      ajouter(opts, "🍄 Donner les 3 champignons")
      ajouter(actions, "champi_rendre")
    sinon si j.q_champi = "en_cours" alors
      texte = "Encore {3 - j.champis} champignon(s) : ils poussent dans la forêt (dalles violettes)."
    sinon
      texte = "Ma soupe est délicieuse grâce à toi ! Tiens, une potion de plus."
      si j.potions < 1 alors
        ajouter(opts, "🧪 Prendre une potion")
        ajouter(actions, "potion_offerte")
      fin
    fin
  sinon si n = 3 alors
    si j.q_lettre = "en_cours" alors
      texte = "Une lettre du maire ? Merci ! Prends ces pièces."
      ajouter(opts, "📜 Donner la lettre")
      ajouter(actions, "lettre_rendre")
    sinon
      texte = "Je forge les meilleures lames d'Eldor. Le marchand les vend."
    fin
  sinon si n = 4 alors
    texte = "Bienvenue dans ma boutique ! Tu as {j.or} pièces."
    ajouter(opts, "🧪 Potion (+15 PV) : 8 or")
    ajouter(actions, "acheter_potion")
    ajouter(opts, "🗡 Épée (+2 attaque) : 40 or")
    ajouter(actions, "acheter_epee")
    ajouter(opts, "🛡 Armure (+2 défense) : 50 or")
    ajouter(actions, "acheter_armure")
  sinon si n = 5 alors
    si j.q_chasse = "" alors
      texte = "Les monstres envahissent la forêt. Élimines-en 3 et je te donnerai mon arc… enfin, une épée !"
      ajouter(opts, "🐺 J'accepte")
      ajouter(actions, "chasse_prendre")
    sinon si j.q_chasse = "en_cours" et j.chasse >= 3 alors
      texte = "3 monstres de moins ! Voici l'Épée du chasseur."
      ajouter(opts, "🗡 Recevoir l'épée")
      ajouter(actions, "chasse_rendre")
    sinon si j.q_chasse = "en_cours" alors
      texte = "Encore {3 - j.chasse} monstre(s) à éliminer dans la forêt."
    sinon
      texte = "Bonne chasse, {j.nom} !"
    fin
  sinon
    texte = "Que la lumière te guide. Je peux soigner tes blessures pour 5 pièces."
    ajouter(opts, "✨ Me soigner (5 or)")
    ajouter(actions, "soigner")
  fin
  ajouter(opts, "Au revoir")
  ajouter(actions, "rien")
  j.actions = actions
  dire j, "{nom} : « {texte} »"
  menu j, "dialogue", nom, opts
fin

// exécute une action de dialogue ; renvoie le message pour le joueur
fonction agir(j, a)
  si a = "lettre_prendre" alors
    j.q_lettre = "en_cours"
    retour "📜 Quête : porter la lettre au forgeron Brok (au sud)."
  fin
  si a = "lettre_rendre" et j.q_lettre = "en_cours" alors
    j.q_lettre = "fini"
    j.or += 20
    retour "📜 Quête terminée ! +20 or, +15 XP" + texte_niveau(j, gagner_xp(j, 15))
  fin
  si a = "champi_prendre" alors
    j.q_champi = "en_cours"
    j.champis = 0
    retour "🍄 Quête : rapporter 3 champignons (dalles violettes de la forêt)."
  fin
  si a = "champi_rendre" et j.champis >= 3 alors
    j.q_champi = "fini"
    j.potions += 2
    retour "🍄 Quête terminée ! +2 potions, +20 XP" + texte_niveau(j, gagner_xp(j, 20))
  fin
  si a = "potion_offerte" alors
    j.potions += 1
    retour "🧪 +1 potion"
  fin
  si a = "chasse_prendre" alors
    j.q_chasse = "en_cours"
    j.chasse = 0
    retour "🐺 Quête : éliminer 3 monstres dans la forêt."
  fin
  si a = "chasse_rendre" et j.chasse >= 3 alors
    j.q_chasse = "fini"
    j.atk += 2
    retour "🗡 Quête terminée ! Épée du chasseur : +2 attaque, +25 XP" + texte_niveau(j, gagner_xp(j, 25))
  fin
  si a = "roi_prendre" alors
    j.q_roi = "en_cours"
    retour "👑 Quête : vaincre le Roi gobelin dans la grotte (nord-est de la forêt)."
  fin
  si a = "roi_rendre" et j.q_roi = "vaincu" alors
    j.q_roi = "fini"
    j.or += 100
    j.titre = "Héros"
    etiquette_joueur(j)
    annoncer "👑 {j.nom} a vaincu le Roi gobelin et devient Héros d'Eldor !"
    retour "🏆 +100 or et le titre de Héros !"
  fin
  si a = "acheter_potion" alors retour acheter(j, 8, "potion")
  si a = "acheter_epee" alors retour acheter(j, 40, "epee")
  si a = "acheter_armure" alors retour acheter(j, 50, "armure")
  si a = "soigner" alors
    si j.or < 5 alors retour "Il te faut 5 pièces."
    j.or -= 5
    j.pv_rpg = j.pv_max
    retour "✨ Tu es soigné ({j.pv_rpg}/{j.pv_max} PV)."
  fin
  retour ""
fin

fonction acheter(j, prix, objet)
  si j.or < prix alors retour "Pas assez d'or ({j.or}/{prix})."
  j.or -= prix
  si objet = "potion" alors j.potions += 1
  si objet = "epee" alors j.atk += 2
  si objet = "armure" alors j.def += 2
  retour "Acheté ! Il te reste {j.or} or."
fin

fonction texte_niveau(j, n)
  si n = 0 alors retour ""
  etiquette_joueur(j)
  annoncer "⭐ {j.nom} passe niveau {j.niveau} !"
  retour " — ⭐ NIVEAU {j.niveau} !"
fin

// ============================== les combats ==============================
// m = [bot, type, PV, case d'origine]
fonction trouver_monstre(bot)
  pour chaque m dans monstres
    si m[1] = bot alors retour m
  fin
  retour rien
fin

fonction ouvrir_combat(j, m)
  local t = m[2]
  barre m[1], m[3], t[3], t[1]
  barre j, j.pv_rpg, j.pv_max, j.nom
  menu j, "combat", "⚔ {t[1]} ({m[3]}/{t[3]} PV) · toi {j.pv_rpg}/{j.pv_max} PV", ["⚔ Attaquer", "🧪 Potion ({j.potions})", "🏃 Fuir"]
fin

// un tour de combat ; renvoie "continue", "gagne", "perdu" ou "fui"
fonction tour_combat(j, m, action)
  local t = m[2]
  si action = 3 alors retour "fui"
  si action = 2 alors
    si j.potions <= 0 alors
      dire j, "Plus de potions !"
    sinon
      j.potions -= 1
      j.pv_rpg = min(j.pv_max, j.pv_rpg + 15)
      dire j, "🧪 +15 PV ({j.pv_rpg}/{j.pv_max})"
    fin
  sinon
    local d = degats(j.atk, t[5])
    m[3] -= d
    dire j, "⚔ Tu infliges {d} dégâts au {t[1]}."
    si m[3] <= 0 alors retour "gagne"
  fin
  local r = degats(t[4], j.def)
  j.pv_rpg -= r
  dire j, "💢 Le {t[1]} t'inflige {r} dégâts."
  si j.pv_rpg <= 0 alors retour "perdu"
  retour "continue"
fin

fonction victoire_combat(j, m)
  local t = m[2]
  j.combat = rien
  j.or += t[7]
  local msg = "🏆 {t[1]} vaincu ! +{t[6]} XP, +{t[7]} or"
  si j.q_chasse = "en_cours" et t != ROI alors j.chasse += 1
  si t = ROI et j.q_roi = "en_cours" alors
    j.q_roi = "vaincu"
    msg = msg + " — retourne voir le maire !"
  fin
  msg = msg + texte_niveau(j, gagner_xp(j, t[6]))
  dire j, msg
  barre j, rien
  retirer(monstres, m)
  supprimer m[1]
  si t = ROI alors
    roi = rien
    ajouter(morts, [ROI, maintenant() + 60])
  sinon
    ajouter(morts, [t, maintenant() + RESPAWN])
  fin
fin

fonction defaite(j, m)
  j.combat = rien
  m[5] = rien
  j.pv_rpg = j.pv_max
  local perte = plancher(j.or / 2)
  j.or -= perte
  barre j, rien
  barre m[1], rien
  dire j, "💫 Tu t'évanouis… Tu te réveilles au temple (-{perte} or)."
  tp j, TEMPLE
fin

// ============================== le monde ==============================
fonction creer_monstre(t, c)
  local b = creer_bot(t[1], t[2], c)
  etiquette b, t[1], "#ff8a8a"
  ajouter(monstres, [b, t, t[3], c, rien])
  retour b
fin

fonction case_foret_libre()
  retour case(hasard(FX1, FX2), hasard(FY1, FY2))
fin

fonction preparer_monde()
  pour chaque z dans bots()
    supprimer z
  fin
  pnj_bots = []
  dalles_pnj = []
  pour chaque p dans PNJ
    local b = creer_bot(p[1], p[2], p[3])
    etiquette b, p[1], "#9dff9d"
    ajouter(pnj_bots, b)
    local d = poser("bb_patch1", p[4])
    etat d, C_DIALOGUE
    etiquette d, "💬", "#ffffff"
    ajouter(dalles_pnj, d)
  fin
  monstres = []
  morts = []
  pour k de 1 a NB_MONSTRES
    local t = GOBELIN
    si k % 2 = 0 alors t = LOUP
    creer_monstre(t, case_foret_libre())
  fin
  roi = creer_monstre(ROI, case(28, 3))
  champignons = []
  repeter NB_CHAMPIGNONS fois
    poser_champignon()
  fin
fin

fonction poser_champignon()
  local d = poser("bb_patch1", case_foret_libre())
  si d = rien alors retour rien
  etat d, C_CHAMPI
  etiquette d, "🍄", "#ffffff"
  ajouter(champignons, d)
fin

// les monstres se promènent ; les morts reviennent ; les combats commencent quand on s'approche
fonction tour_monde()
  pour chaque m dans monstres
    si m[5] = rien et m[2] != ROI et hasard(1, 4) = 1 alors
      local c = m[1].case
      si c != rien alors
        local dx = hasard(-2, 2)
        local dy = hasard(-2, 2)
        local nx = max(FX1, min(FX2, c.x + dx))
        local ny = max(FY1, min(FY2, c.y + dy))
        marcher m[1], case(nx, ny)
      fin
    fin
  fin
  local reste = []
  pour chaque r dans morts
    si maintenant() >= r[2] alors
      si r[1] = ROI alors
        roi = creer_monstre(ROI, case(28, 3))
      sinon
        creer_monstre(r[1], case_foret_libre())
      fin
    sinon
      ajouter(reste, r)
    fin
  fin
  morts = reste
  pour chaque j dans joueurs
    preparer_joueur(j)
    // pas de grotte avant le niveau requis
    si j.niveau < NIVEAU_GROTTE et j.case != rien et sur(j, GROTTE) alors
      tp j, SORTIE_GROTTE
      dire j, "🕳 Une force mystérieuse te repousse… (niveau {NIVEAU_GROTTE} requis)"
    fin
    si j.combat = rien alors
      pour chaque m dans monstres
        si j.combat = rien et m[5] = rien et distance(j, m[1]) != rien et distance(j, m[1]) <= 1 alors
          si m[2] = ROI et j.q_roi != "en_cours" alors
            dire j, "👑 Le Roi gobelin t'ignore… (parle d'abord au maire)"
          sinon
            m[5] = j
            j.combat = m
            ouvrir_combat(j, m)
          fin
        fin
      fin
    sinon
      // trop loin : le combat s'arrête
      local m = j.combat
      si m pas dans monstres ou distance(j, m[1]) = rien ou distance(j, m[1]) > 3 alors
        j.combat = rien
        si m dans monstres alors m[5] = rien
        barre j, rien
      fin
    fin
  fin
fin

// ============================== événements ==============================
au demarrage
  preparer_monde()
  hud "🏰 LE VILLAGE D'ELDOR   ·   marche sur les dalles 💬 pour parler   ·   !aide"
  local tours = 0
  tant que vrai
    tour_monde()
    tours += 1
    // toutes les 10 secondes environ : la progression de chacun est sauvée
    si tours % 16 = 0 alors
      pour chaque j dans joueurs
        sauver_perso(j)
      fin
    fin
    attendre 0.6
  fin
fin

quand sort
  sauver_perso(moi)
fin

quand entre
  attendre 1
  preparer_joueur(moi)
  etiquette_joueur(moi)
  si moi.xp > 0 ou moi.niveau > 1 alors
    dire "🏰 Bon retour à Eldor, {moi.nom} ! Niveau {moi.niveau}, {moi.or} pièces. (!quetes pour tes quêtes)"
  sinon
    dire "🏰 Bienvenue à Eldor, {moi.nom} ! Va voir la Maire Odile (dalle 💬 au nord du village). !aide pour l'aide."
  fin
fin

quand marche sur dalles_pnj
  local n = position(dalles_pnj, furni)
  si n > 0 alors dialoguer(moi, n)
fin

quand marche sur champignons
  preparer_joueur(moi)
  si moi.q_champi != "en_cours" ou moi.champis >= 3 alors
    dire "🍄 Un champignon… la cuisinière en cherche peut-être."
    stop
  fin
  moi.champis += 1
  dire "🍄 Champignon ramassé ({moi.champis}/3)"
  retirer(champignons, furni)
  supprimer furni
  attendre 15
  poser_champignon()
fin

quand choisit "dialogue"
  local a = moi.actions[choix]
  si a = rien alors stop
  local msg = agir(moi, a)
  si msg != "" alors dire msg
fin

quand choisit "combat"
  local m = moi.combat
  si m = rien ou m pas dans monstres alors stop
  local r = tour_combat(moi, m, choix)
  barre m[1], max(0, m[3]), m[2][3], m[2][1]
  barre moi, max(0, moi.pv_rpg), moi.pv_max, moi.nom
  si r = "gagne" alors
    victoire_combat(moi, m)
  sinon si r = "perdu" alors
    defaite(moi, m)
  sinon si r = "fui" alors
    moi.combat = rien
    m[5] = rien
    barre moi, rien
    dire "🏃 Tu prends la fuite !"
  sinon
    ouvrir_combat(moi, m)
  fin
fin

quand dit
  local m = minuscules(message)
  preparer_joueur(moi)
  si m = "!aide" alors
    dire "🏰 Marche sur les dalles 💬 pour parler aux habitants. Approche-toi d'un monstre pour le combattre. !stats · !quetes · !sac · !recommencer"
  sinon si m = "!stats" alors
    dire "⭐ Niveau {moi.niveau} · XP {moi.xp}/{xp_pour(moi.niveau)} · ❤ {moi.pv_rpg}/{moi.pv_max} · ⚔ {moi.atk} · 🛡 {moi.def} · 💰 {moi.or} or"
  sinon si m = "!sac" alors
    dire "🎒 {moi.potions} potion(s) · {moi.or} or · {moi.champis} champignon(s)"
  sinon si m = "!quetes" alors
    dire journal(moi)
  sinon si m = "!recommencer" alors
    effacer(moi, "perso")
    moi.niveau = rien
    preparer_joueur(moi)
    etiquette_joueur(moi)
    dire "🔄 Ta progression repart de zéro."
  fin
fin

fonction journal(j)
  local t = "📖 "
  si j.q_lettre = "en_cours" alors t = t + "📜 lettre au forgeron · "
  si j.q_champi = "en_cours" alors t = t + "🍄 champignons {j.champis}/3 · "
  si j.q_chasse = "en_cours" alors t = t + "🐺 chasse {j.chasse}/3 · "
  si j.q_roi = "en_cours" alors t = t + "👑 vaincre le Roi gobelin · "
  si j.q_roi = "vaincu" alors t = t + "👑 retourner voir le maire · "
  si t = "📖 " alors t = t + "aucune quête en cours : parle aux habitants !"
  retour t
fin

// ============================== tests ==============================
test "un nouveau joueur"
  moi.niveau = rien
  preparer_joueur(moi)
  verifier moi.niveau = 1 et moi.pv_rpg = 25 et moi.or = 15, "niveau 1, 25 PV, 15 or"
fin

test "l'expérience et les niveaux"
  moi.niveau = rien
  preparer_joueur(moi)
  verifier gagner_xp(moi, 10) = 0 et moi.xp = 10, "10 XP : pas encore niveau 2"
  verifier gagner_xp(moi, 15) = 1 et moi.niveau = 2 et moi.xp = 5, "25 XP : niveau 2, il reste 5 XP"
  verifier moi.pv_rpg = moi.pv_max et moi.atk = 5, "monter de niveau soigne et renforce"
  verifier gagner_xp(moi, 100) = 2 et moi.niveau = 4, "100 XP d'un coup : deux niveaux"
fin

test "la quête de la lettre"
  moi.niveau = rien
  preparer_joueur(moi)
  agir(moi, "lettre_prendre")
  verifier moi.q_lettre = "en_cours", "lettre prise"
  agir(moi, "lettre_rendre")
  verifier moi.q_lettre = "fini" et moi.or = 35, "lettre rendue : +20 or"
  agir(moi, "lettre_rendre")
  verifier moi.or = 35, "on ne peut pas la rendre deux fois"
fin

test "la quête des champignons et la boutique"
  moi.niveau = rien
  preparer_joueur(moi)
  agir(moi, "champi_prendre")
  agir(moi, "champi_rendre")
  verifier moi.q_champi = "en_cours", "sans les 3 champignons, rien ne se passe"
  moi.champis = 3
  agir(moi, "champi_rendre")
  verifier moi.q_champi = "fini" et moi.potions = 3, "3 champignons : +2 potions"
  moi.or = 45
  local atk = moi.atk
  agir(moi, "acheter_epee")
  verifier moi.atk = atk + 2 et moi.or = 5, "épée achetée"
  verifier agir(moi, "acheter_armure") = "Pas assez d'or (5/50).", "trop cher"
fin

test "un combat"
  moi.niveau = rien
  preparer_joueur(moi)
  local m = [rien, GOBELIN, 10, case(20, 10), moi]
  monstres = [m]
  local tours = 0
  local r = "continue"
  tant que r = "continue" et tours < 50
    r = tour_combat(moi, m, 1)
    tours += 1
  fin
  verifier r = "gagne" ou r = "perdu", "le combat se termine ({r} en {tours} tours)"
  local pv = moi.pv_rpg
  moi.potions = 1
  moi.pv_rpg = 5
  m[3] = 10
  tour_combat(moi, m, 2)
  verifier moi.potions = 0, "la potion est bue"
  verifier tour_combat(moi, m, 3) = "fui", "on peut fuir"
  verifier degats(10, 20) = 1, "toujours au moins 1 dégât"
fin

test "la chasse compte les victoires"
  moi.niveau = rien
  preparer_joueur(moi)
  agir(moi, "chasse_prendre")
  monstres = []
  morts = []
  repeter 3 fois
    local m = [rien, LOUP, 0, case(20, 10), moi]
    ajouter(monstres, m)
    victoire_combat(moi, m)
  fin
  verifier moi.chasse = 3, "3 monstres comptés"
  agir(moi, "chasse_rendre")
  verifier moi.q_chasse = "fini", "quête de chasse terminée"
fin

test "la progression est sauvée et relue"
  moi.niveau = rien
  preparer_joueur(moi)
  gagner_xp(moi, 25)
  moi.or = 77
  moi.q_lettre = "fini"
  sauver_perso(moi)
  moi.niveau = rien
  moi.or = 0
  preparer_joueur(moi)
  verifier moi.niveau = 2 et moi.or = 77 et moi.q_lettre = "fini", "relue depuis la sauvegarde"
  effacer(moi, "perso")
  moi.niveau = rien
  preparer_joueur(moi)
  verifier moi.niveau = 1 et moi.or = 15, "!recommencer : repart de zéro"
fin
