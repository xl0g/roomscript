// ============================== BATAILLE DE BOMBES ==============================
// Jusqu'à 4 combattants dans une arène de 13 x 11 : les joueurs avec leur vrai avatar, complétés par des bots IA.
// Pose des bombes (Espace), casse les caisses, ramasse les bonus, et sois le dernier debout !
// Map : maps/bombes.txt (les piliers sont des trous dans le plan : personne ne peut passer).
//
// Dans le chat :
//   !bombe   → s'inscrire (ou marcher sur la dalle « ▶ Bombes » du hall)      !quitter → se désinscrire
//   !start   → lancer la partie (organisateurs, voir ADMINS) ; les places libres sont prises par des bots
//   !reset   → arrêter la partie (organisateurs)
// En jeu : clique pour te déplacer (comme d'habitude), Espace pour poser une bombe.
//
// Chaque combattant a 3 ❤ (barre de vie au-dessus de la tête) : une flamme en enlève un.
// Bombe : explose au bout de 3 s, en croix. Les flammes s'arrêtent sur les piliers, cassent la première caisse
// et font exploser les autres bombes. Bonus dans les caisses : 🔥 portée +1 · 💣 une bombe de plus · ❤ une vie.
// Les bots calculent où les bombes vont exploser, fuient vers une case sûre et ne posent une bombe que s'ils
// peuvent s'en échapper.

// ---------- Réglages ----------
ADMINS = ["DarkZone"]           // qui peut faire !start et !reset ; [] = tout le monde
AX = 12                         // coin de l'arène dans la room
AY = 2
L = 13                          // largeur de l'arène (en cases)
H = 11                          // hauteur
HALL = zone(2, 3, 8, 11)        // où vont les éliminés et les spectateurs
PLACE_JOUER = case(5, 5)
CAISSE = "army_c15_crate"       // le furni des caisses (bloquant) : change-le si ton hôtel ne l'a pas
FURNI_BOMBE = "irinc_shadow_bb1_bomb"   // le furni qui montre une bombe : le script le pose lui-même (s'il en a le
                                        // droit), sinon il déplace ceux qui sont déjà dans la room, sinon un 💣
TAUX_CAISSES = 0.6              // proportion de cases libres couvertes de caisses
TAUX_BONUS = 0.35               // chance qu'une caisse cache un bonus
MECHE = 3                       // secondes avant l'explosion
PV_MAX = 3                      // les cœurs de chaque combattant (une flamme en enlève un)
PV_PLAFOND = 5                  // les bonus ❤ montent jusque-là
INVULNERABLE = 1.2              // secondes d'invulnérabilité après une blessure
DUREE_FLAMMES = 0.6
NB_COMBATTANTS = 4              // les places libres sont complétées par des bots
TOUR_BOTS = 0.45

NOMS_BOTS = ["Boumbot", "Kaboum", "Mèche"]
LOOKS_BOTS = ["hd-180-1.ch-215-1408.lg-275-110.sh-290-110.hr-115-1045",
              "hd-180-1361.ch-215-110.lg-275-1408.sh-290-110.hr-115-110",
              "hd-180-1.ch-215-1218.lg-275-110.sh-290-1408.hr-115-1407"]

// ---------- Couleurs (dalles Banzai) ----------
C_SOL = 1
C_BOMBE = 0
C_FLAMME = 14
C_COEUR_FLAMME = 13
C_BONUS = [8, 10, 4]            // portée, bombe, vie
ICONES_BONUS = ["🔥", "💣", "❤"]
NOMS_BONUS = ["portée +1", "une bombe de plus", "une vie de plus"]

// ---------- État ----------
phase = "lobby"
inscrits = []
combattants = []                // joueurs et bots
sol = []                        // la dalle de chaque case (rien sur les piliers)
sol_vu = []
caisses = []                    // le furni caisse de chaque case (ou rien)
bombes = []                     // [case, heure d'explosion, poseur, portée, furni bombe affiché]
reserve_bombes = []             // [furni bombe de la room, sa case d'origine]
flammes = []                    // [case, heure de fin, coeur ?]
bonus = []                      // [case, genre 1-3]
t_jouer = rien
prochain_bots = 0
furnis_bombe = 0                // combien de furnis bombe le script a le droit de poser en même temps (mesuré au lancement)
bombes_posees = []              // les furnis bombe posés par le script en ce moment
essai = []                      // les furnis de l'essai du lancement

// ============================== la grille (testée plus bas) ==============================
fonction idx(gx, gy)
  retour gy * L + gx + 1
fin

fonction gx_de(i)
  retour (i - 1) % L
fin

fonction gy_de(i)
  retour plancher((i - 1) / L)
fin

fonction est_pilier(gx, gy)
  retour gx % 2 = 1 et gy % 2 = 1
fin

fonction dans_arene(gx, gy)
  retour gx >= 0 et gx < L et gy >= 0 et gy < H
fin

// la case de la grille où se trouve un combattant (0 s'il est hors de l'arène)
fonction case_de(c)
  si c.x = rien alors retour 0
  local gx = c.x - AX
  local gy = c.y - AY
  si non dans_arene(gx, gy) alors retour 0
  retour idx(gx, gy)
fin

fonction case_room(i)
  retour case(AX + gx_de(i), AY + gy_de(i))
fin

fonction coins()
  retour [idx(0, 0), idx(L - 1, H - 1), idx(L - 1, 0), idx(0, H - 1)]
fin

// les cases gardées libres autour des coins (pour que chacun puisse poser sa première bombe et fuir)
fonction zone_depart(i)
  local gx = gx_de(i)
  local gy = gy_de(i)
  retour (gx <= 1 ou gx >= L - 2) et (gy <= 1 ou gy >= H - 2)
fin

fonction bombe_en(i)
  pour chaque b dans bombes
    si b[1] = i alors retour b
  fin
  retour rien
fin

// une case où l'on peut marcher (pas de pilier, pas de caisse, pas de bombe)
fonction libre(i)
  si i < 1 ou i > L * H alors retour faux
  si est_pilier(gx_de(i), gy_de(i)) alors retour faux
  si caisses[i] != rien alors retour faux
  retour bombe_en(i) = rien
fin

// les cases touchées par une bombe en i de portée p : [cases en flammes, caisses touchées]
fonction souffle(i, p)
  local feu = [i]
  local touchees = []
  pour chaque d dans [[1, 0], [-1, 0], [0, 1], [0, -1]]
    local gx = gx_de(i)
    local gy = gy_de(i)
    pour k de 1 a p
      gx += d[1]
      gy += d[2]
      si non dans_arene(gx, gy) ou est_pilier(gx, gy) alors sortir
      local j = idx(gx, gy)
      si caisses[j] != rien alors
        ajouter(touchees, j)
        sortir
      fin
      ajouter(feu, j)
    fin
  fin
  retour [feu, touchees]
fin

// toutes les cases menacées par les bombes posées (y compris celles déclenchées en chaîne)
fonction cases_en_danger()
  local danger = []
  pour chaque b dans bombes
    pour chaque j dans souffle(b[1], b[4])[1]
      si j pas dans danger alors ajouter(danger, j)
    fin
  fin
  pour chaque f dans flammes
    si f[1] pas dans danger alors ajouter(danger, f[1])
  fin
  retour danger
fin

// le premier pas vers la case la plus proche qui vérifie « but » (« sure », « caisse », ou un numéro de case) ;
// renvoie [premier pas, case d'arrivée] ou rien ; « evite » : les cases à ne pas traverser
fonction chemin(depart, but, evite)
  local vus = [depart]
  local file = [[depart, 0]]
  tant que longueur(file) > 0
    local e = defiler(file)
    local i = e[1]
    local ok = faux
    si but = "sure" alors ok = i pas dans evite
    si but = "caisse" alors ok = pres_caisse(i) et i pas dans evite
    si but != "sure" et but != "caisse" alors ok = i = but
    si ok et (i != depart ou but = "sure") alors
      local premier = e[2]
      si premier = 0 alors premier = i
      retour [premier, i]
    fin
    pour chaque d dans [[1, 0], [-1, 0], [0, 1], [0, -1]]
      local gx = gx_de(i) + d[1]
      local gy = gy_de(i) + d[2]
      si dans_arene(gx, gy) alors
        local j = idx(gx, gy)
        si j pas dans vus et libre(j) et (j pas dans evite ou but = "sure") alors
          ajouter(vus, j)
          local premier = e[2]
          si premier = 0 alors premier = j
          ajouter(file, [j, premier])
        fin
      fin
    fin
  fin
  retour rien
fin

fonction pres_caisse(i)
  pour chaque d dans [[1, 0], [-1, 0], [0, 1], [0, -1]]
    local gx = gx_de(i) + d[1]
    local gy = gy_de(i) + d[2]
    si dans_arene(gx, gy) et caisses[idx(gx, gy)] != rien alors retour vrai
  fin
  retour faux
fin

// poser une bombe en i serait-il survivable ? (une case sûre atteignable une fois la bombe posée)
fonction peut_fuir(i, portee)
  ajouter(bombes, [i, 0, rien, portee, rien])
  local danger = cases_en_danger()
  local r = chemin(i, "sure", danger)
  retirer(bombes, [i, 0, rien, portee, rien])
  retour r != rien et r[2] != i
fin

// ============================== l'arène ==============================
fonction preparer_grille()
  caisses = []
  repeter L * H fois
    ajouter(caisses, rien)
  fin
  bombes = []
  flammes = []
  bonus = []
fin

fonction construire()
  sol = []
  sol_vu = []
  pour i de 1 a L * H
    si est_pilier(gx_de(i), gy_de(i)) alors
      ajouter(sol, rien)
    sinon
      ajouter(sol, poser("bb_patch1", case_room(i)))
    fin
    ajouter(sol_vu, -1)
  fin
  t_jouer = poser("bb_patch1", PLACE_JOUER)
  etat t_jouer, C_FLAMME
  etiquette t_jouer, "▶ Bombes", "#ffb36b"
fin

fonction poser_caisses()
  pour i de 1 a L * H
    si caisses[i] != rien alors supprimer caisses[i]
  fin
  preparer_grille()
  pour i de 1 a L * H
    si non est_pilier(gx_de(i), gy_de(i)) et non zone_depart(i) et hasard(1, 100) <= TAUX_CAISSES * 100 alors
      caisses[i] = poser(CAISSE, case_room(i))
    fin
  fin
fin

fonction couleur_case(i)
  pour chaque f dans flammes
    si f[1] = i alors
      si f[3] alors retour C_COEUR_FLAMME
      retour C_FLAMME
    fin
  fin
  si bombe_en(i) != rien alors retour C_BOMBE
  pour chaque b dans bonus
    si b[1] = i alors retour C_BONUS[b[2]]
  fin
  retour C_SOL
fin

fonction dessiner()
  pour i de 1 a L * H
    si sol[i] != rien alors
      local c = couleur_case(i)
      si sol_vu[i] != c alors
        sol_vu[i] = c
        etat sol[i], c
      fin
    fin
  fin
  local t = maintenant()
  pour chaque b dans bombes
    si b[5] = rien alors b[5] = montrer_bombe(b[1], faux)
    local texte_meche = "💣{max(0, plancher(b[2] - t) + 1)}"
    si b[5] != rien alors
      etiquette b[5], texte_meche, "#ffb36b"
    sinon si sol[b[1]] != rien alors
      etiquette sol[b[1]], texte_meche, "#ffb36b"
    fin
  fin
fin

// ---------- les furnis bombe de la room : déplacés sur les bombes, rangés après ----------
fonction preparer_reserve()
  reserve_bombes = []
  pour chaque f dans furnis(FURNI_BOMBE)
    ajouter(reserve_bombes, [f, f.case])
  fin
fin

// pose un furni bombe libre sur la case i ; « tout_de_suite » : même si le poseur est encore dessus (sinon on
// attend que la case soit libre, pour ne pas réessayer à chaque instant) ; renvoie le furni ou rien
fonction montrer_bombe(i, tout_de_suite)
  si non tout_de_suite alors
    pour chaque c dans vivants()
      si case_de(c) = i alors retour rien
    fin
  fin
  // 1. le script pose son propre furni bombe (s'il en a le droit et qu'il en reste)
  si longueur(bombes_posees) < furnis_bombe alors
    local f = poser(FURNI_BOMBE, case_room(i))
    si f != rien alors
      ajouter(bombes_posees, f)
      si sol[i] != rien alors etiquette sol[i], rien
      retour f
    fin
  fin
  // 2. sinon, un furni bombe déjà posé dans la room est déplacé dessus
  si longueur(reserve_bombes) = 0 alors preparer_reserve()
  pour chaque r dans reserve_bombes
    local pris = faux
    pour chaque b dans bombes
      si b[5] = r[1] alors pris = vrai
    fin
    si non pris alors
      deplacer r[1], case_room(i)
      si r[1].case != case_room(i) alors retour rien      // refusé (un avatar sur la case) : on réessaiera
      si sol[i] != rien alors etiquette sol[i], rien
      retour r[1]
    fin
  fin
  retour rien
fin

// le furni d'une bombe qui a explosé : supprimé s'il a été posé par le script, sinon remis à sa place
fonction enlever_furni_bombe(f)
  si f = rien alors retour rien
  si f dans bombes_posees alors
    retirer(bombes_posees, f)
    supprimer f
  sinon
    ranger_bombe(f)
  fin
fin

fonction ranger_bombe(f)
  pour chaque r dans reserve_bombes
    si r[1] = f alors
      deplacer f, r[2]
      etiquette f, rien
    fin
  fin
fin

// ============================== bombes, flammes, bonus ==============================
fonction poser_bombe(c)
  si c.en_vie != vrai alors retour faux
  local i = case_de(c)
  si i = 0 ou bombe_en(i) != rien alors retour faux
  local posees = 0
  pour chaque b dans bombes
    si b[3] = c alors posees += 1
  fin
  si posees >= c.max_bombes alors retour faux
  // le furni bombe arrivera dès que le poseur aura quitté la case (l'hôtel refuse un furni sous un avatar) :
  // en attendant, le compte à rebours 💣 s'affiche au-dessus de la case (voir dessiner)
  ajouter(bombes, [i, maintenant() + MECHE, c, c.portee, rien])
  retour vrai
fin

// fait exploser la bombe b (et, en chaîne, celles que ses flammes touchent)
fonction exploser(b)
  si b pas dans bombes alors retour rien
  retirer(bombes, b)
  si sol[b[1]] != rien alors etiquette sol[b[1]], rien
  enlever_furni_bombe(b[5])
  local s = souffle(b[1], b[4])
  local fin_t = maintenant() + DUREE_FLAMMES
  pour chaque j dans s[1]
    ajouter(flammes, [j, fin_t, j = b[1]])
    // un bonus dans les flammes est détruit (et son icône avec)
    local garde = []
    pour chaque bo dans bonus
      si bo[1] != j alors
        ajouter(garde, bo)
      sinon si sol[j] != rien alors
        etiquette sol[j], rien
      fin
    fin
    bonus = garde
  fin
  pour chaque j dans s[2]
    si caisses[j] != rien alors
      supprimer caisses[j]
      caisses[j] = rien
      si hasard(1, 100) <= TAUX_BONUS * 100 alors
        local g = hasard(1, 3)
        ajouter(bonus, [j, g])
        si sol[j] != rien alors etiquette sol[j], ICONES_BONUS[g], "#ffffff"
      fin
    fin
  fin
  pour chaque j dans s[1]
    local autre = bombe_en(j)
    si autre != rien alors exploser(autre)
  fin
fin

fonction ramasser(c)
  local i = case_de(c)
  si i = 0 alors retour rien
  local garde = []
  pour chaque b dans bonus
    si b[1] = i alors
      si b[2] = 1 alors c.portee += 1
      si b[2] = 2 alors c.max_bombes += 1
      si b[2] = 3 alors
        c.pv_jeu = min(PV_PLAFOND, c.pv_jeu + 1)
        barre c, c.pv_jeu, PV_MAX, "{c.nom}"
      fin
      si sol[i] != rien alors etiquette sol[i], rien
      si c.est_bot != vrai alors dire c, "{ICONES_BONUS[b[2]]} {NOMS_BONUS[b[2]]} !"
    sinon
      ajouter(garde, b)
    fin
  fin
  bonus = garde
fin

fonction dans_flammes(c)
  local i = case_de(c)
  si i = 0 alors retour faux
  pour chaque f dans flammes
    si f[1] = i alors retour vrai
  fin
  retour faux
fin

// une flamme touche c : un cœur de moins (une seule fois par explosion grâce à l'invulnérabilité)
fonction blesser(c)
  si maintenant() < c.invuln alors retour rien
  c.pv_jeu -= 1
  c.invuln = maintenant() + INVULNERABLE
  si c.pv_jeu <= 0 alors
    eliminer(c)
  sinon
    barre c, c.pv_jeu, PV_MAX, "{c.nom}"
    si c.est_bot != vrai alors dire c, "💥 Aïe ! Il te reste {c.pv_jeu} ❤"
  fin
fin

fonction eliminer(c)
  barre c, rien
  c.en_vie = faux
  annoncer "💥 {c.nom} est éliminé !"
  etiquette c, rien
  si c.est_bot = vrai alors
    supprimer c
  sinon
    tp c, HALL
  fin
fin

fonction vivants()
  local out = []
  pour chaque c dans combattants
    si c.en_vie = vrai alors ajouter(out, c)
  fin
  retour out
fin

// ============================== les bots ==============================
fonction tour_bot(b)
  local i = case_de(b)
  si i = 0 alors retour rien
  local danger = cases_en_danger()
  // 1. en danger : fuir vers la case sûre la plus proche
  si i dans danger alors
    local r = chemin(i, "sure", danger)
    si r != rien alors marcher b, case_room(r[1])
    retour rien
  fin
  // 2. une caisse à côté ou un adversaire dans la ligne de feu : poser une bombe si on peut fuir
  local cible_proche = faux
  pour chaque c dans vivants()
    si c != b et case_de(c) != 0 et case_de(c) dans souffle(i, b.portee)[1] alors cible_proche = vrai
  fin
  si (pres_caisse(i) ou cible_proche) et peut_fuir(i, b.portee) alors
    si poser_bombe(b) alors
      local r = chemin(i, "sure", cases_en_danger())
      si r != rien alors marcher b, case_room(r[1])
      retour rien
    fin
  fin
  // 3. sinon : aller vers un adversaire ou une caisse, sans passer dans le danger
  local but = "caisse"
  local proie = rien
  pour chaque c dans vivants()
    si c != b et case_de(c) != 0 et (proie = rien ou distance(b, c) < distance(b, proie)) alors proie = c
  fin
  si proie != rien et (distance(b, proie) <= 4 ou non reste_caisses()) alors but = case_de(proie)
  local r = chemin(i, but, danger)
  si r != rien et r[1] pas dans danger alors marcher b, case_room(r[1])
fin

fonction reste_caisses()
  pour chaque c dans caisses
    si c != rien alors retour vrai
  fin
  retour faux
fin

// ============================== le lobby et la partie ==============================
fonction est_admin(j)
  si longueur(ADMINS) = 0 alors retour vrai
  retour j.nom dans ADMINS
fin

fonction hud_lobby()
  hud "💣 BATAILLE DE BOMBES   ·   !bombe pour jouer   ·   {longueur(inscrits)} inscrit(s)   ·   !start (les places libres sont prises par des bots)"
fin

fonction inscrire(j)
  si phase != "lobby" alors
    dire j, "Une partie est en cours, attends la suivante."
    retour rien
  fin
  si j dans inscrits alors retour rien
  si longueur(inscrits) >= NB_COMBATTANTS alors
    dire j, "La partie est pleine ({NB_COMBATTANTS} joueurs)."
    retour rien
  fin
  ajouter(inscrits, j)
  annoncer "💣 {j.nom} rejoint la bataille ({longueur(inscrits)}/{NB_COMBATTANTS})."
  hud_lobby()
fin

fonction preparer_combattant(c, est_bot)
  c.en_vie = vrai
  c.portee = 2
  c.max_bombes = 1
  c.pv_jeu = PV_MAX
  c.invuln = 0
  c.est_bot = est_bot
  barre c, PV_MAX, PV_MAX, "{c.nom}"
fin

fonction lancer(j)
  si phase != "lobby" alors retour rien
  local presents = []
  pour chaque p dans inscrits
    si p.present alors ajouter(presents, p)
  fin
  inscrits = presents
  si longueur(inscrits) = 0 alors
    annoncer "Personne n'est inscrit (!bombe)."
    retour rien
  fin
  phase = "jeu"
  preparer_reserve()
  poser_caisses()
  combattants = []
  local depart = coins()
  pour k de 1 a longueur(inscrits)
    local p = inscrits[k]
    preparer_combattant(p, faux)
    tp p, case_room(depart[k])
    ajouter(combattants, p)
  fin
  local n = longueur(inscrits)
  tant que n < NB_COMBATTANTS
    n += 1
    local b = creer_bot(NOMS_BOTS[n - longueur(inscrits)], LOOKS_BOTS[n - longueur(inscrits)], case_room(depart[n]))
    preparer_combattant(b, vrai)
    ajouter(combattants, b)
  fin
  dessiner()
  annoncer "💣 Que la bataille commence ! Espace pour poser une bombe. Dernier debout gagne."
  attendre 2
  prochain_bots = maintenant()
  boucle()
fin

fonction boucle()
  tant que phase = "jeu"
    local t = maintenant()
    // les bombes dont la mèche est finie
    pour chaque b dans bombes
      si b[2] <= t alors exploser(b)
    fin
    // les flammes éteintes
    local garde = []
    pour chaque f dans flammes
      si f[2] > t alors ajouter(garde, f)
    fin
    flammes = garde
    // les combattants
    pour chaque c dans vivants()
      si c.est_bot != vrai et non c.present alors
        c.en_vie = faux
        annoncer "{c.nom} a quitté l'arène."
      sinon
        si dans_flammes(c) alors blesser(c)
        si c.en_vie = vrai alors ramasser(c)
      fin
    fin
    si t >= prochain_bots alors
      pour chaque c dans vivants()
        si c.est_bot = vrai alors tour_bot(c)
      fin
      prochain_bots = t + TOUR_BOTS
    fin
    dessiner()
    afficher_hud()
    local v = vivants()
    si longueur(v) <= 1 alors
      fin_partie(v)
      retour rien
    fin
    attendre 0.1
  fin
fin

fonction afficher_hud()
  local t = ""
  pour chaque c dans combattants
    si t != "" alors t = t + "   "
    si c.en_vie = vrai alors
      t = t + "{c.nom} ❤{c.pv_jeu} 🔥{c.portee} 💣{c.max_bombes}"
    sinon
      t = t + "💀 {c.nom}"
    fin
  fin
  hud "💣 " + t
fin

fonction fin_partie(v)
  phase = "fini"
  si longueur(v) = 1 alors
    local g = v[1]
    annoncer "🏆 {g.nom} est le dernier debout : VICTOIRE !"
    si g.est_bot != vrai alors g.victoires += 1
    hud "💣 🏆 {g.nom} gagne la bataille !   ·   !bombe pour la prochaine"
  sinon
    annoncer "💥 Tout le monde a sauté en même temps : égalité !"
    hud "💣 Égalité !   ·   !bombe pour la prochaine"
  fin
  attendre 5
  nettoyer()
fin

fonction nettoyer()
  pour chaque c dans combattants
    si c.est_bot = vrai et c.en_vie = vrai alors supprimer c
    si c.est_bot != vrai alors
      etiquette c, rien
      barre c, rien
      si c.present et case_de(c) != 0 alors tp c, HALL
    fin
  fin
  pour chaque z dans bots()
    supprimer z
  fin
  pour chaque b dans bombes
    enlever_furni_bombe(b[5])
  fin
  pour chaque f dans bombes_posees
    supprimer f
  fin
  bombes_posees = []
  pour i de 1 a L * H
    si caisses[i] != rien alors supprimer caisses[i]
    si sol[i] != rien alors etiquette sol[i], rien
  fin
  bonus = []
  preparer_grille()
  combattants = []
  inscrits = []
  phase = "lobby"
  dessiner()
  hud_lobby()
fin

// ============================== événements ==============================
au demarrage
  preparer_grille()
  preparer_reserve()
  construire()
  dessiner()
  hud_lobby()
fin

// au lancement : combien de furnis bombe le script peut-il poser à la fois sur les dalles de l'arène ?
// (si l'hôtel refuse, la vérification s'arrête sur une erreur dans la console : c'est normal, le jeu utilisera
// alors les furnis bombe déjà posés dans la room, ou un 💣 au-dessus de la case)
au demarrage
  attendre 1
  log "essai du furni bombe « {FURNI_BOMBE} » : une erreur juste après veut seulement dire qu'il ne peut pas être posé"
  pour k de 0 a 5
    local f = poser(FURNI_BOMBE, case_room(idx(2 * k + 1, 2)))
    si f = rien alors sortir
    ajouter(essai, f)
    furnis_bombe = k + 1
  fin
  log "furni bombe : {furnis_bombe} à la fois"
fin

// et on range ce qu'a posé l'essai (même s'il s'est arrêté sur une erreur)
au demarrage
  attendre 3
  pour chaque f dans essai
    supprimer f
  fin
  essai = []
fin

quand entre
  attendre 0.5
  dire "💣 Bataille de bombes ! Tape !bombe (ou marche sur « ▶ Bombes ») pour t'inscrire."
fin

quand marche sur t_jouer
  inscrire(moi)
fin

quand touche "espace"
  si phase = "jeu" et moi dans combattants alors poser_bombe(moi)
fin

quand dit
  local m = minuscules(message)
  si m = "!bombe" alors
    inscrire(moi)
  sinon si m = "!quitter" alors
    si phase = "lobby" et moi dans inscrits alors
      retirer(inscrits, moi)
      hud_lobby()
    fin
  sinon si m = "!start" alors
    si non est_admin(moi) alors
      dire "Seuls les organisateurs peuvent lancer la partie."
      stop
    fin
    lancer(moi)
  sinon si m = "!reset" alors
    si non est_admin(moi) alors stop
    annoncer "Partie arrêtée par {moi.nom}."
    nettoyer()
  fin
fin

// ============================== tests ==============================
test "la grille et les piliers"
  preparer_grille()
  verifier est_pilier(1, 1) et non est_pilier(0, 1) et non est_pilier(2, 2), "piliers aux cases impaires"
  verifier gx_de(idx(5, 7)) = 5 et gy_de(idx(5, 7)) = 7, "aller-retour case ↔ numéro"
  verifier libre(idx(0, 0)) et non libre(idx(1, 1)), "libre / pilier"
fin

test "le souffle d'une bombe"
  preparer_grille()
  local s = souffle(idx(0, 0), 2)
  verifier longueur(s[1]) = 5, "dans le coin : la case + 2 à droite + 2 en bas"
  local s2 = souffle(idx(0, 1), 3)
  verifier idx(1, 1) pas dans s2[1], "les piliers arrêtent les flammes"
  caisses[idx(2, 0)] = "caisse"
  local s3 = souffle(idx(0, 0), 3)
  verifier idx(2, 0) dans s3[2] et idx(3, 0) pas dans s3[1], "une caisse arrête les flammes et est touchée"
fin

test "les explosions en chaîne"
  preparer_grille()
  sol = []
  repeter L * H fois
    ajouter(sol, rien)
  fin
  bombes = [[idx(0, 0), 0, rien, 2, rien], [idx(2, 0), 99999999999, rien, 2, rien]]
  exploser(bombes[1])
  verifier longueur(bombes) = 0, "la deuxième bombe, dans les flammes, explose aussi"
  local en_feu = []
  pour chaque f dans flammes
    ajouter(en_feu, f[1])
  fin
  verifier idx(4, 0) dans en_feu, "ses flammes vont jusqu'à 2 cases plus loin"
fin

test "le danger et la fuite"
  preparer_grille()
  flammes = []
  bombes = [[idx(0, 0), 0, rien, 2, rien]]
  local danger = cases_en_danger()
  verifier idx(0, 0) dans danger et idx(2, 0) dans danger et idx(3, 0) pas dans danger, "la croix de la bombe est dangereuse"
  local r = chemin(idx(0, 0), "sure", danger)
  verifier r != rien et r[2] pas dans danger, "un chemin mène à une case sûre"
  bombes = []
  verifier peut_fuir(idx(0, 0), 2), "dans un coin dégagé, on peut poser et fuir"
  caisses[idx(1, 0)] = "caisse"
  caisses[idx(0, 1)] = "caisse"
  verifier non peut_fuir(idx(0, 0), 2), "coincé entre deux caisses : ne pas poser !"
fin

test "aller vers une caisse"
  preparer_grille()
  caisses[idx(4, 0)] = "caisse"
  local r = chemin(idx(0, 0), "caisse", [])
  verifier r != rien et r[2] = idx(3, 0), "le bot va se placer à côté de la caisse"
  verifier r[1] = idx(1, 0), "en commençant par la case d'à côté"
fin

test "la vie des combattants"
  preparer_combattant(moi, faux)
  verifier moi.pv_jeu = PV_MAX, "on commence avec {PV_MAX} cœurs"
  blesser(moi)
  blesser(moi)
  verifier moi.pv_jeu = PV_MAX - 1, "une même explosion ne blesse qu'une fois"
  moi.invuln = 0
  blesser(moi)
  verifier moi.pv_jeu = PV_MAX - 2, "une deuxième explosion, plus tard, enlève un autre cœur"
  moi.invuln = 0
  blesser(moi)
  verifier moi.en_vie = faux, "plus de cœurs : éliminé"
fin

test "un bonus détruit par une explosion perd son icône"
  preparer_grille()
  sol = []
  repeter L * H fois
    ajouter(sol, rien)
  fin
  bonus = [[idx(2, 0), 1]]
  bombes = [[idx(0, 0), 0, rien, 2, rien]]
  exploser(bombes[1])
  verifier longueur(bonus) = 0, "le bonus dans les flammes a disparu"
fin
