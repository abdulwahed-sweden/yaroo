# User guide

This guide shows every Yaroo command with an example. You do not need to know
programming.

## 1. Install

**Ready-made (no programming tools needed).** Download the file for your
computer from the [latest release](https://github.com/abdulwahed-sweden/yaroo/releases/latest):

| Computer | File |
| :-- | :-- |
| Windows | `yaroo-<version>-x86_64-pc-windows-msvc.zip` |
| Mac with Apple chip (M1 and newer) | `yaroo-<version>-aarch64-apple-darwin.tar.gz` |
| Mac with Intel chip | `yaroo-<version>-x86_64-apple-darwin.tar.gz` |
| Linux PC | `yaroo-<version>-x86_64-unknown-linux-musl.tar.gz` |
| Linux ARM, 64-bit (for example Raspberry Pi 4 and 5) | `yaroo-<version>-aarch64-unknown-linux-musl.tar.gz` |

Unpack it and open a terminal in the unpacked folder. It contains the program,
the sample lessons and this documentation:

```bash
./yaroo --version        # Windows: yaroo --version
```

The programs are not signed. On a Mac, if it says the developer cannot be
verified, run `xattr -dr com.apple.quarantine .` once inside the folder. On
Windows, SmartScreen may ask you to confirm. `SHA256SUMS.txt` in the release
lets you check that a download is complete and unchanged.

**From source** (for developers, or computers not listed above). Install
[Rust](https://rustup.rs) 1.85 or newer, then:

```bash
git clone https://github.com/abdulwahed-sweden/yaroo.git
cd yaroo
cargo install --path .
yaroo --version
```

In this guide commands are written as `yaroo …`. If you use the ready-made
program without installing it, type `./yaroo …` inside its folder (on Windows,
`yaroo …` works there as it is).

## 2. Where Yaroo keeps things

| Folder | What is inside | Change with |
| :-- | :-- | :-- |
| `units/` | The lessons (one JSON file each) | `--units <folder>` or `YAROO_UNITS` |
| `books/` | Books: lessons collected in teaching order | `--books <folder>` or `YAROO_BOOKS` |
| `editions/` | Published, frozen versions of lessons | `--editions <folder>` or `YAROO_EDITIONS` |
| `curriculum/` | Imported official curricula | `--curriculum <folder>` or `YAROO_CURRICULUM` |
| `yaroo-data/` | Learners, progress, recorded sessions and tutor notes | `--data <folder>` or `YAROO_DATA` |
| `textbooks/` | Textbooks rebuilt from their PDF, one folder each. Not in Git | `--textbooks <folder>` or `YAROO_TEXTBOOKS` |

All are relative to the folder you run Yaroo in. All files are plain text you
can open, copy and back up.

## 3. For learners

The sample lessons come in English, Swedish and Arabic. The Swedish and Arabic
ones end in `.sv` and `.ar`, for example `math.fractions.equivalent.ar`, and
each language has its own book (`yaroo book list`). You can type answers with
Arabic digits (`٣/٤`) or a decimal comma (`0,2`).

Everything around the lesson speaks its language as well: headings, buttons,
feedback and the tutor chat are in Swedish for a Swedish lesson and in Arabic
for an Arabic one. To skip a question, type `hoppa` (Swedish), `تخطي`
(Arabic) or `skip` (always works). Lessons in other languages get these words
in English.

**See the lessons:**

```bash
yaroo units
yaroo units --language sv     # only the Swedish lessons
```

**Ask what to do next:**

```bash
yaroo next
```

**Do a lesson:**

```bash
yaroo learn math.fractions.equivalent
```

During a lesson:

- Read each part and press **Enter** to continue.
- In **practice**, you can try again and you get hints.
- In **check your understanding**, you answer once. These answers decide your
  progress.
- For choices, type the number (`2`) or the letter (`b`). For fractions, type
  `3/4`. Decimal commas work: `0,5`.
- Type `skip` to skip a question.

**See your progress:**

```bash
yaroo progress
```

## 4. For teachers and parents

**Add learners.** The id is made from the name. Use `--id` for names in other
scripts:

```bash
yaroo learner add "Sara"
yaroo learner add "سارة" --id sara-a
yaroo learner list
```

**Choose the learner's language.** A learner who learns in Swedish should
only be offered Swedish lessons. Give the language when adding, or later:

```bash
yaroo learner add "Omar" --language sv --level 7-9
yaroo learner language sara-a sv     # or `any` for every language
yaroo learner level sara-a 4-6       # or `any` for every level
```

Then `yaroo next` and the suggestion after each lesson come only from lessons
in that language and at that level (grades 4–6 or 7–9; lessons without a
level are always offered). A book (`yaroo next --book …`) is followed as it is.

With more than one learner, add `--learner <id>` to `learn`, `next` and
`progress`.

**See a lesson with the answers:**

```bash
yaroo show science.electricity.circuit
```

**Check progress:**

```bash
yaroo progress --learner sara
```

**Review written answers.** Open (written) answers cannot be checked
automatically, so they wait for you. `yaroo review` shows each one next to the
unit's description of a good answer. Type `c` (correct), `i` (incorrect), `s`
(skip) or `q` (quit), then an optional note:

```bash
yaroo review --list            # only see what is waiting
yaroo review                   # judge everything that is waiting
yaroo review --group class-5a  # only learners in one group
```

Your judgement is saved with the answer and the lesson's state is worked out
again. The learner's current state follows it, unless a newer lesson or your
own `progress set` decision already says more.

**Groups.** A group is a named list of learners, for example a class. A learner
can be in several groups, and taking someone out of a group deletes nothing:

```bash
yaroo group create "Class 5A"
yaroo group add class-5a sara omar
yaroo group remove class-5a omar
yaroo group list
```

**Reports.** Make a progress report for one learner (`--learner`), a group
(`--group`) or everyone (no option). Markdown is for reading and printing; CSV
opens in any spreadsheet program:

```bash
yaroo report --group class-5a
yaroo report --group class-5a -o class-5a.md
yaroo report --group class-5a -o class-5a.csv
```

The report shows each learner's state in each unit, totals per unit, written
answers waiting for review (marked `✎`) and your notes.

**Set a state yourself**, for example after a conversation or a test in class.
Your decision wins until the learner's next session:

```bash
yaroo progress set math.fractions.equivalent understood --learner sara --note "Explained it clearly at the board"
```

States: `not_started`, `learning`, `needs_practice`, `understood`,
`review_later`.

## 5. Official curricula (Sweden)

Yaroo can link lessons to the official Swedish curriculum (Lgr22) published by
Skolverket. You need the internet only to import a subject; after that
everything works offline.

**Find a subject code:**

```bash
yaroo curriculum subjects          # all compulsory-school subjects
yaroo curriculum subjects matem    # search by name or code
```

**Import a subject** (saved in `curriculum/`):

```bash
yaroo curriculum import GRGRMAT01
yaroo curriculum list
```

**Read the official targets and their codes**, for example to put one in a
lesson's `curriculum_refs`:

```bash
yaroo curriculum show GRGRMAT01 --span 4-6
```

**Check your lessons.** `yaroo validate` now also checks every reference to an
imported subject: an unknown code is an error, and a quote that differs from
the official text is a warning that shows the right text.

**See what is covered:**

```bash
yaroo coverage                                  # every imported subject
yaroo coverage --subject GRGRMAT01 --span 4-6   # one subject and year group
yaroo coverage -o coverage.md                   # save to a file
```

Each official target is listed with the lessons that teach it, or "no unit
yet". Only compulsory-school subjects (codes starting with `GR`) can be
imported for now.

The curriculum text belongs to Skolverket. Yaroo keeps it on your computer and
`.gitignore` keeps it out of Git; check the reproduction terms before you
publish it anywhere.

## 6. Books, versions and the offline site

**Books.** A book collects lessons in teaching order, in sections. It is one
JSON file in `books/` (see [Unit format](UNIT_FORMAT.md), section 10):

```bash
yaroo book list
yaroo book show math.fractions              # sections and lessons in order
yaroo book show math.fractions -l sara      # with Sara's state in each lesson
yaroo next --book math.fractions -l sara    # the next lesson inside this book
```

`yaroo validate` also checks books: every lesson must exist and appear once,
and a lesson placed before its own prerequisite gets a warning.

**Versions.** Give a lesson a version (`"version": "1.0"`) and publish it when
it is ready to use:

```bash
yaroo edition publish math.fractions.equivalent
yaroo edition list
```

Publishing copies the lesson exactly as it is into
`editions/<unit>/<version>.json` and never changes it again. If you edit the
lesson later, `yaroo validate` warns that the content changed; raise the
version (for example `1.0` → `1.1`) and publish again. Publishing the same
version with different content, or an older version, is refused. Every
recorded session stores the lesson's version and a **fingerprint** (a short
code computed from the content), so you can always tell which content a
learner saw.

**Offline site.** Build the whole library as a folder of linked web pages:

```bash
yaroo site                          # writes the folder site/
yaroo site -o class-4b --title "Class 4B"
yaroo site --only sv --title "Bibliotek"      # Swedish lessons only
yaroo site --language ar --title "مكتبة الصف"   # front page in Arabic
```

Languages are kept apart. When the library has several languages, the front
page only asks for the language; each language then has its own page with
only its own books and lessons, and every lesson links back to it. With
`--only`, the site has one language and nothing else.

Open `site/index.html` in any browser. The pages need no internet and record
nothing, so you can copy the folder to a USB stick, zip it, or put it on any
simple web host. Each lesson page shows its version and fingerprint at the
bottom.

## 6b. Rebuilding a textbook (AI Book)

Yaroo can rebuild a textbook from its PDF, page by page, and make an **AI
Book** from it: a light reader that works offline, plus Markdown and JSON
copies. The book's own content is never changed; lessons you add next to a
page are marked "Added by Yaroo". The full format is in
[Textbook format](TEXTBOOK_FORMAT.md).

**Before you start.** Make sure you may use the book. Rebuilt textbooks are
kept in `textbooks/`, which Git ignores; keep protected books there and do
not publish them. Yaroo reads PDFs with **Poppler**:

| System | Install |
| :-- | :-- |
| Linux | `sudo apt install poppler-utils` |
| macOS | `brew install poppler` |
| Windows | Download Poppler for Windows (the *poppler-windows* project on GitHub), unzip it, and add its `bin` folder to `PATH` |

**1. Import.** One page of the draft for every page of the PDF:

```bash
yaroo textbook import matte5.pdf --id matte-5 --subject math --language sv --level 4-6
```

The draft has paragraphs and bullet lists only. Yaroo guesses no headings,
exercises or tables, and never overwrites a textbook that is already there.
Add `--page-images` to also save a picture of every page (in
`textbooks/matte-5/pages/`); the reader then shows each page's original
under it. A scanned PDF has no text, so for such a book this picture is
what you write the page from.

A book you only have on paper: photograph every page straight from above,
one photo per page, name the photos so they sort in page order
(`001.jpg`, `002.jpg`, …), and import the folder:

```bash
yaroo textbook import foton/ --id matte-9 --title "Matte 9" --subject math --language sv --level 7-9
```

Each photo becomes an empty page with its photo. Keep the photos small
(about 1200 pixels high): the reader carries every picture inside it.

**2. Review** `textbooks/matte-5/book.json` page by page with the PDF or
the photo open. The page itself is the reference, not the machine text:
look closely at maths, fractions, symbols, drawings, tables, exercise
numbers and page numbers. Write anything you cannot read with certainty in
the page's `to_check` list instead of guessing it. Then
fix the text, mark headings, exercises, notes, tables and figures, write the
printed page number in `printed`, mark empty pages `blank`, add the table of
contents (`outline`) and the credit lines, and set `"checked": true` on each
page you have compared. An AI assistant can help with this, but a person
checks every page.

**3. Check**, also that the PDF is the same file:

```bash
yaroo textbook check matte-5 --source matte5.pdf
```

**4. Add lessons** next to a page if you want (`"additions"`), then set
`"status": "reviewed"` when every page is checked.

**5. Build the AI Book:**

```bash
yaroo textbook build matte-5 --pdf
```

All of these are made from the one `book.json`:

| File | For |
| :-- | :-- |
| `aibook/index.html` | Reading: the light reader. Rebuilt text and maths, redrawn pictures, and only the pictures that could not be redrawn safely. No page photos, so it stays small. Contents, search, bigger or smaller text, and Previous / Next with the book's page numbers. |
| `aibook/review.html` | Checking: the same book, with each page's original photo and, under each redrawn picture, the picture cut from the page. Made only when the book has such photos. |
| `aibook/book.pdf` | Printing and sharing, with `--pdf`: made from the light reader, one sheet for each page of the book, text kept as text. Needs Chrome, Chromium or Edge on the computer (or set `YAROO_BROWSER` to one). Without `--pdf`, the reader's **PDF** button opens the print window: choose "Save as PDF". |
| `aibook/book.md`, `aibook/book.json` | The text in Markdown, and the textbook itself. |

A draft or protected book says so on its cover.

**Redrawing pictures.** A drawing whose every measure is printed on it (a
rectangle "5 cm" by "3 cm", a triangle with its angles written) can be drawn
again as an SVG file, with the printed labels; keep the cut-out as
`original`. Do not redraw a picture whose exact size or position is part of
the task (a number line whose arrows must be read, angles to measure, a line
to draw to scale from a photo that is not true size): keep the cut-out as
`image`.

Try it with the open example: `yaroo --textbooks examples/textbooks textbook
build exempelbok -o aibook`.

## 7. The AI tutor (optional)

Yaroo can let a learner chat with an AI tutor about one lesson. The AI runs
on **your own computer**; Yaroo has no AI inside and needs no account or key.

**1. Start an AI server.** Any server that speaks the OpenAI-compatible API
works. Two common choices:

| Server | Start it | Address for Yaroo |
| :-- | :-- | :-- |
| [llama.cpp](https://github.com/ggml-org/llama.cpp) | `llama-server -m model.gguf --port 8080` | `http://localhost:8080/v1` (the default) |
| [Ollama](https://ollama.com) | `ollama serve`, then `ollama pull <model>` | `http://localhost:11434/v1` |

**2. Check that Yaroo can reach it:**

```bash
yaroo tutor check                                    # llama.cpp on port 8080
yaroo tutor check --url http://localhost:11434/v1    # Ollama
```

To avoid typing the address each time, set `YAROO_TUTOR_URL` (and
`YAROO_TUTOR_MODEL` to choose a model; otherwise the server's first model is
used).

**3. Learn with the tutor:**

```bash
yaroo tutor start math.fractions.equivalent -l sara
```

The tutor greets the learner and teaches the lesson one step at a time. Type
`/end` to finish. Small computers can be slow; `--timeout 600` waits longer.

**4. Read the tutor's note.** At the end the tutor writes a short report for
the teacher: what the learner showed for each success criterion, the
misconceptions seen, and a suggested state.

```bash
yaroo tutor notes                    # every learner
yaroo tutor notes -l sara            # one learner (or -g <group>)
yaroo tutor notes --conversation     # also show the whole chat
```

**The note never changes progress.** A language model can be wrong, so its
report is a suggestion. If you agree, record it yourself:

```bash
yaroo progress set math.fractions.equivalent needs_practice -l sara --note "Tutor chat, checked by me"
```

or let the learner show it with `yaroo learn`. `yaroo progress` reminds you
when tutor notes are waiting.

**Privacy.** The tutor receives the lesson and what the learner types, never
the learner's name or progress. The conversation is saved only in
`yaroo-data/tutor/`. A server that is not on this computer, for example a
school server, is refused unless you add `--allow-remote`, so that messages
never leave the computer by mistake. If such a server needs a key, put it in
the `YAROO_TUTOR_KEY` environment variable; Yaroo never saves it.

## 8. Voice and accessibility

### In exported pages and the site

Each part of a lesson page has a **Read aloud** button. It uses the voices of
the phone or computer, works offline on most devices, and reads in the
lesson's language when the device has a voice for it. Press it again to stop.
If a browser has no speech, the button is not shown.

The page picks the most natural voice the device has for the lesson's
language, and says fractions and minus signs as words ("3 delat med 4",
"minus 5"). If the voice still sounds like a robot, the device only has a
simple voice installed. A better one is free:

| Device | Where to get a natural voice |
| :-- | :-- |
| Windows | Use the **Edge** browser: it has "Natural" voices for Swedish, Arabic and English. Or Settings → Time & language → Speech → Add voices. |
| iPhone, iPad, Mac | Settings → Accessibility → Spoken Content (Mac: Read & Speak) → Voices → choose the language and download an "Enhanced" or "Premium" voice. |
| Android | Settings → Accessibility → Text-to-speech → Google speech services → install the voice data for the language. |
| Chrome on any computer | Has "Google" voices for many languages (for example "Google svenska") when online. |

The pages also work with screen readers (every answer field is named by its
question, and feedback is announced), with the keyboard alone (Tab, Space,
Enter, with a clearly visible focus), in dark mode, with browser zoom, and
right to left for Arabic and other right-to-left languages.

### In the terminal: reading aloud

```bash
yaroo learn math.fractions.equivalent --speak
```

Yaroo reads everything aloud just before it waits for the learner. It has no
voice of its own; it uses a speech program on the computer and finds these by
itself:

| Computer | Speech program | Install |
| :-- | :-- | :-- |
| Linux | `espeak-ng` | `sudo apt install espeak-ng` |
| macOS | `say` | built in |
| Windows | Windows' own voice (through PowerShell) | built in |

`espeak-ng` is small but sounds like a robot. For natural voices, use any
program that reads text from standard input and speaks it, and set it in
`YAROO_SPEAK_COMMAND`. The best free choice is
[Piper](https://github.com/rhasspy/piper): fully offline, with natural voices
for many languages. Download a voice (an `.onnx` file and its `.json`) from
Piper's voice list, for example:

| Language | Piper voice |
| :-- | :-- |
| Swedish | `sv_SE-nst-medium` |
| Arabic | `ar_JO-kareem-medium` |
| English | `en_US-lessac-medium` |

Then, on Linux:

```bash
export YAROO_SPEAK_COMMAND='piper --model ~/voices/sv_SE-nst-medium.onnx --output-raw | aplay -q -r 22050 -f S16_LE -t raw -'
```

The lesson's language (`en`, `sv`, `ar`, …) is in the variable
`YAROO_LANGUAGE`, so a command can choose a voice, as the built-in espeak-ng
command does: `espeak-ng --stdin -v "$YAROO_LANGUAGE"`.

### In the terminal: answering by speaking

```bash
yaroo learn math.fractions.equivalent --listen
```

When a question waits for an answer, press **Enter without typing** and speak.
Yaroo shows what it heard; press Enter to use it, or type the right answer.
Because assessment answers decide progress, a spoken answer never counts
before the learner has seen and confirmed it.

Listening needs a program that records one answer and prints the words. Set
it in `YAROO_LISTEN_COMMAND`. For example with
[whisper.cpp](https://github.com/ggml-org/whisper.cpp), fully offline, on
Linux (records 5 seconds):

```bash
export YAROO_LISTEN_COMMAND='arecord -q -f S16_LE -r 16000 -c 1 -d 5 /tmp/yaroo-answer.wav && whisper-cli -m ~/models/ggml-base.bin -l "$YAROO_LANGUAGE" -nt -np -f /tmp/yaroo-answer.wav'
```

On macOS, record with SoX instead:
`rec -q -r 16000 -c 1 /tmp/yaroo-answer.wav trim 0 5`.

Tips: for a choice question, say the number of the choice. Numbers and
fractions are often easier to type; words and sentences are easier to say.

### Test your setup

```bash
yaroo voice check                  # says a sentence, then listens once
yaroo voice check --language sv    # in Swedish
```

### A voice tutor

Together with the AI tutor (section 7), this gives a tutor you can talk with,
entirely on your own computer:

```bash
yaroo tutor start math.fractions.equivalent --speak --listen
```

Press Enter on an empty line to speak; type `/end` to finish.

**Privacy.** Speaking and listening happen in programs on your own computer.
Yaroo stores no audio; the example listen commands overwrite one temporary
file each time.

## 9. Learning without a computer

**Offline page.** Make one HTML file and send it by message, e-mail or USB. It
opens in any browser, also on a phone, with no internet. It checks answers but
records nothing:

```bash
yaroo export math.fractions.equivalent
```

**With an AI assistant, from a page.** Every lesson page (from `yaroo export`
or `yaroo site`) has a **Learn with AI** box. Open it, press **Copy the
lesson**, open any AI chat (ChatGPT, Claude, Gemini, …), paste and send. The
AI teaches only that lesson, one step at a time, judges the answers honestly,
and ends with a short report in the lesson's language. Where the browser does
not allow copying, the text is selected so you can copy it yourself. The page
itself sends nothing anywhere.

**With an AI assistant, from the terminal.** The same lesson pack as a file:

```bash
yaroo pack math.fractions.equivalent -o lesson.md
```

The report is a suggestion. If you agree with it, record it with
`yaroo progress set`.

## 10. How the next lesson is chosen

1. First, a lesson marked `needs_practice` or `review_later`.
2. Then, a lesson the learner is still `learning`.
3. Then, a new lesson whose prerequisites are all `understood`.

With `--book`, only that book's lessons are considered, in the book's order.

## 11. How the state is decided after a lesson

| Assessment answers | New state |
| :-- | :-- |
| All correct | `understood` |
| At least half correct | `needs_practice` |
| Fewer than half correct, or only open answers not reviewed yet | `learning` |

Open answers count only after a teacher has reviewed them.

## 12. Common messages

| Message | What to do |
| :-- | :-- |
| `the library folder units does not exist` | Run Yaroo inside the folder that contains `units/`, or use `--units` |
| `there are several learners` | Add `--learner <id>` |
| `no group with id ...` | Run `yaroo group list` and copy the id |
| `no curriculum for ...` | Import it first: `yaroo curriculum import <code>` |
| `cannot reach https://api.skolverket.se/...` | Check the internet connection; only importing needs it |
| `no unit with id ...` | Run `yaroo units` and copy the id |
| `cannot make an id from ...` | Add `--id` with Latin letters, for example `--id sara` |
| `no book with id ...` | Run `yaroo book list` and copy the id |
| `... has no version` | Add `"version": "1.0"` to the unit file before publishing |
| `version ... is already published with other content` | Raise the version in the unit file, then publish again |
| `the content changed after version ... was published` | The same: raise the version, then `yaroo edition publish` |
| `cannot reach the AI server at ...` | Start the AI server, or give its address with `--url` (see section 7) |
| `... is not on this computer` | Use a local server, or add `--allow-remote` if you really mean that server |
| `the AI server ... offers no model` | Load a model in the server, or name one with `--model` |
| `--speak needs a speech program` | Install espeak-ng, or set `YAROO_SPEAK_COMMAND` (see section 8) |
| `--listen needs a listening program` | Set `YAROO_LISTEN_COMMAND` (see section 8) |
| `(Speaking stopped: ...)` | The speech program failed; the lesson goes on in text. Test it with `yaroo voice check` |
| `I heard nothing` | Speak after "Listening…" appears, closer to the microphone; or type |
