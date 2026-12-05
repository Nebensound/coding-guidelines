<!-- Generated from pages-src/natural-language-and-naming.md. Do not edit. -->

# Natural language and naming

Which [natural language](items/D0012.md) we write code, technical text and
[user-facing text](items/D0011.md) in, how we write, and how we name things.

## The natural language of code and technical text

Code, the text around it, the text it writes and reads, and its history are
for the people who build and operate a product. We write all of them in
English, so that everybody can read them.

### R0001 (english-names-in-code)

We write identifiers in code and the names of source files, API fields, database fields, environment variables, routes and CSS classes in English.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)

#### Explanation

A name that is not in English yet stays until its code is touched anyway.
Until then, a comment beside it says in English what it means, so that
everybody can work with it. Adding that comment changes nothing the code
does.

#### Rationale

Code is read by people and tools that do not share a second
[natural language](items/D0012.md), so a name that is not in English is lost on some of
its readers. Names in one [natural language](items/D0012.md) can be searched, compared
and shared across repositories.

#### Examples

- `delivery_date` follows the rule.
- `liefertermin`, the German name for the same field, breaks it.

Until its code is touched anyway, the German name keeps an English comment
beside it:

```rust
let liefertermin = order.due_date(); // delivery date
```

### R0002 (english-comments-and-documentation)

We write comments and documentation in English.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `required`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)

#### Explanation

This covers comments in code, documentation comments and the documentation of
the repository.

The rule binds what exists. A repository that takes up the guidelines
translates its comments and its documentation, and nothing the code does
changes by that.

#### Rationale

Text in two [natural languages](items/D0012.md) cannot be searched or read in one pass.
The next reader may not speak the second one at all.

### R0023 (english-technical-output)

We write logs, technical error messages, schemas and configuration in English.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)

#### Explanation

This is text that a program writes or reads for the people who build or
operate the product. [User-facing text](items/D0011.md) is not meant; [R0003 (natural-language-of-the-users)](items/R0003.md) covers
it.

We bring an existing text of this kind in line when we touch its code anyway,
because a changed log line or message can break whatever reads it.

#### Rationale

An operator who searches the logs, and a tool that reads them, find only what
is written in one [natural language](items/D0012.md). A log line in German slips past
both.

### R0022 (english-commits-and-issues)

We write commit messages, pull requests and issues in English.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)

#### Explanation

This covers the title and the text of a commit, a pull request and an issue,
and the comments on them. What was written before the rule stays as it is:
history that others already rely on does not change ([P0009 (whole-and-visible-change)](items/P0009.md)).

#### Rationale

The history of a repository is read by the same people as its code. A search
through it finds only what is written in one [natural language](items/D0012.md).

## The natural language of user-facing text

[User-facing text](items/D0011.md) is for the people who use the product, so we choose
its [natural language](items/D0012.md) for them. We write down who they are and what we
chose, and we keep the text where we can translate it.

### R0003 (natural-language-of-the-users)

We write [user-facing text](items/D0011.md) in whichever [natural languages](items/D0012.md) make it easy to understand for as many of its users as possible.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)

#### Explanation

The [natural language](items/D0012.md) follows the people who use the product, not
whether the repository is public or internal. Usually that is one, sometimes
several. Two cases are common. A product used inside our company is written
in German, the one [natural language](items/D0012.md) everybody there shares. A product
used anywhere in the world is normally written in English, or in several
[natural languages](items/D0012.md).

We can add a translation at any time.

#### Rationale

Text that its users do not understand easily is not usable, however correct
the product is. Users who cannot read it easily make mistakes or give up.

### R0004 (users-stated)

We state in a product's documentation who its users are.

- `level`: `required`
- `status`: `active`
- `addressee`: `repository`
- `repositories`: `own`
- `applies-when`: The repository's product shows [user-facing text](items/D0011.md).
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0015 (documentation-is-the-specification)](items/P0015.md), [P0008 (explicit-and-defaults)](items/P0008.md)

#### Explanation

The documentation is the specification ([P0015 (documentation-is-the-specification)](items/P0015.md)). So we write down there who
the users are before we write the first [user-facing text](items/D0011.md), because
the [natural language](items/D0012.md) follows from them ([R0003 (natural-language-of-the-users)](items/R0003.md)).

#### Rationale

Without it, nobody can tell whether we chose the [natural language](items/D0012.md) for
the right people. Review has nothing to check the choice against.

### R0005 (natural-languages-stated)

We state in a product's documentation which [natural languages](items/D0012.md) its [user-facing text](items/D0011.md) is written in.

- `level`: `required`
- `status`: `active`
- `addressee`: `repository`
- `repositories`: `own`
- `applies-when`: The repository's product shows [user-facing text](items/D0011.md).
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0015 (documentation-is-the-specification)](items/P0015.md), [P0008 (explicit-and-defaults)](items/P0008.md)

#### Explanation

This is the decision of [R0003 (natural-language-of-the-users)](items/R0003.md), written down where [R0004 (users-stated)](items/R0004.md) names the users.

#### Rationale

Without it, every contributor guesses the [natural language](items/D0012.md) anew, and
the product ends up in two. A reviewer has nothing to hold a new text against.

### R0006 (localization-layer)

We keep [user-facing text](items/D0011.md) in a localization layer, not in the code.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `applies-when`: The product's [user-facing text](items/D0011.md) is in more than one
  [natural language](items/D0012.md), or is expected to be.
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md), [P0002 (think-far-build-little)](items/P0002.md)

#### Explanation

Whether a second [natural language](items/D0012.md) is expected is what the
documentation says about the product's users and [natural languages](items/D0012.md)
([R0004 (users-stated)](items/R0004.md), [R0005 (natural-languages-stated)](items/R0005.md)). A product that keeps a single [natural language](items/D0012.md)
for good needs no layer.

#### Rationale

Text scattered through the code cannot be translated, reviewed or kept
consistent without touching the logic. Every translation then means a change
to the program.

## How we write

We write for the people who read a text. Each repository names its readers and
the [grammatical person](items/D0014.md) it writes in, and the other rules follow from
that. Most of them adopt a hint of the booklet
[How to write clearly](https://doi.org/10.2782/54318). Its hints 1, 5, 6, 7
and 10 are not rules here, because two people could not agree whether a text
meets them; we recommend them as further reading.

### R0024 (readers-stated)

We state in a repository's contribution rules who its documentation is written for.

- `level`: `required`
- `status`: `active`
- `addressee`: `repository`
- `repositories`: `own`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md), [P0008 (explicit-and-defaults)](items/P0008.md)
- `standards`: [How to write clearly](https://doi.org/10.2782/54318), Hint 2\: Focus on the reader — be direct and interesting, version 2012 edition, ISBN 978-92-79-23855-0

#### Explanation

The contribution rules are the file that tells a contributor how to work in
the repository, such as `CONTRIBUTING.md` or `AGENTS.md`. There we name the
readers and what they already know, for instance "people who plan pipe
systems every day" or "developers who call the library". The other rules on
how we write follow from it: which terms need an explanation ([R0031 (technical-term-explained)](items/R0031.md)) and
which abbreviations need writing out ([R0030 (abbreviation-written-out)](items/R0030.md)).

We trust the booklet "How to write clearly": the European Commission's
Directorate-General for Translation wrote it for the daily work of its own
staff, who use it in each of the Union's official
[natural languages](items/D0012.md), and it says what we would otherwise write
ourselves.

#### Rationale

A writer who does not know the readers explains too much or too little.
Readers who know the field wade through what they know, and the others get
lost.

### R0025 (grammatical-person-stated)

We state in a repository's contribution rules the [grammatical person](items/D0014.md) its documentation is written in.

- `level`: `required`
- `status`: `active`
- `addressee`: `repository`
- `repositories`: `own`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md), [P0008 (explicit-and-defaults)](items/P0008.md)

#### Explanation

The repository chooses; the guidelines do not. These guidelines speak as
"we", a manual may address its reader as "you", and a specification may name
neither.

#### Rationale

A text that switches between [grammatical persons](items/D0014.md) reads as if several
people wrote it who did not agree. Without a stated choice, every contributor
picks one of their own.

### R0026 (grammatical-person-kept)

We write a repository's documentation in the [grammatical person](items/D0014.md) the repository states.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `except`: A quotation, and text that a tool generates.
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)

#### Explanation

This covers the documentation of the repository: its README, its other
documents and the documentation comments in its code. The exceptions follow
from what they are: a quotation keeps its words, and nobody writes what a tool
generates.

#### Rationale

A sentence in another [grammatical person](items/D0014.md) breaks the voice of the
text. The reader stops to work out who speaks and whom the sentence means.

#### Examples

In a repository that writes as "we":

- "We run the check before every push." follows the rule.
- "You run the check before every push." breaks it.

### R0027 (summary-first)

We start a document with a summary of what it says.

- `level`: `recommended`
- `status`: `active`
- `addressee`: `change`
- `except`: [User-facing text](items/D0011.md), whose writing follows its users ([R0003 (natural-language-of-the-users)](items/R0003.md)).
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)
- `standards`: [How to write clearly](https://doi.org/10.2782/54318), Hint 3\: Get your document into shape, version 2012 edition, ISBN 978-92-79-23855-0

#### Explanation

The first paragraph after the title says what the document is about and what
the reader gets from it. A reader who stops there has the main point. A
document of a few lines is its own summary.

We trust the booklet "How to write clearly": the European Commission's
Directorate-General for Translation wrote it for the daily work of its own
staff, who use it in each of the Union's official
[natural languages](items/D0012.md), and it says what we would otherwise write
ourselves.

#### Rationale

The beginning is the part most readers read, and for many the only one. A
main point that comes last reaches few of them.

### R0028 (average-sentence-length)

We keep the sentences of a document at 20 words or fewer on average.

- `level`: `recommended`
- `status`: `active`
- `addressee`: `change`
- `except`: [User-facing text](items/D0011.md), whose writing follows its users ([R0003 (natural-language-of-the-users)](items/R0003.md)).
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)
- `standards`: [How to write clearly](https://doi.org/10.2782/54318), Hint 4\: KISS\: Keep It Short and Simple, version 2012 edition, ISBN 978-92-79-23855-0

#### Explanation

The figure is a guide, not a limit for every sentence: long and short
sentences alternate. We count the sentences of running text, not code, tables
or lists of names. The figure comes from the booklet and is the same in its
English and its German edition.

We trust the booklet "How to write clearly": the European Commission's
Directorate-General for Translation wrote it for the daily work of its own
staff, who use it in each of the Union's official
[natural languages](items/D0012.md), and it says what we would otherwise write
ourselves.

#### Rationale

A reader has to hold a sentence in mind until it ends. A reader in a second
[natural language](items/D0012.md) runs out of room sooner.

### R0029 (active-voice)

We write in the active voice.

- `level`: `recommended`
- `status`: `active`
- `addressee`: `change`
- `except`: [User-facing text](items/D0011.md), whose writing follows its users ([R0003 (natural-language-of-the-users)](items/R0003.md)).
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)
- `standards`: [How to write clearly](https://doi.org/10.2782/54318), Hint 8\: Prefer active verbs to passive — and name the agent, version 2012 edition, ISBN 978-92-79-23855-0

#### Explanation

The active voice names who acts. The passive is fine where it is obvious who
acts, or where nobody knows, as the booklet says.

We trust the booklet "How to write clearly": the European Commission's
Directorate-General for Translation wrote it for the daily work of its own
staff, who use it in each of the Union's official
[natural languages](items/D0012.md), and it says what we would otherwise write
ourselves.

#### Rationale

A sentence in the passive often leaves out who acts, and the reader has to
guess who does what. In an instruction, that guess decides whether anybody
does it.

#### Examples

- "The check reads the file." follows the rule.
- "The file is read." breaks it: it does not say what reads the file.

### R0030 (abbreviation-written-out)

We write out an abbreviation where a document first uses it, with the abbreviation in brackets after it.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `except`: An abbreviation that the readers the repository names know, such as HTTP for
  developers. [User-facing text](items/D0011.md), whose writing follows its users
  ([R0003 (natural-language-of-the-users)](items/R0003.md)).
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)
- `standards`: [How to write clearly](https://doi.org/10.2782/54318), Hint 9\: Beware of false friends, jargon and abbreviations, section "Take care with abbreviations", version 2012 edition, ISBN 978-92-79-23855-0

#### Explanation

The long form comes first, then the abbreviation in brackets, then the
abbreviation alone. The exception follows from [R0024 (readers-stated)](items/R0024.md): what the named
readers know needs no writing out, and writing it out would slow them down.
An abbreviation that a document uses only once or twice is better left out.

We trust the booklet "How to write clearly": the European Commission's
Directorate-General for Translation wrote it for the daily work of its own
staff, who use it in each of the Union's official
[natural languages](items/D0012.md), and it says what we would otherwise write
ourselves.

#### Rationale

An abbreviation that the reader does not know stops the reading. The reader
has to look it up or guess, and may guess wrong.

#### Examples

- "Trusted Publishing (TP)" at its first use, and "TP" after that, follow the
  rule.
- HTTP in a text for developers needs no long form.

### R0031 (technical-term-explained)

We explain a technical term where a document first uses it, or link its explanation.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `applies-when`: The readers the repository names are not from the field the term belongs to.
- `except`: [User-facing text](items/D0011.md), whose writing follows its users ([R0003 (natural-language-of-the-users)](items/R0003.md)).
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)
- `standards`: [How to write clearly](https://doi.org/10.2782/54318), Hint 9\: Beware of false friends, jargon and abbreviations, section "Avoid or explain jargon", version 2012 edition, ISBN 978-92-79-23855-0

#### Explanation

The condition follows from [R0024 (readers-stated)](items/R0024.md). A text for people of the field uses its
terms as they are; that is not jargon. A text for other readers explains a
term at its first use or links its entry in the glossary ([R0009 (term-before-use)](items/R0009.md)).

We trust the booklet "How to write clearly": the European Commission's
Directorate-General for Translation wrote it for the daily work of its own
staff, who use it in each of the Union's official
[natural languages](items/D0012.md), and it says what we would otherwise write
ourselves.

#### Rationale

A reader who does not know a term stops reading or guesses. Either way, the
text has failed that reader.

### R0032 (no-idioms)

We use no idioms, slang or culture-specific references.

- `level`: `recommended`
- `status`: `active`
- `addressee`: `change`
- `applies-when`: The text is in English.
- `except`: [User-facing text](items/D0011.md), whose writing follows its users ([R0003 (natural-language-of-the-users)](items/R0003.md)).
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)

#### Explanation

English is read by many people whose first [natural language](items/D0012.md) is
another one. An idiom, a joke or a reference to one country's culture is what
they understand last. False friends need the same care: words that look like
a word of the reader's own [natural language](items/D0012.md) and mean something else,
such as "eventually" and the German "eventuell". Hint 9 of the booklet
[How to write clearly](https://doi.org/10.2782/54318) lists some of them. For
further reading, see Google's page
[Write for a global audience](https://developers.google.com/style/translation).

#### Rationale

A reader who does not know an idiom reads it word for word and gets it wrong.
A translation tool makes the same mistake.

#### Examples

- "Out of the box" and "a ballpark figure" break the rule.
- "Without any setup" and "a rough estimate" say the same and follow it.

## What a name says

A name tells the next reader what a thing means. We take it from the
[problem domain](items/D0001.md), keep one name for one thing, and write it so that
nobody has to guess.

### R0011 (names-say-meaning)

We give a thing a name that says what it means in the [problem domain](items/D0001.md).

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)

#### Explanation

A name says what the thing is for the problem we solve, not how we store or
compute it.

#### Rationale

A name like `data` makes every reader work out its meaning from the code
around it. Each reader does that work again, and some get it wrong.

#### Examples

Names that carry meaning, against names that do not:

- `overdue_invoices` instead of `data`.
- `unpaid_total` instead of `tmp2`.
- `send_reminder()` instead of `process()`.

### R0007 (one-name-per-term)

We use exactly one name for each term of the [problem domain](items/D0001.md).

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md), [P0004 (once)](items/P0004.md)

#### Explanation

The name is the same in code, data, interfaces and documentation.

#### Rationale

A second name makes readers look for a difference that does not exist. A
search for one of the names finds only half of the places.

#### Examples

`customer` in the code and `client` in the API for the same thing break the
rule. We pick one of them, say `customer`, and use it everywhere.

### R0008 (one-term-per-name)

We use a name for only one term of the [problem domain](items/D0001.md).

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)

#### Explanation

This is the other direction of [R0007 (one-name-per-term)](items/R0007.md). When one name has come to stand for
two things, one of them gets a name of its own.

#### Rationale

One name for two things hides a difference that does exist. A reader who
knows one of the meanings reads the other one wrong.

#### Examples

`account` for both a login and a customer's balance breaks the rule. We call
the login `login` and keep `account` for the balance.

### R0009 (term-before-use)

We add a new term of the [problem domain](items/D0001.md) to the glossary or the data model before we use it.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0015 (documentation-is-the-specification)](items/P0015.md), [P0004 (once)](items/P0004.md)

#### Explanation

A repository keeps its terms in one place: a glossary in its documentation, or
the data model itself. The entry comes in the same change as the first use at
the latest.

#### Rationale

A term that exists only in code is defined by whoever used it first. The next
person defines it again, and the two meanings drift apart.

### R0010 (one-natural-language-per-name)

We do not mix [natural languages](items/D0012.md) within a name.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)

#### Explanation

This applies to every name, including one that is not in English, such as a
label or the name of a document.

#### Rationale

Only someone who speaks both [natural languages](items/D0012.md) can read a mixed name.
A search in English or in German alone misses it.

#### Examples

`invoiceNummer` mixes English and German. We rename it to `invoiceNumber`.

### R0012 (abbreviations-have-one-meaning)

We use an abbreviation in a name only when it has one meaning.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)

#### Explanation

An abbreviation that everybody in the field reads the same way is fine. One
that reads two ways is not. Whether it is short enough to be worth it is not
what this rule judges.

#### Rationale

An abbreviation with two meanings makes the reader guess. A wrong guess goes
unnoticed until the code does the wrong thing.

#### Examples

- `imap_host` follows the rule: IMAP has one meaning.
- `no` breaks it: it reads as "number" or as "no".
- `res` breaks it: it reads as "result", "response" or "resource".

### R0013 (abbreviations-explained)

We explain every abbreviation that we use in a name in the repository's documentation.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `except`: An abbreviation that the [programming language](items/D0013.md) or the technical field
  defines, such as HTTP, IMAP or URL.
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md), [P0015 (documentation-is-the-specification)](items/P0015.md)

#### Explanation

The glossary of [R0009 (term-before-use)](items/R0009.md) is the place for it. The exception covers what every
reader of the [programming language](items/D0013.md) or the field knows already.

#### Rationale

An abbreviation that nobody wrote down has to be guessed by every new reader.
Two readers may guess two different meanings.

### R0014 (unit-in-the-name)

We put the unit into the name of a value where no type can carry it.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md), [P0006 (strict-and-early)](items/P0006.md)

#### Explanation

The type comes first ([P0006 (strict-and-early)](items/P0006.md)): a value with a unit gets a type that carries
it, such as a duration type. The name carries the unit only where no type
can: in a database field, an API or JSON field, a configuration key or an
environment variable.

#### Rationale

A number without its unit is read in the wrong unit sooner or later. A timeout
of 30 means seconds to one reader and milliseconds to the next.

#### Examples

- `timeout: Duration` in code: the type carries the unit, so the name does
  not.
- `timeout_ms` as a key in a configuration file.
- `weight_kg` as a database field.

### R0015 (unit-as-suffix)

We write the unit in a name as a suffix, using the symbol of the unit.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)

#### Explanation

The unit comes last, in the letter case of the name, with the symbol the unit
usually has (`ms`, `kg`, `km`), so `TIMEOUT_MS` in an environment variable. A
unit without a symbol is written out, as in `size_bytes`.

#### Rationale

A unit in the middle of a name, or written in three ways, is overlooked or
misread. Where it always comes last, the reader finds it at a glance.

#### Examples

`timeout_ms` follows the rule. `ms_timeout` and `timeout_millis` break it.

## The form of a name

How we write a name follows the convention of its
[programming language](items/D0013.md) or format where one exists. Where none does, our
own rules set the form for each kind of name.

### R0016 (convention-of-the-programming-language)

We follow the established naming convention of each [programming language](items/D0013.md) and format.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0010 (adopt-before-inventing)](items/P0010.md)

#### Explanation

Letter case, separators and the form of file names inside a
[programming language](items/D0013.md) or a format follow what its maintainers publish.
The page of each [programming language](items/D0013.md) and format names that document
and the linter that checks it. Where no established convention exists, the
rules [R0017 (environment-variable-names)](items/R0017.md) to [R0021 (file-names)](items/R0021.md) set ours.

#### Rationale

A convention of our own, where one already exists, makes our code look foreign
to everybody who knows the [programming language](items/D0013.md). Its tools expect
the established form too.

### R0017 (environment-variable-names)

We write the names of environment variables in uppercase letters, digits and underscores, and do not start them with a digit.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0010 (adopt-before-inventing)](items/P0010.md), [P0014 (made-for-people)](items/P0014.md)

#### Explanation

This is the form used almost everywhere for the variables of an application.
It is also the set of characters that POSIX gives for the names its own
utilities use. For further reading, see
[The Open Group Base Specifications Issue 8, IEEE Std 1003.1-2024, Base Definitions, section 8.1](https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/V1_chap08.html).

#### Rationale

A name with other characters cannot be set in every shell, and a name in
another case is a different variable. `DATABASE_URL` and `databaseUrl` can
both exist and hold different values.

#### Examples

- `DATABASE_URL` follows the rule.
- `databaseUrl` breaks it.

### R0018 (route-names)

We write the path segments of a route in lowercase kebab-case.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `except`: A route whose path a protocol or a standard that we implement sets.
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md), [P0004 (once)](items/P0004.md)

#### Explanation

A path segment is lowercase words joined by hyphens. A path parameter keeps
the form of the [programming language](items/D0013.md) that reads it.

#### Rationale

A path is case-sensitive, so a second spelling is a second address. An
underscore disappears under the underline of a link.

#### Examples

- `/delivery-notes/{id}` follows the rule.
- `/deliveryNotes` and `/delivery_notes` break it.

### R0019 (field-names)

We write query parameters and API fields in snake_case.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `except`: A name that a protocol, a format or a product that we connect to sets.
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md), [P0004 (once)](items/P0004.md)

#### Explanation

A name is lowercase words joined by underscores. That is the same form as in
Rust and in the database ([R0020 (database-names)](items/R0020.md)), so one name stays the same through every
layer ([R0007 (one-name-per-term)](items/R0007.md)).

#### Rationale

A second form at the interface makes every field a translation, and every
translation is a place for a mistake.

#### Examples

- `delivery_date` follows the rule.
- `deliveryDate` breaks it.

### R0020 (database-names)

We write the names of database tables and columns in lowercase with underscores.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `except`: A database whose schema another product sets.
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md), [P0004 (once)](items/P0004.md)

#### Explanation

A name is lowercase words joined by underscores, without quoting.

#### Rationale

Several databases fold unquoted names to one case. A name in mixed case then
works only in quotes, and it breaks wherever someone forgets them.

#### Examples

- `delivery_note.created_at` follows the rule.
- `"DeliveryNote"."createdAt"` breaks it.

### R0021 (file-names)

We write the names of files and folders in lowercase with hyphens.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `except`: A file or a folder whose name a [programming language](items/D0013.md), a format, a
  tool or a platform sets, such as `README.md`, `Cargo.toml` or a Rust module.
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)

#### Explanation

This applies to the files and folders whose names we are free to choose, such
as documents, scripts, images and configuration of our own. A source file
follows its [programming language](items/D0013.md) ([R0016 (convention-of-the-programming-language)](items/R0016.md)).

#### Rationale

Some file systems tell upper and lower case apart and some do not, so two
names that differ only in case break on one of them. A space has to be quoted
in every command.

#### Examples

- `release-notes.md` follows the rule.
- `Release Notes.md` breaks it.
