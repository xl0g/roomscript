// ===================== DÉFENSE ZOMBIE =====================
// Dalles :  ROUGE = sortie des zombies   ORANGE = devant la barrière (devient rouge quand un zombie y tape)
//           BLEUE = prendre l'arme       JAUNE = lancer la partie      VERTE = zone des joueurs
// Tags : #spawn #front #barriere #arme #start #zone_joueurs
// Tir : clique sur un zombie (il faut l'arme). Chaque zombie a 2 PV, la barrière 40.

PV_BARRIERE = 40
PV_ZOMBIE = 2
LOOK_ZOMBIE = "hd-180-1361.ch-215-1218.lg-275-110.sh-290-110.hr-115-1045"
CRIS = ["GRRRR...", "Braaains...", "*tape la barrière*", "Rhaaa !", "*grogne*"]

en_jeu = faux
vague = 0
tues = 0
pv_barriere = PV_BARRIERE
zombies = []
milieu = #barriere[6]          // la caisse qui porte la barre de vie de la barrière

au demarrage
  etat #front, 2
  barre milieu, pv_barriere, PV_BARRIERE, "Barrière"
  hud "DÉFENSE ZOMBIE · dalle bleue = arme · dalle jaune = jouer"
fin

quand entre
  dire "Bienvenue {moi.nom} ! Dalle BLEUE : prendre l'arme. Dalle JAUNE : lancer la partie."
  dire "Les zombies sortent des dalles ROUGES. Quand ils tapent la barrière, leur dalle ORANGE devient rouge."
fin

// ---------- l'arme ----------
quand marche sur #arme
  effet 101
  moi.arme = vrai
  dire "Arme équipée ! Clique sur un zombie pour lui tirer dessus (2 balles par zombie)."
fin

// ---------- les tirs ----------
quand clique zombies
  local z = cible
  si z pas dans zombies alors stop
  si non moi.arme alors
    dire "Il te faut une arme : va sur la dalle BLEUE !"
    stop
  fin
  z.pv -= 1
  barre z, z.pv, PV_ZOMBIE
  si z.pv <= 0 alors
    retirer(zombies, z)
    tues += 1
    moi.tues += 1
    supprimer z
    dire "Zombie éliminé ! ({moi.tues} pour toi)"
    afficher_hud()
  sinon
    parler z, "ARGH !"
  fin
fin

// ---------- la partie ----------
quand marche sur #start
  si en_jeu alors stop
  si non moi.arme alors
    dire "Prends d'abord l'arme sur la dalle BLEUE !"
    stop
  fin
  nettoyer()
  en_jeu = vrai
  vague = 0
  tues = 0
  pv_barriere = PV_BARRIERE
  barre milieu, pv_barriere, PV_BARRIERE, "Barrière"
  annoncer "{moi.nom} lance la partie ! Défendez la barrière !"
  attendre 2
  tant que en_jeu
    vague += 1
    local nombre = 2 + vague * 2
    annoncer "VAGUE {vague} : {nombre} zombies arrivent !"
    repeter nombre fois
      si non en_jeu alors sortir
      nouveau_zombie()
      afficher_hud()
      attendre max(0.7, 2.6 - vague * 0.2)
    fin
    tant que en_jeu et longueur(zombies) > 0
      attendre 0.5
    fin
    si en_jeu alors
      pv_barriere = min(PV_BARRIERE, pv_barriere + 5)
      barre milieu, pv_barriere, PV_BARRIERE, "Barrière"
      annoncer "Vague {vague} repoussée ! La barrière est réparée (+5). Prochaine vague dans 5 secondes..."
      afficher_hud()
      attendre 5
    fin
  fin
fin

fonction nouveau_zombie()
  local z = creer_bot("Zombie", LOOK_ZOMBIE, hasard(#spawn))
  z.pv = PV_ZOMBIE
  z.but = case_libre()
  barre z, z.pv, PV_ZOMBIE
  ajouter(zombies, z)
  marcher z, z.but
fin

// une dalle orange que personne ne vise encore (sinon une au hasard)
fonction case_libre()
  local libres = []
  pour chaque f dans #front
    local prise = faux
    pour chaque z dans zombies
      si z.but = f alors prise = vrai
    fin
    si non prise alors ajouter(libres, f)
  fin
  si longueur(libres) = 0 alors retour hasard(#front)
  retour hasard(libres)
fin

// ---------- les zombies tapent la barrière (chaque seconde) ----------
toutes les 1 seconde
  si non en_jeu alors stop
  pour chaque z dans zombies
    si z dans #front alors
      pv_barriere -= 1
      si hasard(1, 5) = 1 alors parler z, hasard(CRIS)
    sinon si non z.bouge alors
      z.but = case_libre()
      marcher z, z.but
    fin
  fin
  // couleur des dalles devant la barrière : rouge là où un zombie tape
  pour chaque f dans #front
    local voulu = 2
    pour chaque z dans zombies
      si z dans f alors voulu = 3
    fin
    si f.etat != voulu alors etat f, voulu
  fin
  barre milieu, max(0, pv_barriere), PV_BARRIERE, "Barrière"
  afficher_hud()
  si pv_barriere <= 0 alors perdu()
fin

fonction afficher_hud()
  si en_jeu alors
    hud "VAGUE {vague}   ·   Zombies : {longueur(zombies)}   ·   Tués : {tues}   ·   Barrière : {max(0, pv_barriere)}/{PV_BARRIERE}"
  fin
fin

fonction perdu()
  en_jeu = faux
  annoncer "La barrière est tombée ! Vous avez tenu jusqu'à la vague {vague} et tué {tues} zombies."
  meilleur = rien
  pour chaque j dans joueurs
    si j.tues > 0 et (meilleur = rien ou j.tues > meilleur.tues) alors meilleur = j
  fin
  si meilleur != rien alors annoncer "Meilleur tireur : {meilleur.nom} avec {meilleur.tues} zombies !"
  nettoyer()
  hud "PERDU à la vague {vague} · {tues} zombies tués · dalle JAUNE pour rejouer"
fin

fonction nettoyer()
  pour chaque z dans zombies
    supprimer z
  fin
  pour chaque z dans bots()
    supprimer z
  fin
  zombies = []
  etat #front, 2
  pour chaque j dans joueurs
    j.tues = 0
  fin
fin
