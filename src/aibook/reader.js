// Yaroo AI Book reader: page moves, search, text size and print.
// The book is complete without this script; it only adds the tools.
(function () {
  var words = document.getElementById("yaroo-words");
  var W = words ? JSON.parse(words.textContent) : {};
  var pages = [].slice.call(document.querySelectorAll("section.page"));
  if (!pages.length) return;

  // Print: shrink a page that is a little taller than one A4 sheet (297 mm
  // less 2 x 15 mm margins), so each source page prints on one sheet.
  function fit() {
    var mm = 96 / 25.4, sheet = 267 * mm * 0.98;
    document.body.classList.add("measure");
    pages.forEach(function (p) {
      p.style.removeProperty("--fit");
      // Shrinking by z makes the lines 1/z as wide, so they hold more
      // words: lay the page out at that width and measure again.
      var z = 1;
      for (var round = 0; round < 6; round++) {
        p.style.width = (180 * mm / z) + "px";
        var h = p.scrollHeight * z;
        if (h <= sheet) break;
        z = Math.floor(z * sheet / h * 1000) / 1000;
      }
      p.style.removeProperty("width");
      // Never shrink the text by more than 15%: a page that still does not
      // fit goes on to a second sheet rather than becoming hard to read.
      z = Math.max(z, 0.85);
      if (z < 1) p.style.setProperty("--fit", z.toString());
    });
    document.body.classList.remove("measure");
  }
  fit();
  window.addEventListener("beforeprint", fit);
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
