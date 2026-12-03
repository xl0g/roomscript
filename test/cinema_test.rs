MODE_TEST = vrai
vu = []
repeter L * H fois
  ajouter(vu, -1)
fin
fonction dump(titre)
  log "== " + titre
  pour y de 1 a H
    local l = ""
    pour x de 1 a L
      local c = vu[(y - 1) * L + x]
      local p = position(COUL, c)
      local ch = "?"
      si p > 0 alors ch = PAL[p]
      si c = 12 alors ch = "J"
      l = l + ch
    fin
    log l
  fin
fin
defiler_texte("BIENVENUE", 0)
dump("fin du texte (vide)")
montrer(depuis_ascii(COEUR_GRAND))
dump("coeur")
scene_balle()
dump("balle")
scene_plasma()
dump("plasma")
scene_feux()
dump("feux")
seance()
log "séance complète OK"
