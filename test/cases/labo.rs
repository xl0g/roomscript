// ================= Labo Script : démo de RoomScript =================
// Furnis nommés (tags) : #depart #checkpoint #pont #bouton #porte #arrivee
// Dans le chat : « :tags » pour les voir, « :tag nom » + double-clic pour en créer.

record = 0
record_nom = "personne"
pieges = []

fonction nouveaux_pieges()
  pieges = prendre(melanger(#pont), 8)
fin

au demarrage
  nouveaux_pieges()
  etat #porte, 0
fin

quand entre
  dire "Bienvenue au Labo, {moi.nom} ! Passe la ligne de départ au nord."
  si record > 0 alors dire "Record à battre : {chrono(record)} par {record_nom}."
fin

quand marche sur #depart
  moi.debut = maintenant()
  moi.chutes = 0
  dire "GO ! Traverse le pont : 8 dalles sont piégées (elles bougent toutes les 20 s)."
fin

quand marche sur pieges
  tp #checkpoint
  moi.chutes += 1
  dire "BOUM ! Chute n°{moi.chutes}. Retour au checkpoint."
fin

toutes les 20 secondes
  nouveaux_pieges()
  annoncer "Les pièges du pont ont changé de place !"
fin

quand clique #bouton
  si #porte[1].etat = 1 alors stop
  etat #porte, 1
  annoncer "{moi.nom} a ouvert les portes pour 6 secondes !"
  attendre 6
  etat #porte, 0
fin

quand marche sur #arrivee
  si moi.debut = rien alors stop
  local temps = maintenant() - moi.debut
  moi.debut = rien
  annoncer "{moi.nom} a fini en {chrono(temps)} avec {moi.chutes} chute(s) !"
  si record = 0 ou temps < record alors
    record = temps
    record_nom = moi.nom
    annoncer "NOUVEAU RECORD !"
  fin
fin

quand dit "!record"
  si record = 0 alors
    dire "Pas encore de record. À toi de jouer !"
  sinon
    dire "Record : {chrono(record)} par {record_nom}"
  fin
fin
