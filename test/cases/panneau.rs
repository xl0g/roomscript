// ============================ PANNEAU DÉFILANT ============================
// Un écran de dalles Banzai (30 x 7) où des messages défilent en boucle, en lettres pixel arc-en-ciel.
// Le script construit l'écran lui-même au lancement.
//
// Dans le chat :
//   !texte Bonjour tout le monde   → ajoute ton message au panneau (60 caractères, un message par minute par joueur)
//   !vitesse 1 / 2 / 3             → lent, normal, rapide
//
// Pour changer les messages de base, la taille ou la place de l'écran : les valeurs ci-dessous.

// ---------- Réglages ----------
X0 = 12                               // coin en haut à gauche de l'écran
Y0 = 4
L = 30                                // largeur
H = 7                                 // hauteur : 5 rangées pour les lettres + un cadre en haut et en bas
MESSAGES = ["BIENVENUE DANS LA ROOM MAGIE !", "TAPE !TEXTE ET TON MESSAGE DANS LE CHAT ♥", "FAIT AVEC ROOMSCRIPT"]
VITESSES = [0.2, 0.12, 0.07]         // secondes entre deux pas
vitesse = 2
FOND = 0                              // noir
CADRE = 9                             // gris à pois bleus (le scintillement du cadre)
ARC = [11, 10, 7, 8, 13, 14, 5, 4]    // couleur des lettres, une par lettre

// ---------- Police 3 x 5 ----------
LETTRES = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 !?.,:-'♥"
POLICE = [
  [".#.", "#.#", "###", "#.#", "#.#"], ["##.", "#.#", "##.", "#.#", "##."], [".##", "#..", "#..", "#..", ".##"],
  ["##.", "#.#", "#.#", "#.#", "##."], ["###", "#..", "##.", "#..", "###"], ["###", "#..", "##.", "#..", "#.."],
  [".##", "#..", "#.#", "#.#", ".##"], ["#.#", "#.#", "###", "#.#", "#.#"], ["###", ".#.", ".#.", ".#.", "###"],
  ["..#", "..#", "..#", "#.#", ".#."], ["#.#", "#.#", "##.", "#.#", "#.#"], ["#..", "#..", "#..", "#..", "###"],
  ["#.#", "###", "###", "#.#", "#.#"], ["##.", "#.#", "#.#", "#.#", "#.#"], [".#.", "#.#", "#.#", "#.#", ".#."],
  ["##.", "#.#", "##.", "#..", "#.."], [".#.", "#.#", "#.#", "##.", ".##"], ["##.", "#.#", "##.", "#.#", "#.#"],
  [".##", "#..", ".#.", "..#", "##."], ["###", ".#.", ".#.", ".#.", ".#."], ["#.#", "#.#", "#.#", "#.#", "###"],
  ["#.#", "#.#", "#.#", "#.#", ".#."], ["#.#", "#.#", "###", "###", "#.#"], ["#.#", "#.#", ".#.", "#.#", "#.#"],
  ["#.#", "#.#", ".#.", ".#.", ".#."], ["###", "..#", ".#.", "#..", "###"],
  ["###", "#.#", "#.#", "#.#", "###"], [".#.", "##.", ".#.", ".#.", "###"], ["##.", "..#", ".#.", "#..", "###"],
  ["##.", "..#", ".#.", "..#", "##."], ["#.#", "#.#", "###", "..#", "..#"], ["###", "#..", "##.", "..#", "##."],
  [".##", "#..", "###", "#.#", "###"], ["###", "..#", ".#.", ".#.", ".#."], ["###", "#.#", "###", "#.#", "###"],
  ["###", "#.#", "###", "..#", "##."],
  ["...", "...", "...", "...", "..."], [".#.", ".#.", ".#.", "...", ".#."], ["##.", "..#", ".#.", "...", ".#."],
  ["...", "...", "...", "...", ".#."], ["...", "...", "...", ".#.", "#.."], ["...", ".#.", "...", ".#.", "..."],
  ["...", "...", "###", "...", "..."], [".#.", ".#.", "...", "...", "..."], ["#.#", "###", "###", ".#.", "..."]
]
ACCENTS = "ÀÂÄÁÉÈÊËÎÏÍÔÖÓÙÛÜÚÇ"
SANS_ACCENT = "AAAAEEEEIIIOOOUUUUC"

// ---------- État ----------
dalles = []
vu = []
a_afficher = []          // messages ajoutés par les joueurs (passent avant ceux de base)

// ============================== l'écran ==============================
fonction construire()
  dalles = remplir(zone(X0, Y0, X0 + L - 1, Y0 + H - 1), "bb_patch1", FOND)
  vu = []
  pour i de 1 a longueur(dalles)
    ajouter(vu, FOND)
  fin
fin

fonction allumer(x, y, c)
  local i = (y - 1) * L + x
  si i >= 1 et i <= longueur(vu) et vu[i] != c alors
    vu[i] = c
    etat dalles[i], c
  fin
fin

// le texte en majuscules, sans accents, avec seulement les caractères de la police (les autres deviennent des espaces)
fonction nettoyer(t)
  local m = majuscules(t)
  local out = ""
  pour k de 1 a longueur(m)
    local ch = m[k]
    local a = position(ACCENTS, ch)
    si a > 0 alors ch = SANS_ACCENT[a]
    si position(LETTRES, ch) = 0 alors ch = " "
    out = out + ch
  fin
  retour out
fin

// le message découpé en colonnes de 5 pixels (0 = éteint, sinon la couleur) ; 3 colonnes par lettre + 1 d'espace
fonction colonnes(t)
  local cols = []
  pour n de 1 a longueur(t)
    local g = POLICE[position(LETTRES, t[n])]
    local couleur = ARC[(n - 1) % longueur(ARC) + 1]
    pour cx de 1 a 3
      local c = []
      pour r de 1 a 5
        si g[r][cx] = "#" alors
          ajouter(c, couleur)
        sinon
          ajouter(c, 0)
        fin
      fin
      ajouter(cols, c)
    fin
    ajouter(cols, [0, 0, 0, 0, 0])
  fin
  retour cols
fin

// une image : les colonnes o+1 … o+L du message, centrées en hauteur, et le cadre qui scintille
fonction image_texte(cols, o)
  local haut = plancher((H - 5) / 2) + 1
  pour x de 1 a L
    local k = o + x
    pour r de 1 a 5
      local c = FOND
      si k >= 1 et k <= longueur(cols) alors
        si cols[k][r] != 0 alors c = cols[k][r]
      fin
      allumer(x, haut + r - 1, c)
    fin
    si H >= 7 alors
      local etincelle = FOND
      si (x + o) % 4 = 0 alors etincelle = CADRE
      allumer(x, 1, etincelle)
      allumer(x, H, etincelle)
    fin
  fin
fin

fonction defiler_message(t)
  local cols = colonnes(nettoyer(t))
  pour o de -L a longueur(cols)
    image_texte(cols, o)
    attendre VITESSES[vitesse]
  fin
fin

// ============================== la boucle ==============================
au demarrage
  construire()
  tant que vrai
    pour chaque m dans MESSAGES
      tant que longueur(a_afficher) > 0
        defiler_message(defiler(a_afficher))
      fin
      defiler_message(m)
    fin
  fin
fin

// ============================== le chat ==============================
quand dit
  local m = message
  si commence(minuscules(m), "!texte ") alors
    si moi.dernier_texte != rien et maintenant() - moi.dernier_texte < 60 alors
      dire "Un message par minute : patiente encore {arrondi(60 - (maintenant() - moi.dernier_texte))} s."
      stop
    fin
    local t = ""
    pour k de 8 a min(longueur(m), 67)
      t = t + m[k]
    fin
    si longueur(a_afficher) >= 5 alors
      dire "Il y a déjà 5 messages en attente, réessaie dans un moment."
      stop
    fin
    moi.dernier_texte = maintenant()
    ajouter(a_afficher, "{moi.nom} : {t}")
    dire "Ton message passera bientôt sur le panneau !"
  sinon si commence(minuscules(m), "!vitesse ") alors
    local v = nombre(m[10])
    si v = 1 ou v = 2 ou v = 3 alors
      vitesse = v
      dire "Vitesse {v}."
    fin
  fin
fin

quand entre
  attendre 0.5
  dire "Tape !texte suivi de ton message pour l'afficher sur le panneau."
fin

// ============================== tests ==============================
test "la police est complète"
  verifier longueur(POLICE) = longueur(LETTRES), "un dessin par caractère"
  local ok = vrai
  pour chaque g dans POLICE
    si longueur(g) != 5 alors ok = faux
    pour chaque ligne dans g
      si longueur(ligne) != 3 alors ok = faux
    fin
  fin
  verifier ok, "chaque dessin fait 3 x 5"
fin

test "nettoyer le texte"
  verifier nettoyer("Été à l'œil !") = "ETE A L' IL !", "accents enlevés, caractères inconnus en espaces"
  verifier nettoyer("ça va ?") = "CA VA ?", "minuscules et ç"
fin

test "colonnes et image"
  construire()
  verifier longueur(dalles) = 210 et L = 30 et H = 7, "écran 30 x 7"
  local cols = colonnes("AB")
  verifier longueur(cols) = 8, "4 colonnes par lettre"
  verifier cols[1][1] = 0 et cols[2][1] != 0, "le haut du A : .#."
  image_texte(cols, 0)
  verifier vu[(2 - 1) * L + 2] != FOND, "le haut du A est allumé (rangée 2, colonne 2)"
  verifier vu[(2 - 1) * L + 1] = FOND, "à côté, c'est éteint"
  image_texte(cols, -L)
  local vide = vrai
  pour y de 2 a 6
    pour x de 1 a L
      si vu[(y - 1) * L + x] != FOND alors vide = faux
    fin
  fin
  verifier vide, "avant que le texte arrive, l'écran est noir"
fin
