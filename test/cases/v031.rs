// 0.3.1 : look et costumes
test "look et costume"
  verifier moi.look != rien, "le look d'un joueur"
  costume moi, "hd-180-1361.ch-215-1218.lg-275-110"
  verifier moi.costume = "hd-180-1361.ch-215-1218.lg-275-110", "costume"
  costume moi, rien
  verifier moi.costume = rien, "enlevé"
  local z = creer_bot("Clone", moi.look, case(1, 1))
  verifier z.look != rien, "le look d'un bot"
fin
