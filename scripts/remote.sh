#!/bin/bash
# Variables communes des scripts « distants » : on compile et on teste sur le serveur de l'émulateur via SSH.
# Mets tes valeurs dans un fichier .env à la racine (jamais commité), par exemple :
#   RS_HOST=ubuntu@mon-serveur
#   RS_KEY=~/.ssh/ma_cle
#   RS_POLARIS=/var/www/emulator/Emulator          # dossier de l'émulateur (target/ et plugins/)
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
[ -f "$ROOT/.env" ] && . "$ROOT/.env"
: "${RS_HOST:?définis RS_HOST dans .env (ex. ubuntu@mon-serveur)}"
RS_POLARIS="${RS_POLARIS:-/var/www/emulator/Emulator}"
SSH_OPTS=(-o ControlMaster=auto -o "ControlPath=/tmp/roomscript-ssh-%r@%h" -o ControlPersist=4h)
[ -n "$RS_KEY" ] && SSH_OPTS=(-i "${RS_KEY/#\~/$HOME}" "${SSH_OPTS[@]}")
rs_ssh() { ssh "${SSH_OPTS[@]}" "$RS_HOST" "$@"; }
rs_sync() { rsync -a --delete --exclude .git --exclude .env -e "ssh ${SSH_OPTS[*]}" "$ROOT/" "$RS_HOST:roomscript/"; }
