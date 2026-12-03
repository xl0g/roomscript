construire_chemin()
preparer()
log "chemin : " + longueur(chemin) + " cases, emplacements : " + longueur(socles)
en_jeu = vrai
argent = 150
moi.emplacement = 3
acheter(moi, 2)
log "canon en 3 : types=" + texte(types) + " argent=" + argent + " modèle=" + texte(modeles[3])
gerer(moi, 1)
gerer(moi, 1)
log "canon niveau " + niveaux[3] + ", argent=" + argent
argent = 500
gerer(moi, 1)
log "niveau 3 : " + niveaux[3] + ", dépensé " + depense[3] + ", argent " + argent
gerer(moi, 1)
log "déjà au max : niveau " + niveaux[3] + ", argent " + argent
gerer(moi, 2)
log "vendu : types=" + texte(types) + " argent=" + argent
moi.emplacement = 5
acheter(moi, 4)
acheter(moi, 1)
log "magie en 5 (un 2e achat au même endroit est ignoré) : " + texte(types)
// des ennemis fictifs pour les tirs
pause_fin = maintenant() - 1
vagues()
repeter 6 fois
  prochain = 0
  vagues()
fin
log "vague " + vague + " : " + longueur(ennemis) + " ennemis"
local z = ennemis[1]
z.pv = 3
toucher(z, 1)
log "ennemi touché : pv " + z.pv
tirer(5, 4, 1, z)
log "après l'éclair magique : pv " + z.pv + " (le premier ennemi, mort à 0)"
log "ouverture du menu :"
ouvrir(moi, 7)
