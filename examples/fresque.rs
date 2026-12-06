// ============================== LA FRESQUE (RoomScript 0.5.2) ==============================
// Un furni de la room devient une toile de pixels pour toute la room. On clique dessus : l'atelier s'ouvre en grand,
// on choisit une couleur, on pose un pixel… puis on attend un peu avant le suivant. Au survol on voit qui a posé quoi,
// et « ▶ Timelapse » rejoue toute la fresque en accéléré. Les pixels sont gardés d'une fois sur l'autre.
//
//   Pose un « grand écran MTV » (ads_mtv_bigtv) au mur, ou change TOILE.
//   !pixels : combien tu en as posé  ·  !top : les plus grands peintres
//   Organisateurs (ADMINS) : !effacer (toute la toile), !annuler Pseudo (ses pixels), !cadre (dessine un cadre)

TOILE = "ads_mtv_bigtv"
TAILLE = {largeur: 64, hauteur: 40}
REGLAGE = {delai: 5, haut: 0.12, bas: 0.12, gauche: 0.08, droite: 0.08}
ADMINS = ["lucas"]

toile = rien

fonction brancher()
  local l = furnis(TOILE)
  si longueur(l) = 0 alors
    toile = rien
    hud "🎨 LA FRESQUE  ·  pose un grand écran MTV au mur pour commencer"
    retour faux
  fin
  toile = l[1]
  local r = copie(REGLAGE)
  r.largeur = TAILLE.largeur
  r.hauteur = TAILLE.hauteur
  fresque toile, r
  hud "🎨 LA FRESQUE  ·  clique sur l'écran pour poser un pixel (un toutes les {REGLAGE.delai} s)"
  retour vrai
fin

// un cadre de la couleur donnée tout autour de la toile
fonction cadre(c)
  pour x de 0 a TAILLE.largeur - 1
    peindre toile, x, 0, c
    peindre toile, x, TAILLE.hauteur - 1, c
  fin
  pour y de 0 a TAILLE.hauteur - 1
    peindre toile, 0, y, c
    peindre toile, TAILLE.largeur - 1, y, c
  fin
fin

au demarrage
  brancher()
fin

quand peint
  local n = charger(moi, "pixels", 0) + 1
  sauver(moi, "pixels", n)
  si n % 100 = 0 alors annoncer "🎨 {moi.nom} vient de poser son {n}e pixel !"
fin

quand dit
  local m = minuscules(message)
  si m = "!pixels" alors
    local n = charger(moi, "pixels", 0)
    dire "🎨 Tu as posé {n} couleur_pixel(s)."
  sinon si m = "!top" alors
    local t = classement("pixels", 5)
    si longueur(t) = 0 alors
      dire "Personne n'a encore peint."
    sinon
      local s = "🏆 Peintres :"
      pour i de 1 a longueur(t)
        s = s + "  {i}. {t[i][1]} ({t[i][2]})"
      fin
      dire s
    fin
  sinon si contient(ADMINS, moi.nom) et toile != rien alors
    si m = "!effacer" alors
      fresque_effacer toile
      annoncer "🧽 La fresque a été effacée."
    sinon si commence(m, "!annuler ") alors
      local qui = texte(prendre_apres(message, 9))
      fresque_effacer toile, qui
      dire "Les pixels de {qui} sont retirés."
    sinon si m = "!cadre" alors
      cadre("noir")
    fin
  fin
fin

fonction prendre_apres(t, n)
  local s = ""
  pour i de n + 1 a longueur(t)
    s = s + t[i]
  fin
  retour s
fin

// ============================== tests ==============================
test "pas de toile : on attend"
  verifier brancher() = faux, "sans télé, pas de fresque"
fin

test "peindre et relire"
  toile = poser("ads_mtv_bigtv", case(3, 3))
  fresque toile, {largeur: 8, hauteur: 6, delai: 0}
  peindre toile, 2, 1, "rouge"
  peindre toile, 7, 5, 12
  verifier couleur_pixel(toile, 2, 1) = 6 et couleur_pixel(toile, 7, 5) = 12 et couleur_pixel(toile, 0, 0) = 1, "les couleurs"
  fresque_effacer toile
  verifier couleur_pixel(toile, 2, 1) = 1, "effacée"
fin

test "le cadre"
  toile = poser("ads_mtv_bigtv", case(3, 3))
  TAILLE = {largeur: 10, hauteur: 6}
  fresque toile, {largeur: 10, hauteur: 6}
  cadre(4)
  verifier couleur_pixel(toile, 0, 0) = 4 et couleur_pixel(toile, 9, 5) = 4 et couleur_pixel(toile, 5, 3) = 1, "le tour est noir, le milieu blanc"
fin
