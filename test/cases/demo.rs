// ================================ LA DÉMO ================================
// Un spectacle en dalles, calculé en direct : étoiles, cube 3D, tunnel, feu, plasma, rotozoom, texte ondulant.
// Il passe en boucle dès qu'il y a quelqu'un dans la room ; « !demo » le relance depuis le début.
// Même map que le labyrinthe 3D (maps/labyrinthe_3d.txt) : l'écran de 560 dalles est posé en damier tourné pour
// apparaître droit, et le carré de la mini-carte devient un vumètre.

// ---------- L'écran ----------
U = 40                          // colonnes de l'image
V = 28                          // rangées
OX = 12
OY = 11
VU_X = 38                       // le vumètre (16 x 16)
VU_Y = 25

// ---------- Palettes (dalles Banzai) ----------
NOIR = 0
FEU = [0, 3, 4, 5, 14, 13, 13]              // du froid au chaud
ARC = [11, 10, 7, 8, 13, 14, 5, 4]          // arc-en-ciel
BLEUS = [0, 9, 11, 10]
CHAUDS = [0, 12, 14, 13]

// ---------- Police 3 x 5 (pour le texte) ----------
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
MESSAGE = "ROOMSCRIPT ♥ UNE DEMO EN DALLES BANZAI ! TOUT EST CALCULE EN DIRECT ♥ "

// ---------- État ----------
pix_f = []                      // les dalles de l'écran
pix_k = []                      // leur colonne (1 à U)
pix_v = []                      // leur rangée (0 à V - 1)
pix_vu = []
vu = []                         // le vumètre
vu_vu = []
vu_niv = []
image = []                      // une image U x V : image[v * U + k]
etoiles = []
chaleur = []
relancer = faux

// ============================== l'écran ==============================
fonction construire()
  pix_f = []
  pix_k = []
  pix_v = []
  pix_vu = []
  pour v de 0 a V - 1
    pour u de -U / 2 a U / 2 - 1
      si (u + v) % 2 = 0 alors
        ajouter(pix_f, poser("bb_patch1", case(OX + (u + v) / 2, OY + (v - u) / 2)))
        ajouter(pix_k, u + U / 2 + 1)
        ajouter(pix_v, v)
        ajouter(pix_vu, -1)
      fin
    fin
  fin
  vu = remplir(zone(VU_X, VU_Y, VU_X + 15, VU_Y + 15), "bb_patch1", NOIR)
  vu_vu = []
  repeter 256 fois
    ajouter(vu_vu, -1)
  fin
  vu_niv = []
  repeter 16 fois
    ajouter(vu_niv, 0)
  fin
fin

fonction vider_image(c)
  image = []
  repeter U * V fois
    ajouter(image, c)
  fin
fin

fonction point(k, v, c)
  k = arrondi(k)
  v = arrondi(v)
  si k >= 1 et k <= U et v >= 0 et v < V alors image[v * U + k] = c
fin

// un trait épais (2 colonnes) pour qu'il reste visible sur le damier de l'écran
fonction trait(k1, v1, k2, v2, c)
  local n = max(abs(k2 - k1), abs(v2 - v1))
  si n < 1 alors n = 1
  pour s de 0 a n
    local k = k1 + (k2 - k1) * s / n
    local v = v1 + (v2 - v1) * s / n
    point(k, v, c)
    point(k + 1, v, c)
  fin
fin

// envoie l'image (ou, sans image, la fonction « f(k, v, t) ») à l'écran : seules les dalles qui changent
fonction afficher_image()
  pour i de 1 a longueur(pix_f)
    local c = image[pix_v[i] * U + pix_k[i]]
    si pix_vu[i] != c alors
      pix_vu[i] = c
      etat pix_f[i], c
    fin
  fin
fin

// le vumètre : 16 barres qui rebondissent
fonction vumetre(t)
  pour x de 1 a 16
    local cible = abs(sin(t * 3 + x * 0.7) + sin(t * 5.3 + x * 1.9)) * 7 + hasard(0, 3)
    vu_niv[x] = max(cible, vu_niv[x] - 1.5)
  fin
  pour y de 0 a 15
    pour x de 0 a 15
      local h = 15 - y
      local c = NOIR
      si h < vu_niv[x + 1] alors
        c = 8
        si h >= 9 alors c = 13
        si h >= 13 alors c = 4
      fin
      local i = y * 16 + x + 1
      si vu_vu[i] != c alors
        vu_vu[i] = c
        etat vu[i], c
      fin
    fin
  fin
fin

fonction pause(s, t)
  vumetre(t)
  attendre s
fin

// ============================== les effets ==============================
// ---- 1. les étoiles ----
fonction init_etoiles()
  etoiles = []
  repeter 45 fois
    ajouter(etoiles, [hasard(-100, 100) / 100, hasard(-100, 100) / 100, hasard(5, 100) / 100])
  fin
fin

fonction image_etoiles()
  vider_image(NOIR)
  pour chaque e dans etoiles
    e[3] -= 0.035
    si e[3] <= 0.05 alors
      e[1] = hasard(-100, 100) / 100
      e[2] = hasard(-100, 100) / 100
      e[3] = 1
    fin
    local k = U / 2 + e[1] / e[3] * U * 0.25
    local v = V / 2 + e[2] / e[3] * V * 0.25
    local c = 12
    si e[3] < 0.66 alors c = 1
    si e[3] < 0.33 alors c = 13
    point(k, v, c)
    point(k + 1, v, c)
  fin
fin

// ---- 2. le cube 3D ----
SOMMETS = [[-1, -1, -1], [1, -1, -1], [1, 1, -1], [-1, 1, -1], [-1, -1, 1], [1, -1, 1], [1, 1, 1], [-1, 1, 1]]
ARETES = [[1, 2], [2, 3], [3, 4], [4, 1], [5, 6], [6, 7], [7, 8], [8, 5], [1, 5], [2, 6], [3, 7], [4, 8]]

// renvoie [colonne, rangée, profondeur] du sommet s tourné de a (axe vertical) et b (axe horizontal)
fonction projeter(s, a, b)
  local x = s[1] * cos(a) - s[3] * sin(a)
  local z = s[1] * sin(a) + s[3] * cos(a)
  local y = s[2] * cos(b) - z * sin(b)
  z = s[2] * sin(b) + z * cos(b) + 4
  retour [U / 2 + x / z * 40, V / 2 + y / z * 20, z]
fin

fonction image_cube(t)
  vider_image(NOIR)
  local p = []
  pour chaque s dans SOMMETS
    ajouter(p, projeter(s, t * 1.1, t * 0.7))
  fin
  pour chaque a dans ARETES
    local A = p[a[1]]
    local B = p[a[2]]
    local c = 10
    si (A[3] + B[3]) / 2 > 4 alors c = 11
    trait(A[1], A[2], B[1], B[2], c)
  fin
fin

// ---- 3. le tunnel ----
fonction pixel_tunnel(k, v, t)
  local dx = (k - 0.5 - U / 2) / 2
  local dy = v + 0.5 - V / 2
  local d = racine(dx * dx + dy * dy)
  si d < 1.2 alors retour NOIR
  local prof = 14 / d + t * 3
  local ang = dx / d
  si dy < 0 alors ang = 2 + (2 - ang)
  local motif = (plancher(prof) + plancher(ang * 2 + t)) % 2
  local lum = 4
  si d < 3 alors lum = 2
  si d < 2 alors lum = 1
  si motif = 0 alors retour BLEUS[lum]
  retour CHAUDS[lum]
fin

// ---- 4. le feu ----
fonction init_feu()
  chaleur = []
  repeter U * V fois
    ajouter(chaleur, 0)
  fin
fin

fonction image_feu()
  pour k de 1 a U
    chaleur[(V - 1) * U + k] = hasard(5, 6)
  fin
  pour v de 0 a V - 2
    pour k de 1 a U
      local src = k + hasard(-1, 1)
      si src < 1 alors src = 1
      si src > U alors src = U
      chaleur[v * U + k] = max(0, chaleur[(v + 1) * U + src] - hasard(0, 1) * (hasard(1, 10) <= 4))
    fin
  fin
  pour i de 1 a U * V
    image[i] = FEU[min(6, chaleur[i]) + 1]
  fin
fin

// ---- 5. le plasma ----
fonction pixel_plasma(k, v, t)
  local x = k / 2
  local val = sin(x / 3 + t) + sin(v / 2.5 - t * 0.7) + sin((x + v) / 4 + t * 0.5)
  retour ARC[plancher((val + 3) / 6 * 7.99) + 1]
fin

// ---- 6. le rotozoom ----
fonction pixel_roto(k, v, t)
  local dx = (k - U / 2) / 2
  local dy = v - V / 2
  local z = 1.2 + sin(t * 0.8) * 0.8
  local tx = (dx * cos(t) - dy * sin(t)) * z
  local ty = (dx * sin(t) + dy * cos(t)) * z
  si (plancher(tx / 3) + plancher(ty / 3)) % 2 = 0 alors retour 13
  retour 4
fin

// ---- 7. le texte ondulant ----
fonction image_texte(decalage, t)
  vider_image(NOIR)
  // un fond à bandes qui défilent
  pour v de 0 a V - 1
    si (v + plancher(t * 4)) % 7 = 0 alors
      pour k de 1 a U
        image[v * U + k] = 9
      fin
    fin
  fin
  // les lettres, 2 colonnes et 3 rangées par pixel de police, sur une vague
  pour k de 1 a U
    local col = (k + decalage) / 2
    local n = plancher(col / 4) + 1
    local cx = plancher(col % 4) + 1
    si n >= 1 et n <= longueur(MESSAGE) et cx <= 3 alors
      local g = POLICE[max(1, position(LETTRES, MESSAGE[n]))]
      local haut = 6 + plancher(sin(k / 5 + t * 3) * 4)
      local c = ARC[(n - 1) % 8 + 1]
      pour r de 1 a 5
        si g[r][cx] = "#" alors
          pour dr de 0 a 2
            point(k, haut + (r - 1) * 3 + dr, c)
          fin
        fin
      fin
    fin
  fin
fin

// passe un effet « par pixel » : la fonction est choisie par son nom
fonction image_pixels(effet, t)
  pour i de 1 a longueur(pix_f)
    local k = pix_k[i]
    local v = pix_v[i]
    local c = NOIR
    si effet = "tunnel" alors c = pixel_tunnel(k, v, t)
    si effet = "plasma" alors c = pixel_plasma(k, v, t)
    si effet = "roto" alors c = pixel_roto(k, v, t)
    image[v * U + k] = c
  fin
fin

// ============================== le spectacle ==============================
fonction scene(titre)
  hud "🎆 LA DÉMO   ·   {titre}"
fin

fonction spectacle()
  local t = 0
  scene("✨ les étoiles")
  init_etoiles()
  repeter 40 fois
    si relancer alors retour rien
    image_etoiles()
    afficher_image()
    t += 0.15
    pause(0.15, t)
  fin
  scene("🧊 le cube 3D")
  repeter 45 fois
    si relancer alors retour rien
    image_cube(t)
    afficher_image()
    t += 0.12
    pause(0.2, t)
  fin
  scene("🌀 le tunnel")
  vider_image(NOIR)
  repeter 30 fois
    si relancer alors retour rien
    image_pixels("tunnel", t)
    afficher_image()
    t += 0.25
    pause(0.3, t)
  fin
  scene("🔥 le feu")
  init_feu()
  vider_image(NOIR)
  repeter 35 fois
    si relancer alors retour rien
    image_feu()
    afficher_image()
    t += 0.2
    pause(0.25, t)
  fin
  scene("🌈 le plasma")
  repeter 30 fois
    si relancer alors retour rien
    image_pixels("plasma", t)
    afficher_image()
    t += 0.3
    pause(0.3, t)
  fin
  scene("🔄 le rotozoom")
  repeter 35 fois
    si relancer alors retour rien
    image_pixels("roto", t)
    afficher_image()
    t += 0.15
    pause(0.3, t)
  fin
  scene("〰 " + MESSAGE)
  local longueur_px = longueur(MESSAGE) * 8
  local d = -U
  tant que d <= longueur_px
    si relancer alors retour rien
    image_texte(d, t)
    afficher_image()
    t += 0.1
    d += 2
    pause(0.15, t)
  fin
  scene("🎆 fin — merci d'avoir regardé !")
  init_etoiles()
  repeter 20 fois
    si relancer alors retour rien
    image_etoiles()
    image_cube(t)
    afficher_image()
    t += 0.15
    pause(0.2, t)
  fin
fin

au demarrage
  construire()
  vider_image(NOIR)
  afficher_image()
  tant que vrai
    si longueur(joueurs) = 0 alors
      hud rien
      attendre 2
    sinon
      relancer = faux
      spectacle()
      attendre 1
    fin
  fin
fin

quand dit "!demo"
  relancer = vrai
  annoncer "🎆 {moi.nom} relance la démo !"
fin

quand entre
  attendre 0.5
  dire "🎆 Bienvenue à la démo ! Regarde le grand écran (dézoome si besoin). « !demo » pour la relancer."
fin

// ============================== tests ==============================
test "la police et le message"
  verifier longueur(POLICE) = longueur(LETTRES), "un dessin par caractère"
  local ok = vrai
  pour k de 1 a longueur(MESSAGE)
    si position(LETTRES, MESSAGE[k]) = 0 alors ok = faux
  fin
  verifier ok, "tous les caractères du message existent dans la police"
fin

test "l'écran et l'image"
  construire()
  verifier longueur(pix_f) = U * V / 2, "560 dalles (une sur deux du damier)"
  vider_image(NOIR)
  point(1, 0, 13)
  verifier image[1] = 13, "le point en haut à gauche"
  trait(1, 0, 10, 0, 4)
  verifier image[10] = 4 et image[11] = 4, "un trait épais"
fin

test "chaque effet calcule une image"
  construire()
  vider_image(NOIR)
  init_etoiles()
  image_etoiles()
  image_cube(1)
  local allumes = 0
  pour chaque c dans image
    si c != NOIR alors allumes += 1
  fin
  verifier allumes > 20, "le cube et les étoiles dessinent quelque chose"
  init_feu()
  image_feu()
  verifier image[(V - 1) * U + 5] >= 5, "le feu brûle en bas"
  image_pixels("tunnel", 1)
  image_pixels("plasma", 1)
  image_pixels("roto", 1)
  image_texte(0, 1)
  vumetre(1)
  verifier vrai, "tunnel, plasma, rotozoom, texte et vumètre sans erreur"
fin
