// Yaroo AI Book reader: page moves, search, text size and print.
// The book is complete without this script; it only adds the tools.
(function () {
  var words = document.getElementById("yaroo-words");
  var W = words ? JSON.parse(words.textContent) : {};
  var pages = [].slice.call(document.querySelectorAll("section.page"));
  if (!pages.length) return;
  document.body.classList.add("tools");
  [].forEach.call(document.querySelectorAll(".bar"), function (bar) { bar.hidden = false; });
  var where = document.querySelector(".where");
  var current = 0;

  // The current page is the last one whose top has passed the top bar.
  function update() {
    var line = 80, n = 0;
    for (var i = 0; i < pages.length; i++) {
      if (pages[i].getBoundingClientRect().top <= line) n = i; else break;
    }
    current = n;
    where.textContent = pages[n].getAttribute("data-page") + " / " + pages.length;
  }
  var waiting = false;
  window.addEventListener("scroll", function () {
    if (waiting) return;
    waiting = true;
    window.requestAnimationFrame(function () { waiting = false; update(); });
  }, { passive: true });
  function go(n) {
    n = Math.max(0, Math.min(pages.length - 1, n));
    pages[n].scrollIntoView();
    current = n;
    where.textContent = pages[n].getAttribute("data-page") + " / " + pages.length;
  }
  function beforeFirstPage() { return pages[0].getBoundingClientRect().top > 80; }
  document.querySelector(".previous").addEventListener("click", function () { go(current - 1); });
  document.querySelector(".next").addEventListener("click", function () { go(beforeFirstPage() ? 0 : current + 1); });

  // Text size, from 14 to 28 pixels.
  var size = 18;
  function setSize(s) {
    size = Math.max(14, Math.min(28, s));
    document.documentElement.style.setProperty("--size", size + "px");
  }
  document.querySelector(".smaller").addEventListener("click", function () { var p = current; setSize(size - 2); go(p); });
  document.querySelector(".larger").addEventListener("click", function () { var p = current; setSize(size + 2); go(p); });
  document.querySelector(".print").addEventListener("click", function () { window.print(); });

  // Search: Enter goes to the next page with the words.
  function norm(t) {
    return t.toLowerCase().replace(/[\u064B-\u065F\u0670\u0640]/g, "").replace(/\s+/g, " ");
  }
  var texts = pages.map(function (p) { return norm(p.textContent); });
  var found = document.querySelector(".found");
  var hits = [], hit = -1, last = "";
  var timer;
  document.querySelector(".search").addEventListener("submit", function (event) {
    event.preventDefault();
    var q = norm(this.q.value.trim());
    if (!q) return;
    if (q !== last) {
      last = q;
      hits = [];
      texts.forEach(function (t, i) { if (t.indexOf(q) >= 0) hits.push(i); });
      hit = -1;
    }
    pages.forEach(function (p) { p.classList.remove("hit"); });
    found.hidden = false;
    clearTimeout(timer);
    timer = setTimeout(function () { found.hidden = true; }, 2500);
    if (!hits.length) { found.textContent = W.noResults || "Nothing found."; return; }
    hit = (hit + 1) % hits.length;
    found.textContent = (W.foundOn || "Found on {} page(s).").replace("{}", hits.length) + " " + (hit + 1) + "/" + hits.length;
    pages[hits[hit]].classList.add("hit");
    go(hits[hit]);
  });
  update();
})();
