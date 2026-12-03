// ---------- tests des échecs (sans room) ----------
fonction sq(n)
  retour idx(position(["a", "b", "c", "d", "e", "f", "g", "h"], n[1]), 9 - nombre(n[2]))
fin

fonction coup(de, a)
  pour chaque m dans coups_legaux(trait)
    si m[1] = sq(de) et m[2] = sq(a) alors
      jouer(m)
      retour vrai
    fin
  fin
  retour faux
fin

fonction partie(liste)
  pour chaque c dans liste
    attendre 0
    si non coup(c[1], c[2]) alors log "  refusé : " + c[1] + "-" + c[2]
  fin
fin

fonction perft(s, n)
  si n = 0 alors retour 1
  local total = 0
  pour chaque m dans coups_legaux(s)
    attendre 0
    local sauve = B + []
    appliquer(m)
    total += perft(-s, n - 1)
    B = sauve
  fin
  retour total
fin

fonction voir()
  pour y de 1 a 8
    local l = texte(9 - y) + " "
    pour x de 1 a 8
      local p = B[idx(x, y)]
      local ch = "·"
      si p > 0 alors ch = SYMB_B[p]
      si p < 0 alors ch = SYMB_N[-p]
      l = l + ch
    fin
    log l
  fin
fin

nouvelle_partie()
en_jeu = vrai
log "1) coups au départ : " + longueur(coups_legaux(1)) + " (attendu 20) ; perft 2 = " + perft(1, 2) + " (400) ; perft 3 = " + perft(1, 3) + " (8902)"

log "2) le coup du berger :"
partie([["e2","e4"], ["e7","e5"], ["f1","c4"], ["b8","c6"], ["d1","h5"], ["g8","f6"], ["h5","f7"]])
log "   en_jeu=" + en_jeu

log "3) petit roque blanc :"
nouvelle_partie()
en_jeu = vrai
partie([["e2","e4"], ["e7","e5"], ["g1","f3"], ["b8","c6"], ["f1","c4"], ["g8","f6"], ["e1","g1"]])
log "   roi en g1 : " + (B[sq("g1")] = 6) + ", tour en f1 : " + (B[sq("f1")] = 4) + ", h1 vide : " + (B[sq("h1")] = 0)

log "4) prise en passant :"
nouvelle_partie()
en_jeu = vrai
partie([["e2","e4"], ["a7","a6"], ["e4","e5"], ["d7","d5"], ["e5","d6"]])
log "   pion blanc en d6 : " + (B[sq("d6")] = 1) + ", pion noir d5 pris : " + (B[sq("d5")] = 0)

log "5) coups interdits (doivent être refusés) :"
nouvelle_partie()
en_jeu = vrai
partie([["e2","e4"], ["e7","e5"], ["e1","e3"], ["d1","d3"], ["d2","d4"], ["f8","b4"], ["c2","c3"], ["d8","h4"], ["f2","f3"]])
log "   (attendus : e1-e3 et d1-d3 refusés ; f2-f3 accepté)"
partie([["e8","e7"], ["b4","c3"]])
voir()

log "6) promotion :"
nouvelle_partie()
en_jeu = vrai
B = []
repeter 64 fois
  ajouter(B, 0)
fin
B[sq("e1")] = 6
B[sq("e8")] = -6
B[sq("a7")] = 1
r_bk = faux
r_bq = faux
r_nk = faux
r_nq = faux
partie([["a7","a8"]])
log "   dame en a8 : " + (B[sq("a8")] = 5)

log "7) l'ordinateur contre lui-même :"
nouvelle_partie()
en_jeu = vrai
local n = 0
tant que en_jeu et n < 200
  coup_ordi()
  n += 1
fin
log "   " + n + " coups joués, en_jeu=" + en_jeu + ", rois présents : " + (roi(1) > 0) + " " + (roi(-1) > 0)
voir()
