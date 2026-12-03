#!/bin/bash
# Compile RoomScript.jar.
#   Sur une machine qui a Java 25 et le jar de Polaris :  POLARIS_JAR=/chemin/Polaris-x.y.z-jar-with-dependencies.jar ./build.sh
#   Sur le serveur de l'émulateur, depuis ton poste (voir scripts/remote.sh) :  ./build.sh --remote [--no-install]
set -e
cd "$(dirname "$0")"

if [ "$1" = "--remote" ]; then
  . scripts/remote.sh
  rs_sync
  rs_ssh "MODE=$2 RS_POLARIS=$RS_POLARIS bash -s" <<'REMOTE'
set -e; cd roomscript
JAR=$(ls "$RS_POLARIS"/target/Polaris-*-jar-with-dependencies.jar | head -1)
POLARIS_JAR="$JAR" ./build.sh
if [ "$MODE" != "--no-install" ]; then
  sudo install -o emulator -g emulator -m 644 RoomScript.jar "$RS_POLARIS/plugins/RoomScript.jar"
  echo "installé dans $RS_POLARIS/plugins (redémarre l'émulateur)"
fi
REMOTE
  exit 0
fi

: "${POLARIS_JAR:?indique le jar de Polaris : POLARIS_JAR=…/Polaris-x.y.z-jar-with-dependencies.jar ./build.sh}"
rm -rf out && mkdir -p out/client
javac -nowarn -encoding UTF-8 --release 25 -cp "$POLARIS_JAR" -d out src/roomscript/*.java
cp plugin.json out/
cp res/client/roomscript.js out/client/
cp res/IA.md out/IA.md
(cd out && jar cf ../RoomScript.jar .)
echo "RoomScript.jar prêt"
