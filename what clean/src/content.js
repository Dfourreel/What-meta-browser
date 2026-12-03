(function () {
  if (window.__what) return;
  window.__what = true;
  var WT = __WT__;
  var KEY = __KEY__;
  var CFG = __CFG__;
  var J = JSON.stringify;
  var post = null;
  try { if (window.ipc && window.ipc.postMessage) post = window.ipc.postMessage.bind(window.ipc); } catch (e) {}
  var send = function (o) {
    try {
      if (!post && window.ipc && window.ipc.postMessage) post = window.ipc.postMessage.bind(window.ipc);
      if (post) post(J(o));
    } catch (e) {}
  };
  var def = function (name, fn) {
    try { Object.defineProperty(window, name, { value: fn, writable: false, configurable: false, enumerable: false }); } catch (e) {}
  };
  def('__whatCfg', function (k, c) { if (k === KEY && c) for (var x in c) CFG[x] = c[x]; });

__CLEANJS__
__SCRUBJS__

  var origWrite = null, origWriteText = null, origExec = Document.prototype.execCommand, origSetData = DataTransfer.prototype.setData;
  try {
    if (window.Clipboard) {
      origWriteText = Clipboard.prototype.writeText;
      origWrite = Clipboard.prototype.write;
    }
  } catch (e) {}
  var CMD = /(powershell|pwsh|\bcmd(\.exe)?\s+\/[a-z]|\bmshta\b|rundll32|regsvr32|certutil|bitsadmin|\bwscript\b|\bcscript\b|msiexec\s+\/[iq]|\biex\b|invoke-expression|invoke-webrequest|invoke-restmethod|\biwr\s|\birm\s|frombase64string|downloadstring|downloadfile|net\.webclient|start-process|-e(nc(odedcommand)?)?\s+[a-z0-9+\/=]{24,}|curl\s[^\n|]*\|\s*(sh|bash|zsh|iex)|wget\s[^\n|]*\|\s*(sh|bash)|base64\s+(-d|--decode)\s*\|\s*(sh|bash)|osascript|%comspec%|\bconhost\b|\bfinger\s+\S+@)/i;
  var risky = function (t) { return CFG.clip && typeof t === 'string' && t.length < 50000 && CMD.test(t); };
  var fakeCaptcha = function () {
    var txt = '';
    try { txt = (document.body ? document.body.innerText : '').slice(0, 20000); } catch (e) {}
    var keys = /(win(dows)?\s*(key|touche)?\s*\+\s*r\b|⊞\s*\+?\s*r\b|touche\s+windows|windows\s*\+\s*r|ctrl\s*\+\s*v|run\s+dialog|bo[iî]te\s+de\s+dialogue\s+ex[ée]cuter|win\s*\+\s*x)/i;
    var bait = /(robot|captcha|human|humain|v[ée]rif|cloudflare|verification|security check|ray id)/i;
    return keys.test(txt) && bait.test(txt);
  };
  var viaExec = false, clipBox = null;
  var escH = function (t) {
    return String(t).replace(/[&<>"']/g, function (c) { return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]; });
  };
  var blockClip = function (text) {
    var fake = fakeCaptcha();
    send({ t: 'clip', fake: fake });
    if (window.top !== window) return;
    try {
      if (!clipBox) {
        clipBox = document.createElement('what-guard');
        (document.body || document.documentElement).appendChild(clipBox);
      }
      var sh = clipBox.__s || (clipBox.__s = clipBox.attachShadow({ mode: 'closed' }));
      clipBox.style.cssText = 'all:initial;position:fixed;z-index:2147483647;left:50%;top:16px;transform:translateX(-50%);width:min(460px,calc(100vw - 24px));display:block';
      sh.innerHTML = '<style>:host{all:initial}.c{font:13px/1.45 "Segoe UI",system-ui,sans-serif;background:#141212;color:#eee;border:1px solid #4a2c28;border-radius:12px;padding:14px 16px}' +
        'b{display:block;font-size:14px;margin-bottom:6px;color:#f3c2b8}p{margin:0 0 12px;color:#cfcfcf}.r{display:flex;gap:8px;justify-content:flex-end}' +
        'button{all:unset;box-sizing:border-box;padding:7px 12px;border-radius:8px;cursor:pointer;background:#232020;color:#eee;font-size:12.5px}button:hover{background:#2e2a2a}button.m{background:#eee;color:#111}</style>' +
        '<div class="c"><b>' + escH(WT.clipt) + '</b><p>' + escH(fake ? WT.clipfake : WT.clipbody) + '</p><div class="r">' +
        (fake ? '' : '<button data-f="1">' + escH(WT.clipforce) + '</button>') + '<button class="m" data-o="1">' + escH(WT.clipok) + '</button></div></div>';
      var bf = sh.querySelector('[data-f]'), bo = sh.querySelector('[data-o]');
      bo.addEventListener('click', function () { clipBox.style.display = 'none'; });
      if (bf) bf.addEventListener('click', function (e) {
        if (!e.isTrusted) return;
        clipBox.style.display = 'none';
        try { origWriteText.call(navigator.clipboard, text); } catch (x) {}
      });
    } catch (e) {}
  };
  try {
    if (window.Clipboard && origWriteText) {
      Clipboard.prototype.writeText = function (t) {
        if (risky(String(t))) { blockClip(String(t)); return Promise.reject(new DOMException('what', 'NotAllowedError')); }
        return origWriteText.apply(this, arguments);
      };
    }
    if (window.Clipboard && origWrite) {
      Clipboard.prototype.write = function (items) {
        var self = this, args = arguments;
        var list = Array.prototype.slice.call(items || []);
        return Promise.all(list.map(function (it) {
          return it && it.types && it.types.indexOf('text/plain') >= 0 ? it.getType('text/plain').then(function (b) { return b.text(); }) : '';
        })).then(function (texts) {
          var bad = texts.filter(function (x) { return risky(x); })[0];
          if (bad) { blockClip(bad); throw new DOMException('what', 'NotAllowedError'); }
          return origWrite.apply(self, args);
        });
      };
    }
    Document.prototype.execCommand = function (cmd) {
      var c = String(cmd).toLowerCase();
      if (c === 'copy' || c === 'cut') {
        var sel = '';
        try {
          var a = document.activeElement;
          if (a && (a.tagName === 'TEXTAREA' || a.tagName === 'INPUT') && typeof a.selectionStart === 'number') sel = a.value.substring(a.selectionStart, a.selectionEnd);
          if (!sel) sel = String(document.getSelection() || '');
        } catch (e) {}
        if (risky(sel)) { blockClip(sel); return false; }
        viaExec = true;
        try { return origExec.apply(this, arguments); } finally { viaExec = false; }
      }
      return origExec.apply(this, arguments);
    };
    DataTransfer.prototype.setData = function (type, val) {
      if (viaExec && /text/i.test(String(type)) && risky(String(val))) { blockClip(String(val)); return; }
      return origSetData.apply(this, arguments);
    };
  } catch (e) {}

  document.addEventListener('copy', function (e) {
    if (!CFG.clean || !e.isTrusted || viaExec || !e.clipboardData) return;
    var s = '';
    try {
      var a = document.activeElement;
      if (a && (a.tagName === 'TEXTAREA' || a.tagName === 'INPUT') && typeof a.selectionStart === 'number') s = a.value.substring(a.selectionStart, a.selectionEnd);
      if (!s) s = String(document.getSelection() || '');
    } catch (x) {}
    s = s.trim();
    if (!/^https?:\/\/\S+$/i.test(s)) return;
    var c = cleanUrl(s);
    if (c === s) return;
    origSetData.call(e.clipboardData, 'text/plain', c);
    e.preventDefault();
  }, true);
  document.addEventListener('contextmenu', function (e) {
    if (!CFG.clean) return;
    var a = e.target && e.target.closest && e.target.closest('a[href]');
    if (!a || !/^https?:/i.test(a.href)) return;
    var c = cleanUrl(a.href);
    if (c !== a.href) try { a.href = c; } catch (x) {}
  }, true);

  var ours = typeof WeakSet === 'function' ? new WeakSet() : null;
  var isImg = function (f) { return f && /^image\/(jpeg|png|webp)$/i.test(f.type || '') && f.size > 0 && f.size < 60 * 1024 * 1024; };
  var scrubFiles = function (files) {
    var info = { gps: false, cam: false, date: false, other: false, n: 0 };
    return Promise.all(files.map(function (f) {
      if (!isImg(f)) return f;
      return f.arrayBuffer().then(function (buf) {
        var r = scrubBytes(new Uint8Array(buf));
        if (!r.out) return f;
        info.n++;
        ['gps', 'cam', 'date', 'other'].forEach(function (k) { if (r.info[k]) info[k] = true; });
        return new File([r.out], f.name, { type: f.type, lastModified: Date.now() });
      }).catch(function () { return f; });
    })).then(function (out) { return { files: out, info: info }; });
  };
  var report = function (info) {
    if (info.n) send({ t: 'scrub', n: info.n, gps: info.gps, cam: info.cam, date: info.date });
  };
  var toDT = function (files) {
    var dt = new DataTransfer();
    files.forEach(function (f) { dt.items.add(f); });
    return dt;
  };
  var hasImg = function (list) { for (var i = 0; list && i < list.length; i++) if (isImg(list[i])) return true; return false; };
  var pendingInput = typeof WeakMap === 'function' ? new WeakMap() : null;
  var onFile = function (e) {
    var i = e.target;
    if (!CFG.scrub || !ours || !pendingInput || ours.has(e) || !i || i.tagName !== 'INPUT' || (i.type || '').toLowerCase() !== 'file') return;
    if (pendingInput.has(i)) { e.stopImmediatePropagation(); return; }
    if (!hasImg(i.files)) return;
    e.stopImmediatePropagation();
    pendingInput.set(i, 1);
    scrubFiles(Array.prototype.slice.call(i.files)).then(function (r) {
      if (r.info.n) { try { i.files = toDT(r.files).files; } catch (x) {} }
      setTimeout(function () {
        pendingInput.delete(i);
        ['input', 'change'].forEach(function (t) {
          var ev = new Event(t, { bubbles: true });
          ours.add(ev);
          i.dispatchEvent(ev);
        });
        report(r.info);
      }, 0);
    });
  };
  window.addEventListener('input', onFile, true);
  window.addEventListener('change', onFile, true);
  window.addEventListener('drop', function (e) {
    if (!CFG.scrub || !ours || ours.has(e) || !e.dataTransfer || !hasImg(e.dataTransfer.files)) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    var target = e.target, init = { bubbles: true, cancelable: true, composed: true, clientX: e.clientX, clientY: e.clientY, screenX: e.screenX, screenY: e.screenY };
    scrubFiles(Array.prototype.slice.call(e.dataTransfer.files)).then(function (r) {
      init.dataTransfer = toDT(r.files);
      var ev = new DragEvent('drop', init);
      ours.add(ev);
      target.dispatchEvent(ev);
      report(r.info);
    });
  }, true);
  window.addEventListener('paste', function (e) {
    if (!CFG.scrub || !ours || ours.has(e) || !e.clipboardData || !hasImg(e.clipboardData.files)) return;
    var types = Array.prototype.slice.call(e.clipboardData.types || []);
    if (types.indexOf('text/html') >= 0 || types.indexOf('text/plain') >= 0) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    var target = e.target;
    scrubFiles(Array.prototype.slice.call(e.clipboardData.files)).then(function (r) {
      var ev;
      try { ev = new ClipboardEvent('paste', { bubbles: true, cancelable: true, composed: true, clipboardData: toDT(r.files) }); } catch (x) { return; }
      ours.add(ev);
      target.dispatchEvent(ev);
      report(r.info);
    });
  }, true);

  var postNote = function (form) {
    try { if (form && String(form.method).toLowerCase() === 'post' && /^https?:/i.test(form.action)) send({ t: 'post', u: form.action }); } catch (e) {}
  };
  document.addEventListener('submit', function (e) { postNote(e.target); }, true);
  try {
    var origSubmit = HTMLFormElement.prototype.submit;
    HTMLFormElement.prototype.submit = function () { postNote(this); return origSubmit.apply(this, arguments); };
  } catch (e) {}

  var formOk = false, formPass = false, formBox = null;
  var plainForm = function (form, sub) {
    if (!CFG.https || formOk || !form) return '';
    var act = '', u = null;
    try { act = sub && sub.hasAttribute && sub.hasAttribute('formaction') ? sub.formAction : form.action; } catch (e) {}
    try { u = new URL(act || location.href, location.href); } catch (e) { return ''; }
    if (u.protocol !== 'http:') return '';
    var h = u.hostname.toLowerCase();
    if (!h || h === 'localhost' || h.indexOf('.') < 0 || h.indexOf(':') >= 0 || /^[\d.]+$/.test(h) || /\.(localhost|local|lan|home|internal|test|invalid|intranet|home\.arpa)$/.test(h)) return '';
    var m = '';
    try { m = sub && sub.hasAttribute && sub.hasAttribute('formmethod') ? sub.formMethod : form.method; } catch (e) {}
    var filled = false, touchy = false;
    Array.prototype.slice.call(form.elements || []).forEach(function (el) {
      var t = String(el.type || '').toLowerCase();
      if (!el.value || /^(hidden|submit|button|reset|checkbox|radio|image|file|range|color)$/.test(t)) return;
      filled = true;
      var n = (el.name || '') + ' ' + (el.id || '') + ' ' + (el.getAttribute && el.getAttribute('autocomplete') || '');
      if (/^(password|email|tel)$/.test(t) || /pass|mail|phone|card|cc-|iban|cvc|cvv|address|adresse|login|user/i.test(n)) touchy = true;
    });
    return touchy || (filled && String(m).toLowerCase() === 'post') ? h : '';
  };
  var askForm = function (form, sub, host) {
    try {
      if (!formBox) {
        formBox = document.createElement('what-guard');
        (document.body || document.documentElement).appendChild(formBox);
      }
      var sh = formBox.__s || (formBox.__s = formBox.attachShadow({ mode: 'closed' }));
      formBox.style.cssText = 'all:initial;position:fixed;z-index:2147483647;left:50%;top:16px;transform:translateX(-50%);width:min(460px,calc(100vw - 24px));display:block';
      sh.innerHTML = '<style>:host{all:initial}.c{font:13px/1.45 "Segoe UI",system-ui,sans-serif;background:#141212;color:#eee;border:1px solid #4a3a22;border-radius:12px;padding:14px 16px}' +
        'b{display:block;font-size:14px;margin-bottom:6px;color:#f0c987}p{margin:0 0 12px;color:#cfcfcf}i{font-style:normal;color:#fff}.r{display:flex;gap:8px;justify-content:flex-end}' +
        'button{all:unset;box-sizing:border-box;padding:7px 12px;border-radius:8px;cursor:pointer;background:#232020;color:#eee;font-size:12.5px}button:hover{background:#2e2a2a}button.m{background:#eee;color:#111}</style>' +
        '<div class="c"><b>' + escH(WT.formt) + '</b><p>' + escH(WT.formbody).replace('{0}', '<i>' + escH(host) + '</i>') + '</p><div class="r">' +
        '<button data-s="1">' + escH(WT.formsend) + '</button><button class="m" data-n="1">' + escH(WT.formno) + '</button></div></div>';
      sh.querySelector('[data-n]').addEventListener('click', function () { formBox.style.display = 'none'; });
      sh.querySelector('[data-s]').addEventListener('click', function (e) {
        if (!e.isTrusted) return;
        formBox.style.display = 'none';
        formOk = true;
        formPass = true;
        try {
          if (form.requestSubmit) form.requestSubmit(sub && sub.form === form ? sub : undefined);
          else origSubmit.call(form);
        } catch (x) {
          try { origSubmit.call(form); } catch (y) {}
        }
        formPass = false;
      });
      var no = sh.querySelector('[data-n]');
      if (no && no.focus) no.focus();
    } catch (e) {}
  };
  window.addEventListener('submit', function (e) {
    if (formPass) return;
    var form = e.target, sub = e.submitter || null;
    if (!form || form.tagName !== 'FORM') return;
    var host = plainForm(form, sub);
    if (!host) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    askForm(form, sub, host);
  }, true);

  document.addEventListener('change', function (e) {
    var t = e.target;
    if (e.isTrusted && t && t.tagName === 'INPUT' && (t.getAttribute('type') || '').toLowerCase() === 'password' && t.value && t.value.length >= 6) send({ t: 'pw', p: t.value });
  }, true);

  if (window.top === window) {
    window.addEventListener('keydown', function (e) {
      var k = (e.key || '').toLowerCase();
      var a = null;
      if (e.ctrlKey && !e.altKey) {
        if (k === 't' && !e.shiftKey) a = 'newtab';
        else if (k === 'n' && e.shiftKey) a = 'ghosttab';
        else if (k === 'w') a = 'closetab';
        else if (k === 'l') a = 'focusurl';
        else if (k === 'tab') a = e.shiftKey ? 'prevtab' : 'nexttab';
        else if (k === 'r') a = 'reload';
        else if (k === 'd' && !e.shiftKey) a = 'fav';
      } else if (k === 'f5') a = 'reload';
      else if (k === 'f11') a = 'fullscreen';
      else if (k === 'escape' && e.shiftKey && !e.altKey) a = 'tasks';
      else if (e.altKey && k === 'arrowleft') a = 'back';
      else if (e.altKey && k === 'arrowright') a = 'forward';
      if (a) {
        e.preventDefault();
        e.stopPropagation();
        send({ t: 'key', a: a });
      }
    }, true);
    window.addEventListener('keydown', function (e) {
      if (e.defaultPrevented || !e.ctrlKey || e.altKey || e.shiftKey || (e.key || '').toLowerCase() !== 'k') return;
      e.preventDefault();
      send({ t: 'key', a: 'quick' });
    });
  }

  document.addEventListener('click', function (e) {
    var a = e.target && e.target.closest && e.target.closest('a[href]');
    if (!a) return;
    var h = a.getAttribute('href') || '';
    if ((/^(blob|data):/i.test(h) || a.hasAttribute('download')) && a.target && a.target.toLowerCase() !== '_self') a.removeAttribute('target');
  }, true);
  var openWin = window.open;
  window.open = function (u) {
    if (typeof u === 'string' && /^(blob|data):/i.test(u)) {
      var a = document.createElement('a');
      a.href = u;
      a.download = '';
      a.style.display = 'none';
      (document.body || document.documentElement).appendChild(a);
      a.click();
      a.remove();
      return null;
    }
    return openWin.apply(this, arguments);
  };

  var visible = function (el) {
    return !!(el.offsetWidth || el.offsetHeight || el.getClientRects().length);
  };
  var arr = function (l) { return Array.prototype.slice.call(l); };
  var typeOf = function (i) { return (i.getAttribute('type') || 'text').toLowerCase().trim(); };
  var userScore = function (i) {
    var t = typeOf(i);
    if (!/^(text|email|tel)$/.test(t) || !visible(i) || !i.value) return 0;
    var ac = (i.getAttribute('autocomplete') || '').toLowerCase();
    var id = ((i.name || '') + ' ' + (i.id || '') + ' ' + (i.getAttribute('placeholder') || '') + ' ' + (i.getAttribute('aria-label') || '')).toLowerCase();
    if (/search|recherche|query|^q$/.test(id) || /search/.test(ac)) return 0;
    if (/username|email/.test(ac)) return 3;
    if (t === 'email' || /mail|user|login|ident|account|compte|pseudo|phone|t[ée]l/.test(id)) return 2;
    return 1;
  };
  var findUser = function (scope, pw) {
    var best = null, bs = 0;
    arr(scope.querySelectorAll('input')).forEach(function (i) {
      if (pw && !(i.compareDocumentPosition(pw) & Node.DOCUMENT_POSITION_FOLLOWING)) return;
      var sc = userScore(i);
      if (sc && sc >= bs) { best = i; bs = sc; }
    });
    return best;
  };
  var pickPass = function (pws) {
    var nw = pws.filter(function (p) { return /new-password/i.test(p.getAttribute('autocomplete') || ''); });
    if (nw.length) return nw[0];
    if (pws.length >= 2 && pws[pws.length - 1].value === pws[pws.length - 2].value) return pws[pws.length - 1];
    return pws[0];
  };
  var snapshot = function (root) {
    root = root || document;
    var pws = arr(root.querySelectorAll('input[type=password]')).filter(function (p) { return p.value; });
    if (!pws.length && root !== document) pws = arr(document.querySelectorAll('input[type=password]')).filter(function (p) { return p.value; });
    if (!pws.length) return null;
    var pw = pickPass(pws);
    var u = findUser(pw.form || pw.closest('form') || document, pw);
    return { user: u ? u.value : '', pass: pw.value };
  };
  var last = '', lastUser = '', armed = null;
  var push = function (snap) {
    if (!snap || !snap.pass) return;
    var key = snap.user + '\u0000' + snap.pass;
    if (key === last) return;
    last = key;
    armed = null;
    send({ t: 'login', user: snap.user, pass: snap.pass });
  };
  var grab = function (root) {
    var snap = snapshot(root);
    if (snap) { push(snap); return; }
    var u = findUser(root && root.querySelectorAll ? root : document, null);
    if (u && userScore(u) >= 2 && u.value !== lastUser) {
      lastUser = u.value;
      send({ t: 'loginuser', user: u.value });
    }
  };
  document.addEventListener('submit', function (e) { grab(e.target); }, true);
  document.addEventListener('click', function (e) {
    var b = e.target && e.target.closest && e.target.closest('button, input[type=submit], input[type=button], [role=button], a');
    if (b) setTimeout(function () { grab(b.form || b.closest('form') || document); }, 0);
  }, true);
  document.addEventListener('keydown', function (e) {
    if (e.key === 'Enter' && e.target && e.target.tagName === 'INPUT') {
      var t = e.target;
      setTimeout(function () { grab(t.form || document); }, 0);
    }
  }, true);
  document.addEventListener('input', function (e) {
    if (e.target && e.target.type === 'password') armed = snapshot(document);
  }, true);
  var flush = function () { if (armed) push(armed); };
  ['pushState', 'replaceState'].forEach(function (m) {
    var orig = history[m];
    if (typeof orig !== 'function') return;
    history[m] = function () {
      var r = orig.apply(this, arguments);
      if (armed) setTimeout(flush, 0);
      return r;
    };
  });
  window.addEventListener('popstate', flush);
  window.addEventListener('pagehide', flush);

  if (window.top === window) {
    var field = null, box = null, shadow = null, offer = { list: [], locked: false };
    var esc = function (t) {
      return String(t).replace(/[&<>"']/g, function (c) { return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]; });
    };
    var loginField = function (el) {
      if (!el || el.tagName !== 'INPUT' || el.disabled || el.readOnly) return false;
      var t = typeOf(el);
      if (t === 'password') return true;
      if (!/^(text|email|tel)$/.test(t)) return false;
      var scope = el.form || el.closest('form') || document;
      if (scope.querySelector('input[type=password]')) return true;
      var ac = (el.getAttribute('autocomplete') || '').toLowerCase();
      return /username|email/.test(ac) || t === 'email';
    };
    var newPassField = function (el) {
      if (!el || typeOf(el) !== 'password') return false;
      if (/new-password/i.test(el.getAttribute('autocomplete') || '')) return true;
      if (/current-password/i.test(el.getAttribute('autocomplete') || '')) return false;
      var scope = el.form || el.closest('form') || document;
      var n = scope.querySelectorAll('input[type=password]').length;
      var hint = ((el.name || '') + ' ' + (el.id || '') + ' ' + location.pathname).toLowerCase();
      return n >= 2 || /new|confirm|regist|signup|sign-up|inscri|create|nouveau|join/.test(hint);
    };
    var strong = function () {
      var sets = ['abcdefghijkmnopqrstuvwxyz', 'ABCDEFGHJKLMNPQRSTUVWXYZ', '23456789', '-_.!?#@*'];
      var all = sets.join(''), out = [];
      var rnd = function (n) { var a = new Uint32Array(1); crypto.getRandomValues(a); return a[0] % n; };
      sets.forEach(function (s) { out.push(s[rnd(s.length)]); });
      while (out.length < 18) out.push(all[rnd(all.length)]);
      for (var i = out.length - 1; i > 0; i--) { var j = rnd(i + 1); var t = out[i]; out[i] = out[j]; out[j] = t; }
      return out.join('');
    };
    var setVal = function (el, v) {
      var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
      setter.call(el, v);
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
    };
    var hide = function () { if (box) box.style.display = 'none'; };
    var descOf = function (el) {
      var t = [el.name, el.id, el.getAttribute('placeholder'), el.getAttribute('aria-label'), el.getAttribute('autocomplete'), el.getAttribute('data-testid')];
      try {
        if (el.id) { var l = document.querySelector('label[for="' + window.CSS.escape(el.id) + '"]'); if (l) t.push(l.textContent); }
        var pl = el.closest('label');
        if (pl) t.push(pl.textContent);
        var lb = el.getAttribute('aria-labelledby');
        if (lb) lb.split(/\s+/).forEach(function (x) { var n = document.getElementById(x); if (n) t.push(n.textContent); });
      } catch (e) {}
      return t.filter(Boolean).join(' ').toLowerCase().replace(/\s+/g, ' ').slice(0, 300);
    };
    var emailish = function (el) {
      if (!el || el.tagName !== 'INPUT') return false;
      var t = typeOf(el);
      if (t === 'email') return true;
      if (!/^(text|)$/.test(t)) return false;
      return /e-?mail|courriel|correo/.test(descOf(el));
    };
    var signup = function (el) {
      if (!CFG.ident || !el) return false;
      var scope = el.form || el.closest('form') || document;
      if (newPassField(el)) return true;
      if (arr(scope.querySelectorAll('input[type=password]')).some(newPassField)) return true;
      if (!emailish(el)) return false;
      var txt = '';
      try { txt = ((scope !== document ? scope.innerText : '') + ' ' + document.title + ' ' + location.pathname + ' ' + location.search).toLowerCase().slice(0, 4000); } catch (e) {}
      return /regist|sign.?up|inscri|cr[ée]er (un |ton |votre )?compte|create (an |your )?account|join|nouveau compte|new account|get started|registr|crear (una )?cuenta|konto erstellen|crea (un )?account|criar conta|新規|注册|регистрац|إنشاء حساب/.test(txt);
    };
    var codeWait = null;
    var otp = function () {
      var bad = /postal|zip|promo|coupon|gift|cadeau|parrain|referr|invit|country|pays|phone|t[ée]l[ée]phone|search|recherche|captcha/;
      var ins = arr(document.querySelectorAll('input')).filter(function (i) {
        return visible(i) && !i.disabled && !i.readOnly && /^(text|tel|number|password)$/.test(typeOf(i)) && !i.value && !bad.test(descOf(i));
      });
      var singles = ins.filter(function (i) { return i.maxLength === 1; });
      if (singles.length >= 4 && singles.length <= 8) return singles;
      var one = ins.filter(function (i) {
        var d = descOf(i);
        return /one-time-code/.test(d) || /\b(otp|code|verif\w*|pin|token|2fa|mfa|digits?|chiffres?|c[oó]digo|kod)\b/.test(d);
      });
      return one.length ? [one[0]] : null;
    };
    var tryCode = function () {
      if (!codeWait) return false;
      if (Date.now() > codeWait.until) { codeWait = null; return false; }
      var f = otp();
      if (!f) return false;
      var c = codeWait.code;
      if (f.length === 1) setVal(f[0], c);
      else f.forEach(function (i, n) { if (c.charAt(n)) setVal(i, c.charAt(n)); });
      codeWait = null;
      send({ t: 'codeok' });
      return true;
    };
    def('__whatCode', function (k, code) {
      if (k !== KEY || !/^\d{4,10}$/.test(String(code))) return;
      codeWait = { code: String(code), until: Date.now() + 120000 };
      if (tryCode()) return;
      var iv = setInterval(function () { if (!codeWait || tryCode()) clearInterval(iv); }, 1500);
    });
    var identScope = null, identField = null;
    var pad = function (n) { return (n < 10 ? '0' : '') + n; };
    var fire = function (el) {
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
    };
    var setSel = function (el, cands) {
      var opts = arr(el.options);
      for (var i = 0; i < cands.length; i++) {
        var c = String(cands[i]).toLowerCase();
        for (var j = 0; j < opts.length; j++) {
          if (String(opts[j].value).toLowerCase() === c || opts[j].text.trim().toLowerCase() === c) {
            el.selectedIndex = j;
            fire(el);
            return true;
          }
        }
      }
      return false;
    };
    var selKind = function (el) {
      var vals = arr(el.options).map(function (o) { return (o.value || o.text).trim(); });
      var nums = vals.filter(function (v) { return /^\d+$/.test(v); }).map(Number);
      var max = nums.length ? Math.max.apply(null, nums) : 0;
      if (nums.some(function (n) { return n > 1900 && n < 2100; })) return 'year';
      if (nums.length >= 28 && max === 31) return 'day';
      if ((nums.length >= 12 && max === 12) || vals.length === 12 || vals.length === 13) return 'month';
      return null;
    };
    var kindOf = function (el) {
      var ac = (el.getAttribute('autocomplete') || '').toLowerCase(), d = descOf(el);
      var dayRe = /bday-day|\bday\b|\bjour\b|\bdd\b|\bjj\b|\btag\b|\bd[ií]a\b|giorno/, monRe = /bday-month|\bmonth\b|\bmois\b|\bmm\b|\bmonat\b|\bmes\b|\bmese\b/, yearRe = /bday-year|\byear\b|ann[ée]e|\byyyy\b|\baaaa\b|\bjahr\b|\ba[ñn]o\b|\banno\b/;
      if (el.tagName === 'SELECT') {
        if (dayRe.test(d)) return 'day';
        if (monRe.test(d)) return 'month';
        if (yearRe.test(d)) return 'year';
        return /birth|naissance|bday|geburt|nacimiento|nascita|dob/.test(d) ? selKind(el) : null;
      }
      var t = typeOf(el);
      if (t === 'password') return 'pass';
      if (t === 'date') return /birth|naissance|bday|geburt|nacimiento|nascita|dob|anniv/.test(d) || ac.indexOf('bday') >= 0 ? 'date' : null;
      if (!/^(text|email|tel|number)$/.test(t)) return null;
      if (ac === 'bday' || (/birth|naissance|geburt|nacimiento|nascita|\bdob\b|anniversaire/.test(d) && !dayRe.test(d) && !monRe.test(d) && !yearRe.test(d))) return t === 'number' ? null : 'bdaytext';
      if (dayRe.test(d) && t !== 'email') return 'day';
      if (monRe.test(d) && t !== 'email') return 'month';
      if (yearRe.test(d) && t !== 'email') return 'year';
      if (t === 'tel' || t === 'number') return null;
      if (ac === 'email' || t === 'email' || /e-?mail|courriel|correo/.test(d)) return /confirm|verif|repeat|retype|again|re-?enter|second|bis\b/.test(d) ? 'email2' : 'email';
      if (/given-name/.test(ac) || /first.?name|pr[ée]nom|given|fname|vorname|\bnombre\b|primeiro/.test(d)) return 'first';
      if (/family-name/.test(ac) || /last.?name|surname|family|lname|nom de famille|nachname|apellido|cognome|sobrenome/.test(d)) return 'last';
      if (/username|nickname/.test(ac) || /user.?name|pseudo|nick|handle|display.?name|identifiant|utilisateur|screen.?name|gamertag|login|benutzername|usuario|utente/.test(d)) return 'user';
      if (ac === 'name' || /full.?name|nom complet|\bnom\b|\bname\b/.test(d)) return 'name';
      return null;
    };
    var fillIdent = function (d) {
      var scope = identScope && document.contains(identScope) ? identScope : (identField && identField.form) || document;
      var done = 0;
      arr(scope.querySelectorAll('input, select')).forEach(function (el) {
        if (!visible(el) || el.disabled || el.readOnly) return;
        var k = kindOf(el);
        if (!k) return;
        var empty = el.tagName === 'SELECT' ? el.selectedIndex <= 0 : !el.value;
        if (!empty && el !== identField) return;
        if (el.tagName === 'SELECT') {
          var ok = false;
          if (k === 'day') ok = setSel(el, [d.d, pad(d.d)]);
          else if (k === 'year') ok = setSel(el, [d.y]);
          else if (k === 'month') {
            ok = setSel(el, [d.m, pad(d.m)]);
            if (!ok) {
              var n = el.options.length, idx = n === 13 ? d.m : n === 12 ? d.m - 1 : -1;
              if (idx >= 0) { el.selectedIndex = idx; fire(el); ok = true; }
            }
          }
          if (ok) done++;
          return;
        }
        var v = null;
        if (k === 'email' || k === 'email2') v = d.email;
        else if (k === 'user') v = d.user;
        else if (k === 'first') v = d.first;
        else if (k === 'last') v = d.last;
        else if (k === 'name') v = d.first + ' ' + d.last;
        else if (k === 'pass') v = d.pass;
        else if (k === 'date') v = d.y + '-' + pad(d.m) + '-' + pad(d.d);
        else if (k === 'day') v = pad(d.d);
        else if (k === 'month') v = pad(d.m);
        else if (k === 'year') v = String(d.y);
        else if (k === 'bdaytext') {
          var ph = (el.getAttribute('placeholder') || '').toLowerCase(), sep = (ph.match(/[\/.\-]/) || ['/'])[0];
          v = /^m/.test(ph) ? [pad(d.m), pad(d.d), d.y].join(sep) : /^[ya]/.test(ph) ? [d.y, pad(d.m), pad(d.d)].join(sep) : [pad(d.d), pad(d.m), d.y].join(sep);
        }
        if (v !== null) { setVal(el, v); done++; }
      });
      armed = snapshot(scope);
      return done;
    };
    def('__whatIdent', function (k, d) {
      if (k !== KEY || !d) return;
      send({ t: 'identok', n: fillIdent(d) });
    });
    document.addEventListener('focusin', function (e) {
      var el = e.target;
      if (codeWait && el && el.tagName === 'INPUT') tryCode();
      var su = false;
      if (el && el.tagName === 'INPUT' && !el.disabled && !el.readOnly && (emailish(el) || typeOf(el) === 'password')) {
        var sc = el.form || el.closest('form') || document;
        su = signup(el) && (emailish(el) || !arr(sc.querySelectorAll('input')).some(function (x) { return x !== el && visible(x) && emailish(x); }));
      }
      if (!loginField(el) && !su) return;
      field = el;
      var scope = field.form || field.closest('form') || document;
      var fresh = newPassField(field) && arr(scope.querySelectorAll('input[type=password]')).every(function (p) { return !p.value || !newPassField(p); });
      offer = { list: [], locked: false, gen: fresh ? strong() : null, ident: su, warn: '' };
      if (offer.gen || offer.ident) render();
      send({ t: 'fillreq' });
    }, true);
    document.addEventListener('focusout', function () {
      setTimeout(function () { if (document.activeElement !== field) hide(); }, 120);
    }, true);
    document.addEventListener('keydown', function (e) { if (e.key === 'Escape') hide(); }, true);
    document.addEventListener('input', function (e) { if (e.target === field && e.isTrusted) hide(); }, true);
    window.addEventListener('scroll', hide, true);
    window.addEventListener('resize', hide);

    var CSS = ':host{all:initial}' +
      '.c{font:13px/1.3 "Segoe UI",system-ui,sans-serif;background:#111;color:#eee;border:1px solid #2a2a2a;border-radius:10px;' +
      'box-shadow:0 10px 30px rgba(0,0,0,.45);overflow:hidden;padding:4px}' +
      '.h{display:flex;align-items:center;gap:6px;padding:6px 8px 4px;color:#8a8a8a;font-size:11px;letter-spacing:.04em}' +
      '.h svg{width:11px;height:11px}' +
      'button{all:unset;box-sizing:border-box;display:flex;align-items:center;gap:10px;width:100%;padding:8px 10px;border-radius:7px;cursor:pointer}' +
      'button:hover,button:focus{background:#1f1f1f}' +
      '.u{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}' +
      '.u small{display:block;color:#8a8a8a;font-size:11px;margin-top:2px;font-family:Consolas,monospace;letter-spacing:.02em}' +
      '.p{color:#777;letter-spacing:2px;font-size:11px}' +
      '.k{width:22px;height:22px;border-radius:50%;background:#222;display:grid;place-items:center;font-size:11px;color:#bbb;flex:none}' +
      '.sep{height:1px;background:#222;margin:4px 6px}' +
      '.u em{display:block;font-style:normal;color:#8a8a8a;font-size:11px;margin-top:2px;white-space:normal}' +
      '.w{display:flex;gap:10px;align-items:flex-start;padding:8px 10px;color:#f3c2b8;font-size:12px;line-height:1.4}' +
      '.k.x{background:#3a2522;color:#f3c2b8;font-weight:700}';
    var STAR = '<svg viewBox="0 0 100 100"><polygon fill="#fff" points="50,10.2 60.86,39.25 91.85,40.61 67.58,59.91 75.86,89.8 50,72.68 24.14,89.8 32.42,59.91 8.15,40.61 39.14,39.25"/></svg>';

    function render() {
      if (!field || !document.contains(field) || document.activeElement !== field) return;
      var rows = '';
      if (offer.warn) rows += '<div class="w"><span class="k x">!</span><span>' + esc(offer.warn) + '</span></div>';
      if (offer.locked) {
        rows += '<button data-unlock="1"><span class="k">&#128274;</span><span class="u">' + esc(WT.locked) + '</span></button>';
      }
      offer.list.forEach(function (x) {
        var u = x.user || WT.noid;
        rows += '<button data-id="' + x.id + '"><span class="k">' + esc(u.charAt(0).toUpperCase() || '?') + '</span>' +
          '<span class="u">' + esc(u) + '</span><span class="p">&#8226;&#8226;&#8226;&#8226;&#8226;&#8226;</span></button>';
      });
      if (offer.ident) {
        if (rows) rows += '<div class="sep"></div>';
        rows += '<button data-ident="1"><span class="k">@</span><span class="u">' + esc(WT.ident) + '<em>' + esc(WT.identsub) + '</em></span></button>';
      }
      if (offer.gen) {
        if (rows && !offer.ident) rows += '<div class="sep"></div>';
        rows += '<button data-gen="1"><span class="k">&#128273;</span><span class="u">' + esc(WT.strong) + '<small>' + esc(offer.gen) + '</small></span></button>';
      }
      if (!rows) { hide(); return; }
      if (!box) {
        box = document.createElement('what-offer');
        shadow = box.attachShadow({ mode: 'closed' });
        document.documentElement.appendChild(box);
        box.addEventListener('mousedown', function (e) { e.preventDefault(); }, true);
      }
      var r = field.getBoundingClientRect();
      var w = Math.max(250, Math.min(380, r.width));
      box.style.cssText = 'all:initial;position:fixed;z-index:2147483647;display:block;width:' + w + 'px;left:' +
        Math.max(4, Math.min(r.left, innerWidth - w - 4)) + 'px;top:' + Math.min(r.bottom + 4, innerHeight - 60) + 'px';
      shadow.innerHTML = '<style>' + CSS + '</style><div class="c"><div class="h">' + STAR + 'what</div>' + rows + '</div>';
      shadow.querySelectorAll('button').forEach(function (b) {
        b.addEventListener('click', function (ev) {
          hide();
          if (b.getAttribute('data-ident')) {
            if (!ev.isTrusted) return;
            identField = field;
            identScope = field.form || field.closest('form') || document;
            send({ t: 'ident', k: KEY });
          } else if (b.getAttribute('data-unlock')) send({ t: 'unlock' });
          else if (b.getAttribute('data-gen')) {
            var scope = field.form || field.closest('form') || document;
            var pws = arr(scope.querySelectorAll('input[type=password]')).filter(function (p) { return p === field || (!p.value && newPassField(p)); });
            pws.forEach(function (p) { setVal(p, offer.gen); });
            armed = snapshot(scope);
          } else send({ t: 'fillpick', id: Number(b.getAttribute('data-id')) });
        });
      });
    }

    def('__whatOffer', function (list, locked, warn) {
      offer.list = list || [];
      offer.locked = !!locked;
      offer.warn = warn || '';
      render();
    });
  }
})();
