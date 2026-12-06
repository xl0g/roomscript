// ============================== LE SALON DOOM (RoomScript 0.4.3) ==============================
// La télé de la room fait tourner le vrai DOOM (le moteur Chocolate Doom, avec les niveaux libres de Freedoom).
// Assieds-toi sur un canapé : c'est toi qui joues, sur l'écran de la télé, et toute la room regarde ta partie.
//
//   Pose un « grand écran MTV » (ads_mtv_bigtv) au mur, ou une autre télé de la liste TELES, et des sièges.
//   Assis :  ⬆ ⬇ avancer / reculer   ⬅ ➡ tourner   Espace tirer   Maj ouvrir les portes (et rejouer après la mort)
//            1 à 7 changer d'arme   Échap se lever  (ou !lever)
//   Personne ne joue : la télé passe les démos du jeu.
//
// Le jeu est hébergé par le serveur web de l'hôtel, à l’adresse /client/roomscript-doom/ (voir res/doom/README.md).
// Si l'image ne tombe pas pile sur l'écran de ta télé, règle les marges (en part de la taille du furni) dans REGLAGE.

TELES = ["ads_mtv_bigtv", "ads_mtv_bigtv2", "ads_mtv_tv", "ads_mtv_tv2"]
REGLAGE = {haut: 0.12, bas: 0.12, gauche: 0.08, droite: 0.08}
PARTIE = {carte: "E1M1", niveau: 3}       // niveau : 1 (facile) à 5 (cauchemar)
PAUSE = 4                                 // secondes avant de pouvoir reprendre la manette

tele = rien
pilote = rien
debut = 0
repos = {}                                // id du joueur → l'heure où il peut rejouer

// ============================== la télé ==============================
fonction chercher_tele()
  pour chaque nom dans TELES
    local l = furnis(nom)
    si longueur(l) > 0 alors retour l[1]
  fin
  retour rien
fin

fonction hud_attente()
  hud "📺 SALON DOOM   ·   assieds-toi sur un canapé pour jouer sur la télé"
fin

fonction brancher_tele()
  local t = chercher_tele()
  si t = tele alors retour rien
  si pilote != rien alors arreter(pilote)
  tele = t
  si tele = rien alors
    ecran3d rien
    hud "📺 SALON DOOM   ·   pose un grand écran MTV au mur pour allumer la télé"
  sinon
    ecran3d tele, REGLAGE
    doom vrai
    hud_attente()
  fin
fin

// ============================== une partie ==============================
fonction jouer(j)
  pilote = j
  debut = maintenant()
  marcher_au_clic j, faux
  doom j, PARTIE
  annoncer "📺 {j.nom} prend la manette de DOOM ! Regardez la télé…"
  dire j, "🎮 ⬆⬇⬅➡ bouger · Espace tirer · Maj ouvrir · 1-7 armes · Échap pour te lever."
fin

fonction arreter(j)
  si j = rien alors retour rien
  si pilote = j alors
    pilote = rien
    si tele != rien alors doom vrai
    hud_attente()
  fin
  marcher_au_clic j, vrai
  repos[j.id] = maintenant() + PAUSE
fin

// quelqu'un d'assis, qui n'est pas au repos
fonction candidat()
  pour chaque j dans joueurs
    local r = repos[j.id]
    si j.assis et (r = rien ou maintenant() >= r) alors retour j
  fin
  retour rien
fin

// ============================== événements ==============================
au demarrage
  hud "📺 SALON DOOM"
  brancher_tele()
  local n = 0
  tant que vrai
    n += 1
    si n % 5 = 0 alors brancher_tele()          // la télé a été posée, enlevée ou changée
    si pilote != rien alors
      si non pilote.present ou non pilote.en3d alors
        arreter(pilote)
      sinon
        hud "📺 {pilote.nom} joue à DOOM   ·   ⏱ {plancher((maintenant() - debut) / 60)} min   ·   Échap pour se lever"
      fin
    sinon si tele != rien alors
      local j = candidat()
      si j != rien alors jouer(j)
    fin
    attendre 0.4
  fin
fin

quand quitte vue3d
  si moi = pilote alors
    arreter(moi)
    dire "Tu te lèves du canapé. Rassieds-toi pour rejouer !"
  fin
fin

quand sort
  si moi = pilote alors arreter(moi)
  repos[moi.id] = rien
fin

quand dit
  si minuscules(message) = "!lever" et moi = pilote alors
    arreter(moi)
    dire "Tu te lèves du canapé."
  fin
fin

quand entre
  attendre 1
  si tele != rien alors dire "📺 Le Salon DOOM : assieds-toi sur un canapé pour jouer à DOOM sur la télé !"
fin

// ============================== tests ==============================
test "pas de télé : on attend"
  brancher_tele()
  verifier tele = rien et candidat() = rien, "pas de télé, personne d'assis"
fin

test "une partie"
  jouer(moi)
  verifier pilote = moi, "il a la manette"
  arreter(moi)
  verifier pilote = rien et repos[moi.id] != rien, "il se lève, une petite pause"
fin
