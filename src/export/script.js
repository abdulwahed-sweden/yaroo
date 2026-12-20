// Yaroo offline answer checker. Mirrors the rules in src/answer.rs.
(function () {
  function norm(t) { return t.trim().split(/\s+/).join(" ").replace(/\.+$/, "").toLowerCase(); }
  function frac(t) {
    var m = /^\s*(\d+)\s*\/\s*(\d+)\s*$/.exec(t);
    return m && +m[2] > 0 ? [+m[1], +m[2]] : null;
  }
  function gcd(a, b) { while (b) { var r = a % b; a = b; b = r; } return a; }
  // Returns "correct", "incorrect", "unreadable" or "review".
  function check(key, form) {
    if (key.kind === "choice") {
      var picked = [].slice.call(form.querySelectorAll("input:checked")).map(function (i) { return +i.value; });
      if (!picked.length) return "unreadable";
      var want = key.correct.slice().sort().join(",");
      return picked.sort().join(",") === want ? "correct" : "incorrect";
    }
    var field = form.querySelector("[name=answer]");
    var value = field ? field.value : "";
    if (key.kind === "open") return "review";
    if (!value.trim()) return "unreadable";
    if (key.kind === "number") {
      var t = value.trim();
      if (key.unit && t.slice(-key.unit.length) === key.unit) t = t.slice(0, -key.unit.length);
      var n = Number(t.trim().replace(",", ".").replace("\u2212", "-"));
      if (!isFinite(n)) return "unreadable";
      return Math.abs(n - key.value) <= Math.max(key.tolerance || 0, 1e-9) ? "correct" : "incorrect";
    }
    if (key.kind === "text") {
      return key.accepted.some(function (a) { return norm(a) === norm(value); }) ? "correct" : "incorrect";
    }
    if (key.kind === "fraction") {
      var g = frac(value), e = frac(key.value);
      if (!g || !e) return "unreadable";
      if (g[0] * e[1] !== e[0] * g[1]) return "incorrect";
      return key.simplest && gcd(g[0], g[1]) !== 1 ? "incorrect" : "correct";
    }
    return "unreadable";
  }
  function line(cls, text) {
    var p = document.createElement("p");
    if (cls) p.className = cls;
    p.textContent = text;
    return p;
  }
  [].forEach.call(document.querySelectorAll("form.question"), function (form) {
    var q = JSON.parse(form.getAttribute("data-question"));
    var out = form.querySelector(".feedback");
    var hintsShown = 0, tries = 0;
    function showHint() {
      if (hintsShown < q.hints.length) out.appendChild(line("", "Hint: " + q.hints[hintsShown++]));
    }
    var hintButton = form.querySelector("button.hint");
    if (hintButton) hintButton.addEventListener("click", showHint);
    form.addEventListener("submit", function (event) {
      event.preventDefault();
      var verdict = check(q.answer, form);
      out.textContent = "";
      if (verdict === "unreadable") { out.appendChild(line("bad", "Please answer first.")); return; }
      tries++;
      if (verdict === "review") {
        out.appendChild(line("good", "Thank you. Compare your answer with this:"));
        out.appendChild(line("", q.expected));
      } else if (verdict === "correct") {
        out.appendChild(line("good", "Correct! " + (q.correct || "")));
      } else {
        out.appendChild(line("bad", "Not quite. " + (q.incorrect || "")));
        q.corrections.forEach(function (c) { out.appendChild(line("", "Remember: " + c)); });
        if (q.assessment || tries >= Math.max(q.hints.length + 1, 2)) {
          out.appendChild(line("", "The answer is: " + q.expected));
        } else {
          showHint();
        }
      }
    });
  });
})();
