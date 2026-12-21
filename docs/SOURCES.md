# Sources — what Yaroo takes from earlier projects

Yaroo is a new project. No code was copied wholesale; each idea below was
re-implemented in a smaller, simpler form.

| Project | What it does | What Yaroo keeps | What Yaroo leaves out |
| :-- | :-- | :-- | :-- |
| **sweetlearn-core** (Rust) | Curriculum-grounded learning engine with tutor sessions, lesson packs and MCP | How Skolverket's central content is split into coded targets (`<subject>/<span>/<area>/<n>`), so codes match SweetLearn's; the learning loop (curriculum → learner → progress → next target → session → history); the five neutral learning states; portable lesson packs for any AI chat; private learner data kept out of Git | Multi-provider AI clients, MCP servers, session binding protocol, live curriculum cache |
| **sweetlearn-platform** (Rust) | Full web platform with units, editions, books, roles and evidence gate | The learning-unit format (objective, success criteria, stages, misconceptions); answer-key checking; fraction misconception diagnosis; "evidence, not activity"; no gamification; humans keep authority; books and immutable editions, as plain files with a SHA-256 fingerprint (0.4) | PostgreSQL, web server, accounts and roles, authoring workflow |
| **zadi** (Python) | Offline Arabic university books as single HTML files | One self-contained offline HTML file per lesson; mobile-friendly reading; right-to-left support; works with weak internet and power cuts; a catalogue site of linked offline pages (0.4) | PDF text reconstruction tooling |
| **local-arabic-tutor** (Python) | Fully local Arabic voice tutor with llama.cpp, Whisper and Piper | Local-first and no-API-key philosophy; Arabic as a first-class language; optional local AI (0.5: `yaroo tutor` with llama.cpp) and voice (0.6: `--speak` and `--listen` with Piper and whisper.cpp) | Windows launch scripts, bundled model servers |
| **classrooms** (Rust) | School management: courses, teachers, students, enrollments | The idea of simple learner records and, later, groups of learners (roadmap 0.2) | Web framework, admin UI, Postgres schema |
| **mcp-server-schools** (Rust) and **student-mcp-server** (Python) | Student record APIs with statistics | Input validation and simple statistics over learner records | Docker, HTTP API, GPA-style grading |
| **Skolverket-MCP** (TypeScript, fork) | Access to Sweden's open school APIs | Skolverket's Syllabus API as the first curriculum source (0.3) | The MCP server itself |
| **sweetlearn** (static site) | Public demo of SweetLearn's local page | The value of a page that needs no server | — |

Reviewed and excluded because they are not about education: **lursystem**
(whistleblower case handling).
