/* RoomScript : l'éditeur de script de la room (bouton « Script »). */
(function () {
    'use strict';

    var CH = 'roomscript';
    var WIN = 'roomscript-editor';
    var CHUNK = 6000;
    var api = null;
    var ui = null;
    var parts = null;
    var state = { running: false, tags: {}, tagmode: '' };
    var currentRoom = null;

    var EXAMPLES = {
        'Accueil + compteur': [
            '// Un message d\'accueil et un compteur de visites',
            'visites = 0',
            '',
            'quand entre',
            '  visites += 1',
            '  dire "Bienvenue {moi.nom} ! Tu es le visiteur n°{visites}."',
            'fin',
            ''
        ],
        'Course chronométrée': [
            '// Tags à poser : #depart (ligne de départ) et #arrivee (ligne d\'arrivée)',
            'record = 0',
            'record_nom = ""',
            '',
            'quand marche sur #depart',
            '  moi.debut = maintenant()',
            '  dire "GO ! Chrono lancé."',
            'fin',
            '',
            'quand marche sur #arrivee',
            '  si moi.debut = rien alors stop',
            '  local temps = maintenant() - moi.debut',
            '  moi.debut = rien',
            '  annoncer "{moi.nom} a fini en {chrono(temps)} !"',
            '  si record = 0 ou temps < record alors',
            '    record = temps',
            '    record_nom = moi.nom',
            '    annoncer "NOUVEAU RECORD : {chrono(record)} par {record_nom} !"',
            '  fin',
            'fin',
            ''
        ],
        'Pont aux pièges mouvants': [
            '// Tags : #pont (toutes les dalles du pont), #checkpoint (où on revient)',
            '// 10 dalles au hasard sont piégées, et elles changent toutes les 30 secondes.',
            'pieges = []',
            '',
            'fonction nouveaux_pieges()',
            '  pieges = prendre(melanger(#pont), 10)',
            'fin',
            '',
            'au demarrage',
            '  nouveaux_pieges()',
            'fin',
            '',
            'toutes les 30 secondes',
            '  nouveaux_pieges()',
            '  annoncer "Attention, les pièges du pont ont bougé !"',
            'fin',
            '',
            'quand marche sur pieges',
            '  tp #checkpoint',
            '  dire "BOUM ! Retour au checkpoint."',
            'fin',
            ''
        ],
        'Quiz dans le chat': [
            '// Tape !quiz dans le chat. Le premier qui répond juste marque un point.',
            'questions = [["Capitale de la France ?", "paris"], ["Combien font 7 x 8 ?", "56"], ["Combien de pattes a une araignée ?", "8"]]',
            'q = 0',
            'reponse = ""',
            '',
            'fonction question_suivante()',
            '  q += 1',
            '  si q > longueur(questions) alors',
            '    annoncer "Quiz terminé ! Tape !quiz pour recommencer."',
            '    reponse = ""',
            '    stop',
            '  fin',
            '  annoncer "Question {q} : {questions[q][1]}"',
            '  reponse = questions[q][2]',
            'fin',
            '',
            'quand dit "!quiz"',
            '  q = 0',
            '  annoncer "Le quiz commence !"',
            '  attendre 2',
            '  question_suivante()',
            'fin',
            '',
            'quand dit',
            '  si reponse != "" et minuscules(message) = reponse alors',
            '    reponse = ""',
            '    moi.points += 1',
            '    annoncer "Bravo {moi.nom} ! ({moi.points} point(s))"',
            '    attendre 3',
            '    question_suivante()',
            '  fin',
            'fin',
            ''
        ],
        'Bouton qui ouvre des portes': [
            '// Tags : #bouton (un levier ou un interrupteur), #porte (des portails)',
            'quand clique #bouton',
            '  basculer #porte',
            '  attendre 5',
            '  basculer #porte',
            '  dire "La porte se referme..."',
            'fin',
            ''
        ]
    };

    var HELP = [
        ['Événements', 'quand entre / quand sort\nquand marche sur #tag   (furni dans « furni »)\nquand quitte #tag\nquand clique #tag       (clic ; « cible »)\nquand dit "texte"   ou   quand dit   (texte dans « message »)\nquand touche "gauche"  (gauche droite haut bas espace ; ou quand touche → « touche »)\ntoutes les 5 secondes\nau demarrage\n… et chaque bloc se termine par fin'],
        ['Cibles', '#piege            les furnis nommés piege (:tag piege puis double-clic)\ncase(3, 4)        une case       zone(1, 1, 5, 5)  un rectangle\n"lt_lava"         tous les furnis de ce type\n[#a, case(2,2)]   une liste de cibles'],
        ['Actions', 'dire "texte"            bulle pour le joueur (ou: dire j, "texte")\nannoncer "texte"        bulle pour toute la room\nparler "texte"          le joueur le dit à voix haute\ntp #depart              téléporter (ou: tp j, case(3,4))\neffet 4 / effet 0       effet d\'avatar / enlever\ngeler / liberer / expulser\nbasculer #lampe         état suivant\netat #lampe, 2          état précis\ndeplacer #bloc, 3, 4    déplacer un furni\nlog valeur              écrire dans la console'],
        ['Bots, barres, bandeau', 'z = creer_bot("Zombie", "hd-180-1361.ch-215-1218", case(3, 1))\nmarcher z, case(5, 9)     supprimer z     bots()  (tous les bots du script)\nz.pv = 2   z.bouge   z.case   distance(z, moi)\nquand clique zombies … fin   (clic sur un bot, un joueur ou un furni ; « cible » = ce qui est cliqué)\nbarre z, z.pv, 2            barre de vie au-dessus (furni, joueur ou bot)\nbarre #mur[1], 30, 40, "Mur"   ·   barre z, rien  (enlever)\netiquette z, "♔", "#ffffff"   texte au-dessus (etiquette z, rien pour l\'enlever)\nhud "Vague {vague}"          bandeau en haut de l\'écran pour toute la room\nf = poser("hween13_castleturret1", case(5, 5))   furni temporaire (supprimer f)\nprojectile tour, z, "#ffe066", 6, faux   tir animé (vrai = explosion)\nmenu moi, "achat", "Titre", ["Choix 1", "Choix 2"]  puis  quand choisit "achat" … fin  (« choix » = numéro)'],
        ['Logique', 'si x > 3 alors … sinon si … sinon … fin\nsi cond alors <une instruction>   (sur une ligne)\ntant que cond … fin     repeter 3 fois … fin\npour i de 1 a 10 … fin  pour chaque j dans joueurs … fin\nattendre 2   (secondes ; aussi 500 ms, 1 minute)\nstop · sortir (d\'une boucle) · retour valeur\nfonction nom(a, b) … fin'],
        ['Variables', 'score = 0              globale à la room\nlocal t = 3            seulement dans ce bloc\nmoi.vies = 3           à chaque joueur la sienne\nmoi.nom moi.x moi.y    joueur ;  furni.etat furni.x furni.type\n"Salut {moi.nom} !"    texte avec valeurs dedans\net ou non · = != < > · dans · + - * / %\nListes : [1, 2, 3]   l[1] est le premier'],
        ['Fonctions', 'hasard(1, 6) · hasard(liste) · melanger(l) · prendre(l, n)\nlongueur(x) · ajouter(l, x) · retirer(l, x) · position(l, x)\ntrier(l) · inverser(l) · liste(5) → [1..5]\nmaintenant() · chrono(secondes) → 1:05.3\njoueurs · joueur("pseudo") · sur(j, cible)\nfurnis("type") · furnis_en(x, y) · tag("nom")\narrondi · plancher · abs · min · max · texte · nombre\nminuscules · majuscules · commence · contient'],
        ['Dans le chat', ':tag nom     nommer des furnis par double-clic (:tag seul pour finir)\n:untag       retirer les tags d\'un furni\n:tags        voir les tags      :coords   ta case\n:script      ouvrir l\'éditeur  ·  :script stop / :script start']
    ];

    // Le serveur refuse plus d'un message par 100 ms (anti-flood) : tout passe par une file espacée de 120 ms,
    // sinon les morceaux d'un long script se perdent et la sauvegarde attend pour rien.
    var outbox = [], outTimer = null;

    function pumpOut() {
        if (!outbox.length) {
            outTimer = null;
            return;
        }
        if (api) api.sendChannel(CH, outbox.shift());
        outTimer = setTimeout(pumpOut, 120);
    }

    function send(o) {
        outbox.push(o);
        if (!outTimer) pumpOut();
    }

    function el(tag, css, text) {
        var e = document.createElement(tag);
        if (css) e.style.cssText = css;
        if (text != null) e.textContent = text;
        return e;
    }

    function button(label, cls, onClick) {
        var b = el('button', 'padding:3px 10px;font-size:12px;cursor:pointer;white-space:nowrap', label);
        b.className = cls;
        b.type = 'button';
        b.addEventListener('click', onClick);
        return b;
    }

    // --- éditeur --------------------------------------------------------------------------------
    function build(root) {
        root.style.cssText += ';display:flex;flex-direction:column;gap:6px;padding:8px;font-size:12px;color:#222';
        ['keydown', 'keyup', 'keypress'].forEach(function (t) {
            root.addEventListener(t, function (e) { e.stopPropagation(); });
        });

        var bar = el('div', 'display:flex;gap:6px;align-items:center;flex-wrap:wrap');
        var roomLabel = el('span', 'font-weight:bold;color:#2d6cdf');
        var status = el('span', 'font-weight:bold;margin-right:auto');
        var save = button('▶ Enregistrer et lancer', 'habbo-btn-primary', doSave);
        var stop = button('■ Arrêter', 'habbo-btn-danger', function () { send({ a: 'stop' }); });
        var examples = el('select', 'font-size:12px;padding:2px;max-width:170px');
        var o0 = el('option', '', 'Exemples…');
        o0.value = '';
        examples.appendChild(o0);
        Object.keys(EXAMPLES).forEach(function (k) {
            var o = el('option', '', k);
            o.value = k;
            examples.appendChild(o);
        });
        examples.addEventListener('change', function () {
            var k = examples.value;
            examples.value = '';
            if (!k) return;
            if (text.value.trim() && !window.confirm('Remplacer le script actuel par l\'exemple « ' + k + ' » ?')) return;
            text.value = EXAMPLES[k].join('\n');
            refreshGutter();
        });
        var helpBtn = button('? Aide', 'habbo-btn-secondary', function () {
            help.style.display = help.style.display === 'none' ? 'block' : 'none';
        });
        var checkBtn = button('✓ Vérifier', 'habbo-btn-secondary', function () { upload('check'); addLog('info', 'vérification…'); });
        var testBtn = button('🧪 Tester', 'habbo-btn-secondary', function () { upload('test'); addLog('info', 'tests en cours…'); });
        var aiBtn = button('🤖 Copier pour l\'IA', 'habbo-btn-secondary', function () { send({ a: 'export' }); addLog('info', 'préparation du contexte pour ton IA…'); });
        aiBtn.title = 'Copie le plan, les furnis, les tags, le script, la console et la référence du langage : colle-le dans ton IA';
        bar.append(roomLabel, status, examples, helpBtn, aiBtn, checkBtn, testBtn, stop, save);

        var help = el('div', 'display:none;max-height:260px;overflow:auto;background:#fffbe6;border:1px solid #d9c98a;border-radius:4px;padding:6px');
        HELP.forEach(function (h) {
            help.appendChild(el('div', 'font-weight:bold;margin-top:4px', h[0]));
            help.appendChild(el('pre', 'margin:0;font:11px/1.35 Menlo,Consolas,monospace;white-space:pre-wrap', h[1]));
        });

        var wrap = el('div', 'display:flex;height:360px;border:1px solid #444;border-radius:4px;overflow:hidden;background:#1e1f29');
        var gutter = el('div', 'padding:6px 4px;min-width:30px;text-align:right;color:#6b6f85;background:#181922;font:12px/18px Menlo,Consolas,monospace;overflow:hidden;user-select:none');
        var text = el('textarea', 'flex:1;resize:none;border:0;outline:0;padding:6px 8px;background:#1e1f29;color:#e6e6f0;font:12px/18px Menlo,Consolas,monospace;white-space:pre;overflow:auto;tab-size:2');
        text.spellcheck = false;
        text.setAttribute('autocomplete', 'off');
        text.setAttribute('autocapitalize', 'off');
        text.placeholder = '// Écris ton script ici, ou choisis un exemple.\n\nquand entre\n  dire "Salut {moi.nom} !"\nfin';
        wrap.append(gutter, text);

        var errLine = el('div', 'display:none;color:#b00020;font-weight:bold');

        var tagsRow = el('div', 'display:flex;gap:6px;align-items:center;flex-wrap:wrap');
        var tagInput = el('input', 'width:110px;font-size:12px;padding:2px 4px');
        tagInput.placeholder = 'nom du tag';
        var tagBtn = button('Nommer des furnis', 'habbo-btn-secondary', function () {
            if (state.tagmode && state.tagmode !== '-') send({ a: 'tagmode', tag: '' });
            else if (tagInput.value.trim()) send({ a: 'tagmode', tag: tagInput.value.trim() });
            else tagInput.focus();
        });
        var untagBtn = button('Effacer des tags', 'habbo-btn-secondary', function () {
            send({ a: 'tagmode', tag: state.tagmode === '-' ? '' : '-' });
        });
        var chips = el('span', 'display:flex;gap:4px;flex-wrap:wrap');
        tagsRow.append(el('b', '', 'Tags :'), chips, tagInput, tagBtn, untagBtn);
        var tagHint = el('div', 'display:none;color:#0a5;font-weight:bold');

        var cons = el('div', 'height:110px;overflow:auto;background:#111;color:#ddd;border-radius:4px;padding:4px 6px;font:11px/1.4 Menlo,Consolas,monospace');

        root.append(bar, help, wrap, errLine, tagsRow, tagHint, cons);

        var errorAt = 0;

        function refreshGutter() {
            var n = text.value.split('\n').length;
            var html = '';
            for (var i = 1; i <= n; i++) {
                html += i === errorAt
                    ? '<div style="background:#b00020;color:#fff;border-radius:2px">' + i + '</div>'
                    : '<div>' + i + '</div>';
            }
            gutter.innerHTML = html;
            gutter.scrollTop = text.scrollTop;
        }

        text.addEventListener('input', refreshGutter);
        text.addEventListener('scroll', function () { gutter.scrollTop = text.scrollTop; });
        text.addEventListener('keydown', function (e) {
            if ((e.ctrlKey || e.metaKey) && (e.key === 's' || e.key === 'Enter')) {
                e.preventDefault();
                doSave();
                return;
            }
            if (e.key === 'Tab') {
                e.preventDefault();
                insert('  ');
                return;
            }
            if (e.key === 'Enter') {
                // garde l'indentation, et la creuse après un début de bloc
                var start = text.selectionStart;
                var before = text.value.slice(0, start);
                var line = before.slice(before.lastIndexOf('\n') + 1);
                var indent = (line.match(/^\s*/) || [''])[0];
                var opens = /^\s*(quand|toutes|au demarrage|au démarrage|fonction|tant|pour|repeter|répéter|sinon)\b/i.test(line)
                    || (/^\s*si\b/i.test(line) && /alors\s*$/i.test(line));
                e.preventDefault();
                insert('\n' + indent + (opens ? '  ' : ''));
            }
        });

        function insert(s) {
            var a = text.selectionStart, b = text.selectionEnd;
            text.value = text.value.slice(0, a) + s + text.value.slice(b);
            text.selectionStart = text.selectionEnd = a + s.length;
            refreshGutter();
        }

        function upload(action) {
            var src = text.value;
            var n = Math.max(1, Math.ceil(src.length / CHUNK));
            if (n > 1) addLog('info', 'envoi du script en ' + n + ' morceaux…');
            for (var i = 0; i < n; i++) send({ a: action, i: i, n: n, s: src.slice(i * CHUNK, (i + 1) * CHUNK) });
            setError(0, '');
        }

        function doSave() {
            upload('save');
            addLog('info', 'enregistrement…');
        }

        function setError(line, msg) {
            errorAt = line || 0;
            errLine.style.display = msg ? 'block' : 'none';
            errLine.textContent = msg ? '✖ ' + (line ? 'Ligne ' + line + ' : ' : '') + msg : '';
            refreshGutter();
            if (line) {
                var lines = text.value.split('\n');
                var pos = 0;
                for (var i = 0; i < line - 1 && i < lines.length; i++) pos += lines[i].length + 1;
                text.focus();
                text.setSelectionRange(pos, pos + (lines[line - 1] || '').length);
                text.scrollTop = Math.max(0, (line - 5) * 18);
            }
        }

        function addLog(lvl, msg) {
            var colors = { err: '#ff6b6b', warn: '#ffcc66', ok: '#7ee787', log: '#9ecbff', info: '#aaa' };
            var d = new Date();
            var row = el('div', 'color:' + (colors[lvl] || '#ddd') + ';white-space:pre-wrap');
            row.textContent = ('0' + d.getHours()).slice(-2) + ':' + ('0' + d.getMinutes()).slice(-2) + ':'
                + ('0' + d.getSeconds()).slice(-2) + '  ' + msg;
            cons.appendChild(row);
            while (cons.childNodes.length > 200) cons.removeChild(cons.firstChild);
            cons.scrollTop = cons.scrollHeight;
        }

        function render() {
            status.textContent = state.running ? '● Script en marche' : '○ Script arrêté';
            status.style.color = state.running ? '#0a7d2c' : '#888';
            chips.innerHTML = '';
            var names = Object.keys(state.tags || {});
            if (!names.length) chips.appendChild(el('i', 'color:#888', 'aucun'));
            names.forEach(function (k) {
                var c = el('span', 'background:#2d6cdf;color:#fff;border-radius:10px;padding:1px 8px;cursor:pointer',
                    '#' + k + ' (' + state.tags[k] + ')');
                c.title = 'Cliquer pour insérer #' + k + ' dans le script';
                c.addEventListener('click', function () { text.focus(); insert('#' + k); });
                chips.appendChild(c);
            });
            var m = state.tagmode;
            tagBtn.textContent = m && m !== '-' ? 'Terminer #' + m : 'Nommer des furnis';
            untagBtn.textContent = m === '-' ? 'Terminer l\'effacement' : 'Effacer des tags';
            tagHint.style.display = m ? 'block' : 'none';
            tagHint.textContent = m === '-'
                ? '➜ Double-clique sur un furni pour lui retirer ses tags.'
                : m ? '➜ Double-clique sur les furnis à nommer #' + m + ' (re-double-clic pour retirer).' : '';
        }

        function setRoom(r) {
            var changed = currentRoom !== null && currentRoom !== r.id;
            currentRoom = r.id;
            roomLabel.textContent = '« ' + r.name + ' »';
            if (changed) {
                cons.innerHTML = '';
                setError(0, '');
                text.value = '';
                refreshGutter();
            }
            save.disabled = stop.disabled = !r.canEdit;
            text.readOnly = !r.canEdit;
            if (!r.canEdit) {
                text.value = '';
                refreshGutter();
                state = { running: false, tags: {}, tagmode: '' };
                render();
                status.textContent = 'pas de droits ici';
                addLog('err', 'Seul le propriétaire de « ' + r.name + ' » (ou quelqu\'un avec des droits) peut voir et modifier son script.');
            }
        }

        refreshGutter();
        render();
        return { text: text, setError: setError, addLog: addLog, render: render, refreshGutter: refreshGutter, setRoom: setRoom };
    }

    var exportParts = null;

    // copie dans le presse-papiers ; sinon (hôtel en http) une fenêtre avec le texte déjà sélectionné
    function copyText(t) {
        var done = function () { if (ui) ui.addLog('ok', 'copié ! (' + Math.round(t.length / 1000) + ' k caractères) : colle-le dans ton IA, puis colle sa réponse ici.'); };
        var fallback = function () {
            var ta = el('textarea', 'position:fixed;left:-9999px;top:0');
            ta.value = t;
            document.body.appendChild(ta);
            ta.select();
            var ok = false;
            try { ok = document.execCommand('copy'); } catch (e) { ok = false; }
            ta.remove();
            if (ok) { done(); return; }
            var root = api.createWindow('roomscript-export', 'Contexte pour ton IA', 620);
            if (!root) return;
            root.style.cssText += ';display:flex;flex-direction:column;gap:6px;padding:8px';
            root.appendChild(el('div', '', 'Sélectionne tout (Cmd/Ctrl+A) et copie (Cmd/Ctrl+C), puis colle dans ton IA.'));
            var area = el('textarea', 'height:380px;font:11px/1.4 Menlo,Consolas,monospace');
            area.value = t;
            ['keydown', 'keyup', 'keypress'].forEach(function (ty) { root.addEventListener(ty, function (e) { e.stopPropagation(); }); });
            root.appendChild(area);
            setTimeout(function () { area.focus(); area.select(); }, 50);
        };
        if (navigator.clipboard && window.isSecureContext) navigator.clipboard.writeText(t).then(done, fallback);
        else fallback();
    }

    function watchClose() {
        var overlay = document.getElementById('octane-plugin-window-' + WIN);
        if (!overlay || !overlay.parentNode) return;
        var parent = overlay.parentNode;
        var obs = new MutationObserver(function () {
            if (!document.getElementById('octane-plugin-window-' + WIN)) {
                obs.disconnect();
                ui = null;
                send({ a: 'close' });
            }
        });
        obs.observe(parent, { childList: true });
    }

    function open() {
        if (ui && document.getElementById('octane-plugin-window-' + WIN)) {
            send({ a: 'open' }); // déjà ouverte : on recharge le script de la room actuelle
            return;
        }
        currentRoom = null;
        var root = api.createWindow(WIN, 'Script de la room', 780);
        if (!root) return;
        parts = null;
        ui = build(root);
        watchClose();
        send({ a: 'open' });
    }

    // --- barres de vie et bandeau (visibles par tous les joueurs de la room) --------------------
    var overlay = { room: 0, hud: '', bars: [], keys: false };
    var layer = null, hudEl = null, barEls = {}, looping = false;

    function barColor(r) {
        return r > 0.6 ? '#3ccf4e' : r > 0.3 ? '#f0b429' : '#e5484d';
    }

    function ensureLayer() {
        if (layer && document.body.contains(layer)) return;
        layer = el('div', 'position:fixed;left:0;top:0;width:0;height:0;z-index:40;pointer-events:none');
        hudEl = el('div', 'position:fixed;left:50%;top:64px;transform:translateX(-50%);display:none;padding:6px 16px;'
            + 'background:rgba(20,20,28,.82);color:#fff;font:bold 15px/1.3 Ubuntu,Arial,sans-serif;border-radius:8px;'
            + 'border:2px solid rgba(255,255,255,.25);text-shadow:0 1px 2px #000;white-space:pre;text-align:center');
        layer.appendChild(hudEl);
        document.body.appendChild(layer);
        barEls = {};
    }

    function currentRoomId() {
        try {
            var s = api.getRoomSession();
            return s ? s.roomId : 0;
        } catch (e) {
            return 0;
        }
    }

    function renderOverlay() {
        ensureLayer();
        var here = currentRoomId() === overlay.room;
        hudEl.style.display = here && overlay.hud ? 'block' : 'none';
        hudEl.textContent = overlay.hud || '';
        var keep = {};
        (here ? overlay.bars : []).forEach(function (b) {
            var key = b.c + ':' + b.id + ':' + (b.k || 'b');
            keep[key] = true;
            var e = barEls[key];
            if (b.k === 'l') {
                // étiquette : un texte au-dessus de l'objet
                if (!e) {
                    e = el('div', 'position:fixed;transform:translate(-50%,-100%);font:bold 22px/1 "Segoe UI Symbol","Apple Symbols",Ubuntu,Arial,sans-serif;white-space:nowrap');
                    layer.appendChild(e);
                    barEls[key] = e;
                }
                e.textContent = b.l;
                e.style.color = b.col || '#fff';
                var dark = /^#?(0|1|2|3)/.test((b.col || '#fff').replace('#', ''));
                e.style.textShadow = dark ? '0 0 3px #fff,0 0 3px #fff,0 0 2px #fff' : '0 0 3px #000,0 0 3px #000,0 0 2px #000';
                return;
            }
            if (!e) {
                e = el('div', 'position:fixed;transform:translate(-50%,-100%);display:flex;flex-direction:column;align-items:center;gap:1px');
                e.label = el('div', 'font:bold 10px/1 Ubuntu,Arial,sans-serif;color:#fff;text-shadow:0 0 2px #000,0 0 2px #000;white-space:nowrap');
                var track = el('div', 'width:44px;height:7px;background:#222;border:1px solid #000;border-radius:3px;overflow:hidden;box-shadow:0 1px 2px rgba(0,0,0,.5)');
                e.fill = el('div', 'height:100%;transition:width .2s,background .2s');
                track.appendChild(e.fill);
                if (b.c === 10) track.style.width = '90px'; // barre plus large pour un furni (barrière…)
                e.append(e.label, track);
                layer.appendChild(e);
                barEls[key] = e;
            }
            var r = b.m > 0 ? Math.max(0, Math.min(1, b.v / b.m)) : 0;
            e.fill.style.width = Math.round(r * 100) + '%';
            e.fill.style.background = barColor(r);
            var v = Math.round(b.v * 10) / 10, m = Math.round(b.m * 10) / 10;
            e.label.textContent = (b.l ? b.l + ' ' : '') + v + '/' + m;
        });
        Object.keys(barEls).forEach(function (k) {
            if (!keep[k]) {
                barEls[k].remove();
                delete barEls[k];
            }
        });
        if (!looping && Object.keys(barEls).length) {
            looping = true;
            requestAnimationFrame(follow);
        }
    }

    // place chaque barre au-dessus de son objet, à chaque image
    function follow() {
        var keys = Object.keys(barEls);
        if (!keys.length || currentRoomId() !== overlay.room) {
            looping = false;
            if (currentRoomId() !== overlay.room) renderOverlay();
            return;
        }
        var engine = api.getRoomEngine();
        var roomId = overlay.room;
        keys.forEach(function (k) {
            var parts = k.split(':');
            var e = barEls[k];
            var rect = null;
            try {
                rect = engine.getRoomObjectBoundingRectangle(roomId, +parts[1], +parts[0], 1);
            } catch (err) {
                rect = null;
            }
            if (!rect) {
                e.style.display = 'none';
                return;
            }
            e.style.display = parts[2] === 'l' ? 'block' : 'flex';
            e.style.left = Math.round(rect.x + rect.width / 2) + 'px';
            e.style.top = Math.round(rect.y - (parts[2] === 'l' && barEls[parts[0] + ':' + parts[1] + ':b'] ? 22 : 4)) + 'px';
        });
        requestAnimationFrame(follow);
    }

    // --- clavier : flèches et espace envoyés au script quand il a un « quand touche » -----------
    var KEYMAP = { ArrowLeft: 'gauche', ArrowRight: 'droite', ArrowUp: 'haut', ArrowDown: 'bas', ' ': 'espace', Spacebar: 'espace' };
    var keyQueue = [], keyTimer = null;

    function typingTarget(t) {
        if (!t || !t.tagName) return false;
        if (t.closest && t.closest('#octane-plugin-window-' + WIN)) return true;
        if (t.isContentEditable || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT') return true;
        // le champ du chat : on ne prend les touches que s'il est vide
        if (t.tagName === 'INPUT') return !!t.value;
        return false;
    }

    function pumpKeys() {
        if (!keyQueue.length) {
            keyTimer = null;
            return;
        }
        if (outbox.length < 3) send({ a: 'key', k: keyQueue.shift() });
        else keyQueue.shift();
        keyTimer = setTimeout(pumpKeys, 120);
    }

    window.addEventListener('keydown', function (e) {
        if (!overlay.keys || currentRoomId() !== overlay.room) return;
        var k = KEYMAP[e.key];
        if (!k || e.ctrlKey || e.metaKey || e.altKey || typingTarget(e.target)) return;
        e.preventDefault();
        e.stopPropagation();
        if (keyQueue.length < 4) keyQueue.push(k);
        if (!keyTimer) pumpKeys();
    }, true);

    // --- projectiles : un point qui file d'un objet à un autre (la cible peut bouger) ---------------
    function objectPoint(key, roomId, high) {
        var p = key.split(':');
        var r = null;
        try {
            r = api.getRoomEngine().getRoomObjectBoundingRectangle(roomId, +p[1], +p[0], 1);
        } catch (e) {
            r = null;
        }
        if (!r) return null;
        return { x: r.x + r.width / 2, y: r.y + r.height * (high ? 0.15 : 0.45) };
    }

    function playFx(d) {
        if (currentRoomId() !== d.room) return;
        ensureLayer();
        var start = objectPoint(d.a, d.room, true);
        if (!start) return;
        var size = d.size || 6;
        var dot = el('div', 'position:fixed;width:' + size + 'px;height:' + size + 'px;margin:-' + size / 2 + 'px 0 0 -' + size / 2 + 'px;'
            + 'border-radius:50%;background:' + d.col + ';box-shadow:0 0 ' + (size + 4) + 'px ' + d.col + ',0 0 2px #000;pointer-events:none');
        layer.appendChild(dot);
        var t0 = performance.now();
        var ms = 260;
        var last = start;
        function step(now) {
            var end = objectPoint(d.b, d.room, false) || last;
            last = end;
            var k = Math.min(1, (now - t0) / ms);
            var arc = Math.sin(k * Math.PI) * (d.boom ? 40 : 12);   // une petite parabole
            dot.style.left = (start.x + (end.x - start.x) * k) + 'px';
            dot.style.top = (start.y + (end.y - start.y) * k - arc) + 'px';
            if (k < 1) {
                requestAnimationFrame(step);
                return;
            }
            dot.remove();
            var burst = d.boom ? 46 : size * 2.6;
            var ring = el('div', 'position:fixed;left:' + end.x + 'px;top:' + end.y + 'px;width:' + burst + 'px;height:' + burst + 'px;'
                + 'margin:-' + burst / 2 + 'px 0 0 -' + burst / 2 + 'px;border-radius:50%;pointer-events:none;'
                + 'background:radial-gradient(circle,' + (d.boom ? '#fff3b0,#ff8c1a 45%,rgba(255,60,0,0) 70%' : '#ffffff,' + d.col + ' 40%,rgba(0,0,0,0) 70%') + ');'
                + 'transition:transform .25s ease-out,opacity .25s ease-out;transform:scale(.3);opacity:1');
            layer.appendChild(ring);
            requestAnimationFrame(function () {
                ring.style.transform = 'scale(1.2)';
                ring.style.opacity = '0';
            });
            setTimeout(function () { ring.remove(); }, 300);
        }
        requestAnimationFrame(step);
    }

    // --- fenêtre de choix (commande « menu ») ------------------------------------------------------
    function showMenu(d) {
        var id = 'roomscript-menu';
        var root = api.createWindow(id, d.title || 'Choix', 320);
        if (!root) return;
        root.style.cssText += ';display:flex;flex-direction:column;gap:6px;padding:10px';
        (d.options || []).forEach(function (label, i) {
            var b = button(label, i === (d.options.length - 1) && /annuler/i.test(label) ? 'habbo-btn-secondary' : 'habbo-btn-primary', function () {
                api.destroyWindow(id);
                send({ a: 'menu', id: d.id, i: i + 1, l: label });
            });
            b.style.cssText += ';white-space:normal;text-align:left;padding:6px 10px;font-size:13px';
            root.appendChild(b);
        });
    }

    function onMessage(data) {
        if (!data || typeof data.t !== 'string') return;
        if (data.t === 'fx') {
            playFx(data);
            return;
        }
        if (data.t === 'menu') {
            showMenu(data);
            return;
        }
        if (data.t === 'overlay') {
            overlay = { room: data.room, hud: data.hud || '', bars: data.bars || [], keys: !!data.keys };
            renderOverlay();
            return;
        }
        if (data.t === 'open') {
            open();
            return;
        }
        if (!ui) return;
        switch (data.t) {
            case 'src':
                if (!parts || parts.length !== data.n || data.i === 0) parts = new Array(data.n);
                parts[data.i] = data.s;
                for (var i = 0; i < parts.length; i++) if (parts[i] == null) return;
                ui.text.value = parts.join('');
                parts = null;
                ui.refreshGutter();
                break;
            case 'room':
                ui.setRoom(data);
                break;
            case 'state':
                state = data;
                ui.render();
                break;
            case 'log':
                ui.addLog(data.lvl, data.msg);
                break;
            case 'saved':
                if (data.ok) ui.addLog('ok', 'enregistré ✔');
                else {
                    ui.setError(data.line || 0, data.msg || 'erreur');
                    ui.addLog('err', (data.line ? 'ligne ' + data.line + ' : ' : '') + (data.msg || 'erreur'));
                }
                break;
            case 'export':
                if (!exportParts || exportParts.length !== data.n || data.i === 0) exportParts = new Array(data.n);
                exportParts[data.i] = data.s;
                for (var k = 0; k < exportParts.length; k++) if (exportParts[k] == null) return;
                copyText(exportParts.join(''));
                exportParts = null;
                break;
            case 'denied':
                ui.addLog('err', 'Seul le propriétaire de la room (ou quelqu\'un avec des droits) peut modifier son script.');
                break;
        }
    }

    window.OctanePlugins.register({
        name: 'roomscript',
        label: 'Script',
        icon: 'icon-wired',
        onInit: function (a) {
            api = a;
            api.onChannel(CH, function (data) { onMessage(data); });
        },
        onOpen: open,
        onClose: function () {
            if (api) api.destroyWindow(WIN);
            ui = null;
        }
    });
})();
