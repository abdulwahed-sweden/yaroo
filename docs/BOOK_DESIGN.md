# Book design

How every rebuilt book looks. Yaroo works like the design department of a
printing house that publishes the same book again: the reader should see a
**book**, the same pages, exercises and page numbers as the printed one,
only easier to read. These rules hold for every textbook Yaroo rebuilds;
they are carried out by `src/aibook/reader.css` and `src/aibook.rs`, and the
light reader, the review reader and the PDF all follow them.

## The rules

1. **It is a book, not a web page.** White pages on a quiet background, one
   page of the book is one sheet. No dashed frames, no technical labels, no
   tool text inside the page.
2. **One very legible typeface, dark and clear.** Lexend (SIL Open Font
   License, in `src/aibook/fonts/`), made for reading fluency, with plain
   digits (no slashed zero) and a capital I that cannot be read as l. Text
   is set at weight 500 in near-black (#111), bold at 700. It is embedded in
   the reader, so every computer and the PDF show the same letters. Books in
   Arabic script also embed Noto Naskh Arabic (OFL) at the same weights, set
   8% larger with more room between lines (12.5 pt in print), as Naskh needs.
3. **Comfortable size.** Screen text 19 px (18 px on phones), line height
   1.6; printed text 11 pt. A printed page may shrink by at most 15% to stay
   on one sheet; a page that is still too long goes on to a second sheet
   rather than becoming small.
4. **Chapter colours, as printed books have them.** Each chapter in the
   book's outline (a title that starts with its number, or with the word for
   chapter, such as "الفصل") gets a colour (amber, orange, purple, blue, green,
   rose, then again). The colour marks the chapter title line, the exercise
   numbers, the sub-headings, the list markers, the box of choices and the
   page number. All colours are dark enough to read on white.
5. **The book's page number sits at the foot of the page**, bold, as in
   print. A page without a printed number shows none.
6. **Exercises read like the book.** The number in bold chapter colour, the
   task in plain text, the parts a), b), c) in a grid (a long part takes two
   cells so it stays on one line), choices in a tinted rounded box, maths
   set with real fractions, powers and roots.
7. **Pictures without frames.** Redrawn drawings (SVG) sit beside their
   task's words, as in the book; cut-outs that must stay as they were (a
   number line to read, angles to measure, a length to measure) keep their
   full width. A photo that was left out shows one short line saying what
   it was.
8. **Contents pages look like contents pages:** chapter lines in bold
   chapter colour, dotted leaders, page numbers to the right, in the book's
   own columns.
9. **What Yaroo adds is plainly apart:** a framed box headed "Added by
   Yaroo", in its own colour, never mixed into the book's text.
10. **Checking is for the review reader only.** The source page number
    ("Page 5 · printed page 35"), the places still to check, the words that
    describe each picture and the original photos are shown in
    `review.html`, never in the light reader or the PDF. The descriptions
    stay in the light reader for screen readers (as `alt` text).

## What the design never changes

The design decides how the book looks, never what it says. Words, spelling
(also the book's own mistakes and inconsistencies), numbers, exercise
numbers, page numbers and the order of things come from the book; see
`TEXTBOOK_FORMAT.md`.
