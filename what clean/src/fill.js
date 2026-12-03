(function (u, p) {
  var visible = function (el) { return !!(el.offsetWidth || el.offsetHeight || el.getClientRects().length); };
  var set = function (el, v) {
    var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(el, v);
    el.dispatchEvent(new Event('input', { bubbles: true }));
    el.dispatchEvent(new Event('change', { bubbles: true }));
  };
  var pw = Array.prototype.slice.call(document.querySelectorAll('input[type=password]')).filter(visible)[0];
  var scope = (pw && pw.form) || document;
  var user = null;
  Array.prototype.slice.call(scope.querySelectorAll('input')).forEach(function (i) {
    var t = (i.getAttribute('type') || '').toLowerCase().trim();
    var ok = (t === '' || t === 'text' || t === 'email' || t === 'tel') && visible(i);
    if (ok && (!pw || (i.compareDocumentPosition(pw) & Node.DOCUMENT_POSITION_FOLLOWING))) user = i;
  });
  if (user && u) set(user, u);
  if (pw) { set(pw, p); pw.focus(); }
  else if (user) user.focus();
})(__USER__, __PASS__);
