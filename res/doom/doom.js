// Doom dans la télé : la page parle à RoomScript par postMessage (et à rien d'autre).
//   #mode=demo                    → Doom tourne tout seul (les démos du jeu)
//   #mode=pilote&ep=1&map=1&sk=3  → le joueur aux commandes : ses touches arrivent de la page, ses commandes repartent
//   #mode=spect&ep=1&map=1&sk=3   → un spectateur : il rejoue les commandes du joueur, dans l'ordre (Doom est déterministe)
(function () {
    'use strict';
    var q = {};
    location.hash.slice(1).split('&').forEach(function (kv) {
        var p = kv.split('=');
        if (p[0]) q[p[0]] = decodeURIComponent(p[1] || '');
    });
    var mode = q.mode === 'pilote' || q.mode === 'spect' ? q.mode : 'demo';
    var num = function (v, lo, hi, d) { v = parseInt(v, 10); return isNaN(v) ? d : Math.max(lo, Math.min(hi, v)); };
    var ep = num(q.ep, 1, 4, 1), map = num(q.map, 1, 9, 1), sk = num(q.sk, 1, 5, 3);
    var started = false;
    var st = document.getElementById('st'), pc = document.getElementById('pc');
    var up = function (m) { try { parent.postMessage(m, '*'); } catch (e) { /* rien */ } };

    // --- spectateur : la file des commandes du joueur -------------------------------------------------
    var fq = [], fs = [], fa = [], fb = [], qi = 0;
    function ajouter(i, hex) {
        if (typeof hex !== 'string' || !/^([0-9a-f]{10})*$/.test(hex) || typeof i !== 'number' || i > fq.length) return;
        for (var k = (fq.length - i) * 10; k < hex.length; k += 10) {
            var f = parseInt(hex.substr(k, 2), 16), s = parseInt(hex.substr(k + 2, 2), 16);
            var a = parseInt(hex.substr(k + 4, 4), 16), b = parseInt(hex.substr(k + 8, 2), 16);
            fq.push(f > 127 ? f - 256 : f);
            fs.push(s > 127 ? s - 256 : s);
            fa.push(a > 32767 ? a - 65536 : a);
            fb.push(b);
        }
    }

    // --- joueur : ses commandes, envoyées par paquets ---------------------------------------------------
    var out = '', outStart = 0, outCount = 0;
    var h2 = function (v) { return ('0' + (v & 255).toString(16)).slice(-2); };
    var h4 = function (v) { return ('000' + (v & 65535).toString(16)).slice(-4); };
    setInterval(function () {
        while (out.length) {
            var part = out.substr(0, 1400);       // 140 commandes au plus par message
            out = out.substr(part.length);
            up({ t: 'cmds', i: outStart, c: part });
            outStart += part.length / 10;
        }
    }, 100);

    window.addEventListener('message', function (e) {
        if (e.source !== parent) return;
        var d = e.data;
        if (!d || typeof d !== 'object') return;
        if (d.t === 'cmds' && mode === 'spect') ajouter(d.i, d.c);
        else if (d.t === 'key' && mode === 'pilote' && started && Module._rs_key) Module._rs_key(d.k | 0, d.d ? 1 : 0);
    });

    var CFG = 'joyb_speed 29\nsfx_volume 8\nmusic_volume 0\nscreenblocks 10\nshow_messages 1\nusegamma 1\nsnd_channels 8\n';

    window.Module = {
        noInitialRun: true,
        canvas: document.getElementById('canvas'),
        print: function (t) { if (q.debug) up({ t: 'log', m: String(t) }); },
        printErr: function (t) { if (q.debug) up({ t: 'log', m: '! ' + t }); },
        setStatus: function () { /* rien */ },
        rsEmit: function (f, s, a, b) { out += h2(f) + h2(s) + h4(a) + h2(b); outCount++; },
        rsNext: function (ptr) {
            if (qi >= fq.length) return 0;
            var i = ptr >> 2;
            Module.HEAP32[i] = fq[qi]; Module.HEAP32[i + 1] = fs[qi]; Module.HEAP32[i + 2] = fa[qi]; Module.HEAP32[i + 3] = fb[qi];
            qi++;
            return 1;
        },
        rsQueued: function () { return fq.length - qi; },
        preRun: [function () {
            Module.addRunDependency('wad');
            fetch('freedoom1.wad').then(function (r) {
                if (!r.ok || !r.body) throw new Error('wad ' + r.status);
                var total = +r.headers.get('Content-Length') || 28000000, got = 0, parts = [], rd = r.body.getReader();
                var lire = function () {
                    return rd.read().then(function (x) {
                        if (x.done) return;
                        parts.push(x.value);
                        got += x.value.length;
                        pc.textContent = 'chargement… ' + Math.min(99, Math.round(got * 100 / total)) + ' %';
                        return lire();
                    });
                };
                return lire().then(function () {
                    var all = new Uint8Array(got), o = 0;
                    parts.forEach(function (p) { all.set(p, o); o += p.length; });
                    Module.FS.writeFile('/freedoom1.wad', all);
                    Module.FS.writeFile('/default.cfg', CFG);
                    Module.removeRunDependency('wad');
                });
            }).catch(function (err) {
                pc.textContent = 'impossible de charger le jeu';
                up({ t: 'err', m: String(err) });
            });
        }],
        onRuntimeInitialized: function () {
            var args = ['-iwad', 'freedoom1.wad', '-window', '-nogui', '-nomusic', '-nomouse', '-nojoy', '-config', 'default.cfg'];
            if (mode !== 'demo') args.push('-warp', String(ep), String(map), '-skill', String(sk), mode === 'pilote' ? '-rspilote' : '-rsspect');
            st.style.display = 'none';
            started = true;
            up({ t: 'started' });
            Module.callMain(args);
        }
    };
    up({ t: 'ready' });
})();
