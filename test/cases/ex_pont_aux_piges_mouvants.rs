// Tags : #pont (toutes les dalles du pont), #checkpoint (où on revient)
// 10 dalles au hasard sont piégées, et elles changent toutes les 30 secondes.
pieges = []

fonction nouveaux_pieges()
  pieges = prendre(melanger(#pont), 10)
fin

au demarrage
  nouveaux_pieges()
fin

toutes les 30 secondes
  nouveaux_pieges()
  annoncer "Attention, les pièges du pont ont bougé !"
fin

quand marche sur pieges
  tp #checkpoint
  dire "BOUM ! Retour au checkpoint."
fin
