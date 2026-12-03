var cleanUrl = (function (CL) {
  var dec = function (s, plus) {
    try { return decodeURIComponent(plus ? s.replace(/\+/g, ' ') : s); } catch (e) { return s; }
  };
  var splitU = function (u) {
    var m = /^(https?:\/\/)([^\/?#]*)([^?#]*)(\?[^#]*)?(#[\s\S]*)?$/i.exec(u);
    if (!m) return null;
    var auth = m[2], at = auth.lastIndexOf('@');
    if (at >= 0) auth = auth.slice(at + 1);
    var host = auth.charAt(0) === '[' ? auth.split(']')[0] + ']' : auth.split(':')[0];
    return {
      head: m[1] + m[2] + m[3],
      query: m[4] !== undefined ? m[4].slice(1) : null,
      frag: m[5] !== undefined ? m[5].slice(1) : null,
      host: host.replace(/\.$/, '').toLowerCase(),
      path: m[3]
    };
  };
  var hostIs = function (host, want) {
    var h = host.replace(/^www\./, '');
    if (want.slice(-2) === '.*') {
      var brand = want.slice(0, -2);
      if (h.indexOf(brand + '.') !== 0) return false;
      var parts = h.slice(brand.length + 1).split('.');
      return parts.length >= 1 && parts.length <= 2 && parts.every(function (p) { return /^[a-z]{2,3}$/.test(p); });
    }
    return h === want || h.slice(-want.length - 1) === '.' + want;
  };
  var siteHas = function (host, key) {
    var h = host.replace(/^www\./, '');
    if (key.slice(-1) === '.') return h.indexOf(key) === 0 || h.indexOf('.' + key) >= 0;
    return h === key || h.slice(-key.length - 1) === '.' + key;
  };
  var tracker = function (host, key) {
    var k = key.toLowerCase();
    if (CL.params.indexOf(k) >= 0) return true;
    for (var i = 0; i < CL.prefixes.length; i++) if (k.indexOf(CL.prefixes[i]) === 0) return true;
    for (var j = 0; j < CL.sites.length; j++) if (siteHas(host, CL.sites[j][0]) && CL.sites[j][1].indexOf(k) >= 0) return true;
    return false;
  };
  var param = function (query, key) {
    var ps = query.split('&');
    for (var i = 0; i < ps.length; i++) {
      var eq = ps[i].indexOf('='), k = eq >= 0 ? ps[i].slice(0, eq) : ps[i], v = eq >= 0 ? ps[i].slice(eq + 1) : '';
      if (dec(k, true).toLowerCase() === key.toLowerCase()) return v;
    }
    return null;
  };
  var b64url = function (s) {
    try {
      var t = s.split('=')[0].replace(/-/g, '+').replace(/_/g, '/');
      while (t.length % 4) t += '=';
      var bin = atob(t), arr = new Uint8Array(bin.length);
      for (var i = 0; i < bin.length; i++) arr[i] = bin.charCodeAt(i);
      return new TextDecoder('utf-8', { fatal: true }).decode(arr);
    } catch (e) { return null; }
  };
  var unwrapOnce = function (u) {
    var p = splitU(u);
    if (!p || p.query === null) return null;
    for (var i = 0; i < CL.wraps.length; i++) {
      var w = CL.wraps[i];
      if (!hostIs(p.host, w[0])) continue;
      var base = w[1].replace(/\/$/, '');
      if (!(w[1] === '/' || p.path === w[1] || p.path.indexOf(base + '/') === 0)) continue;
      for (var j = 0; j < w[2].length; j++) {
        var raw = param(p.query, w[2][j]);
        if (raw === null) continue;
        var v = dec(raw, true);
        if (w[3]) {
          if (v.indexOf('a1') !== 0) continue;
          v = b64url(v.slice(2));
          if (v === null) continue;
        }
        v = v.trim();
        var x = splitU(v);
        if (x && x.host && !/[\n\r ]/.test(v)) return v;
      }
    }
    return null;
  };
  var strip = function (u) {
    var p = splitU(u);
    if (!p) return u;
    var out = p.head;
    if (p.query !== null) {
      var q = p.query, pieces = q.split('&');
      var bad = function (x) { return tracker(p.host, dec(x.split('=')[0], true)); };
      if (pieces.some(bad)) {
        var keep = pieces.filter(function (x) { return x && !bad(x); });
        if (keep.length) out += '?' + keep.join('&');
      } else out += '?' + q;
    }
    if (p.frag !== null) {
      var fl = p.frag.toLowerCase();
      if (!(fl.indexOf('utm_') === 0 || fl.indexOf('xtor') === 0)) out += '#' + p.frag;
    }
    return out;
  };
  return function (u) {
    var cur = String(u || '').trim();
    for (var i = 0; i < 4; i++) {
      var n = unwrapOnce(cur);
      if (n === null || n === cur) break;
      cur = n;
    }
    return strip(cur);
  };
})(__CLEAN__);
