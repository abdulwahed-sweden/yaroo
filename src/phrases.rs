//! The words of the learner's interface, in each supported language.
//!
//! Lessons can be written in any language. The words around them ("Goal",
//! "Correct!", "Read aloud", …) come from here and follow the lesson's own
//! language, so an Arabic lesson is Arabic from start to end. A language
//! without a table here gets English.
//!
//! Every table has the same fields, so a phrase missing in one language is a
//! compile error, never an English word in the middle of a Swedish page.
//! Teacher and author tools (reports, review, outlines, help) stay English.
//!
//! In a phrase, `{}` marks where a value goes; see [`fill`].

use std::fmt::Display;

use crate::progress::State;
use crate::unit::StageKind;

/// All the words of the learner's interface in one language.
#[derive(Debug)]
pub struct Phrases {
    /// The language tag, for example `sv`.
    pub language: &'static str,

    // The lesson in the terminal.
    pub goal: &'static str,
    pub you_will_show: &'static str,
    /// What the learner types to skip a question. `skip` always works too.
    pub skip_word: &'static str,
    pub skip_tip: &'static str,
    pub speak_tip: &'static str,
    pub assessment_intro: &'static str,
    pub press_enter: &'static str,
    pub problem: &'static str,
    /// The label before a figure's description in the terminal.
    pub figure: &'static str,
    pub answer: &'static str,
    /// The short label before a question, like "Q".
    pub question: &'static str,
    pub skipped: &'static str,
    pub the_answer_is: &'static str,
    pub correct: &'static str,
    pub compare: &'static str,
    pub not_quite: &'static str,
    pub hint: &'static str,
    pub try_again: &'static str,
    pub not_this_time: &'static str,
    pub saved_for_review: &'static str,
    pub unreadable: &'static str,
    pub watch_out: &'static str,
    pub remember: &'static str,

    // Expected answers and how to type them.
    /// Joins the correct options: "1. a and 3. c".
    pub and: &'static str,
    pub in_simplest_form: &'static str,
    pub or_equivalent: &'static str,
    pub good_answer: &'static str,
    pub choose_many: &'static str,
    pub choose_one: &'static str,
    pub type_number: &'static str,
    pub type_short: &'static str,
    pub type_fraction: &'static str,
    pub write_own: &'static str,

    // General explanations of fraction mistakes.
    pub additive: &'static str,
    pub one_part_only: &'static str,
    pub different_factors: &'static str,
    pub incomplete_simplification: &'static str,
    pub inverted: &'static str,

    // The parts of a lesson.
    pub introduction: &'static str,
    pub explanation: &'static str,
    pub example: &'static str,
    pub practice: &'static str,
    pub assessment: &'static str,
    pub summary: &'static str,

    // States.
    pub not_started: &'static str,
    pub learning: &'static str,
    pub needs_practice: &'static str,
    pub understood: &'static str,
    pub review_later: &'static str,

    // After a lesson.
    pub hello: &'static str,
    pub builds_on: &'static str,
    pub state_now: &'static str,
    /// `{}` is the unit, then the reason.
    pub next: &'static str,
    pub why_marked: &'static str,
    pub why_started: &'static str,
    pub why_start: &'static str,
    pub why_ready: &'static str,

    // Speaking and listening.
    pub listening: &'static str,
    pub could_not_listen: &'static str,
    pub type_instead: &'static str,
    pub heard_nothing: &'static str,
    pub heard: &'static str,
    pub use_or_type: &'static str,

    // The AI tutor.
    pub tutor: &'static str,
    pub you: &'static str,
    pub tutor_today: &'static str,
    pub tutor_can_be_wrong: &'static str,
    pub tutor_done: &'static str,
    pub tutor_speak: &'static str,
    pub sent_to: &'static str,
    pub tutor_no_answer: &'static str,
    pub type_again: &'static str,
    pub writing_note: &'static str,
    pub nothing_said: &'static str,
    pub note_saved: &'static str,

    // Offline pages and the library site.
    pub check: &'static str,
    pub read_aloud: &'static str,

    // "Learn with AI" on lesson pages.
    pub learn_with_ai: &'static str,
    pub ai_intro: &'static str,
    pub copy_lesson: &'static str,
    pub copied: &'static str,
    pub copy_by_hand: &'static str,
    pub ai_privacy: &'static str,

    // The AI Book reader.
    pub contents: &'static str,
    pub search: &'static str,
    pub previous_page: &'static str,
    pub next_page: &'static str,
    pub print: &'static str,
    pub smaller_text: &'static str,
    pub larger_text: &'static str,
    pub page: &'static str,
    pub printed_page: &'static str,
    pub from_source: &'static str,
    pub from_photos: &'static str,
    pub original_page: &'static str,
    pub original_picture: &'static str,
    pub review_reader: &'static str,
    pub to_check: &'static str,
    pub draft_notice: &'static str,
    pub private_notice: &'static str,
    pub blank_page: &'static str,
    pub not_rebuilt: &'static str,
    pub added_by_yaroo: &'static str,
    pub practise_with: &'static str,
    pub back_to_book: &'static str,
    pub no_results: &'static str,
    pub found_on: &'static str,
    pub stop: &'static str,
    /// Read aloud between the parts of a fraction: "3 over 4".
    pub over: &'static str,
    /// Read aloud for the minus sign between two numbers: "5 − 3".
    pub minus: &'static str,
    /// Read aloud for the sign of a negative number: "−3".
    pub negative: &'static str,
    pub please_answer: &'static str,
    pub page_footer: &'static str,
    pub edition: &'static str,
    pub fingerprint: &'static str,
    pub back_to_library: &'static str,
    /// The language's own name for itself: "Svenska".
    pub language_name: &'static str,
    pub choose_language: &'static str,
    pub all_languages: &'static str,
    pub books: &'static str,
    pub level: &'static str,
    pub version: &'static str,
    pub one_book: &'static str,
    pub many_books: &'static str,
    pub one_unit: &'static str,
    pub many_units: &'static str,
    pub site_footer: &'static str,
    pub math: &'static str,
    pub science: &'static str,
    pub physics: &'static str,
    pub chemistry: &'static str,
    pub biology: &'static str,
    pub law: &'static str,
    pub university: &'static str,
}

/// English, also used for any language without its own table.
pub const EN: Phrases = Phrases {
    language: "en",
    goal: "Goal",
    you_will_show: "You will show that you:",
    skip_word: "skip",
    skip_tip: "(Type `skip` to skip a question.)",
    speak_tip: "(To answer by speaking, press Enter without typing.)",
    assessment_intro: "These answers decide your progress. No hints here, take your time.",
    press_enter: "[Press Enter to continue] ",
    problem: "Problem",
    figure: "Picture",
    answer: "Answer",
    question: "Q",
    skipped: "Skipped.",
    the_answer_is: "The answer is:",
    correct: "Correct!",
    compare: "Thank you. Compare your answer with this:",
    not_quite: "Not quite.",
    hint: "Hint",
    try_again: "Try again.",
    not_this_time: "Not this time.",
    saved_for_review: "Saved. A teacher can read and review this answer.",
    unreadable: "I could not read that.",
    watch_out: "Watch out:",
    remember: "Remember:",

    and: " and ",
    in_simplest_form: "(in simplest form)",
    or_equivalent: "(or an equivalent fraction)",
    good_answer: "A good answer:",
    choose_many: "Type the numbers of all correct options, for example 1,3",
    choose_one: "Type the number of your choice",
    type_number: "Type a number",
    type_short: "Type a short answer",
    type_fraction: "Type a fraction like 3/4",
    write_own: "Write your answer in your own words",

    additive: "It looks like the same number was added to the top and the bottom. Equivalent fractions come from multiplying (or dividing) both parts by the same number.",
    one_part_only: "It looks like only one part of the fraction was changed. To keep the value, change the top and the bottom together.",
    different_factors: "It looks like the top and the bottom were multiplied by different numbers. Use the same number for both.",
    incomplete_simplification: "The value is right, but the fraction can be simplified further. Divide top and bottom by their greatest common factor.",
    inverted: "It looks like the top and the bottom were swapped.",

    introduction: "Introduction",
    explanation: "Explanation",
    example: "Example",
    practice: "Practice",
    assessment: "Check your understanding",
    summary: "Summary",

    not_started: "Not started",
    learning: "Learning",
    needs_practice: "Needs practice",
    understood: "Understood",
    review_later: "Review later",

    hello: "Hello {}!",
    builds_on: "Note: this unit builds on {}, which is not marked as understood yet.",
    state_now: "Your state in this unit is now: {}.",
    next: "Next suggestion: {} ({}).",
    why_marked: "it is marked \"{}\"",
    why_started: "you have started it but not shown understanding yet",
    why_start: "it is a good place to start",
    why_ready: "you understand everything it builds on",

    listening: "Listening… speak now.",
    could_not_listen: "I could not listen:",
    type_instead: "Please type your answer instead.",
    heard_nothing: "I heard nothing. Press Enter to try again, or type.",
    heard: "I heard:",
    use_or_type: "Press Enter to use this, or type your answer > ",

    tutor: "Tutor",
    you: "You",
    tutor_today: "Hello {}! Your tutor today is {}.",
    tutor_can_be_wrong: "The tutor is a computer program and can be wrong. Do not share personal details.",
    tutor_done: "Type {} when you are done. The conversation is saved on this computer for your teacher.",
    tutor_speak: "To speak instead of typing, press Enter on an empty line.",
    sent_to: "Your messages are sent to {}.",
    tutor_no_answer: "The tutor did not answer:",
    type_again: "Type your message again, or {} to finish.",
    writing_note: "Thank you! The tutor is writing a note for your teacher…",
    nothing_said: "Nothing was said, so nothing was saved.",
    note_saved: "Saved a note for your teacher. Your progress has not changed: to record what you understood, run {}.",

    check: "Check",
    read_aloud: "Read aloud",
    learn_with_ai: "Learn with AI",
    ai_intro: "Copy this lesson and paste it into an AI chat (ChatGPT, Claude, Gemini or another). The AI teaches only this lesson, one step at a time, and tells you honestly at the end what you have understood.",
    copy_lesson: "Copy the lesson",
    copied: "Copied! Open an AI chat, paste and send.",
    copy_by_hand: "Select all the text below and copy it.",
    ai_privacy: "This page sends nothing by itself. Do not write your full name in the chat.",
    contents: "Contents",
    search: "Search",
    previous_page: "Previous",
    next_page: "Next",
    print: "Print or save as PDF",
    smaller_text: "Smaller text",
    larger_text: "Larger text",
    page: "Page {}",
    printed_page: "printed page {}",
    from_source: "Rebuilt from {} ({} pages).",
    from_photos: "Rebuilt from photos of the printed book ({} photos).",
    original_page: "Original page (photo)",
    original_picture: "Original picture (photo)",
    review_reader: "Compare with the original pages",
    to_check: "To check against the original",
    draft_notice: "Draft: not yet checked page by page against the printed book.",
    private_notice: "Protected content: only for the people allowed to use it. Do not share it.",
    blank_page: "This page is empty in the book.",
    not_rebuilt: "This page has not been rebuilt yet. Look at it in the printed book.",
    added_by_yaroo: "Added by Yaroo",
    practise_with: "Practise with the lesson:",
    back_to_book: "← Back to the book",
    no_results: "Nothing found.",
    found_on: "Found on {} page(s).",
    stop: "Stop",
    over: "over",
    minus: "minus",
    negative: "minus",
    please_answer: "Please answer first.",
    page_footer: "Made with Yaroo · works offline · nothing you type leaves this page",
    edition: "Version {} · fingerprint {}",
    fingerprint: "Fingerprint {}",
    back_to_library: "← Library",
    language_name: "English",
    choose_language: "Choose a language",
    all_languages: "← All languages",
    books: "Books",
    level: "Level {}",
    version: "Version {}",
    one_book: "{} book",
    many_books: "{} books",
    one_unit: "{} unit",
    many_units: "{} units",
    site_footer: "Made with Yaroo · works offline",
    math: "Math",
    science: "Science",
    physics: "Physics",
    chemistry: "Chemistry",
    biology: "Biology",
    law: "Law",
    university: "University",
};

/// Swedish.
pub const SV: Phrases = Phrases {
    language: "sv",
    goal: "Mål",
    you_will_show: "Du ska visa att du:",
    skip_word: "hoppa",
    skip_tip: "(Skriv `hoppa` för att hoppa över en fråga.)",
    speak_tip: "(Tryck Enter utan att skriva för att svara med rösten.)",
    assessment_intro: "De här svaren avgör dina framsteg. Inga ledtrådar här, ta den tid du behöver.",
    press_enter: "[Tryck Enter för att fortsätta] ",
    problem: "Uppgift",
    figure: "Bild",
    answer: "Svar",
    question: "F",
    skipped: "Överhoppad.",
    the_answer_is: "Svaret är:",
    correct: "Rätt!",
    compare: "Tack. Jämför ditt svar med det här:",
    not_quite: "Inte riktigt.",
    hint: "Ledtråd",
    try_again: "Försök igen.",
    not_this_time: "Inte den här gången.",
    saved_for_review: "Sparat. En lärare kan läsa och bedöma ditt svar.",
    unreadable: "Jag kunde inte läsa det.",
    watch_out: "Se upp:",
    remember: "Kom ihåg:",

    and: " och ",
    in_simplest_form: "(i enklaste form)",
    or_equivalent: "(eller ett likvärdigt bråk)",
    good_answer: "Ett bra svar:",
    choose_many: "Skriv numren på alla rätta alternativ, till exempel 1,3",
    choose_one: "Skriv numret på ditt val",
    type_number: "Skriv ett tal",
    type_short: "Skriv ett kort svar",
    type_fraction: "Skriv ett bråk, till exempel 3/4",
    write_own: "Skriv ditt svar med egna ord",

    additive: "Det ser ut som att samma tal lades till i täljaren och nämnaren. Likvärdiga bråk får man genom att multiplicera (eller dividera) båda delarna med samma tal.",
    one_part_only: "Det ser ut som att bara en del av bråket ändrades. För att behålla värdet ändrar du täljaren och nämnaren tillsammans.",
    different_factors: "Det ser ut som att täljaren och nämnaren multiplicerades med olika tal. Använd samma tal för båda.",
    incomplete_simplification: "Värdet är rätt, men bråket kan förenklas mer. Dividera täljaren och nämnaren med deras största gemensamma delare.",
    inverted: "Det ser ut som att täljaren och nämnaren har bytt plats.",

    introduction: "Introduktion",
    explanation: "Förklaring",
    example: "Exempel",
    practice: "Övning",
    assessment: "Kontrollera din förståelse",
    summary: "Sammanfattning",

    not_started: "Inte påbörjad",
    learning: "Pågår",
    needs_practice: "Behöver övning",
    understood: "Förstådd",
    review_later: "Repetera senare",

    hello: "Hej {}!",
    builds_on: "Obs: den här lektionen bygger på {}, som inte är markerad som förstådd än.",
    state_now: "Din status i den här lektionen är nu: {}.",
    next: "Förslag på vad du kan göra härnäst: {} ({}).",
    why_marked: "den är markerad ”{}”",
    why_started: "du har börjat men inte visat förståelse än",
    why_start: "den är ett bra ställe att börja på",
    why_ready: "du förstår allt som den bygger på",

    listening: "Jag lyssnar … säg ditt svar nu.",
    could_not_listen: "Jag kunde inte lyssna:",
    type_instead: "Skriv ditt svar i stället.",
    heard_nothing: "Jag hörde ingenting. Tryck Enter för att försöka igen, eller skriv.",
    heard: "Jag hörde:",
    use_or_type: "Tryck Enter för att använda det, eller skriv ditt svar > ",

    tutor: "Handledaren",
    you: "Du",
    tutor_today: "Hej {}! Din handledare i dag är {}.",
    tutor_can_be_wrong: "Handledaren är ett datorprogram och kan ha fel. Dela inga personliga uppgifter.",
    tutor_done: "Skriv {} när du är klar. Samtalet sparas på den här datorn till din lärare.",
    tutor_speak: "Tryck Enter på en tom rad för att prata i stället för att skriva.",
    sent_to: "Dina meddelanden skickas till {}.",
    tutor_no_answer: "Handledaren svarade inte:",
    type_again: "Skriv ditt meddelande igen, eller {} för att avsluta.",
    writing_note: "Tack! Handledaren skriver en anteckning till din lärare …",
    nothing_said: "Inget sades, så inget sparades.",
    note_saved: "En anteckning till din lärare är sparad. Dina framsteg har inte ändrats: kör {} för att registrera vad du har förstått.",

    check: "Kontrollera",
    read_aloud: "Läs upp",
    learn_with_ai: "Lär dig med AI",
    ai_intro: "Kopiera lektionen och klistra in den i en AI-chatt (ChatGPT, Claude, Gemini eller en annan). AI:n undervisar bara om den här lektionen, ett steg i taget, och säger ärligt i slutet vad du har förstått.",
    copy_lesson: "Kopiera lektionen",
    copied: "Kopierat! Öppna en AI-chatt, klistra in och skicka.",
    copy_by_hand: "Markera all text nedan och kopiera den.",
    ai_privacy: "Sidan skickar ingenting själv. Skriv inte ditt fullständiga namn i chatten.",
    contents: "Innehåll",
    search: "Sök",
    previous_page: "Föregående",
    next_page: "Nästa",
    print: "Skriv ut eller spara som PDF",
    smaller_text: "Mindre text",
    larger_text: "Större text",
    page: "Sida {}",
    printed_page: "tryckt sida {}",
    from_source: "Återskapad från {} ({} sidor).",
    from_photos: "Återskapad från foton av den tryckta boken ({} foton).",
    original_page: "Originalsidan (foto)",
    original_picture: "Originalbilden (foto)",
    review_reader: "Jämför med originalsidorna",
    to_check: "Att kontrollera mot originalet",
    draft_notice: "Utkast: ännu inte kontrollerad sida för sida mot den tryckta boken.",
    private_notice: "Skyddat innehåll: bara för dem som får använda det. Dela det inte.",
    blank_page: "Sidan är tom i boken.",
    not_rebuilt: "Den här sidan är inte återskapad än. Titta i den tryckta boken.",
    added_by_yaroo: "Tillagt av Yaroo",
    practise_with: "Öva med lektionen:",
    back_to_book: "← Tillbaka till boken",
    no_results: "Inget hittades.",
    found_on: "Hittades på {} sida/sidor.",
    stop: "Stopp",
    over: "delat med",
    minus: "minus",
    negative: "minus",
    please_answer: "Svara först.",
    page_footer: "Gjord med Yaroo · fungerar utan internet · inget du skriver lämnar sidan",
    edition: "Version {} · fingeravtryck {}",
    fingerprint: "Fingeravtryck {}",
    back_to_library: "← Bibliotek",
    language_name: "Svenska",
    choose_language: "Välj språk",
    all_languages: "← Alla språk",
    books: "Böcker",
    level: "Nivå {}",
    version: "Version {}",
    one_book: "{} bok",
    many_books: "{} böcker",
    one_unit: "{} lektion",
    many_units: "{} lektioner",
    site_footer: "Gjord med Yaroo · fungerar utan internet",
    math: "Matematik",
    science: "Naturvetenskap",
    physics: "Fysik",
    chemistry: "Kemi",
    biology: "Biologi",
    law: "Juridik",
    university: "Universitet",
};

/// Arabic (Modern Standard Arabic).
pub const AR: Phrases = Phrases {
    language: "ar",
    goal: "الهدف",
    you_will_show: "ستُظهر أنك:",
    skip_word: "تخطي",
    skip_tip: "(اكتب `تخطي` لتخطي سؤال.)",
    speak_tip: "(للإجابة بصوتك، اضغط Enter دون أن تكتب.)",
    assessment_intro: "هذه الإجابات تحدد تقدمك. لا توجد تلميحات هنا، خذ وقتك.",
    press_enter: "[اضغط Enter للمتابعة] ",
    problem: "المسألة",
    figure: "صورة",
    answer: "الجواب",
    question: "س",
    skipped: "تم التخطي.",
    the_answer_is: "الجواب هو:",
    correct: "صحيح!",
    compare: "شكراً. قارن إجابتك بهذا:",
    not_quite: "ليس تماماً.",
    hint: "تلميح",
    try_again: "حاول مرة أخرى.",
    not_this_time: "ليس هذه المرة.",
    saved_for_review: "حُفظت. يستطيع المعلم قراءة هذه الإجابة ومراجعتها.",
    unreadable: "لم أستطع قراءة ذلك.",
    watch_out: "انتبه:",
    remember: "تذكّر:",

    and: " و",
    in_simplest_form: "(في أبسط صورة)",
    or_equivalent: "(أو كسر مكافئ له)",
    good_answer: "إجابة جيدة:",
    choose_many: "اكتب أرقام كل الخيارات الصحيحة، مثلاً 1,3",
    choose_one: "اكتب رقم اختيارك",
    type_number: "اكتب عدداً",
    type_short: "اكتب إجابة قصيرة",
    type_fraction: "اكتب كسراً مثل 3/4",
    write_own: "اكتب إجابتك بكلماتك",

    additive: "يبدو أن العدد نفسه أُضيف إلى البسط والمقام. الكسور المتكافئة تأتي من ضرب البسط والمقام (أو قسمتهما) في العدد نفسه.",
    one_part_only: "يبدو أن جزءاً واحداً فقط من الكسر تغيّر. لتبقى القيمة نفسها، غيّر البسط والمقام معاً.",
    different_factors: "يبدو أن البسط والمقام ضُربا في عددين مختلفين. استخدم العدد نفسه لكليهما.",
    incomplete_simplification: "القيمة صحيحة، لكن يمكن تبسيط الكسر أكثر. اقسم البسط والمقام على القاسم المشترك الأكبر لهما.",
    inverted: "يبدو أن البسط والمقام تبادلا مكانيهما.",

    introduction: "مقدمة",
    explanation: "شرح",
    example: "مثال",
    practice: "تدريب",
    assessment: "تحقق من فهمك",
    summary: "خلاصة",

    not_started: "لم يبدأ بعد",
    learning: "قيد التعلّم",
    needs_practice: "يحتاج إلى تدريب",
    understood: "مفهوم",
    review_later: "للمراجعة لاحقاً",

    hello: "مرحباً {}!",
    builds_on: "ملاحظة: هذا الدرس مبني على {}، وهو غير معلَّم كمفهوم بعد.",
    state_now: "حالتك في هذا الدرس الآن: {}.",
    next: "الاقتراح التالي: {} ({}).",
    why_marked: "لأنه معلَّم «{}»",
    why_started: "لأنك بدأته ولم تُظهر الفهم بعد",
    why_start: "لأنه مكان جيد للبدء",
    why_ready: "لأنك تفهم كل ما يُبنى عليه",

    listening: "أستمع… تكلّم الآن.",
    could_not_listen: "لم أستطع الاستماع:",
    type_instead: "من فضلك اكتب إجابتك بدلاً من ذلك.",
    heard_nothing: "لم أسمع شيئاً. اضغط Enter للمحاولة مرة أخرى، أو اكتب.",
    heard: "سمعت:",
    use_or_type: "اضغط Enter لاستخدام هذا، أو اكتب إجابتك > ",

    tutor: "المرشد",
    you: "أنت",
    tutor_today: "مرحباً {}! مرشدك اليوم هو {}.",
    tutor_can_be_wrong: "المرشد برنامج حاسوبي وقد يخطئ. لا تشارك معلوماتك الشخصية.",
    tutor_done: "اكتب {} عندما تنتهي. تُحفظ المحادثة على هذا الحاسوب لمعلمك.",
    tutor_speak: "للتكلم بدلاً من الكتابة، اضغط Enter على سطر فارغ.",
    sent_to: "تُرسل رسائلك إلى {}.",
    tutor_no_answer: "لم يُجب المرشد:",
    type_again: "اكتب رسالتك مرة أخرى، أو {} للإنهاء.",
    writing_note: "شكراً! المرشد يكتب ملاحظة لمعلمك…",
    nothing_said: "لم يُكتب شيء، لذلك لم يُحفظ شيء.",
    note_saved: "حُفظت ملاحظة لمعلمك. لم يتغير تقدمك: لتسجيل ما فهمته، شغّل {}.",

    check: "تحقّق",
    read_aloud: "اقرأ بصوت عالٍ",
    learn_with_ai: "تعلّم مع الذكاء الاصطناعي",
    ai_intro: "انسخ هذا الدرس والصقه في محادثة ذكاء اصطناعي (ChatGPT أو Claude أو Gemini أو غيرها). يشرح الذكاء الاصطناعي هذا الدرس فقط، خطوة خطوة، ويخبرك بصدق في النهاية بما فهمته.",
    copy_lesson: "انسخ الدرس",
    copied: "تم النسخ! افتح محادثة ذكاء اصطناعي، ثم الصق وأرسل.",
    copy_by_hand: "حدّد كل النص في الأسفل وانسخه.",
    ai_privacy: "هذه الصفحة لا ترسل شيئاً بنفسها. لا تكتب اسمك الكامل في المحادثة.",
    contents: "المحتويات",
    search: "بحث",
    previous_page: "السابقة",
    next_page: "التالية",
    print: "اطبع أو احفظ بصيغة PDF",
    smaller_text: "نص أصغر",
    larger_text: "نص أكبر",
    page: "الصفحة {}",
    printed_page: "الصفحة المطبوعة {}",
    from_source: "أعيد بناؤه من {} ({} صفحة).",
    from_photos: "أعيد بناؤه من صور الكتاب المطبوع ({} صورة).",
    original_page: "الصفحة الأصلية (صورة)",
    original_picture: "الصورة الأصلية للشكل",
    review_reader: "قارن بالصفحات الأصلية",
    to_check: "للتحقق مقابل الأصل",
    draft_notice: "مسودة: لم تُراجَع بعد صفحةً صفحة مقابل الكتاب المطبوع.",
    private_notice: "محتوى محمي: فقط لمن يحق لهم استخدامه. لا تشاركه.",
    blank_page: "هذه الصفحة فارغة في الكتاب.",
    not_rebuilt: "لم يُعَد بناء هذه الصفحة بعد. انظر إليها في الكتاب المطبوع.",
    added_by_yaroo: "أضافه ياروو",
    practise_with: "تدرّب مع الدرس:",
    back_to_book: "→ العودة إلى الكتاب",
    no_results: "لم يُعثر على شيء.",
    found_on: "وُجد في {} صفحة.",
    stop: "إيقاف",
    over: "على",
    minus: "ناقص",
    negative: "سالب",
    please_answer: "من فضلك أجب أولاً.",
    page_footer: "صُنع باستخدام Yaroo · يعمل دون إنترنت · لا يغادر ما تكتبه هذه الصفحة",
    edition: "الإصدار {} · البصمة {}",
    fingerprint: "البصمة {}",
    back_to_library: "→ المكتبة",
    language_name: "العربية",
    choose_language: "اختر اللغة",
    all_languages: "→ كل اللغات",
    books: "الكتب",
    level: "المستوى {}",
    version: "الإصدار {}",
    one_book: "الكتب: {}",
    many_books: "الكتب: {}",
    one_unit: "الدروس: {}",
    many_units: "الدروس: {}",
    site_footer: "صُنع باستخدام Yaroo · يعمل دون إنترنت",
    math: "الرياضيات",
    science: "العلوم",
    physics: "الفيزياء",
    chemistry: "الكيمياء",
    biology: "الأحياء",
    law: "القانون",
    university: "جامعي",
};

/// Every table, English first.
pub const ALL: [&Phrases; 3] = [&EN, &SV, &AR];

impl Phrases {
    /// The table for a language tag such as `sv`, `ar` or `ar-SA`. Only the
    /// first part of the tag counts. Unknown languages get English.
    pub fn for_language(tag: &str) -> &'static Phrases {
        let primary = tag.split(['-', '_']).next().unwrap_or("").to_lowercase();
        ALL.into_iter()
            .find(|p| p.language == primary)
            .unwrap_or(&EN)
    }

    /// Whether this language has its own table (and is not English by
    /// fallback).
    pub fn has_language(tag: &str) -> bool {
        let primary = tag.split(['-', '_']).next().unwrap_or("").to_lowercase();
        ALL.iter().any(|p| p.language == primary)
    }

    /// The name of a part of a lesson.
    pub fn stage(&self, kind: StageKind) -> &'static str {
        match kind {
            StageKind::Intro => self.introduction,
            StageKind::Explanation => self.explanation,
            StageKind::Example => self.example,
            StageKind::Practice => self.practice,
            StageKind::Assessment => self.assessment,
            StageKind::Summary => self.summary,
        }
    }

    /// The name of a state.
    pub fn state(&self, state: State) -> &'static str {
        match state {
            State::NotStarted => self.not_started,
            State::Learning => self.learning,
            State::NeedsPractice => self.needs_practice,
            State::Understood => self.understood,
            State::ReviewLater => self.review_later,
        }
    }

    /// The name of a subject. Subjects without a name here are shown as
    /// written, with a capital first letter.
    pub fn subject(&self, subject: &str) -> String {
        match subject.to_lowercase().as_str() {
            "math" | "maths" | "mathematics" => self.math.to_owned(),
            "science" => self.science.to_owned(),
            "physics" => self.physics.to_owned(),
            "chemistry" => self.chemistry.to_owned(),
            "biology" => self.biology.to_owned(),
            "law" => self.law.to_owned(),
            _ => {
                let mut chars = subject.chars();
                match chars.next() {
                    Some(first) => first.to_uppercase().chain(chars).collect(),
                    None => String::new(),
                }
            }
        }
    }

    /// The name of a level: `university`, or a grade span such as `4-6`,
    /// shown as written.
    pub fn level(&self, level: &str) -> String {
        match level.to_lowercase().as_str() {
            "university" => self.university.to_owned(),
            _ => level.to_owned(),
        }
    }

    /// "1 unit", "3 units".
    pub fn units(&self, n: usize) -> String {
        fill(
            if n == 1 {
                self.one_unit
            } else {
                self.many_units
            },
            &[&n],
        )
    }

    /// "1 book", "3 books".
    pub fn books_count(&self, n: usize) -> String {
        fill(
            if n == 1 {
                self.one_book
            } else {
                self.many_books
            },
            &[&n],
        )
    }

    /// Whether the learner asked to skip: the word of this language, or
    /// `skip`, which always works.
    pub fn is_skip(&self, answer: &str) -> bool {
        let answer = answer.trim();
        answer.eq_ignore_ascii_case("skip") || answer.to_lowercase() == self.skip_word
    }
}

/// Puts the values into a phrase, one for each `{}`, in order.
pub fn fill(phrase: &str, values: &[&dyn Display]) -> String {
    let mut out = String::with_capacity(phrase.len() + 16);
    let mut values = values.iter();
    let mut rest = phrase;
    while let Some(at) = rest.find("{}") {
        out.push_str(&rest[..at]);
        if let Some(value) = values.next() {
            out.push_str(&value.to_string());
        }
        rest = &rest[at + 2..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_language_or_english() {
        assert_eq!(Phrases::for_language("sv").language, "sv");
        assert_eq!(Phrases::for_language("ar-SA").language, "ar");
        assert_eq!(Phrases::for_language("AR").language, "ar");
        assert_eq!(Phrases::for_language("fi").language, "en");
        assert_eq!(Phrases::for_language("").language, "en");
        assert!(Phrases::has_language("sv-FI"));
        assert!(!Phrases::has_language("fi"));
    }

    #[test]
    fn fills_values_in_order() {
        assert_eq!(fill("Hello {}!", &[&"Sara"]), "Hello Sara!");
        assert_eq!(fill("{} and {}", &[&1, &2]), "1 and 2");
        assert_eq!(fill("no values", &[]), "no values");
        assert_eq!(fill("{} {}", &[&"one"]), "one ");
    }

    #[test]
    fn every_phrase_has_its_values() {
        // A phrase must keep the same number of `{}` in every language.
        for p in ALL {
            for (name, phrase, wanted) in [
                ("hello", p.hello, 1),
                ("builds_on", p.builds_on, 1),
                ("state_now", p.state_now, 1),
                ("next", p.next, 2),
                ("why_marked", p.why_marked, 1),
                ("tutor_today", p.tutor_today, 2),
                ("tutor_done", p.tutor_done, 1),
                ("sent_to", p.sent_to, 1),
                ("type_again", p.type_again, 1),
                ("note_saved", p.note_saved, 1),
                ("edition", p.edition, 2),
                ("fingerprint", p.fingerprint, 1),
                ("level", p.level, 1),
                ("version", p.version, 1),
                ("one_book", p.one_book, 1),
                ("many_books", p.many_books, 1),
                ("one_unit", p.one_unit, 1),
                ("many_units", p.many_units, 1),
            ] {
                assert_eq!(
                    phrase.matches("{}").count(),
                    wanted,
                    "{} `{name}`",
                    p.language
                );
            }
            assert!(p.skip_tip.contains(p.skip_word), "{}", p.language);
        }
    }

    #[test]
    fn skip_works_in_every_language() {
        assert!(SV.is_skip("Hoppa"));
        assert!(SV.is_skip("skip"));
        assert!(AR.is_skip(" تخطي "));
        assert!(!EN.is_skip("hoppa"));
    }

    #[test]
    fn names_subjects_and_counts() {
        assert_eq!(AR.subject("math"), "الرياضيات");
        assert_eq!(SV.subject("history"), "History");
        assert_eq!(EN.units(1), "1 unit");
        assert_eq!(SV.units(3), "3 lektioner");
        assert_eq!(EN.books_count(2), "2 books");
    }
}
