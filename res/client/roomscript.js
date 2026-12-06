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
        ['Panneaux, images, sons', 'panneau moi, "role", "Ton rôle", [carte("Voyante", "img:voyante", "Chaque nuit…"), bouton("OK")]\n  → quand choisit "role" … fin   (choix = n° du bouton, 0 = fermé)   ·   panneau j, "role", rien  (fermer)\n  options : "fixe" (pas de ×) "large" "etroit" "modal" "retourner" (cartes retournées) "garder" "haut" "bas"\néléments : carte(titre, image, texte, "#coul") · image("img:nom") · ligne("texte", "grand") · bouton("OK") ou bouton(carte(…))\n           rangee([…]) · jauge(v, max, "PV") · minuteur(30) · avatar(j, "légende")  ·  un texte seul = une ligne\nimages : "img:nom" (bibliothèque, « :script media ») · un emoji "🐺" · "https://…" (rangs autorisés)\nvoile "#0a0a30", 0.7, 2   (toute la room ; voile rien)   ·   flash "#ff0000"   ·   secouer\nbanniere "LA NUIT TOMBE", 3   ·   son "son:hurlement", 80\nparticules golem, "explosion"  (etincelles fumee feu confettis coeurs bulles etoiles magie eclaboussures)   ·   meteo "neige" / meteo rien   ·   musique "son:nuit", 40 / musique rien\n(voile, flash, secouer, banniere, son, musique : toute la room ; un joueur en premier pour lui seul)'],
        ['Sprites, clics, sauvegarde, dictionnaires', 's = sprite("img:soldat", case(5, 5))   (ou un emoji "🌲" ; sprite(image, case, taille))\ndeplacer s, case(8, 5), 0.6   (glisse en 0,6 s)  ·  supprimer s  ·  sprites()\ns.image = "🔥"  s.taille = 1.5  s.hauteur = 1  s.visible = faux  s.pour = [moi]  s.cliquable = vrai\nquand clique s … fin   ·   barre s, 3, 5   ·   etiquette s, "Roi"\nquand clique case … fin   (cible = la case cliquée)   ·   marcher_au_clic faux  (le clic ne fait plus marcher)\nsauver(moi, "niveau", 3) · charger(moi, "niveau", 1) · sauver("record", 42) · effacer(moi, "niveau")\nclassement("score", 10) → [[nom, score], …]   (classement("temps", 10, "croissant"))\nd = {pv: 10, nom: "Rex"}   d.pv -= 1   d["nom"]   cles(d)   valeurs(d)   "pv" dans d   pour chaque k dans d\nj.look (son look) · creer_bot("Clone", j.look, case) · costume j, autre.look · costume j, rien (vrai look)'],
        ['DOOM sur la télé', 'ecran3d furnis("ads_mtv_bigtv")  → la télé où passe DOOM (marges : ecran3d tele, {haut: 0.12, bas: 0.12})\ndoom vrai  (les démos)   ·   doom moi, {carte: "E1M1", niveau: 3}  (moi joue, la room regarde)   ·   doom rien\nmoi.assis   ·   moi.en3d  (il joue)   ·   quand quitte vue3d … fin  (il s’est levé avec Échap)   ·   exemple : Le Salon DOOM'],
        ['Logique', 'si x > 3 alors … sinon si … sinon … fin\nsi cond alors <une instruction>   (sur une ligne)\ntant que cond … fin     repeter 3 fois … fin\npour i de 1 a 10 … fin  pour chaque j dans joueurs … fin\nattendre 2   (secondes ; aussi 500 ms, 1 minute)\nstop · sortir (d\'une boucle) · retour valeur\nfonction nom(a, b) … fin'],
        ['Variables', 'score = 0              globale à la room\nlocal t = 3            seulement dans ce bloc\nmoi.vies = 3           à chaque joueur la sienne\nmoi.nom moi.x moi.y    joueur ;  furni.etat furni.x furni.type\n"Salut {moi.nom} !"    texte avec valeurs dedans\net ou non · = != < > · dans · + - * / %\nListes : [1, 2, 3]   l[1] est le premier'],
        ['Fonctions', 'hasard(1, 6) · hasard(liste) · melanger(l) · prendre(l, n)\nlongueur(x) · ajouter(l, x) · retirer(l, x) · position(l, x)\ntrier(l) · inverser(l) · liste(5) → [1..5]\nmaintenant() · chrono(secondes) → 1:05.3\njoueurs · joueur("pseudo") · sur(j, cible)\nfurnis("type") · furnis_en(x, y) · tag("nom")\narrondi · plancher · abs · min · max · texte · nombre\nminuscules · majuscules · commence · contient'],
        ['Dans le chat', ':tag nom     nommer des furnis par double-clic (:tag seul pour finir)\n:untag       retirer les tags d\'un furni\n:tags        voir les tags      :coords   ta case\n:script      ouvrir l\'éditeur  ·  :script stop / :script start\n:monde lien  au bord de la room, puis au bord de la voisine : on passe de l\'une à l\'autre en marchant  ·  :monde (liste)\n:fresque creer 64x40  puis double-clic sur un furni : une toile de pixels pour toute la room  ·  :fresque (aide)']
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
                rect = parts[0] === '-1' ? sprRect(parts[1]) : engine.getRoomObjectBoundingRectangle(roomId, +parts[1], +parts[0], 1);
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
            r = p[0] === '-1' ? sprRect(p[1]) : api.getRoomEngine().getRoomObjectBoundingRectangle(roomId, +p[1], +p[0], 1);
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

    // --- médias : images et sons envoyés par le serveur (jamais chargés depuis un autre site) -------------
    var MIME_OK = /^(image\/(png|jpeg|gif)|audio\/(mpeg|ogg|wav|mp4))$/;
    var media = {};            // clé → { h, url, waiters, asking, parts, got, err, errAt }
    var mediaAsk = [], mediaAskTimer = null;
    var idb = null, idbWait = null;

    function idbOpen(cb) {
        if (idb) return cb(idb);
        if (idbWait === false) return cb(null);
        if (idbWait) { idbWait.push(cb); return; }
        idbWait = [cb];
        var finished = false;
        var done = function (db) {
            if (finished) return;
            finished = true;
            var w = idbWait;
            idb = db;
            idbWait = db ? null : false;
            w.forEach(function (f) { try { f(db); } catch (e) { /* rien */ } });
        };
        // certains navigateurs (navigation privée, page locale) ne répondent jamais : on s'en passe
        setTimeout(function () { done(null); }, 1500);
        try {
            var r = window.indexedDB.open('roomscript-media', 1);
            r.onupgradeneeded = function () { r.result.createObjectStore('m'); };
            r.onsuccess = function () { done(r.result); };
            r.onerror = function () { done(null); };
            r.onblocked = function () { done(null); };
        } catch (e) {
            done(null);
        }
    }

    function idbGet(h, cb) {
        var answered = false;
        var once = function (v) {
            if (answered) return;
            answered = true;
            cb(v);
        };
        setTimeout(function () { once(null); }, 2500);
        idbOpen(function (db) {
            if (!db) return once(null);
            try {
                var q = db.transaction('m').objectStore('m').get(h);
                q.onsuccess = function () { once(q.result instanceof Blob ? q.result : null); };
                q.onerror = function () { once(null); };
            } catch (e) {
                once(null);
            }
        });
    }

    function idbPut(h, blob) {
        idbOpen(function (db) {
            if (!db) return;
            try { db.transaction('m', 'readwrite').objectStore('m').put(blob, h); } catch (e) { /* quota : tant pis */ }
        });
    }

    function flushAsk() {
        mediaAskTimer = null;
        while (mediaAsk.length) send({ a: 'media', k: mediaAsk.splice(0, 20) });
    }

    function mediaDone(e, url, err) {
        e.asking = false;
        var w = e.waiters;
        e.waiters = [];
        w.forEach(function (f) { try { f(url, err); } catch (x) { /* rien */ } });
    }

    function mediaReady(e, blob, h) {
        if (e.url) { try { URL.revokeObjectURL(e.url); } catch (x) { /* rien */ } }
        e.h = h;
        e.url = URL.createObjectURL(blob);
        e.err = null;
        mediaDone(e, e.url, null);
    }

    /** cb(url) quand le média est là, cb(null, erreur) sinon. ref = { m: clé, h: empreinte (si connue) } */
    function getMedia(ref, cb) {
        if (!ref || typeof ref.m !== 'string') return cb(null, 'aucun');
        var e = media[ref.m];
        if (e && e.url && (!ref.h || e.h === ref.h)) return cb(e.url);
        if (!e) e = media[ref.m] = { h: null, url: null, waiters: [], asking: false, parts: null, got: 0, err: null, errAt: 0 };
        if (e.err && !e.asking && Date.now() - e.errAt < 30000) return cb(null, e.err);
        e.waiters.push(cb);
        if (e.asking) return;
        e.asking = true;
        e.err = null;
        var ask = function () {
            mediaAsk.push(ref.m);
            if (!mediaAskTimer) mediaAskTimer = setTimeout(flushAsk, 40);
        };
        if (ref.h) {
            idbGet(ref.h, function (blob) {
                if (blob) mediaReady(e, blob, ref.h);
                else ask();
            });
        } else {
            ask();
        }
    }

    function onMediaMsg(d) {
        var e = media[d.k];
        if (!e || !e.asking) return;
        if (d.err) {
            e.err = String(d.err);
            e.errAt = Date.now();
            e.parts = null;
            mediaDone(e, null, e.err);
            return;
        }
        if (typeof d.n !== 'number' || d.n < 1 || d.n > 400 || typeof d.i !== 'number' || d.i < 0 || d.i >= d.n) return;
        if (!e.parts || e.parts.length !== d.n || e.ph !== d.h) {
            e.parts = new Array(d.n);
            e.ph = d.h;
            e.got = 0;
        }
        if (e.parts[d.i] == null) {
            e.parts[d.i] = String(d.s || '');
            e.got++;
        }
        if (e.got < d.n) return;
        var b64 = e.parts.join('');
        e.parts = null;
        try {
            var bin = atob(b64), arr = new Uint8Array(bin.length);
            for (var i = 0; i < bin.length; i++) arr[i] = bin.charCodeAt(i);
            var blob = new Blob([arr], { type: MIME_OK.test(d.mime) ? d.mime : 'application/octet-stream' });
            if (typeof d.h === 'string') idbPut(d.h, blob);
            mediaReady(e, blob, d.h);
        } catch (x) {
            e.err = 'illisible';
            e.errAt = Date.now();
            mediaDone(e, null, e.err);
        }
    }

    // --- styles des panneaux et effets ------------------------------------------------------------
    var COLOR_OK = /^(#[0-9a-fA-F]{3,8}|[a-zA-Z]{3,20})$/;

    function col(c, dflt) {
        return typeof c === 'string' && COLOR_OK.test(c) ? c : dflt;
    }

    function injectStyles() {
        if (document.getElementById('roomscript-styles')) return;
        var st = document.createElement('style');
        st.id = 'roomscript-styles';
        st.textContent = [
            '@keyframes rs-pop{from{transform:scale(.85);opacity:0}to{transform:scale(1);opacity:1}}',
            '@keyframes rs-shake{0%,100%{transform:translate(0,0)}10%{transform:translate(-8px,3px)}20%{transform:translate(7px,-4px)}30%{transform:translate(-6px,-3px)}40%{transform:translate(6px,4px)}50%{transform:translate(-4px,2px)}60%{transform:translate(4px,-2px)}70%{transform:translate(-3px,1px)}80%{transform:translate(2px,-1px)}90%{transform:translate(-1px,1px)}}',
            '@keyframes rs-banner{0%{transform:translate(-50%,-50%) scale(.6);opacity:0}12%{transform:translate(-50%,-50%) scale(1.06);opacity:1}20%{transform:translate(-50%,-50%) scale(1)}85%{opacity:1}100%{transform:translate(-50%,-50%) scale(1);opacity:0}}',
            '.rs-panel button.rs-btn{cursor:pointer;border:0;border-radius:8px;padding:8px 12px;font:bold 13px/1.2 Ubuntu,Arial,sans-serif;color:#fff;box-shadow:0 2px 0 rgba(0,0,0,.35);transition:transform .08s,filter .15s}',
            '.rs-panel button.rs-btn:hover{filter:brightness(1.15)}',
            '.rs-panel button.rs-btn:active{transform:translateY(1px)}',
            '.rs-panel button.rs-wrap{cursor:pointer;background:none;border:0;padding:0;border-radius:12px;transition:transform .12s,box-shadow .12s;color:inherit;font:inherit}',
            '.rs-panel button.rs-wrap:hover{transform:translateY(-3px);box-shadow:0 0 0 3px rgba(255,230,120,.8)}',
            '.rs-panel button:disabled{opacity:.6;cursor:default}',
            '.rs-flip{perspective:700px}',
            '.rs-flip-in{position:relative;transition:transform .7s cubic-bezier(.2,.8,.2,1);transform-style:preserve-3d}',
            '.rs-face{backface-visibility:hidden;-webkit-backface-visibility:hidden}',
            '.rs-back{position:absolute;inset:0;transform:rotateY(180deg);backface-visibility:hidden;-webkit-backface-visibility:hidden;border-radius:10px;border:2px solid #c9a227;'
                + 'background:repeating-linear-gradient(45deg,#3b2a6b 0 10px,#2c1f52 10px 20px);display:flex;align-items:center;'
                + 'justify-content:center;font:bold 42px/1 Georgia,serif;color:#e8cf6a;text-shadow:0 2px 4px #000}'
        ].join('\n');
        document.head.appendChild(st);
    }

    // --- panneaux ---------------------------------------------------------------------------------
    var panels = {};   // id → { root, room }
    var panelZ = 480;

    function closePanel(id) {
        var p = panels[id];
        if (!p) return;
        delete panels[id];
        if (p.timer) clearInterval(p.timer);
        p.root.remove();
    }

    function closePanels(room) {
        Object.keys(panels).forEach(function (id) {
            if (room == null || panels[id].room === room) closePanel(id);
        });
    }

    var FONT = { petit: '12px', normal: '14px', grand: 'bold 18px', titre: 'bold 24px' };

    function mediaBox(ref, emoji, css, emojiSize) {
        var box = el('div', css + ';display:flex;align-items:center;justify-content:center;overflow:hidden');
        if (ref) {
            box.appendChild(el('span', 'font-size:22px;opacity:.5', '⏳'));
            getMedia(ref, function (url, err) {
                box.textContent = '';
                if (!url) {
                    box.appendChild(el('span', 'font-size:12px;opacity:.7;text-align:center', '🖼 ' + (err || 'indisponible')));
                    return;
                }
                var img = el('img', 'max-width:100%;max-height:100%;object-fit:contain;display:block');
                img.alt = '';
                img.draggable = false;
                img.src = url;
                box.appendChild(img);
            });
        } else if (emoji) {
            box.appendChild(el('span', 'font-size:' + (emojiSize || 56) + 'px;line-height:1', emoji));
        }
        return box;
    }

    var figureImgs = {};

    function renderFigure(f, cb) {
        if (figureImgs[f]) return cb(figureImgs[f].cloneNode());
        var use = function (res) {
            if (!res || !res.getImage) return;
            Promise.resolve(res.getImage()).then(function (img) {
                if (!img) return;
                figureImgs[f] = img;
                cb(img.cloneNode());
            }).catch(function () { /* rien */ });
        };
        try {
            var eng = api.getRoomEngine();
            var listener = { imageReady: function (r) { use(r); }, imageFailed: function () { /* rien */ } };
            var r = eng.getGenericRoomObjectImage('user', f, { x: 90, y: 0, z: 0 }, 64, listener, 0, null, null, -1, -1, 'std');
            if (r && r.data) use(r);
        } catch (e) { /* client sans rendu d'avatar : on garde l'icône */ }
    }

    function renderItem(it, ctx) {
        if (!it || typeof it.k !== 'string') return null;
        switch (it.k) {
            case 'ligne': {
                var size = typeof it.px === 'number' ? it.px + 'px' : (FONT[it.s] || FONT.normal);
                var d = el('div', 'font:' + size + '/1.35 Ubuntu,Arial,sans-serif;white-space:pre-wrap;word-break:break-word;'
                    + (it.s === 'titre' ? 'text-align:center;' : '') + 'color:' + col(it.c, 'inherit'), it.t || '');
                return d;
            }
            case 'carte': {
                var accent = col(it.c, '#8b7bff');
                var card = el('div', (ctx.inRow ? 'flex:0 1 128px;min-width:92px;' : '') + 'width:' + (ctx.inRow ? '128px' : '100%') + ';box-sizing:border-box;display:flex;flex-direction:column;'
                    + 'align-items:center;gap:6px;padding:8px;border-radius:10px;border:2px solid ' + accent + ';'
                    + 'background:linear-gradient(180deg,#3a3f5c,#24283a);box-shadow:0 4px 14px rgba(0,0,0,.45);text-align:center');
                card.className = 'rs-face';
                card.appendChild(mediaBox(it.img, it.e, 'width:100%;height:' + (ctx.inRow ? '120px' : '170px')
                    + ';border-radius:8px;background:rgba(0,0,0,.28)', ctx.inRow ? 52 : 72));
                card.appendChild(el('div', 'font:bold 15px/1.2 Ubuntu,Arial,sans-serif;color:' + accent, it.t || ''));
                if (it.d) card.appendChild(el('div', 'font:12px/1.35 Ubuntu,Arial,sans-serif;color:#d6d8e6;white-space:pre-wrap', it.d));
                if (!ctx.flip) return card;
                var outer = el('div', ctx.inRow ? 'flex:0 1 128px;min-width:92px' : 'width:100%');
                card.style.width = '100%';
                outer.className = 'rs-flip';
                var inner = el('div', 'transform:rotateY(180deg)');
                inner.className = 'rs-flip-in';
                var back = el('div', '', '?');
                back.className = 'rs-back';
                inner.append(card, back);
                outer.appendChild(inner);
                var delay = 350 + (ctx.flipN++) * 260;
                setTimeout(function () { inner.style.transform = 'rotateY(0deg)'; }, delay);
                return outer;
            }
            case 'image':
                return mediaBox(it.img, it.e, 'width:' + (it.w ? it.w + 'px' : '100%') + ';max-width:100%;min-height:40px;'
                    + (it.w ? '' : 'max-height:260px;') + 'margin:0 auto', 48);
            case 'bouton': {
                var b;
                if (it.in) {
                    b = el('button', '');
                    b.className = 'rs-wrap';
                    var inner2 = renderItem(it.in, ctx);
                    if (inner2) b.appendChild(inner2);
                } else {
                    b = el('button', 'background:' + col(it.c, '#4f7cff') + ';width:' + (ctx.inRow ? 'auto' : '100%'), it.t || '');
                    b.className = 'rs-btn';
                }
                b.type = 'button';
                b.addEventListener('click', function () { ctx.choose(it.n, it.l || it.t || ''); });
                ctx.buttons.push(b);
                return b;
            }
            case 'rangee': {
                var row = el('div', 'display:flex;flex-wrap:wrap;gap:8px;justify-content:center;align-items:stretch');
                var sub = Object.create(ctx);
                sub.inRow = true;
                (it.items || []).forEach(function (c) {
                    var e = renderItem(c, sub);
                    if (e) row.appendChild(e);
                });
                return row;
            }
            case 'jauge': {
                var r = it.m > 0 ? Math.max(0, Math.min(1, it.v / it.m)) : 0;
                var g = el('div', 'display:flex;flex-direction:column;gap:3px;min-width:120px;flex:1');
                var v = Math.round(it.v * 10) / 10, m = Math.round(it.m * 10) / 10;
                g.appendChild(el('div', 'font:bold 12px Ubuntu,Arial,sans-serif;display:flex;justify-content:space-between', ''));
                g.lastChild.append(el('span', '', it.t || ''), el('span', 'opacity:.8', v + ' / ' + m));
                var track = el('div', 'height:10px;background:#11131c;border:1px solid #000;border-radius:5px;overflow:hidden');
                track.appendChild(el('div', 'height:100%;width:' + Math.round(r * 100) + '%;background:' + col(it.c, barColor(r))));
                g.appendChild(track);
                return g;
            }
            case 'minuteur': {
                var end = Date.now() + (+it.s || 0) * 1000;
                var t = el('div', 'font:bold 22px/1 Ubuntu,Arial,sans-serif;text-align:center;letter-spacing:1px');
                var tick = function () {
                    var left = Math.max(0, Math.ceil((end - Date.now()) / 1000));
                    t.textContent = (it.t ? it.t + ' ' : '⏱ ') + Math.floor(left / 60) + ':' + ('0' + (left % 60)).slice(-2);
                    t.style.color = left <= 5 ? '#ff6b6b' : '#ffe27a';
                };
                tick();
                ctx.ticks.push(tick);
                return t;
            }
            case 'avatar': {
                var box = el('div', 'display:flex;flex-direction:column;align-items:center;gap:2px;min-width:64px');
                var holder = el('div', 'width:64px;height:112px;display:flex;align-items:flex-end;justify-content:center;font-size:40px', '👤');
                box.appendChild(holder);
                if (it.t) box.appendChild(el('div', 'font:bold 12px Ubuntu,Arial,sans-serif;max-width:120px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap', it.t));
                if (it.f) renderFigure(it.f, function (img) {
                    holder.textContent = '';
                    img.style.cssText = 'max-width:64px;max-height:112px';
                    holder.appendChild(img);
                });
                return box;
            }
        }
        return null;
    }

    function showPanel(d) {
        if (typeof d.id !== 'string') return;
        closePanel(d.id);
        if (d.close || d.room !== currentRoomId()) return;
        injectStyles();
        var opts = {};
        (d.opts || []).forEach(function (o) { opts[o] = true; });
        var width = opts.large ? 560 : opts.etroit ? 260 : 380;
        var wrap = el('div', 'position:fixed;inset:0;z-index:' + (++panelZ) + ';display:flex;justify-content:center;padding:70px 10px 90px;'
            + 'box-sizing:border-box;align-items:' + (opts.haut ? 'flex-start' : opts.bas ? 'flex-end' : 'center') + ';'
            + (opts.modal ? 'background:rgba(0,0,0,.45);pointer-events:auto' : 'pointer-events:none'));
        var box = el('div', 'pointer-events:auto;width:' + width + 'px;max-width:100%;max-height:100%;display:flex;flex-direction:column;'
            + 'background:linear-gradient(180deg,#2d3149,#1b1e2e);color:#f2f2f7;border:2px solid rgba(255,255,255,.2);border-radius:12px;'
            + 'box-shadow:0 12px 40px rgba(0,0,0,.6);font:14px/1.35 Ubuntu,Arial,sans-serif;animation:rs-pop .18s ease-out');
        box.className = 'rs-panel';
        var head = el('div', 'display:flex;align-items:center;gap:8px;padding:8px 10px;border-bottom:1px solid rgba(255,255,255,.12);cursor:move;user-select:none');
        head.appendChild(el('div', 'flex:1;font:bold 15px/1.2 Ubuntu,Arial,sans-serif;text-align:center', d.title || ''));
        var choose = function (n, label) {
            if (!panels[d.id] || panels[d.id].root !== wrap) return;
            send({ a: 'menu', id: d.id, i: n, l: String(label).slice(0, 200) });
            if (!opts.garder) closePanel(d.id);
            else ctx.buttons.forEach(function (b) {
                b.disabled = true;
                setTimeout(function () { b.disabled = false; }, 400);
            });
        };
        if (!opts.fixe) {
            var x = el('button', 'background:none;border:0;color:#fff;font:bold 18px/1 Arial;cursor:pointer;padding:0 4px;opacity:.8', '×');
            x.type = 'button';
            x.title = 'Fermer';
            x.addEventListener('mousedown', function (e) { e.stopPropagation(); });
            x.addEventListener('click', function () { choose(0, 'fermer'); closePanel(d.id); });
            head.appendChild(x);
        }
        var body = el('div', 'display:flex;flex-direction:column;gap:8px;padding:10px;overflow:auto');
        var ctx = { inRow: false, flip: !!opts.retourner, flipN: 0, buttons: [], ticks: [], choose: choose };
        (d.items || []).forEach(function (it) {
            var e = renderItem(it, ctx);
            if (e) body.appendChild(e);
        });
        box.append(head, body);
        wrap.appendChild(box);
        // déplacer le panneau en tirant son titre
        var dx = 0, dy = 0;
        head.addEventListener('mousedown', function (e) {
            var sx = e.clientX - dx, sy = e.clientY - dy;
            var move = function (ev) {
                dx = ev.clientX - sx;
                dy = ev.clientY - sy;
                box.style.transform = 'translate(' + dx + 'px,' + dy + 'px)';
            };
            var up = function () {
                document.removeEventListener('mousemove', move);
                document.removeEventListener('mouseup', up);
            };
            document.addEventListener('mousemove', move);
            document.addEventListener('mouseup', up);
        });
        // les touches tapées dans un panneau ne font pas marcher l'avatar
        ['keydown', 'keyup', 'keypress'].forEach(function (t) { box.addEventListener(t, function (e) { e.stopPropagation(); }); });
        document.body.appendChild(wrap);
        var p = { root: wrap, room: d.room, timer: null };
        if (ctx.ticks.length) p.timer = setInterval(function () { ctx.ticks.forEach(function (f) { f(); }); }, 250);
        panels[d.id] = p;
    }

    // --- voile, flash, secousse, bannière -----------------------------------------------------------
    var veilEl = null, veilKey = '', overlayVeilKey = '', bannerEl = null, bannerTimer = null;

    function setVeil(v) {
        var key = v ? JSON.stringify([v.c, v.o]) : '';
        var fade = v && typeof v.fade === 'number' ? v.fade : 1;
        if (key === veilKey) return;
        veilKey = key;
        if (!veilEl || !document.body.contains(veilEl)) {
            veilEl = el('div', 'position:fixed;inset:0;z-index:35;pointer-events:none;opacity:0');
            document.body.appendChild(veilEl);
        }
        veilEl.style.transition = 'opacity ' + fade + 's ease, background-color ' + fade + 's ease';
        if (v) veilEl.style.backgroundColor = col(v.c, '#000');
        // reflow pour que la transition parte
        void veilEl.offsetWidth;
        veilEl.style.opacity = v ? String(Math.max(0, Math.min(1, +v.o || 0))) : '0';
    }

    function flash(c, d) {
        var f = el('div', 'position:fixed;inset:0;z-index:41;pointer-events:none;opacity:.85;background:' + col(c, '#fff')
            + ';transition:opacity ' + (d || 0.5) + 's ease-out');
        document.body.appendChild(f);
        requestAnimationFrame(function () { requestAnimationFrame(function () { f.style.opacity = '0'; }); });
        setTimeout(function () { f.remove(); }, (d || 0.5) * 1000 + 100);
    }

    function shake(force) {
        injectStyles();
        var target = null, best = 0;
        if (!target) document.querySelectorAll('canvas').forEach(function (c) {
            var a = c.clientWidth * c.clientHeight;
            if (a > best) { best = a; target = c; }
        });
        if (!target) return;
        var ms = 250 + 150 * (force || 2);
        target.style.animation = 'none';
        void target.offsetWidth;
        target.style.animation = 'rs-shake ' + ms + 'ms linear';
        setTimeout(function () { target.style.animation = ''; }, ms + 50);
    }

    function banner(text, secs, c) {
        injectStyles();
        if (bannerEl) bannerEl.remove();
        if (bannerTimer) clearTimeout(bannerTimer);
        bannerEl = el('div', 'position:fixed;left:50%;top:22%;z-index:650;pointer-events:none;white-space:pre;text-align:center;'
            + 'font:bold 46px/1.15 Georgia,"Times New Roman",serif;letter-spacing:2px;color:' + col(c, '#fff3c4') + ';'
            + 'text-shadow:0 0 18px rgba(0,0,0,.9),0 3px 6px #000;animation:rs-banner ' + secs + 's ease forwards', text);
        document.body.appendChild(bannerEl);
        var mine = bannerEl;
        bannerTimer = setTimeout(function () { mine.remove(); if (bannerEl === mine) bannerEl = null; }, secs * 1000 + 100);
    }

    // --- sons et musique ------------------------------------------------------------------------------
    var muted = false;
    try { muted = window.localStorage.getItem('roomscript-muted') === '1'; } catch (e) { /* rien */ }
    var music = null, musicKey = '', overlayMusicKey = '', sounds = [], blocked = false, soundBtn = null;

    function volumeOf(a) {
        return muted ? 0 : Math.max(0, Math.min(1, a.rsVolume || 0));
    }

    function tryPlay(a) {
        var p;
        try { p = a.play(); } catch (e) { p = null; }
        if (p && p.catch) p.catch(function (err) {
            if (err && err.name === 'NotAllowedError') { blocked = true; showSoundBtn(); }
        });
    }

    function showSoundBtn() {
        if (!soundBtn || !document.body.contains(soundBtn)) {
            soundBtn = el('button', 'position:fixed;right:14px;bottom:86px;z-index:475;border:2px solid rgba(255,255,255,.3);border-radius:18px;'
                + 'background:rgba(20,22,34,.85);color:#fff;font:bold 13px Ubuntu,Arial,sans-serif;padding:6px 12px;cursor:pointer');
            soundBtn.type = 'button';
            soundBtn.addEventListener('click', function () {
                if (blocked) {
                    blocked = false;
                    if (music) tryPlay(music);
                } else {
                    muted = !muted;
                    try { window.localStorage.setItem('roomscript-muted', muted ? '1' : '0'); } catch (e) { /* rien */ }
                    if (music) music.volume = volumeOf(music);
                    sounds.forEach(function (s) { s.volume = volumeOf(s); });
                }
                showSoundBtn();
            });
            document.body.appendChild(soundBtn);
        }
        soundBtn.textContent = blocked ? '🔊 Activer le son' : muted ? '🔇' : '🔊';
        soundBtn.title = blocked ? 'Ton navigateur attend un clic pour jouer le son' : muted ? 'Remettre le son' : 'Couper le son';
    }

    function hideSoundBtn() {
        if (soundBtn) soundBtn.remove();
        soundBtn = null;
    }

    // le premier clic dans la page débloque le son (règle des navigateurs)
    document.addEventListener('pointerdown', function () {
        if (!blocked) return;
        blocked = false;
        if (music) tryPlay(music);
        if (soundBtn) showSoundBtn();
    }, true);

    function playSound(d) {
        var room = d.room;
        if (d.snd && d.snd.k) { kit(d.snd.k, typeof d.v === 'number' ? d.v : 0.8); return; }
        getMedia(d.snd, function (url) {
            if (!url || currentRoomId() !== room) return;
            var a = new Audio(url);
            a.rsVolume = typeof d.v === 'number' ? d.v : 1;
            a.volume = volumeOf(a);
            sounds.push(a);
            while (sounds.length > 8) sounds.shift().pause();
            a.addEventListener('ended', function () {
                var i = sounds.indexOf(a);
                if (i >= 0) sounds.splice(i, 1);
            });
            tryPlay(a);
            showSoundBtn();
        });
    }

    function fadeOut(a) {
        var v = a.volume;
        var t = setInterval(function () {
            v -= 0.08;
            if (v <= 0) {
                clearInterval(t);
                a.pause();
                return;
            }
            a.volume = v;
        }, 60);
    }

    function setMusic(d) {
        if (d && d.snd && d.snd.k) d = null; // les sons du kit ne sont pas des musiques
        var key = d && d.snd ? JSON.stringify([d.snd.m, d.v]) : '';
        if (key === musicKey) return;
        musicKey = key;
        if (music) {
            fadeOut(music);
            music = null;
        }
        if (!key) return;
        var room = d.room;
        getMedia(d.snd, function (url) {
            if (!url || musicKey !== key || currentRoomId() !== room) return;
            var a = new Audio(url);
            a.loop = true;
            a.rsVolume = typeof d.v === 'number' ? d.v : 1;
            a.volume = 0;
            music = a;
            tryPlay(a);
            var target = volumeOf(a), v = 0;
            var t = setInterval(function () {
                if (music !== a) { clearInterval(t); return; }
                v = Math.min(volumeOf(a), v + 0.05);
                a.volume = v;
                if (v >= target || muted) clearInterval(t);
            }, 80);
            showSoundBtn();
        });
    }

    function stopSounds() {
        sounds.forEach(function (s) { s.pause(); });
        sounds = [];
        musicKey = '';
        if (music) fadeOut(music);
        music = null;
        hideSoundBtn();
    }

    function onFx2(d) {
        if (d.room !== currentRoomId()) return;
        switch (d.kind) {
            case 'voile': setVeil(d.off ? null : d); break;
            case 'flash': flash(d.c, d.d); break;
            case 'secouer': shake(d.f); break;
            case 'banniere': banner(String(d.x || ''), Math.max(0.5, Math.min(30, +d.d || 3)), d.c); break;
            case 'son': playSound(d); break;
            case 'musique': setMusic(d.off ? null : d); break;
            case 'part': onParticles(d); break;
            case 'meteo': setWeather(d.off ? null : d); break;
        }
    }

    /** Le script s'arrête ou le joueur change de room : tout ce qu'il affichait disparaît. */
    function resetFx(room) {
        sprClear();
        setDark(null, []);
        onDoom({ t: 'doom', on: false, s: 0 });
        setScreen3(null);
        parts = [];
        emitters = [];
        setWeather(null);
        overlayWeatherKey = '';
        closePanels(room);
        setVeil(null);
        overlayVeilKey = '';
        overlayMusicKey = '';
        stopSounds();
        if (bannerEl) bannerEl.remove();
        bannerEl = null;
    }

    var watchedRoom = null;
    setInterval(function () {
        var r = currentRoomId();
        if (watchedRoom !== null && r !== watchedRoom) resetFx(null);
        watchedRoom = r;
    }, 500);

    // --- sprites : des images posées sur les cases, dessinées ici (le serveur n'envoie que ceux que ce joueur voit) ---
    var spr = {};              // id → { el, x, y, z, fx, fy, fz, t0, dur, size, key }
    var sprLayer = null, sprLooping = false, sprLastClick = 0;

    function sprEnsureLayer() {
        if (sprLayer && document.body.contains(sprLayer)) return;
        sprLayer = el('div', 'position:fixed;left:0;top:0;width:0;height:0;z-index:34;pointer-events:none');
        document.body.appendChild(sprLayer);
    }

    function sprPos(s, now) {
        var k = s.dur > 0 ? Math.min(1, (now - s.t0) / (s.dur * 1000)) : 1;
        return { x: s.fx + (s.x - s.fx) * k, y: s.fy + (s.y - s.fy) * k, z: s.fz + (s.z - s.fz) * k };
    }

    function sprContent(s, d) {
        var key = d.img ? 'm:' + d.img.m + ':' + (d.img.h || '') : 'e:' + (d.e || '');
        if (key === s.key) return;
        s.key = key;
        s.el.textContent = '';
        s.kind = !d.img ? kindOf(d.e) : null;
        if (s.kind) {
            // une créature ou un objet dessiné et animé par le moteur
            s.cv = el('canvas', 'display:block;width:100%;height:auto;pointer-events:none');
            s.el.appendChild(s.cv);
            s.isImg = true;
            return;
        }
        s.cv = null;
        if (d.img) {
            var img = el('img', 'width:100%;height:auto;display:block;pointer-events:none;user-select:none');
            img.alt = '';
            img.draggable = false;
            s.el.appendChild(img);
            getMedia(d.img, function (url) {
                if (url && s.key === key) img.src = url;
            });
            s.isImg = true;
        } else {
            s.el.appendChild(el('span', 'display:block;line-height:1;white-space:nowrap;text-shadow:0 2px 3px rgba(0,0,0,.5);pointer-events:none', d.e || ''));
            s.isImg = false;
        }
    }

    function sprRemove(id) {
        var s = spr[id];
        if (!s) return;
        s.el.remove();
        delete spr[id];
    }

    function sprClear() {
        Object.keys(spr).forEach(sprRemove);
    }

    function onSpr(d) {
        if (d.room !== currentRoomId()) return;
        sprEnsureLayer();
        if (d.reset) sprClear();
        (d.del || []).forEach(function (id) { sprRemove(id); });
        var now = performance.now();
        (d.up || []).forEach(function (u) {
            if (typeof u.i !== 'number' || typeof u.x !== 'number' || typeof u.y !== 'number') return;
            var s = spr[u.i];
            if (!s) {
                s = spr[u.i] = { el: el('div', 'position:fixed;left:0;top:0;transform:translate(-50%,-100%);display:none'),
                    x: u.x, y: u.y, z: +u.z || 0, fx: u.x, fy: u.y, fz: +u.z || 0, t0: now, dur: 0, key: null };
                s.el.addEventListener('click', function (e) {
                    e.stopPropagation();
                    var t = Date.now();
                    if (!s.click || t - sprLastClick < 120) return;
                    sprLastClick = t;
                    send({ a: 'sprite', i: u.i });
                });
                s.el.addEventListener('mousedown', function (e) { if (s.click) e.stopPropagation(); });
                sprLayer.appendChild(s.el);
            } else if (s.x !== u.x || s.y !== u.y || s.z !== (+u.z || 0)) {
                var p = sprPos(s, now);
                s.fx = p.x;
                s.fy = p.y;
                s.fz = p.z;
                s.t0 = now;
            }
            s.x = u.x;
            s.y = u.y;
            s.z = +u.z || 0;
            s.dur = Math.max(0, Math.min(30, +u.d || 0));
            if (!s.dur) { s.fx = s.x; s.fy = s.y; s.fz = s.z; }
            s.size = Math.max(0.2, Math.min(4, +u.s || 1));
            s.click = !!u.c;
            s.el.style.pointerEvents = s.click ? 'auto' : 'none';
            s.el.style.cursor = s.click ? 'pointer' : 'default';
            sprContent(s, u);
        });
        if (!sprLooping && Object.keys(spr).length) {
            sprLooping = true;
            requestAnimationFrame(sprFrame);
        }
    }

    // la case (x, y, z) → le point de l'écran, comme le moteur de la room le calcule pour ses objets
    function tileToScreen(geo, canvas, scale, x, y, z) {
        var p = geo.getScreenPoint({ x: x, y: y, z: z });
        if (!p) return null;
        var cw = canvas.isFlipped ? -canvas.width : canvas.width;
        var ch = canvas.isFlipped ? -canvas.height : canvas.height;
        return {
            x: Math.round(p.x) * scale + Math.round(cw / 2) + (canvas.screenOffsetX || 0),
            y: Math.round(p.y) * scale + Math.round(ch / 2) + (canvas.screenOffsetY || 0)
        };
    }

    function sprFrame() {
        var ids = Object.keys(spr);
        var roomId = currentRoomId();
        if (!ids.length || roomId !== overlay.room) {
            sprLooping = false;
            return;
        }
        var geo = null, canvas = null, scale = 1;
        try {
            var eng = api.getRoomEngine();
            geo = eng.getRoomInstanceGeometry(roomId, 1);
            canvas = eng.getRoomInstanceRenderingCanvas(roomId, 1);
            if (canvas) {
                if (typeof eng.getCanvasTransformScale === 'function') scale = eng.getCanvasTransformScale(canvas);
                else if (typeof canvas.scale === 'number') scale = canvas.scale;
            }
        } catch (e) {
            geo = null;
        }
        var now = performance.now();
        var abs = Math.abs(scale) || 1;
        ids.forEach(function (id) {
            var s = spr[id];
            var pt = null;
            if (geo && canvas) {
                var p = sprPos(s, now);
                try { pt = tileToScreen(geo, canvas, scale, p.x, p.y, p.z); } catch (e) { pt = null; }
                if (pt) s.depth = p.x + p.y;
            }
            if (!pt) {
                s.el.style.display = 'none';
                return;
            }
            s.el.style.display = 'block';
            s.ax = Math.round(pt.x);
            s.ay = Math.round(pt.y + 10 * abs);
            s.el.style.left = s.ax + 'px';
            s.el.style.top = s.ay + 'px';
            s.el.style.zIndex = String(Math.round(s.depth * 10) + 1000);
            if (s.kind && s.cv) {
                var kimg = kindImage(s.kind, now + (+id) * 37);
                if (s.cv.width !== kimg.width || s.cv.height !== kimg.height) { s.cv.width = kimg.width; s.cv.height = kimg.height; }
                var kc2 = s.cv.getContext('2d');
                kc2.clearRect(0, 0, s.cv.width, s.cv.height);
                kc2.drawImage(kimg, 0, 0);
                s.el.style.width = Math.round(kimg.width * s.size * abs) + 'px';
            } else if (s.isImg) s.el.style.width = Math.round(64 * s.size * abs) + 'px';
            else s.el.style.fontSize = Math.round(40 * s.size * abs) + 'px';
        });
        requestAnimationFrame(sprFrame);
    }

    // le cadre d'un sprite, d'après sa position (ancré en bas au centre) et sa taille affichée
    function sprRect(id) {
        var s = spr[id];
        if (!s || s.el.style.display === 'none' || typeof s.ax !== 'number') return null;
        var w = s.el.offsetWidth, h = s.el.offsetHeight;
        return { x: s.ax - w / 2, y: s.ay - h, width: w, height: h };
    }

    // --- particules : calculées ici, dans le navigateur (le script n'envoie que « tel effet, à tel endroit ») ------
    var PMAX = 1500;
    var parts = [], emitters = [], weather = null, weatherKey = '', overlayWeatherKey = '';
    var pCanvas = null, pCtx = null, pLooping = false, pW = 0, pH = 0;
    var FEU = ['#fff3b0', '#ffd54a', '#ff8c1a', '#ff3d00'];
    var CONFETTIS = ['#ff6b6b', '#ffe066', '#7ee787', '#6cb6ff', '#c77dff', '#ff9ff3'];

    function pEnsure() {
        if (pCanvas && document.body.contains(pCanvas)) return;
        pCanvas = el('canvas', 'position:fixed;left:0;top:0;width:100vw;height:100vh;z-index:37;pointer-events:none');
        document.body.appendChild(pCanvas);
        pCtx = pCanvas.getContext('2d');
        pW = pH = 0;
    }

    function rnd(a, b) { return a + Math.random() * (b - a); }
    function pick(l) { return l[Math.floor(Math.random() * l.length)]; }

    // le point de l'écran d'une case (x, y, z) ou d'un objet (« catégorie:id »)
    function pAnchor(src) {
        if (src.k) {
            var p = src.k.split(':');
            var r = null;
            try { r = p[0] === '-1' ? sprRect(p[1]) : api.getRoomEngine().getRoomObjectBoundingRectangle(overlay.room, +p[1], +p[0], 1); } catch (e) { r = null; }
            return r ? { x: r.x + r.width / 2, y: r.y + r.height * 0.45, s: 1 } : null;
        }
        try {
            var eng = api.getRoomEngine(), id = overlay.room;
            var geo = eng.getRoomInstanceGeometry(id, 1), c = eng.getRoomInstanceRenderingCanvas(id, 1);
            if (!geo || !c) return null;
            var sc = typeof eng.getCanvasTransformScale === 'function' ? eng.getCanvasTransformScale(c) : (c.scale || 1);
            var pt = tileToScreen(geo, c, sc, src.x, src.y, src.z || 0);
            return pt ? { x: pt.x, y: pt.y, s: Math.abs(sc) || 1 } : null;
        } catch (e) {
            return null;
        }
    }

    function pAdd(p) {
        if (parts.length >= PMAX) parts.shift();
        p.age = 0;
        parts.push(p);
    }

    // une particule de l'effet « e » au point a (s : échelle du zoom)
    function pSpawn(e, a, col, i, n) {
        var s = a.s, ang, sp;
        switch (e) {
            case 'explosion':
                ang = rnd(0, Math.PI * 2); sp = rnd(1.5, 7) * s;
                pAdd({ x: a.x, y: a.y, vx: Math.cos(ang) * sp, vy: Math.sin(ang) * sp - 1.5 * s, g: 0.06 * s, dr: 0.96, life: rnd(35, 70),
                    r: rnd(2, 6) * s, c: col || pick(FEU), add: true, shrink: true });
                break;
            case 'etincelles':
                ang = rnd(-Math.PI, 0); sp = rnd(2, 6) * s;
                pAdd({ x: a.x, y: a.y, vx: Math.cos(ang) * sp, vy: Math.sin(ang) * sp, g: 0.18 * s, dr: 0.98, life: rnd(25, 50),
                    r: rnd(1.2, 2.6) * s, c: col || '#ffd54a', add: true, trail: true });
                break;
            case 'fumee':
                pAdd({ x: a.x + rnd(-6, 6) * s, y: a.y, vx: rnd(-0.3, 0.3) * s, vy: rnd(-1.2, -0.5) * s, g: 0, dr: 0.99, life: rnd(60, 110),
                    r: rnd(5, 9) * s, grow: 0.25 * s, c: col || '#8a8f99', alpha: 0.35 });
                break;
            case 'feu':
                pAdd({ x: a.x + rnd(-8, 8) * s, y: a.y + 6 * s, vx: rnd(-0.4, 0.4) * s, vy: rnd(-2.2, -1) * s, g: -0.02 * s, dr: 0.97,
                    life: rnd(25, 45), r: rnd(3, 7) * s, c: col || null, fire: true, add: true, shrink: true });
                break;
            case 'confettis':
                ang = rnd(-Math.PI * 0.9, -Math.PI * 0.1); sp = rnd(3, 8) * s;
                pAdd({ x: a.x, y: a.y, vx: Math.cos(ang) * sp, vy: Math.sin(ang) * sp, g: 0.12 * s, dr: 0.97, life: rnd(70, 120),
                    w: rnd(4, 8) * s, h: rnd(2, 4) * s, rot: rnd(0, 6), vr: rnd(-0.3, 0.3), c: col || pick(CONFETTIS), rect: true, sway: 0.6 * s });
                break;
            case 'coeurs':
            case 'etoiles':
                ang = rnd(0, Math.PI * 2); sp = rnd(0.5, 2.5) * s;
                pAdd({ x: a.x + rnd(-10, 10) * s, y: a.y, vx: e === 'etoiles' ? Math.cos(ang) * sp : rnd(-0.5, 0.5) * s,
                    vy: e === 'etoiles' ? Math.sin(ang) * sp : rnd(-1.6, -0.7) * s, g: 0, dr: 0.98, life: rnd(50, 90),
                    glyph: e === 'coeurs' ? '❤' : '✦', size: rnd(10, 18) * s, c: col || (e === 'coeurs' ? '#ff5c8a' : '#fff3a0'),
                    rot: 0, vr: e === 'etoiles' ? rnd(-0.1, 0.1) : 0, sway: e === 'coeurs' ? 0.8 * s : 0, twinkle: e === 'etoiles' });
                break;
            case 'bulles':
                pAdd({ x: a.x + rnd(-12, 12) * s, y: a.y, vx: 0, vy: rnd(-1.6, -0.6) * s, g: 0, dr: 1, life: rnd(60, 110),
                    r: rnd(3, 8) * s, c: col || '#9fe3ff', ring: true, sway: 0.7 * s });
                break;
            case 'magie':
                pAdd({ cx: a, ang: (i / Math.max(1, n)) * Math.PI * 2 + rnd(0, 0.5), rad: rnd(8, 22) * s, vy: rnd(-1.2, -0.5) * s, oy: 0,
                    life: rnd(50, 80), r: rnd(1.5, 3.5) * s, c: col || pick(['#c77dff', '#7fdcff', '#ffffff']), add: true, orbit: true });
                break;
            case 'eclaboussures':
                ang = rnd(-Math.PI * 0.95, -Math.PI * 0.05); sp = rnd(2, 6) * s;
                pAdd({ x: a.x, y: a.y, vx: Math.cos(ang) * sp, vy: Math.sin(ang) * sp, g: 0.25 * s, dr: 0.98, life: rnd(30, 55),
                    r: rnd(1.5, 3.5) * s, c: col || '#c0392b' });
                break;
        }
    }

    var P_DEFAUT = { explosion: [70, 0], etincelles: [40, 0], fumee: [25, 1.5], feu: [40, 2], confettis: [90, 0], coeurs: [12, 1.2],
        bulles: [14, 1.5], etoiles: [24, 0], magie: [36, 1.5], eclaboussures: [30, 0] };

    function onParticles(d) {
        if (!P_DEFAUT[d.e]) return;
        pEnsure();
        var def = P_DEFAUT[d.e];
        var n = Math.max(1, Math.min(200, +d.n || def[0]));
        var dur = +d.d || def[1];
        var src = d.k ? { k: String(d.k) } : { x: +d.x, y: +d.y, z: +d.z || 0 };
        var col = typeof d.c === 'string' && COLOR_OK.test(d.c) ? d.c : null;
        if (dur > 0) {
            // un émetteur : les particules sortent pendant « dur » secondes, en suivant la cible si elle bouge
            emitters.push({ src: src, e: d.e, col: col, until: performance.now() + Math.min(10, dur) * 1000, perFrame: n / (Math.min(10, dur) * 60), acc: 0, i: 0, n: n });
        } else {
            var a = pAnchor(src);
            if (a) for (var i = 0; i < n; i++) pSpawn(d.e, a, col, i, n);
        }
        pStart();
    }

    function setWeather(w) {
        var key = w ? w.e + ':' + w.i : '';
        if (key === weatherKey) return;
        weatherKey = key;
        weather = w ? { e: w.e, i: Math.max(1, Math.min(3, +w.i || 2)) } : null;
        if (weather) { pEnsure(); pStart(); }
    }

    function pWeatherSpawn() {
        if (!weather) return;
        var rate = { neige: 1.2, pluie: 4, feuilles: 0.25, petales: 0.3 }[weather.e] * weather.i;
        var k = Math.floor(rate) + (Math.random() < rate % 1 ? 1 : 0);
        for (var i = 0; i < k; i++) {
            var x = rnd(-50, pW + 50);
            if (weather.e === 'neige') pAdd({ x: x, y: -10, vx: rnd(-0.3, 0.3), vy: rnd(0.6, 1.6), g: 0, dr: 1, life: 900, r: rnd(1.2, 3.2), c: '#ffffff', alpha: 0.85, sway: 0.5, sky: true });
            else if (weather.e === 'pluie') pAdd({ x: x, y: -20, vx: -1.2, vy: rnd(9, 13), g: 0, dr: 1, life: 200, len: rnd(8, 14), c: '#9ec9ff', alpha: 0.55, streak: true, sky: true });
            else pAdd({ x: x, y: -20, vx: rnd(-0.6, 0.2), vy: rnd(0.7, 1.4), g: 0, dr: 1, life: 1200, glyph: weather.e === 'feuilles' ? pick(['🍂', '🍁']) : '🌸',
                size: rnd(12, 20), rot: rnd(0, 6), vr: rnd(-0.04, 0.04), sway: 1.2, sky: true });
        }
    }

    function pStart() {
        if (pLooping) return;
        pLooping = true;
        requestAnimationFrame(pFrame);
    }

    function pFrame() {
        if (!pCanvas || currentRoomId() !== overlay.room) {
            parts = []; emitters = [];
            if (pCtx) pCtx.clearRect(0, 0, pW, pH);
            pLooping = false;
            return;
        }
        var dpr = window.devicePixelRatio || 1;
        var w = window.innerWidth, h = window.innerHeight;
        if (w !== pW || h !== pH) {
            pW = w; pH = h;
            pCanvas.width = Math.round(w * dpr);
            pCanvas.height = Math.round(h * dpr);
        }
        var now = performance.now();
        // les émetteurs
        for (var ei = emitters.length - 1; ei >= 0; ei--) {
            var em = emitters[ei];
            if (now > em.until) { emitters.splice(ei, 1); continue; }
            var a = pAnchor(em.src);
            if (!a) continue;
            em.acc += em.perFrame;
            while (em.acc >= 1) { pSpawn(em.e, a, em.col, em.i++, em.n); em.acc -= 1; }
        }
        pWeatherSpawn();
        var ctx = pCtx;
        ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
        ctx.clearRect(0, 0, pW, pH);
        for (var i = parts.length - 1; i >= 0; i--) {
            var p = parts[i];
            p.age++;
            if (p.age > p.life || (p.sky && p.y > pH + 30)) { parts.splice(i, 1); continue; }
            var k = p.age / p.life;
            if (p.orbit) {
                p.ang += 0.12;
                p.oy += p.vy;
                var c0 = p.cx;
                p.x = c0.x + Math.cos(p.ang) * p.rad * (1 - k * 0.5);
                p.y = c0.y + p.oy + Math.sin(p.ang) * p.rad * 0.4;
            } else {
                p.vy += p.g || 0;
                p.vx *= p.dr || 1;
                p.vy *= p.dr || 1;
                p.x += p.vx + (p.sway ? Math.sin((p.age + i) * 0.07) * p.sway * 0.4 : 0);
                p.y += p.vy;
            }
            if (p.vr) p.rot += p.vr;
            if (p.grow) p.r += p.grow;
            var alpha = (p.alpha || 1) * (p.sky ? 1 : (k < 0.15 ? k / 0.15 : 1 - Math.max(0, (k - 0.5) / 0.5)));
            if (p.twinkle) alpha *= 0.6 + 0.4 * Math.sin(p.age * 0.4 + i);
            ctx.globalAlpha = Math.max(0, Math.min(1, alpha));
            ctx.globalCompositeOperation = p.add ? 'lighter' : 'source-over';
            var col = p.c;
            if (p.fire && !p.c) col = k < 0.3 ? '#fff3b0' : k < 0.55 ? '#ffd54a' : k < 0.8 ? '#ff8c1a' : '#ff3d00';
            var r = p.shrink ? p.r * (1 - k * 0.8) : p.r;
            if (p.glyph) {
                ctx.save();
                ctx.translate(p.x, p.y);
                if (p.rot) ctx.rotate(p.rot);
                ctx.font = Math.round(p.size) + 'px "Segoe UI Symbol","Apple Color Emoji",sans-serif';
                ctx.textAlign = 'center';
                ctx.textBaseline = 'middle';
                ctx.fillStyle = col || '#fff';
                ctx.fillText(p.glyph, 0, 0);
                ctx.restore();
            } else if (p.rect) {
                ctx.save();
                ctx.translate(p.x, p.y);
                ctx.rotate(p.rot);
                ctx.fillStyle = col;
                ctx.fillRect(-p.w / 2, -p.h / 2 * Math.abs(Math.cos(p.age * 0.15)), p.w, p.h * Math.abs(Math.cos(p.age * 0.15)) + 0.5);
                ctx.restore();
            } else if (p.streak) {
                ctx.strokeStyle = col;
                ctx.lineWidth = 1.2;
                ctx.beginPath();
                ctx.moveTo(p.x, p.y);
                ctx.lineTo(p.x - p.vx * 1.2, p.y - p.len);
                ctx.stroke();
            } else if (p.ring) {
                ctx.strokeStyle = col;
                ctx.lineWidth = 1.2;
                ctx.beginPath();
                ctx.arc(p.x, p.y, Math.max(0.5, r), 0, Math.PI * 2);
                ctx.stroke();
            } else {
                if (p.trail) {
                    ctx.strokeStyle = col;
                    ctx.lineWidth = Math.max(0.5, r);
                    ctx.beginPath();
                    ctx.moveTo(p.x, p.y);
                    ctx.lineTo(p.x - p.vx * 2, p.y - p.vy * 2);
                    ctx.stroke();
                }
                ctx.fillStyle = col;
                ctx.beginPath();
                ctx.arc(p.x, p.y, Math.max(0.3, r), 0, Math.PI * 2);
                ctx.fill();
            }
        }
        ctx.globalAlpha = 1;
        ctx.globalCompositeOperation = 'source-over';
        if (parts.length || emitters.length || weather) {
            requestAnimationFrame(pFrame);
        } else {
            pLooping = false;
        }
    }

    // --- sons du kit (« kit:tir ») : fabriqués par le navigateur, sans fichier ------------------------
    var actx = null;
    function audioCtx() {
        if (!actx) {
            var AC = window.AudioContext || window.webkitAudioContext;
            if (!AC) return null;
            actx = new AC();
        }
        if (actx.state === 'suspended') { actx.resume().catch(function () { /* rien */ }); }
        return actx;
    }

    function bruit(ac, dur) {
        var b = ac.createBuffer(1, Math.max(1, Math.floor(ac.sampleRate * dur)), ac.sampleRate);
        var d = b.getChannelData(0);
        for (var i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
        var s = ac.createBufferSource();
        s.buffer = b;
        return s;
    }

    function kit(nom, vol) {
        if (muted) return;
        var ac = audioCtx();
        if (!ac) return;
        if (ac.state !== 'running') { blocked = true; showSoundBtn(); }
        var t = ac.currentTime, out = ac.createGain();
        out.gain.value = Math.max(0, Math.min(1, vol == null ? 0.8 : vol)) * 0.5;
        out.connect(ac.destination);
        var env = function (node, a, d, peak) {
            var g = ac.createGain();
            g.gain.setValueAtTime(0.0001, t);
            g.gain.exponentialRampToValueAtTime(peak || 1, t + a);
            g.gain.exponentialRampToValueAtTime(0.0001, t + a + d);
            node.connect(g);
            g.connect(out);
            return g;
        };
        var osc = function (type, f0, f1, dur, a, peak, start) {
            var o = ac.createOscillator();
            o.type = type;
            o.frequency.setValueAtTime(f0, t + (start || 0));
            if (f1) o.frequency.exponentialRampToValueAtTime(f1, t + (start || 0) + dur);
            var g = ac.createGain();
            g.gain.setValueAtTime(0.0001, t + (start || 0));
            g.gain.exponentialRampToValueAtTime(peak || 0.8, t + (start || 0) + (a || 0.01));
            g.gain.exponentialRampToValueAtTime(0.0001, t + (start || 0) + dur);
            o.connect(g);
            g.connect(out);
            o.start(t + (start || 0));
            o.stop(t + (start || 0) + dur + 0.05);
        };
        var noise = function (dur, freq, q, peak, start) {
            var n = bruit(ac, dur), f = ac.createBiquadFilter();
            f.type = 'bandpass';
            f.frequency.value = freq;
            f.Q.value = q || 1;
            n.connect(f);
            var g = ac.createGain();
            g.gain.setValueAtTime(peak || 0.6, t + (start || 0));
            g.gain.exponentialRampToValueAtTime(0.0001, t + (start || 0) + dur);
            f.connect(g);
            g.connect(out);
            n.start(t + (start || 0));
        };
        switch (nom) {
            case 'tir': osc('sawtooth', 1200, 180, 0.18, 0.005, 0.5); osc('sine', 600, 90, 0.2, 0.005, 0.4); noise(0.08, 3000, 0.8, 0.25); break;
            case 'impact': noise(0.16, 900, 0.7, 0.8); osc('sine', 220, 70, 0.15, 0.005, 0.6); break;
            case 'mort': osc('sawtooth', 380, 50, 0.55, 0.02, 0.5); noise(0.4, 500, 0.5, 0.4); break;
            case 'ramasser': osc('triangle', 660, 0, 0.12, 0.005, 0.6); osc('triangle', 990, 0, 0.18, 0.005, 0.6, 0.09); osc('sine', 1320, 0, 0.2, 0.005, 0.4, 0.16); break;
            case 'porte': noise(0.9, 160, 0.6, 0.9); osc('square', 70, 45, 0.8, 0.05, 0.25); break;
            case 'degats': osc('sine', 150, 55, 0.25, 0.005, 0.9); noise(0.12, 400, 0.6, 0.5); break;
            case 'victoire': [523, 659, 784, 1047].forEach(function (f, i) { osc('triangle', f, 0, 0.35, 0.01, 0.55, i * 0.13); }); break;
            case 'boss': osc('sawtooth', 70, 48, 1.3, 0.1, 0.7); osc('sawtooth', 73, 50, 1.3, 0.1, 0.5); noise(1.2, 250, 0.4, 0.5); break;
            case 'levier': osc('square', 1400, 0, 0.03, 0.002, 0.4); osc('square', 900, 0, 0.04, 0.002, 0.4, 0.06); break;
            case 'magie': for (var k = 0; k < 6; k++) osc('sine', 900 + Math.random() * 1400, 0, 0.35, 0.02, 0.18, k * 0.05); break;
            case 'pas': noise(0.06, 300, 0.8, 0.25); break;
        }
    }

    // --- les créatures et objets dessinés et animés (« spectre », « torche:#ff9a3c »…) ----------
    var KINDS3 = { spectre: 1, slime: 1, demon: 1, gardien: 1, torche: 1, brasier: 1, cle: 1, potion: 1, coffre: 1, portail: 1,
        orbe: 1, boule_feu: 1, levier: 1, levier_on: 1, poussiere: 1, crane: 1 };
    var LIGHTS3 = { torche: ['#ff9a3c', 4.5], brasier: ['#ff7a2a', 6], portail: ['#b48cff', 4.5], orbe: ['#7fdcff', 3],
        boule_feu: ['#ff6a00', 3.5], levier_on: ['#5dff8a', 1.8], gardien: ['#ff3b3b', 3],
        cle: ['#ffd54a', 1.4], potion: ['#ff6b6b', 1.1], coffre: ['#ffe27a', 1.2], levier: ['#ff8a8a', 0.9] };
    var kindCache = {};

    function kindOf(e) {
        if (typeof e !== 'string') return null;
        var p = e.split(':');
        return KINDS3[p[0]] ? { k: p[0], c: p[1] && COLOR_OK.test(p[1]) ? p[1] : null } : null;
    }

    function drawKind(k, col, f, t) {
        var tall = { spectre: 1, demon: 1, gardien: 1, torche: 1, portail: 1 }[k];
        var W = 64, H = tall ? 96 : 64;
        if (k === 'gardien') { W = 96; H = 128; }
        var cv = document.createElement('canvas');
        cv.width = W; cv.height = H;
        var g = cv.getContext('2d');
        var ph = f / 8 * Math.PI * 2;
        var glow = function (x, y, r, c) {
            var gr = g.createRadialGradient(x, y, 0, x, y, r);
            gr.addColorStop(0, c); gr.addColorStop(1, 'rgba(0,0,0,0)');
            g.fillStyle = gr; g.beginPath(); g.arc(x, y, r, 0, 6.3); g.fill();
        };
        var flamme = function (x, y, s, c1, c2) {
            for (var i = 0; i < 3; i++) {
                var w = s * (1 - i * 0.28), hh = s * 1.9 * (1 - i * 0.2) * (0.9 + 0.12 * Math.sin(ph * 2 + i));
                g.fillStyle = i === 0 ? c1 : i === 1 ? c2 : '#fff6c8';
                g.beginPath();
                g.moveTo(x - w, y);
                g.quadraticCurveTo(x - w * 0.9, y - hh * 0.6, x + Math.sin(ph + i) * w * 0.3, y - hh);
                g.quadraticCurveTo(x + w * 0.9, y - hh * 0.6, x + w, y);
                g.closePath(); g.fill();
            }
        };
        switch (k) {
            case 'spectre': {
                var c = col || '#9fdcff', by = 8 + Math.sin(ph) * 4;
                glow(32, 40 + by, 34, 'rgba(120,200,255,0.25)');
                g.globalAlpha = 0.85;
                var gr = g.createLinearGradient(0, 10, 0, 90);
                gr.addColorStop(0, '#ffffff'); gr.addColorStop(0.45, c); gr.addColorStop(1, 'rgba(60,90,140,0)');
                g.fillStyle = gr;
                g.beginPath();
                g.moveTo(10, 50 + by);
                g.bezierCurveTo(10, 8 + by, 54, 8 + by, 54, 50 + by);
                for (var wv = 0; wv <= 4; wv++) g.lineTo(54 - wv * 11, 86 + by + Math.sin(ph * 2 + wv) * 5 * (wv % 2 ? 1 : -1));
                g.closePath(); g.fill();
                g.globalAlpha = 1;
                g.fillStyle = '#0b1a2e';
                g.beginPath(); g.ellipse(24, 38 + by, 5, 7, 0, 0, 6.3); g.ellipse(40, 38 + by, 5, 7, 0, 0, 6.3); g.fill();
                glow(24, 38 + by, 6, 'rgba(160,240,255,0.9)'); glow(40, 38 + by, 6, 'rgba(160,240,255,0.9)');
                g.fillStyle = '#0b1a2e'; g.beginPath(); g.ellipse(32, 54 + by, 6, 4 + Math.sin(ph) * 2, 0, 0, 6.3); g.fill();
                break;
            }
            case 'slime': {
                var c2 = col || '#5ee06a', sq = Math.sin(ph) * 4;
                g.fillStyle = 'rgba(0,0,0,0.3)'; g.beginPath(); g.ellipse(32, 60, 24, 4, 0, 0, 6.3); g.fill();
                var gs = g.createRadialGradient(26, 30 + sq, 4, 32, 40, 30);
                gs.addColorStop(0, '#eaffd8'); gs.addColorStop(0.35, c2); gs.addColorStop(1, '#1f6b2a');
                g.fillStyle = gs;
                g.beginPath(); g.moveTo(6, 60); g.bezierCurveTo(4, 20 + sq, 60, 20 + sq, 58, 60); g.closePath(); g.fill();
                g.fillStyle = '#fff'; g.beginPath(); g.arc(24, 40 + sq / 2, 6, 0, 6.3); g.arc(40, 40 + sq / 2, 6, 0, 6.3); g.fill();
                g.fillStyle = '#111'; g.beginPath(); g.arc(25, 41 + sq / 2, 3, 0, 6.3); g.arc(41, 41 + sq / 2, 3, 0, 6.3); g.fill();
                break;
            }
            case 'demon': {
                var c3 = col || '#c0392b';
                glow(32, 50, 40, 'rgba(255,80,20,' + (0.25 + 0.1 * Math.sin(ph * 2)) + ')');
                var gd = g.createLinearGradient(0, 14, 0, 94);
                gd.addColorStop(0, shade(c3, 1.2)); gd.addColorStop(1, shade(c3, 0.35));
                g.fillStyle = gd;
                g.beginPath(); g.moveTo(16, 94); g.lineTo(12, 50); g.quadraticCurveTo(10, 22, 32, 20); g.quadraticCurveTo(54, 22, 52, 50); g.lineTo(48, 94); g.closePath(); g.fill();
                g.fillStyle = '#2a0a06';
                g.beginPath(); g.moveTo(18, 26); g.quadraticCurveTo(8, 10, 6, 2); g.quadraticCurveTo(16, 10, 24, 22); g.fill();
                g.beginPath(); g.moveTo(46, 26); g.quadraticCurveTo(56, 10, 58, 2); g.quadraticCurveTo(48, 10, 40, 22); g.fill();
                glow(25, 36, 7, '#ffdd55'); glow(39, 36, 7, '#ffdd55');
                g.fillStyle = '#2a0a06'; g.fillRect(24, 48, 16, 3);
                flamme(32, 96, 10 + Math.sin(ph) * 2, 'rgba(255,90,20,0.7)', 'rgba(255,200,60,0.7)');
                break;
            }
            case 'gardien': {
                var pul = 0.5 + 0.5 * Math.sin(ph);
                glow(48, 60, 60, 'rgba(255,40,40,' + (0.15 + 0.15 * pul) + ')');
                var gg = g.createLinearGradient(0, 10, 0, 128);
                gg.addColorStop(0, '#5b5f6e'); gg.addColorStop(1, '#22242c');
                g.fillStyle = gg;
                g.beginPath(); g.moveTo(14, 126); g.lineTo(8, 56); g.lineTo(22, 30); g.lineTo(34, 14); g.lineTo(62, 14); g.lineTo(74, 30); g.lineTo(88, 56); g.lineTo(82, 126); g.closePath(); g.fill();
                g.fillStyle = '#3a3d48'; g.fillRect(0, 50, 18, 46); g.fillRect(78, 50, 18, 46);
                g.strokeStyle = 'rgba(255,70,70,' + (0.5 + 0.5 * pul) + ')'; g.lineWidth = 2;
                g.beginPath(); g.moveTo(48, 50); g.lineTo(40, 70); g.lineTo(56, 80); g.lineTo(44, 104); g.stroke();
                g.beginPath(); g.moveTo(26, 66); g.lineTo(32, 86); g.moveTo(70, 66); g.lineTo(64, 86); g.stroke();
                glow(38, 34, 9, '#ff4040'); glow(58, 34, 9, '#ff4040');
                g.fillStyle = '#fff2f2'; g.beginPath(); g.arc(38, 34, 2.5, 0, 6.3); g.arc(58, 34, 2.5, 0, 6.3); g.fill();
                break;
            }
            case 'torche': {
                g.fillStyle = '#4a2c14'; g.fillRect(29, 46, 6, 50);
                g.fillStyle = '#6b4321'; g.fillRect(25, 40, 14, 8);
                glow(32, 26, 30, 'rgba(255,150,50,0.35)');
                flamme(32, 42, 9, '#ff6a00', '#ffc23a');
                break;
            }
            case 'brasier': {
                glow(32, 22, 32, 'rgba(255,130,40,0.4)');
                flamme(32, 36, 16, '#ff5a00', '#ffb02e');
                g.fillStyle = '#3a3a40'; g.beginPath(); g.moveTo(8, 34); g.lineTo(56, 34); g.lineTo(48, 50); g.lineTo(16, 50); g.closePath(); g.fill();
                g.fillStyle = '#26262b'; g.fillRect(28, 50, 8, 12); g.fillRect(18, 60, 28, 4);
                break;
            }
            case 'cle': {
                var ky = 32 + Math.sin(ph) * 3;
                glow(32, ky, 22, 'rgba(255,215,80,0.35)');
                g.strokeStyle = '#f1c40f'; g.lineWidth = 5;
                g.beginPath(); g.arc(20, ky, 9, 0, 6.3); g.stroke();
                g.beginPath(); g.moveTo(29, ky); g.lineTo(54, ky); g.moveTo(46, ky); g.lineTo(46, ky + 8); g.moveTo(52, ky); g.lineTo(52, ky + 6); g.stroke();
                g.fillStyle = '#fff6c8'; g.fillRect(16 + (f % 8) * 4, ky - 2, 3, 3);
                break;
            }
            case 'potion': {
                var pc = col || '#e74c3c';
                glow(32, 40, 22, 'rgba(255,80,80,0.25)');
                g.fillStyle = 'rgba(220,240,255,0.55)';
                g.beginPath(); g.arc(32, 42, 15, 0, 6.3); g.fill(); g.fillRect(27, 14, 10, 18);
                g.fillStyle = pc; g.beginPath(); g.arc(32, 44, 13, 0, Math.PI); g.lineTo(19, 44); g.fill();
                g.fillRect(19, 38, 26, 6);
                g.fillStyle = '#8b5a2b'; g.fillRect(26, 9, 12, 7);
                g.fillStyle = 'rgba(255,255,255,0.7)'; g.fillRect(24, 32, 3, 8);
                break;
            }
            case 'coffre': {
                g.fillStyle = '#6b4321'; g.fillRect(8, 30, 48, 30);
                g.fillStyle = '#7d5129'; g.beginPath(); g.moveTo(8, 30); g.quadraticCurveTo(32, 12, 56, 30); g.fill();
                g.fillStyle = '#c9a227'; g.fillRect(8, 34, 48, 4); g.fillRect(29, 30, 6, 30);
                glow(32, 44, 6, '#ffe27a');
                break;
            }
            case 'portail': {
                glow(32, 50, 34, 'rgba(180,140,255,0.4)');
                for (var r = 0; r < 3; r++) {
                    g.strokeStyle = ['#b48cff', '#7fdcff', '#ffffff'][r]; g.lineWidth = 4 - r;
                    g.beginPath(); g.ellipse(32, 50, 22 - r * 5, 38 - r * 9, 0, ph + r, ph + r + 4.6); g.stroke();
                }
                glow(32, 50, 14, 'rgba(255,255,255,0.8)');
                break;
            }
            case 'orbe': {
                var oy = 30 + Math.sin(ph) * 4;
                glow(32, oy, 28, 'rgba(127,220,255,0.45)');
                var go = g.createRadialGradient(28, oy - 4, 2, 32, oy, 14);
                go.addColorStop(0, '#ffffff'); go.addColorStop(0.5, col || '#7fdcff'); go.addColorStop(1, '#1b4f8a');
                g.fillStyle = go; g.beginPath(); g.arc(32, oy, 13, 0, 6.3); g.fill();
                break;
            }
            case 'boule_feu': {
                glow(32, 32, 30, 'rgba(255,120,20,0.5)');
                var gb = g.createRadialGradient(32, 32, 2, 32, 32, 18);
                gb.addColorStop(0, '#fff6c8'); gb.addColorStop(0.4, '#ffb02e'); gb.addColorStop(1, 'rgba(255,60,0,0)');
                g.fillStyle = gb; g.beginPath(); g.arc(32 + Math.sin(ph * 3) * 2, 32, 18, 0, 6.3); g.fill();
                break;
            }
            case 'levier':
            case 'levier_on': {
                var on = k === 'levier_on';
                g.fillStyle = '#3a3d48'; g.fillRect(18, 40, 28, 20);
                g.strokeStyle = '#8b8f9c'; g.lineWidth = 5;
                g.beginPath(); g.moveTo(32, 46); g.lineTo(on ? 48 : 16, on ? 30 : 22); g.stroke();
                g.fillStyle = on ? '#5dff8a' : '#ff5d5d'; g.beginPath(); g.arc(on ? 48 : 16, on ? 30 : 22, 5, 0, 6.3); g.fill();
                if (on) glow(32, 50, 20, 'rgba(93,255,138,0.35)');
                break;
            }
            case 'poussiere': {
                for (var q = 0; q < 6; q++) {
                    var rr = 6 + f * 2 + q * 2;
                    g.fillStyle = 'rgba(200,200,210,' + Math.max(0, 0.5 - f * 0.06) + ')';
                    g.beginPath(); g.arc(32 + Math.cos(q) * f * 2.5, 40 + Math.sin(q * 2) * f * 2, rr, 0, 6.3); g.fill();
                }
                break;
            }
            case 'crane': {
                g.fillStyle = '#e8e2d0'; g.beginPath(); g.arc(32, 42, 14, 0, 6.3); g.fill(); g.fillRect(24, 50, 16, 10);
                g.fillStyle = '#1a1a1a'; g.beginPath(); g.arc(26, 42, 4, 0, 6.3); g.arc(38, 42, 4, 0, 6.3); g.fill();
                break;
            }
        }
        return cv;
    }

    function kindImage(kc, t) {
        var f = Math.floor(t / 110) % 8;
        var key = kc.k + ':' + (kc.c || '') + ':' + f;
        if (!kindCache[key]) kindCache[key] = drawKind(kc.k, kc.c, f, t);
        return kindCache[key];
    }

    var shadeCtx = document.createElement('canvas').getContext('2d');
    function shade(col, f) {
        shadeCtx.fillStyle = '#888';
        shadeCtx.fillStyle = col;
        var h = shadeCtx.fillStyle;
        if (h[0] !== '#') return col;
        var r = parseInt(h.substr(1, 2), 16), g = parseInt(h.substr(3, 2), 16), b = parseInt(h.substr(5, 2), 16);
        var k = function (v) { return Math.max(0, Math.min(255, Math.round(f >= 1 ? v + (255 - v) * (f - 1) : v * f))); };
        return 'rgb(' + k(r) + ',' + k(g) + ',' + k(b) + ')';
    }

    // --- la télé de la room (ecran3d) : DOOM s'affiche sur l'écran de ce furni -----------------------------
    var scr3 = null, scrKey3 = '', tv3 = null, tvHint3 = null;

    function setScreen3(e) {
        var key = e ? JSON.stringify(e) : '';
        if (key === scrKey3) return;
        scrKey3 = key;
        var m = e && Array.isArray(e.m) && e.m.length === 4 ? e.m.map(function (v) { return Math.max(0, Math.min(0.45, +v || 0)); }) : [0.08, 0.08, 0.08, 0.08];
        scr3 = e && /^(10|20):\d+$/.test(String(e.k)) ? { k: String(e.k), m: m, p: e.p === 'g' || e.p === 'd' ? e.p : '' } : null;
        dmFermer();
        if (tv3) { tv3.remove(); tvHint3.remove(); tv3 = tvHint3 = null; }
        if (scr3) {
            creerTele3();
            if (dm && dm.on) dmOuvrir();
        }
    }

    // --- Doom sur la télé : le vrai moteur, dans une iframe isolée (sans accès à la page ni à la session) ----------
    // Le joueur aux commandes reçoit les touches ; ses commandes partent au serveur, qui les relaie aux spectateurs.
    var dm = null, dmIf = null, dmLbl = null, dmKey = '', dmHist = [], dmReady = false, dmLoop = false, dmKeys = {};
    var DM_URL = /^\/[A-Za-z0-9_\/-]*\/$/;

    function onDoom(d) {
        if (d.t === 'dmc') {
            if (!dm || d.s !== dm.s || dm.role !== 'spect' || typeof d.c !== 'string') return;
            dmHist.push({ i: +d.i, c: d.c });
            if (dmIf && dmReady) dmIf.contentWindow.postMessage({ t: 'cmds', i: +d.i, c: d.c }, '*');
            return;
        }
        var on = !!d.on && DM_URL.test(String(d.url || ''));
        dm = on ? { on: true, s: +d.s || 0, role: d.s ? (d.role === 'pilote' ? 'pilote' : 'spect') : '', ep: +d.ep || 1, map: +d.map || 1,
            sk: +d.sk || 3, n: String(d.n || ''), url: String(d.url) } : null;
        var key = dm ? [dm.url, dm.s, dm.role, dm.ep, dm.map, dm.sk].join('|') : '';
        if (key !== dmKey) {
            dmKey = key;
            dmHist = [];
            dmFermer();
            if (dm && scr3 && tv3) dmOuvrir();
        }
        dmLabel();
    }

    function dmOuvrir() {
        if (!dm || !tv3) return;
        dmFermer();
        dmReady = false;
        dmIf = document.createElement('iframe');
        dmIf.setAttribute('sandbox', 'allow-scripts');
        dmIf.setAttribute('allow', 'autoplay');
        dmIf.setAttribute('referrerpolicy', 'no-referrer');
        dmIf.style.cssText = 'position:absolute;border:0;background:#000;pointer-events:none;box-shadow:0 0 14px rgba(255,80,40,.45)';
        var mode = dm.s ? dm.role : 'demo';
        dmIf.src = dm.url + 'index.html#mode=' + mode + '&ep=' + dm.ep + '&map=' + dm.map + '&sk=' + dm.sk + '&s=' + dm.s;
        dmLbl = el('div', 'position:absolute;height:1.6em;display:flex;align-items:center;justify-content:center;pointer-events:none;'
            + 'font:bold 11px Ubuntu,Arial,sans-serif;color:#fff;text-shadow:0 1px 2px #000;white-space:nowrap;overflow:hidden');
        tv3.append(dmIf, dmLbl);
        dmLabel();
        if (!dmLoop) { dmLoop = true; requestAnimationFrame(dmFrame); }
    }

    function dmFermer() {
        dmRelacher();
        if (dmIf) dmIf.remove();
        if (dmLbl) dmLbl.remove();
        dmIf = dmLbl = null;
        dmReady = false;
    }

    function dmLabel() {
        if (!dmLbl || !dm) return;
        dmLbl.textContent = dm.role === 'pilote' ? '' : dm.s ? '🎮 ' + (dm.n || 'Un joueur') + ' joue à DOOM' : '🛋 Assieds-toi pour jouer à DOOM';
        dmLbl.style.background = dmLbl.textContent ? 'rgba(0,0,0,.45)' : 'transparent';
    }

    function dmFrame() {
        if (!dmIf || !dm || !scr3) { dmLoop = false; return; }
        placerTele3();
        requestAnimationFrame(dmFrame);
    }

    window.addEventListener('message', function (e) {
        if (!dmIf || e.source !== dmIf.contentWindow) return;
        var d = e.data;
        if (!d || typeof d !== 'object') return;
        if (d.t === 'ready') {
            dmReady = true;
            dmHist.forEach(function (h) { dmIf.contentWindow.postMessage({ t: 'cmds', i: h.i, c: h.c }, '*'); });
        } else if (d.t === 'cmds' && dm && dm.s && dm.role === 'pilote' && typeof d.c === 'string' && /^([0-9a-f]{10}){1,140}$/.test(d.c)) {
            send({ a: 'dm', s: dm.s, i: +d.i, c: d.c });
        }
    });

    // les touches de Doom (codes du moteur) : flèches, tir, ouvrir, armes
    var DM_CODES = { ArrowLeft: 0xac, ArrowUp: 0xad, ArrowRight: 0xae, ArrowDown: 0xaf, Space: 0x9d, ShiftLeft: 32, ShiftRight: 32,
        Digit1: 49, Digit2: 50, Digit3: 51, Digit4: 52, Digit5: 53, Digit6: 54, Digit7: 55 };
    function dmTouche(code, down) {
        if (!dmIf || !dmReady) return;
        if (down && dmKeys[code]) return;
        dmKeys[code] = down;
        dmIf.contentWindow.postMessage({ t: 'key', k: DM_CODES[code], d: down }, '*');
    }
    function dmRelacher() {
        Object.keys(dmKeys).forEach(function (c) { if (dmKeys[c]) dmTouche(c, false); });
        dmKeys = {};
    }
    window.addEventListener('keydown', function (e) {
        if (!dm || dm.role !== 'pilote' || !dmIf) return;
        var tg = e.target, ecrit = tg && (tg.tagName === 'INPUT' || tg.tagName === 'TEXTAREA') && tg.value;
        if (e.code === 'Escape') {
            e.preventDefault(); e.stopPropagation();
            send({ a: 'q3' });
            return;
        }
        if (!DM_CODES[e.code]) return;
        if ((e.code === 'Space' || e.code.indexOf('Digit') === 0 || e.code.indexOf('Shift') === 0) && ecrit) return;
        e.preventDefault(); e.stopPropagation();
        dmTouche(e.code, true);
    }, true);
    window.addEventListener('keyup', function (e) {
        if (dm && dm.role === 'pilote' && DM_CODES[e.code] && dmKeys[e.code]) dmTouche(e.code, false);
    }, true);
    window.addEventListener('blur', dmRelacher);

    function creerTele3() {
        if (tv3 && document.body.contains(tv3)) return;
        tv3 = el('div', 'position:fixed;z-index:33;pointer-events:none;transform-origin:0 0;display:none;overflow:visible');
        tvHint3 = el('div', 'position:fixed;z-index:40;pointer-events:none;display:none;transform:translateX(-50%);background:rgba(10,12,24,.88);'
            + 'color:#fff;font:bold 11px Ubuntu,Arial,sans-serif;padding:3px 9px;border-radius:6px;white-space:nowrap;border:1px solid rgba(255,255,255,.2)',
            '⬆ ⬇ ⬅ ➡ bouger  ·  Espace : tirer  ·  Maj : ouvrir  ·  1-7 : armes  ·  Échap : se lever');
        document.body.append(tv3, tvHint3);
    }

    // l'écran suit le furni (zoom, déplacement de la vue) ; sur un mur, il penche comme le mur
    function placerTele3() {
        if (!tv3 || !scr3) return;
        var p = scr3.k.split(':'), r = null;
        try { r = api.getRoomEngine().getRoomObjectBoundingRectangle(currentRoomId(), +p[1], +p[0], 1); } catch (e) { r = null; }
        if (!r || !(r.width > 6) || !(r.height > 6)) {
            tv3.style.display = 'none';
            tvHint3.style.display = 'none';
            return;
        }
        var sk = scr3.p === 'g' ? -1 : scr3.p === 'd' ? 1 : 0;
        var hFull = Math.max(6, r.height - (sk ? r.width / 2 : 0));
        var top = sk < 0 ? r.y + r.width / 2 : r.y;
        tv3.style.display = 'block';
        tv3.style.left = Math.round(r.x) + 'px';
        tv3.style.top = Math.round(top) + 'px';
        tv3.style.width = Math.round(r.width) + 'px';
        tv3.style.height = Math.round(hFull) + 'px';
        tv3.style.transform = sk ? 'skewY(' + (sk * 26.565) + 'deg)' : 'none';
        var m = scr3.m;   // haut, droite, bas, gauche
        var L = (m[3] * 100) + '%', T = (m[0] * 100) + '%', W = ((1 - m[1] - m[3]) * 100) + '%', H = ((1 - m[0] - m[2]) * 100) + '%';
        if (dmIf) {
            dmIf.style.left = L; dmIf.style.top = T; dmIf.style.width = W; dmIf.style.height = H;
            dmLbl.style.left = L; dmLbl.style.width = W;
            dmLbl.style.top = 'calc(' + T + ' + ' + H + ' - 1.6em)';
        }
        if (dm && dm.role === 'pilote') {
            tvHint3.style.display = 'block';
            tvHint3.style.left = Math.round(r.x + r.width / 2) + 'px';
            tvHint3.style.top = Math.round(r.y + r.height + 6) + 'px';
        } else tvHint3.style.display = 'none';
    }

    // --- le monde ouvert : les bords reliés à une room voisine (flèches et panneau), et le passage --------------
    var MONDE_FL = ['↘', '↙', '↖', '↗'];
    var monde = null, mondeEls = [], mondeLoop = false, mondeVoile = null;

    function onMonde(d) {
        mondeEls.forEach(function (m) { m.el.remove(); });
        mondeEls = [];
        monde = { room: d.room };
        (Array.isArray(d.l) ? d.l : []).slice(0, 4).forEach(function (b) {
            var c = b.c | 0;
            if (c < 0 || c > 3) return;
            var cs = (Array.isArray(b.cases) ? b.cases : []).slice(0, 128);
            cs.forEach(function (t) {
                var e = el('div', 'position:fixed;z-index:30;pointer-events:none;transform:translate(-50%,-50%);color:rgba(255,255,255,.7);'
                    + 'font:bold 15px Ubuntu,Arial,sans-serif;text-shadow:0 0 4px rgba(0,0,0,.9);display:none', MONDE_FL[c]);
                document.body.appendChild(e);
                mondeEls.push({ el: e, x: +t[0], y: +t[1], z: +t[2] || 0, dy: 0 });
            });
            var mid = cs[Math.floor(cs.length / 2)];
            if (!mid) return;
            var s = el('div', 'position:fixed;z-index:31;pointer-events:none;transform:translate(-50%,-100%);background:rgba(18,22,40,.85);'
                + 'color:#fff;font:bold 12px Ubuntu,Arial,sans-serif;padding:3px 9px;border-radius:7px;white-space:nowrap;'
                + 'border:1px solid rgba(255,255,255,.25);box-shadow:0 2px 6px rgba(0,0,0,.4);display:none',
                MONDE_FL[c] + '  ' + String(b.nom || '').slice(0, 60));
            document.body.appendChild(s);
            mondeEls.push({ el: s, x: +mid[0], y: +mid[1], z: +mid[2] || 0, dy: -26 });
        });
        if (mondeEls.length && !mondeLoop) { mondeLoop = true; requestAnimationFrame(mondeFrame); }
    }

    function mondeFrame() {
        var roomId = currentRoomId();
        if (!monde || !mondeEls.length || roomId !== monde.room) {
            mondeEls.forEach(function (m) { m.el.style.display = 'none'; });
            mondeLoop = false;
            return;
        }
        var geo = null, canvas = null, scale = 1;
        try {
            var eng = api.getRoomEngine();
            geo = eng.getRoomInstanceGeometry(roomId, 1);
            canvas = eng.getRoomInstanceRenderingCanvas(roomId, 1);
            if (canvas) scale = typeof eng.getCanvasTransformScale === 'function' ? eng.getCanvasTransformScale(canvas) : (canvas.scale || 1);
        } catch (e) { geo = null; }
        var abs = Math.abs(scale) || 1;
        mondeEls.forEach(function (m) {
            var pt = null;
            if (geo && canvas) { try { pt = tileToScreen(geo, canvas, scale, m.x, m.y, m.z); } catch (e) { pt = null; } }
            if (!pt) { m.el.style.display = 'none'; return; }
            m.el.style.display = 'block';
            m.el.style.left = Math.round(pt.x) + 'px';
            m.el.style.top = Math.round(pt.y + (m.dy || 0) * abs) + 'px';
        });
        requestAnimationFrame(mondeFrame);
    }

    // on part vers la room voisine : un fondu avec son nom, jusqu'à ce que la nouvelle room soit là
    function mondeGo(d) {
        if (!mondeVoile) {
            mondeVoile = el('div', 'position:fixed;inset:0;z-index:520;pointer-events:none;display:flex;align-items:center;justify-content:center;'
                + 'background:radial-gradient(circle,rgba(14,18,36,.8),rgba(4,5,12,.97));opacity:0;transition:opacity .22s ease;'
                + 'color:#fff;font:bold 26px Ubuntu,Arial,sans-serif;text-shadow:0 2px 10px #000;letter-spacing:.5px');
            document.body.appendChild(mondeVoile);
        }
        var c = d.c | 0;
        mondeVoile.textContent = (MONDE_FL[c] || '') + '  ' + String(d.nom || '').slice(0, 60);
        void mondeVoile.offsetWidth;
        mondeVoile.style.opacity = '1';
        var depart = currentRoomId(), t0 = performance.now(), vu = 0;
        var tick = setInterval(function () {
            var r = currentRoomId(), now = performance.now();
            if (r && r !== depart && !vu) vu = now;
            if ((vu && now - vu > 450) || now - t0 > 6000) {
                clearInterval(tick);
                mondeVoile.style.opacity = '0';
            }
        }, 60);
    }

    // --- la fresque collective : un furni de la room devient une toile de pixels --------------------------
    var fqRoom = 0, fqs = {}, fqPal = [], fqLoop = false, fqEd = null, fqSel = 5;

    function onFresque(d) {
        if (d.t === 'fqs') {
            Object.keys(fqs).forEach(function (id) { fqs[id].box.remove(); });
            fqs = {};
            fqRoom = d.room;
            fqPal = (Array.isArray(d.pal) ? d.pal : []).slice(0, 16).map(function (c) { return /^#[0-9a-fA-F]{6}$/.test(c) ? c : '#ffffff'; });
            while (fqPal.length < 16) fqPal.push('#ffffff');
            (Array.isArray(d.l) ? d.l : []).slice(0, 4).forEach(function (f) {
                if (!/^(10|20):\d+$/.test(String(f.k))) return;
                var w = Math.max(4, Math.min(128, f.w | 0)), h = Math.max(4, Math.min(128, f.h | 0));
                var m = Array.isArray(f.m) && f.m.length === 4 ? f.m.map(function (v) { return Math.max(0, Math.min(0.45, +v || 0)); }) : [0.05, 0.05, 0.05, 0.05];
                var o = { id: f.id | 0, k: String(f.k), w: w, h: h, m: m, p: f.p === 'g' || f.p === 'd' ? f.p : '', d: Math.max(0, f.d | 0),
                    px: new Uint8Array(w * h), attente: 0 };
                var s = String(f.px || '');
                for (var i = 0; i < w * h; i++) o.px[i] = parseInt(s.charAt(i), 16) || 0;
                o.box = el('div', 'position:fixed;z-index:32;pointer-events:none;transform-origin:0 0;display:none');
                o.cv = el('canvas', 'position:absolute;image-rendering:pixelated;pointer-events:auto;cursor:pointer;box-shadow:0 0 5px rgba(0,0,0,.35)');
                o.cv.width = w;
                o.cv.height = h;
                o.cv.title = '🎨 Fresque collective : clique pour peindre';
                o.cv.addEventListener('mousedown', function (e) { e.stopPropagation(); });
                o.cv.addEventListener('click', function (e) { e.stopPropagation(); fqOuvrir(o); });
                o.box.appendChild(o.cv);
                document.body.appendChild(o.box);
                fqDessiner(o);
                var vieux = fqEd && fqEd.o.id === o.id ? fqEd : null;
                fqs[o.id] = o;
                if (vieux) { vieux.o = o; fqEdDessiner(); }
            });
            if (fqEd && !fqs[fqEd.o.id]) fqFermer();
            if (Object.keys(fqs).length && !fqLoop) { fqLoop = true; requestAnimationFrame(fqFrame); }
            return;
        }
        var o = fqs[d.id];
        if (!o || d.room !== fqRoom) return;
        if (d.t === 'fqp') {
            var x = d.x | 0, y = d.y | 0, c = d.c & 15;
            if (x < 0 || y < 0 || x >= o.w || y >= o.h) return;
            o.px[y * o.w + x] = c;
            var g = o.cv.getContext('2d');
            g.fillStyle = fqPal[c];
            g.fillRect(x, y, 1, 1);
            if (fqEd && fqEd.o === o && !fqEd.tl) fqEdDessiner();
        } else if (d.t === 'fqw') {
            o.attente = performance.now() + Math.max(0, +d.w || 0) * 1000;
            if (fqEd && fqEd.o === o) fqEdStatut();
        } else if (d.t === 'fqi') {
            if (fqEd && fqEd.o === o && fqEd.hx === d.x && fqEd.hy === d.y) {
                fqEd.qui = String(d.n || '');
                fqEdInfo();
            }
        } else if (d.t === 'fqt') {
            if (!fqEd || fqEd.o !== o || !fqEd.tlRecu) return;
            var n = Math.max(1, Math.min(400, d.n | 0)), i = d.i | 0;
            if (i < 0 || i >= n || typeof d.d !== 'string' || !/^[0-9a-f]*$/.test(d.d)) return;
            fqEd.tlRecu[i] = d.d;
            fqEd.tlN = n;
            var tous = true;
            for (var k = 0; k < n; k++) if (typeof fqEd.tlRecu[k] !== 'string') { tous = false; break; }
            if (tous) fqTimelapse(fqEd.tlRecu.join(''));
        }
    }

    function fqDessiner(o) {
        var g = o.cv.getContext('2d'), img = g.createImageData(o.w, o.h);
        var rgb = fqPal.map(function (c) { return [parseInt(c.substr(1, 2), 16), parseInt(c.substr(3, 2), 16), parseInt(c.substr(5, 2), 16)]; });
        for (var i = 0; i < o.w * o.h; i++) {
            var q = rgb[o.px[i]] || rgb[0];
            img.data[i * 4] = q[0]; img.data[i * 4 + 1] = q[1]; img.data[i * 4 + 2] = q[2]; img.data[i * 4 + 3] = 255;
        }
        g.putImageData(img, 0, 0);
    }

    // la toile suit le furni (zoom, déplacement de la vue) ; sur un mur, elle penche comme le mur
    function fqFrame() {
        var roomId = currentRoomId(), ids = Object.keys(fqs);
        if (!ids.length || roomId !== fqRoom) {
            ids.forEach(function (id) { fqs[id].box.remove(); });
            if (roomId !== fqRoom) { fqs = {}; fqFermer(); }
            fqLoop = false;
            return;
        }
        ids.forEach(function (id) {
            var o = fqs[id], p = o.k.split(':'), r = null;
            try { r = api.getRoomEngine().getRoomObjectBoundingRectangle(roomId, +p[1], +p[0], 1); } catch (e) { r = null; }
            if (!r || !(r.width > 6) || !(r.height > 6)) { o.box.style.display = 'none'; return; }
            var sk = o.p === 'g' ? -1 : o.p === 'd' ? 1 : 0;
            var hFull = Math.max(6, r.height - (sk ? r.width / 2 : 0));
            var top = sk < 0 ? r.y + r.width / 2 : r.y;
            o.box.style.display = 'block';
            o.box.style.left = Math.round(r.x) + 'px';
            o.box.style.top = Math.round(top) + 'px';
            o.box.style.width = Math.round(r.width) + 'px';
            o.box.style.height = Math.round(hFull) + 'px';
            o.box.style.transform = sk ? 'skewY(' + (sk * 26.565) + 'deg)' : 'none';
            var m = o.m;
            o.cv.style.left = (m[3] * 100) + '%';
            o.cv.style.top = (m[0] * 100) + '%';
            o.cv.style.width = ((1 - m[1] - m[3]) * 100) + '%';
            o.cv.style.height = ((1 - m[0] - m[2]) * 100) + '%';
        });
        requestAnimationFrame(fqFrame);
    }

    // --- l'atelier : la fresque en grand, la palette, le délai, qui a posé quoi, le timelapse ------------------
    function fqOuvrir(o) {
        fqFermer();
        injectStyles();
        var sc = Math.max(3, Math.floor(Math.min(680 / o.w, 400 / o.h)));
        var box = el('div', 'position:fixed;left:50%;top:50%;transform:translate(-50%,-50%);z-index:470;background:#1c2030;'
            + 'border:2px solid rgba(255,255,255,.18);border-radius:12px;padding:10px 14px 12px;color:#fff;font:13px Ubuntu,Arial,sans-serif;'
            + 'box-shadow:0 12px 40px rgba(0,0,0,.6);user-select:none');
        var head = el('div', 'display:flex;align-items:center;gap:10px;margin-bottom:8px;cursor:move');
        head.appendChild(el('div', 'font-weight:bold;font-size:15px;flex:1', '🎨 Fresque collective'));
        var x = button('✖', 'habbo-btn-secondary', fqFermer);
        head.appendChild(x);
        var cv = el('canvas', 'display:block;image-rendering:pixelated;cursor:crosshair;border-radius:4px;background:#fff');
        cv.width = o.w * sc;
        cv.height = o.h * sc;
        var bas = el('div', 'display:flex;align-items:center;gap:10px;margin-top:8px;min-height:20px');
        var info = el('div', 'flex:1;color:#c9cde0;white-space:nowrap;overflow:hidden;text-overflow:ellipsis', ' ');
        var statut = el('div', 'font-weight:bold;white-space:nowrap');
        bas.append(info, statut);
        var pal = el('div', 'display:flex;gap:5px;margin-top:8px;align-items:center;flex-wrap:wrap');
        var sw = [];
        fqPal.forEach(function (c, i) {
            var b = el('div', 'width:24px;height:24px;border-radius:6px;cursor:pointer;background:' + c + ';box-sizing:border-box');
            b.addEventListener('click', function () { fqSel = i; majPal(); });
            sw.push(b);
            pal.appendChild(b);
        });
        var tl = button('▶ Timelapse', 'habbo-btn-secondary', function () {
            if (fqEd.tl || fqEd.tlRecu) return;
            fqEd.tlRecu = [];
            info.textContent = 'chargement du timelapse…';
            send({ a: 'fqt', id: o.id });
        });
        tl.style.marginLeft = 'auto';
        pal.appendChild(tl);
        function majPal() {
            sw.forEach(function (b, i) { b.style.border = i === fqSel ? '3px solid #fff' : '1px solid rgba(255,255,255,.3)'; b.style.transform = i === fqSel ? 'scale(1.12)' : 'none'; });
        }
        box.append(head, cv, bas, pal);
        document.body.appendChild(box);
        fqEd = { o: o, box: box, cv: cv, sc: sc, info: info, statut: statut, hx: -1, hy: -1, qui: '', tl: null, tlRecu: null };
        majPal();
        ['keydown', 'keyup', 'keypress'].forEach(function (t) { box.addEventListener(t, function (e) { e.stopPropagation(); }); });
        box.addEventListener('mousedown', function (e) { e.stopPropagation(); });
        // déplacer l'atelier en tirant son titre
        head.addEventListener('mousedown', function (e) {
            if (e.target !== head && e.target.parentNode !== head || e.target === x) return;
            var r = box.getBoundingClientRect(), ox = e.clientX - r.left, oy = e.clientY - r.top;
            var mv = function (ev) { box.style.transform = 'none'; box.style.left = (ev.clientX - ox) + 'px'; box.style.top = (ev.clientY - oy) + 'px'; };
            var up = function () { window.removeEventListener('mousemove', mv); window.removeEventListener('mouseup', up); };
            window.addEventListener('mousemove', mv);
            window.addEventListener('mouseup', up);
        });
        cv.addEventListener('mousemove', function (e) {
            var r = cv.getBoundingClientRect();
            var px = Math.floor((e.clientX - r.left) / r.width * o.w), py = Math.floor((e.clientY - r.top) / r.height * o.h);
            if (px === fqEd.hx && py === fqEd.hy) return;
            fqEd.hx = px; fqEd.hy = py; fqEd.qui = null;
            fqEdDessiner();
            fqEdInfo();
            clearTimeout(fqEd.qt);
            fqEd.qt = setTimeout(function () {
                if (fqEd && fqEd.hx === px && fqEd.hy === py && px >= 0 && py >= 0 && px < o.w && py < o.h) send({ a: 'fqi', id: o.id, x: px, y: py });
            }, 350);
        });
        cv.addEventListener('mouseleave', function () { if (!fqEd) return; fqEd.hx = fqEd.hy = -1; fqEdDessiner(); fqEdInfo(); });
        cv.addEventListener('click', function () {
            var e = fqEd;
            if (!e || e.tl || e.hx < 0 || e.hy < 0 || e.hx >= o.w || e.hy >= o.h) return;
            if (e.o.attente > performance.now()) {
                e.statut.style.color = '#ff8a8a';
                setTimeout(function () { if (fqEd) fqEd.statut.style.color = ''; }, 400);
                return;
            }
            e.o.attente = performance.now() + 1500;
            send({ a: 'fq', id: o.id, x: e.hx, y: e.hy, c: fqSel });
            kit('ramasser', 0.25);
        });
        fqEd.tick = setInterval(fqEdStatut, 250);
        fqEdDessiner();
        fqEdInfo();
        fqEdStatut();
    }

    function fqFermer() {
        if (!fqEd) return;
        clearInterval(fqEd.tick);
        clearTimeout(fqEd.qt);
        if (fqEd.tlTimer) clearInterval(fqEd.tlTimer);
        fqEd.box.remove();
        fqEd = null;
    }

    function fqEdDessiner(src) {
        var e = fqEd;
        if (!e) return;
        var g = e.cv.getContext('2d'), o = e.o, sc = e.sc;
        g.imageSmoothingEnabled = false;
        g.drawImage(src || o.cv, 0, 0, o.w * sc, o.h * sc);
        if (sc >= 8) {
            g.strokeStyle = 'rgba(0,0,0,.07)';
            g.lineWidth = 1;
            g.beginPath();
            for (var i = 1; i < o.w; i++) { g.moveTo(i * sc + 0.5, 0); g.lineTo(i * sc + 0.5, o.h * sc); }
            for (var j = 1; j < o.h; j++) { g.moveTo(0, j * sc + 0.5); g.lineTo(o.w * sc, j * sc + 0.5); }
            g.stroke();
        }
        if (!src && e.hx >= 0 && e.hy >= 0 && e.hx < o.w && e.hy < o.h) {
            g.fillStyle = fqPal[fqSel];
            g.globalAlpha = 0.65;
            g.fillRect(e.hx * sc, e.hy * sc, sc, sc);
            g.globalAlpha = 1;
            g.strokeStyle = '#000';
            g.lineWidth = 2;
            g.strokeRect(e.hx * sc + 1, e.hy * sc + 1, sc - 2, sc - 2);
        }
    }

    function fqEdInfo() {
        var e = fqEd;
        if (!e || e.tl) return;
        if (e.hx < 0 || e.hy < 0 || e.hx >= e.o.w || e.hy >= e.o.h) { e.info.textContent = e.o.w + ' × ' + e.o.h + ' pixels · survole un pixel pour voir qui l’a posé'; return; }
        e.info.textContent = '(' + e.hx + ', ' + e.hy + ')' + (e.qui === null ? '' : e.qui ? '  ·  posé par ' + e.qui : '  ·  vierge');
    }

    function fqEdStatut() {
        var e = fqEd;
        if (!e) return;
        if (e.tl) { e.statut.textContent = '▶ timelapse'; return; }
        var reste = Math.ceil((e.o.attente - performance.now()) / 1000);
        e.statut.textContent = reste > 0 ? '⏳ prochain pixel dans ' + reste + ' s' : '✏ à toi ! clique sur la toile';
    }

    // le timelapse : la fresque se reconstruit pixel après pixel, en 4 à 15 secondes
    function fqTimelapse(log) {
        var e = fqEd;
        if (!e) return;
        e.tlRecu = null;
        var o = e.o, n = Math.floor(log.length / 5);
        if (!n) { e.info.textContent = 'rien à rejouer : la toile est vierge'; return; }
        var buf = el('canvas');
        buf.width = o.w;
        buf.height = o.h;
        var g = buf.getContext('2d');
        g.fillStyle = fqPal[0];
        g.fillRect(0, 0, o.w, o.h);
        var duree = Math.max(4000, Math.min(15000, n * 25)), t0 = performance.now(), fait = 0;
        e.tl = true;
        e.info.textContent = n + ' pixels posés';
        e.tlTimer = setInterval(function () {
            if (fqEd !== e) return;
            var but = Math.min(n, Math.ceil((performance.now() - t0) / duree * n));
            for (; fait < but; fait++) {
                var p = fait * 5, x = parseInt(log.substr(p, 2), 16), y = parseInt(log.substr(p + 2, 2), 16), c = parseInt(log.charAt(p + 4), 16);
                g.fillStyle = fqPal[c] || fqPal[0];
                g.fillRect(x, y, 1, 1);
            }
            fqEdDessiner(buf);
            fqEdStatut();
            if (fait >= n) {
                clearInterval(e.tlTimer);
                e.tlTimer = null;
                setTimeout(function () { if (fqEd === e) { e.tl = null; fqEdDessiner(); fqEdInfo(); fqEdStatut(); } }, 1500);
            }
        }, 33);
    }

    // --- obscurité : un voile noir percé par les lumières (joueurs, torches, cases…) -------------------
    var dark = null, darkLights = [], dCanvas = null, dCtx = null, dLooping = false;

    function setDark(d, lights) {
        dark = d && typeof d.o === 'number' ? { o: Math.max(0, Math.min(0.97, d.o)), c: COLOR_OK.test(d.c || '') ? d.c : '#05060c' } : null;
        darkLights = Array.isArray(lights) ? lights.slice(0, 120) : [];
        if (dark) {
            if (!dCanvas || !document.body.contains(dCanvas)) {
                dCanvas = el('canvas', 'position:fixed;left:0;top:0;width:100vw;height:100vh;z-index:36;pointer-events:none');
                document.body.appendChild(dCanvas);
                dCtx = dCanvas.getContext('2d');
            }
            if (!dLooping) { dLooping = true; requestAnimationFrame(darkFrame); }
        } else if (dCanvas) {
            dCanvas.remove();
            dCanvas = null;
        }
    }

    function hexRgb(c) {
        shadeCtx.fillStyle = '#000';
        shadeCtx.fillStyle = c;
        var h = shadeCtx.fillStyle;
        if (h[0] !== '#') return [255, 170, 90];
        return [parseInt(h.substr(1, 2), 16), parseInt(h.substr(3, 2), 16), parseInt(h.substr(5, 2), 16)];
    }

    function darkFrame(now) {
        if (!dark || !dCanvas || currentRoomId() !== overlay.room) {
            dLooping = false;
            if (dCanvas && currentRoomId() !== overlay.room) { dCanvas.remove(); dCanvas = null; dark = null; }
            return;
        }
        var dpr = window.devicePixelRatio || 1, w = window.innerWidth, h = window.innerHeight;
        if (dCanvas.width !== Math.round(w * dpr) || dCanvas.height !== Math.round(h * dpr)) {
            dCanvas.width = Math.round(w * dpr);
            dCanvas.height = Math.round(h * dpr);
        }
        var g = dCtx;
        g.setTransform(dpr, 0, 0, dpr, 0, 0);
        g.globalCompositeOperation = 'source-over';
        g.clearRect(0, 0, w, h);
        var rgb = hexRgb(dark.c);
        g.fillStyle = 'rgba(' + rgb[0] + ',' + rgb[1] + ',' + rgb[2] + ',' + dark.o + ')';
        g.fillRect(0, 0, w, h);
        // l'échelle du zoom de la room (pour la taille des halos)
        var scale = 1;
        try {
            var eng = api.getRoomEngine(), cvs = eng.getRoomInstanceRenderingCanvas(overlay.room, 1);
            if (cvs) scale = Math.abs(typeof eng.getCanvasTransformScale === 'function' ? eng.getCanvasTransformScale(cvs) : (cvs.scale || 1)) || 1;
        } catch (e) { /* rien */ }
        var spots = [];
        darkLights.forEach(function (L) {
            var pt = null;
            if (L.k) {
                var p = String(L.k).split(':'), r = null;
                try { r = p[0] === '-1' ? sprRect(p[1]) : api.getRoomEngine().getRoomObjectBoundingRectangle(overlay.room, +p[1], +p[0], 1); } catch (e) { r = null; }
                if (r) pt = { x: r.x + r.width / 2, y: r.y + r.height * 0.62 };
            } else {
                pt = pAnchor({ x: +L.x, y: +L.y, z: +L.z || 0 });
            }
            if (pt) spots.push({ x: pt.x, y: pt.y, r: (+L.r || 3) * 42 * scale, c: L.c || null, f: 1 });
        });
        // les créatures et objets lumineux (torches, brasiers, portail…) éclairent tout seuls
        Object.keys(spr).forEach(function (id) {
            var s = spr[id];
            if (!s.kind || !LIGHTS3[s.kind.k] || s.el.style.display === 'none') return;
            var r = sprRect(id);
            if (!r) return;
            var L = LIGHTS3[s.kind.k];
            var fl = s.kind.k === 'torche' || s.kind.k === 'brasier' ? 0.92 + 0.1 * Math.sin(now / 85 + +id * 1.7) : 1;
            spots.push({ x: r.x + r.width / 2, y: r.y + r.height * 0.45, r: L[1] * 40 * scale * fl, c: L[0], f: fl });
        });
        // on perce le voile…
        g.globalCompositeOperation = 'destination-out';
        spots.forEach(function (s) {
            var gr = g.createRadialGradient(s.x, s.y, 0, s.x, s.y, s.r);
            gr.addColorStop(0, 'rgba(0,0,0,1)'); gr.addColorStop(0.55, 'rgba(0,0,0,0.75)'); gr.addColorStop(1, 'rgba(0,0,0,0)');
            g.fillStyle = gr;
            g.beginPath(); g.ellipse(s.x, s.y, s.r, s.r * 0.62, 0, 0, 6.3); g.fill();
        });
        // … et on teinte la lumière (chaude pour les flammes)
        g.globalCompositeOperation = 'lighter';
        spots.forEach(function (s) {
            if (!s.c) return;
            var c = hexRgb(s.c);
            var gr = g.createRadialGradient(s.x, s.y, 0, s.x, s.y, s.r * 0.8);
            gr.addColorStop(0, 'rgba(' + c[0] + ',' + c[1] + ',' + c[2] + ',' + (0.22 * s.f).toFixed(2) + ')'); gr.addColorStop(1, 'rgba(0,0,0,0)');
            g.fillStyle = gr;
            g.beginPath(); g.ellipse(s.x, s.y, s.r * 0.8, s.r * 0.5, 0, 0, 6.3); g.fill();
        });
        g.globalCompositeOperation = 'source-over';
        requestAnimationFrame(darkFrame);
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
            if (data.room === currentRoomId()) {
                // voile et musique de toute la room : appliqués seulement quand ils changent
                var vk = data.veil ? JSON.stringify(data.veil) : '';
                if (vk !== overlayVeilKey) {
                    overlayVeilKey = vk;
                    setVeil(data.veil || null);
                }
                setDark(data.dark || null, data.lights || []);
                setScreen3(data.e3 || null);
                var wk = data.weather ? JSON.stringify(data.weather) : '';
                if (wk !== overlayWeatherKey) {
                    overlayWeatherKey = wk;
                    setWeather(data.weather || null);
                }
                var mk = data.music ? JSON.stringify(data.music) : '';
                if (mk !== overlayMusicKey) {
                    overlayMusicKey = mk;
                    setMusic(data.music || null);
                }
            }
            return;
        }
        if (data.t === 'panel') {
            showPanel(data);
            return;
        }
        if (data.t === 'fx2') {
            onFx2(data);
            return;
        }
        if (data.t === 'media') {
            onMediaMsg(data);
            return;
        }
        if (data.t === 'reset') {
            resetFx(data.room);
            return;
        }
        if (data.t === 'spr') {
            onSpr(data);
            return;
        }
        if (data.t === 'monde') {
            onMonde(data);
            return;
        }
        if (data.t === 'mondego') {
            mondeGo(data);
            return;
        }
        if (data.t === 'fqs' || data.t === 'fqp' || data.t === 'fqw' || data.t === 'fqi' || data.t === 'fqt') {
            onFresque(data);
            return;
        }
        if (data.t === 'doom' || data.t === 'dmc') {
            if (data.room === currentRoomId()) onDoom(data);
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
