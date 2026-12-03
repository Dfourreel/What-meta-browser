(function () {
  var P = __PACK__;
  var root = document.documentElement;
  root.lang = P.lang;
  window.__whatLang = P.lang;
  if (P.rtl && root.getAttribute('data-mode') !== 'bar') root.dir = 'rtl';
  if (!P.d) return;
  var D = P.d, own = Object.prototype.hasOwnProperty;
  var R = P.p.map(function (x) { return [new RegExp('^' + x[0] + '$'), x[1]]; });
  var cache = Object.create(null), size = 0;
  var SKIP = { SCRIPT: 1, STYLE: 1, TEXTAREA: 1, NOSCRIPT: 1 };
  var ATTRS = ['title', 'placeholder', 'aria-label', 'alt'];

  function core(k, depth) {
    if (!k) return null;
    if (own.call(D, k)) return D[k];
    if (k in cache) return cache[k];
    var v = null, i, m, deep = depth < 5;
    if (deep) v = parts(k, ' · ', depth);
    for (i = 0; i < R.length && v === null; i++) {
      m = R[i][0].exec(k);
      if (m) {
        v = R[i][1].replace(/\{(\d)\}/g, function (_, n) {
          var g = m[+n] || '';
          var t = deep ? core(g, depth + 1) : null;
          return t === null ? g : t;
        });
      }
    }
    if (v === null && deep) v = parts(k, /(?<=\.) (?=\S)/, depth);
    if (v === null && deep && k.length > 1 && /\.$/.test(k) && !/\.\.$/.test(k)) {
      var c = core(k.slice(0, -1), depth + 1);
      if (c !== null) v = /[.!?。！？]$/.test(c) ? c : c + (P.dot || '.');
    }
    if (size > 3000) { cache = Object.create(null); size = 0; }
    cache[k] = v; size++;
    return v;
  }
  function parts(k, sep, depth) {
    var a = k.split(sep);
    if (a.length < 2) return null;
    var hit = false;
    var b = a.map(function (s) { var t = core(s, depth + 1); if (t !== null) { hit = true; return t; } return s; });
    return hit ? b.join(typeof sep === 'string' ? sep : (P.sp === undefined ? ' ' : P.sp)) : null;
  }
  function tr(s) {
    var m = /^(\s*)([\s\S]*?)(\s*)$/.exec(s);
    if (!m[2]) return null;
    var t = core(m[2], 0);
    return t === null ? null : m[1] + t + m[3];
  }
  window.__whatT = function (s) { var t = tr(s); return t === null ? s : t; };

  function blocked(el) {
    for (; el && el.nodeType === 1; el = el.parentNode) {
      if (SKIP[el.tagName] || el.getAttribute('translate') === 'no') return true;
    }
    return false;
  }
  function textNode(n) {
    var p = n.parentNode;
    if (!p || p.nodeType !== 1) return;
    if (p.hasAttribute('data-tr')) { elem(p); return; }
    var v = n.nodeValue;
    if (v === n.__w) return;
    if (blocked(p)) { n.__w = v; return; }
    var t = tr(v);
    if (t !== null && t !== v) { n.__w = t; n.nodeValue = t; } else n.__w = v;
  }
  function attrs(el) {
    if (el.getAttribute('translate') === 'no') return;
    for (var i = 0; i < ATTRS.length; i++) {
      var a = ATTRS[i], v = el.getAttribute(a);
      if (!v) continue;
      var w = el.__wa || (el.__wa = {});
      if (w[a] === v) continue;
      var t = tr(v);
      if (t !== null && t !== v) { w[a] = t; el.setAttribute(a, t); } else w[a] = v;
    }
  }
  function key(el, kids) {
    var k = '';
    for (var c = el.firstChild; c; c = c.nextSibling) {
      if (c.nodeType === 3) k += c.nodeValue;
      else if (c.nodeType === 1) { k += '{' + kids.length + '}'; kids.push(c); }
    }
    return k;
  }
  function elem(el) {
    var kids = [], k = key(el, kids);
    if (k === el.__w) return;
    var t = tr(k);
    if (t === null || t === k) { el.__w = k; return; }
    var frag = document.createDocumentFragment(), re = /\{(\d)\}/g, last = 0, m;
    while ((m = re.exec(t))) {
      if (m.index > last) frag.appendChild(document.createTextNode(t.slice(last, m.index)));
      if (kids[+m[1]]) frag.appendChild(kids[+m[1]]);
      last = re.lastIndex;
    }
    if (last < t.length) frag.appendChild(document.createTextNode(t.slice(last)));
    while (el.firstChild) el.removeChild(el.firstChild);
    el.appendChild(frag);
    el.__w = key(el, []);
  }
  function walk(node) {
    if (node.nodeType === 3) { textNode(node); return; }
    if (node.nodeType !== 1 || blocked(node)) return;
    var list = [node], w = document.createTreeWalker(node, 5, {
      acceptNode: function (n) {
        return n.nodeType === 1 && (SKIP[n.tagName] || n.getAttribute('translate') === 'no') ? 2 : 1;
      }
    }), n;
    while ((n = w.nextNode())) list.push(n);
    for (var i = 0; i < list.length; i++) {
      n = list[i];
      if (n.nodeType === 3) textNode(n);
      else { attrs(n); if (n.hasAttribute('data-tr')) elem(n); }
    }
  }
  new MutationObserver(function (recs) {
    for (var i = 0; i < recs.length; i++) {
      var r = recs[i], t = r.target;
      if (r.type === 'childList') {
        for (var j = 0; j < r.addedNodes.length; j++) walk(r.addedNodes[j]);
        if (t.nodeType === 1 && t.hasAttribute('data-tr')) elem(t);
      } else if (r.type === 'characterData') textNode(t);
      else if (t.nodeType === 1) attrs(t);
    }
  }).observe(root, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ATTRS });
  walk(root);
})();
