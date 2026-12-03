var scrubBytes = (function () {
  var ascii = function (b, at, n) {
    var s = '';
    for (var i = 0; i < n && at + i < b.length; i++) s += String.fromCharCode(b[at + i]);
    return s;
  };
  var readExif = function (b, at, len, info) {
    var t = at + 6, end = at + len;
    if (t + 8 > end) return 1;
    var le = b[t] === 0x49;
    var u16 = function (o) { return le ? b[o] | (b[o + 1] << 8) : (b[o] << 8) | b[o + 1]; };
    var u32 = function (o) { return le ? (b[o] | (b[o + 1] << 8) | (b[o + 2] << 16)) + b[o + 3] * 16777216 : b[o] * 16777216 + ((b[o + 1] << 16) | (b[o + 2] << 8) | b[o + 3]); };
    var orient = 1, seen = 0;
    var walk = function (off, depth) {
      if (depth > 3 || off <= 0 || t + off + 2 > end || seen++ > 8) return;
      var n = u16(t + off);
      if (n > 400) return;
      for (var i = 0; i < n; i++) {
        var e = t + off + 2 + i * 12;
        if (e + 12 > end) return;
        var tag = u16(e);
        if (tag === 0x0112) { var v = u16(e + 8); if (v >= 1 && v <= 8) orient = v; }
        else if (tag === 0x8825) { info.gps = true; }
        else if (tag === 0x010f || tag === 0x0110 || tag === 0xa434 || tag === 0xa431) info.cam = true;
        else if (tag === 0x0132 || tag === 0x9003 || tag === 0x9004) info.date = true;
        else if (tag === 0x8769) walk(u32(e + 8), depth + 1);
        else if (tag === 0x013b || tag === 0x8298 || tag === 0xa430 || tag === 0x927c || tag === 0x010e || (tag >= 0x9c9b && tag <= 0x9c9f)) info.other = true;
      }
    };
    walk(u32(t + 4), 0);
    return orient;
  };
  var miniExif = function (orient) {
    return [0xff, 0xe1, 0x00, 0x22, 0x45, 0x78, 0x69, 0x66, 0x00, 0x00, 0x4d, 0x4d, 0x00, 0x2a, 0x00, 0x00, 0x00, 0x08,
      0x00, 0x01, 0x01, 0x12, 0x00, 0x03, 0x00, 0x00, 0x00, 0x01, 0x00, orient, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
  };
  var jpeg = function (b, info) {
    var parts = [], i = 2, orient = 1, removed = false;
    while (i + 4 <= b.length) {
      if (b[i] !== 0xff) return null;
      var m = b[i + 1];
      if (m === 0xff) { i++; continue; }
      if (m === 0xd8 || (m >= 0xd0 && m <= 0xd7) || m === 0x01) { parts.push([i, i + 2]); i += 2; continue; }
      if (m === 0xd9) { parts.push([i, i + 2]); i += 2; break; }
      var len = (b[i + 2] << 8) | b[i + 3];
      if (len < 2 || i + 2 + len > b.length) return null;
      if (m === 0xda) {
        var j = i + 2 + len;
        while (j + 1 < b.length && !(b[j] === 0xff && b[j + 1] === 0xd9)) j++;
        if (j + 1 >= b.length) { parts.push([i, b.length]); i = b.length; break; }
        parts.push([i, j + 2]);
        if (b.length - (j + 2) > 16) { removed = true; info.other = true; }
        i = j + 2;
        break;
      }
      var seg = [i, i + 2 + len], drop = false, id = ascii(b, i + 4, 29);
      if (m === 0xe1) {
        drop = true;
        if (id.indexOf('Exif\u0000') === 0) {
          var before = info.gps || info.cam || info.date || info.other;
          var o2 = readExif(b, i + 4, len - 2, info);
          if (!before && !(info.gps || info.cam || info.date || info.other) && len <= 64) drop = false;
          else orient = o2;
        } else info.other = true;
      } else if (m === 0xe2) {
        if (id.indexOf('ICC_PROFILE') !== 0) { drop = true; info.other = true; }
      } else if (m === 0xed || m === 0xfe || (m >= 0xe3 && m <= 0xec) || m === 0xef) {
        drop = true;
        info.other = true;
      }
      if (drop) removed = true; else parts.push(seg);
      i += 2 + len;
    }
    if (!removed) return null;
    var head = orient > 1 ? miniExif(orient) : [];
    var total = 2 + head.length;
    parts.forEach(function (p) { total += p[1] - p[0]; });
    var out = new Uint8Array(total);
    out[0] = 0xff; out[1] = 0xd8;
    out.set(head, 2);
    var o = 2 + head.length;
    parts.forEach(function (p) { out.set(b.subarray(p[0], p[1]), o); o += p[1] - p[0]; });
    return out;
  };
  var png = function (b, info) {
    var parts = [[0, 8]], i = 8, removed = false;
    while (i + 12 <= b.length) {
      var len = ((b[i] << 24) >>> 0) + ((b[i + 1] << 16) | (b[i + 2] << 8) | b[i + 3]);
      var type = ascii(b, i + 4, 4), end = i + 12 + len;
      if (end > b.length) return null;
      if (type === 'tEXt' || type === 'zTXt' || type === 'iTXt' || type === 'eXIf' || type === 'tIME') {
        removed = true;
        if (type === 'eXIf') readExifRaw(b, i + 8, len, info); else if (type === 'tIME') info.date = true; else info.other = true;
      } else parts.push([i, end]);
      i = end;
      if (type === 'IEND') break;
    }
    if (!removed) return null;
    var total = 0;
    parts.forEach(function (p) { total += p[1] - p[0]; });
    var out = new Uint8Array(total), o = 0;
    parts.forEach(function (p) { out.set(b.subarray(p[0], p[1]), o); o += p[1] - p[0]; });
    return out;
  };
  var readExifRaw = function (b, at, len, info) {
    var tmp = new Uint8Array(len + 6);
    tmp.set([0x45, 0x78, 0x69, 0x66, 0, 0], 0);
    tmp.set(b.subarray(at, at + len), 6);
    readExif(tmp, 0, len + 6, info);
  };
  var webp = function (b, info) {
    if (ascii(b, 0, 4) !== 'RIFF' || ascii(b, 8, 4) !== 'WEBP') return null;
    var parts = [], i = 12, removed = false, vp8x = -1;
    while (i + 8 <= b.length) {
      var type = ascii(b, i, 4), len = b[i + 4] | (b[i + 5] << 8) | (b[i + 6] << 16) | (b[i + 7] * 16777216);
      var end = i + 8 + len + (len & 1);
      if (end > b.length) end = b.length;
      if (type === 'EXIF' || type === 'XMP ') {
        removed = true;
        if (type === 'EXIF') {
          var off = ascii(b, i + 8, 4) === 'Exif' ? 6 : 0;
          readExifRaw(b, i + 8 + off, len - off, info);
        } else info.other = true;
      } else {
        if (type === 'VP8X') vp8x = parts.length;
        parts.push([i, end]);
      }
      i = end;
    }
    if (!removed) return null;
    var total = 12;
    parts.forEach(function (p) { total += p[1] - p[0]; });
    var out = new Uint8Array(total), o = 12;
    out.set(b.subarray(0, 12), 0);
    parts.forEach(function (p, k) {
      out.set(b.subarray(p[0], p[1]), o);
      if (k === vp8x) out[o + 8] &= ~0x0c;
      o += p[1] - p[0];
    });
    var size = total - 8;
    out[4] = size & 255; out[5] = (size >> 8) & 255; out[6] = (size >> 16) & 255; out[7] = (size >>> 24) & 255;
    return out;
  };
  return function (b) {
    var info = { gps: false, cam: false, date: false, other: false };
    var out = null;
    try {
      if (b.length > 3 && b[0] === 0xff && b[1] === 0xd8 && b[2] === 0xff) out = jpeg(b, info);
      else if (b.length > 8 && b[0] === 0x89 && ascii(b, 1, 3) === 'PNG') out = png(b, info);
      else if (b.length > 12 && ascii(b, 0, 4) === 'RIFF') out = webp(b, info);
    } catch (e) { out = null; }
    return { out: out, info: info };
  };
})();
