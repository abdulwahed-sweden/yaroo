# User guide

This guide shows every Yaroo command with an example. You do not need to know
programming.

## 1. Install

1. Install Rust from [rustup.rs](https://rustup.rs) (one command on Linux and
   macOS; an installer on Windows).
2. Download Yaroo and install it:

```bash
git clone https://github.com/abdulwahed-sweden/yaroo.git
cd yaroo
cargo install --path .
```

3. Check that it works:

```bash
yaroo --version
```

## 2. Where Yaroo keeps things

| Folder | What is inside | Change with |
| :-- | :-- | :-- |
| `units/` | The lessons (one JSON file each) | `--units <folder>` or `YAROO_UNITS` |
| `yaroo-data/` | Learners, progress and recorded sessions | `--data <folder>` or `YAROO_DATA` |

Both are relative to the folder you run Yaroo in. All files are plain text you
can open, copy and back up.

## 3. For learners

**See the lessons:**

```bash
yaroo units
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

With more than one learner, add `--learner <id>` to `learn`, `next` and
`progress`.

**See a lesson with the answers:**

```bash
yaroo show science.electricity.circuit
```

**Check progress and open answers:**

```bash
yaroo progress --learner sara
```

Open (written) answers do not change the state automatically. They are saved in
`yaroo-data/sessions/<learner>/` for you to read.

**Set a state yourself**, for example after a conversation or a test in class.
Your decision wins until the learner's next session:

```bash
yaroo progress set math.fractions.equivalent understood --learner sara --note "Explained it clearly at the board"
```

States: `not_started`, `learning`, `needs_practice`, `understood`,
`review_later`.

## 5. Learning without a computer

**Offline page.** Make one HTML file and send it by message, e-mail or USB. It
opens in any browser, also on a phone, with no internet. It checks answers but
records nothing:

```bash
yaroo export math.fractions.equivalent
```

**With an AI assistant.** Make a lesson pack and paste it into any AI chat.
The assistant teaches the lesson and ends with a short report for you:

```bash
yaroo pack math.fractions.equivalent -o lesson.md
```

The report is a suggestion. If you agree with it, record it with
`yaroo progress set`.

## 6. How the next lesson is chosen

1. First, a lesson marked `needs_practice` or `review_later`.
2. Then, a lesson the learner is still `learning`.
3. Then, a new lesson whose prerequisites are all `understood`.

## 7. How the state is decided after a lesson

| Assessment answers (open answers not counted) | New state |
| :-- | :-- |
| All correct | `understood` |
| At least half correct | `needs_practice` |
| Fewer than half correct, or only open answers | `learning` |

## 8. Common messages

| Message | What to do |
| :-- | :-- |
| `the library folder units does not exist` | Run Yaroo inside the folder that contains `units/`, or use `--units` |
| `there are several learners` | Add `--learner <id>` |
| `no unit with id ...` | Run `yaroo units` and copy the id |
| `cannot make an id from ...` | Add `--id` with Latin letters, for example `--id sara` |
