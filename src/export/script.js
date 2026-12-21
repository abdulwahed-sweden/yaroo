// Yaroo offline answer checker. Mirrors the rules in src/answer.rs.
(function () {
  // The interface words, in the page's language (see src/phrases.rs).
  var words = document.getElementById("yaroo-words");
  var W = words ? JSON.parse(words.textContent) : {};
  function say(key, english) { return W[key] || english; }
  // Arabic-Indic digits, the Arabic decimal separator and the fraction slash
  // become 0-9, "." and "/" (western_digits in answer.rs).
  function digits(t) {
    return t.replace(/[\u0660-\u0669]/g, function (c) { return String(c.charCodeAt(0) - 0x0660); })
      .replace(/[\u06F0-\u06F9]/g, function (c) { return String(c.charCodeAt(0) - 0x06F0); })
      .replace(/\u066B/g, ".").replace(/\u2044/g, "/");
  }
  // Words compared without Arabic diacritics or tatweel, with common Arabic
  // spelling variants made equal (normalize_text in answer.rs).
  function norm(t) {
    return t.replace(/[\u064B-\u065F\u0670\u0640]/g, "")
      .replace(/[\u0623\u0625\u0622\u0671]/g, "\u0627").replace(/\u0629/g, "\u0647").replace(/\u0649/g, "\u064A")
      .trim().split(/\s+/).join(" ").replace(/[.\u06D4]+$/, "").toLowerCase();
  }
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
    var value = field ? digits(field.value) : "";
    if (key.kind === "open") return "review";
    if (!value.trim()) return "unreadable";
    if (key.kind === "number") {
      var t = value.trim();
      if (key.unit && t.slice(-key.unit.length) === key.unit) t = t.slice(0, -key.unit.length);
      t = t.trim().replace("\u2212", "-");
      // Thousands grouped with a space, as in Swedish: "1 000".
      if (/^-?\d{1,3}([ \u00A0\u202F]\d{3})+([.,]\d+)?$/.test(t)) t = t.replace(/[ \u00A0\u202F]/g, "");
      var n = Number(t.replace(",", "."));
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
  // Read aloud with the browser's own speech. Long text is spoken sentence
  // by sentence, because some browsers stop long utterances early.
  var synth = window.speechSynthesis;
  if (synth && window.SpeechSynthesisUtterance) {
    var lang = document.documentElement.lang || "en";
    var primary = lang.toLowerCase().split(/[-_]/)[0];
    // The most natural voice the device has for the page's language. The
    // first voice is often a robotic one; the "natural", "neural", "online",
    // "enhanced" or "premium" voices sound much more human.
    var voice = null;
    var pickVoice = function () {
      var best = null, bestScore = -1;
      synth.getVoices().forEach(function (v) {
        var vl = (v.lang || "").toLowerCase().replace("_", "-");
        if (vl.split("-")[0] !== primary) return;
        var score = 1;
        if (/natural|neural|online|premium|enhanced|siri/i.test(v.name)) score += 10;
        if (/google/i.test(v.name)) score += 6;
        if (/espeak|compact|eloquence/i.test(v.name)) score -= 5;
        if (v.default) score += 1;
        if (score > bestScore) { best = v; bestScore = score; }
      });
      voice = best;
    };
    pickVoice();
    if (synth.addEventListener) synth.addEventListener("voiceschanged", pickVoice);
    // Said as words: "3/4" as "3 over 4", and the minus sign, which many
    // voices skip: "5 − 3" (minus) and "−3" (negative) are said differently
    // in some languages.
    var spoken = function (text) {
      return text.replace(/(\d)\s*\/\s*(\d)/g, "$1 " + say("over", "over") + " $2")
        .replace(/\s[\u2212-]\s/g, " " + say("minus", "minus") + " ")
        .replace(/(^|[\s(])[\u2212-](?=\d)/g, "$1" + say("negative", "minus") + " ");
    };
    var speaking = null;
    var stop = function () {
      synth.cancel();
      if (speaking) {
        speaking.textContent = say("readAloud", "Read aloud");
        speaking.setAttribute("aria-pressed", "false");
        speaking = null;
      }
    };
    [].forEach.call(document.querySelectorAll("button.speak"), function (button) {
      button.hidden = false;
      button.addEventListener("click", function () {
        var wasThis = speaking === button;
        stop();
        if (wasThis) return;
        var part = button.closest("section, header").cloneNode(true);
        [].forEach.call(part.querySelectorAll("button, .feedback, script, svg, .steps"), function (n) { n.parentNode.removeChild(n); });
        // A pause after headings, list items and choices.
        [].forEach.call(part.querySelectorAll("h1, h2, li, label, p"), function (n) {
          if (!/[.!?\u061F:]\s*$/.test(n.textContent)) n.appendChild(document.createTextNode(". "));
        });
        var sentences = part.textContent.replace(/\s+/g, " ").match(/[^.!?\u061F]+[.!?\u061F]*/g) || [];
        sentences = sentences.map(function (t) { return t.trim(); }).filter(Boolean);
        if (!sentences.length) return;
        speaking = button;
        button.textContent = say("stop", "Stop");
        button.setAttribute("aria-pressed", "true");
        sentences.forEach(function (sentence, i) {
          var u = new SpeechSynthesisUtterance(spoken(sentence));
          u.lang = lang;
          if (voice) u.voice = voice;
          u.rate = 0.95;
          if (i === sentences.length - 1) u.onend = function () { if (speaking === button) stop(); };
          synth.speak(u);
        });
      });
    });
  }
  // "Learn with AI": copy the lesson pack. Where the clipboard is not
  // available the text is selected, so the learner can copy it by hand.
  [].forEach.call(document.querySelectorAll("details.ai"), function (panel) {
    var button = panel.querySelector("button.copy");
    var status = panel.querySelector(".copy-status");
    var pack = panel.querySelector("textarea.pack");
    status.textContent = "";
    button.hidden = false;
    function byHand() {
      pack.focus();
      pack.select();
      status.textContent = say("copyByHand", "Select all the text below and copy it.");
    }
    function done() { status.textContent = say("copied", "Copied!"); }
    button.addEventListener("click", function () {
      if (navigator.clipboard && window.isSecureContext) {
        navigator.clipboard.writeText(pack.value).then(done, function () {
          pack.select();
          try { if (document.execCommand("copy")) { done(); return; } } catch (e) {}
          byHand();
        });
        return;
      }
      pack.select();
      try { if (document.execCommand("copy")) { done(); return; } } catch (e) {}
      byHand();
    });
  });
  [].forEach.call(document.querySelectorAll("form.question"), function (form) {
    var q = JSON.parse(form.getAttribute("data-question"));
    var out = form.querySelector(".feedback");
    var hintsShown = 0, tries = 0;
    function showHint() {
      if (hintsShown < q.hints.length) out.appendChild(line("", say("hint", "Hint") + ": " + q.hints[hintsShown++]));
    }
    var hintButton = form.querySelector("button.hint");
    if (hintButton) hintButton.addEventListener("click", showHint);
    form.addEventListener("submit", function (event) {
      event.preventDefault();
      var verdict = check(q.answer, form);
      out.textContent = "";
      if (verdict === "unreadable") { out.appendChild(line("bad", say("pleaseAnswer", "Please answer first."))); return; }
      tries++;
      if (verdict === "review") {
        out.appendChild(line("good", say("compare", "Thank you. Compare your answer with this:")));
        out.appendChild(line("", q.expected));
      } else if (verdict === "correct") {
        out.appendChild(line("good", say("correct", "Correct!") + " " + (q.correct || "")));
      } else {
        out.appendChild(line("bad", say("notQuite", "Not quite.") + " " + (q.incorrect || "")));
        q.corrections.forEach(function (c) { out.appendChild(line("", say("remember", "Remember:") + " " + c)); });
        if (q.assessment || tries >= Math.max(q.hints.length + 1, 2)) {
          out.appendChild(line("", say("theAnswerIs", "The answer is:") + " " + q.expected));
        } else {
          showHint();
        }
      }
    });
  });
})();
