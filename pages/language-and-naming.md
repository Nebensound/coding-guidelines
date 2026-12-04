<!-- Generated from pages-src/language-and-naming.md. Do not edit. -->

# Language and naming

Which language we write code, technical text and [user-facing text](items/D0011.md)
in, and how we name things.

## The language of code and technical text

Code and the text around it are for the people who build and operate a
product. We write both in English, so that all of them can read it.

### R0001 (english-names-in-code)

We write identifiers in code and the names of source files, API fields, database fields, environment variables, routes and CSS classes in English.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)

#### Rationale

Code is read by people and tools that do not share a second language, so a
name in another language is lost on some of its readers. Names in one
language can be searched, compared and shared across repositories.

#### Examples

- `delivery_date` follows the rule.
- `liefertermin`, the German name for the same field, breaks it.

### R0002 (english-technical-text)

We write comments, documentation, logs, technical error messages, commit messages, schemas and configuration in English.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `except`: A repository whose documentation is in German keeps its technical text in
  German throughout until it is translated as a whole.
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)

#### Explanation

Technical text is text we write for the people who build or operate the
product. [User-facing text](items/D0011.md) is not technical text; [R0003 (language-of-the-users)](items/R0003.md) covers it.

The exception keeps a repository in one language instead of mixing two. A
repository whose documentation is in German stays in German until we
translate it as a whole. From then on, the rule applies to it in full.

#### Rationale

Technical text in two languages cannot be searched or read in one pass. The
next reader may not speak the second language at all.

## The language of user-facing text

[User-facing text](items/D0011.md) is for the people who use the product, so its
language follows them. We choose the language for them, write the choice down
and keep the text where we can translate it.

### R0003 (language-of-the-users)

We write [user-facing text](items/D0011.md) in the language or languages that make it easy to understand for as many of its users as possible.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)

#### Explanation

The language follows the people who use the product, not whether the
repository is public or internal. There are two usual cases. A product used
inside our company is written in German, the one language everybody there
shares. A product used anywhere in the world is normally written in English,
or in several languages.

We can add a translation at any time.

#### Rationale

Text that its users do not understand easily is not usable, however correct
the product is. Users who cannot read it easily make mistakes or give up.

### R0004 (users-and-languages-stated)

We state in a product's documentation who its users are and which languages its [user-facing text](items/D0011.md) is written in.

- `level`: `required`
- `status`: `active`
- `addressee`: `repository`
- `repositories`: `own`
- `applies-when`: The repository's product shows [user-facing text](items/D0011.md).
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0015 (documentation-is-the-specification)](items/P0015.md), [P0008 (explicit-and-defaults)](items/P0008.md)

#### Explanation

The documentation is the specification ([P0015 (documentation-is-the-specification)](items/P0015.md)). So we write the decision
of [R0003 (language-of-the-users)](items/R0003.md) there, together with the users we made it for, before we write the
first [user-facing text](items/D0011.md).

#### Rationale

Without it, every contributor guesses the language anew, and the product
ends up in two. A reviewer has nothing to hold a new text against.

### R0005 (localization-layer)

We keep [user-facing text](items/D0011.md) in a localization layer, not in the code.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `applies-when`: The product has more than one language or is expected to get one.
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md), [P0002 (think-far-build-little)](items/P0002.md)

#### Explanation

Whether a product is "expected to get one" is what its documentation says
about its users ([R0004 (users-and-languages-stated)](items/R0004.md)). A product that keeps one language for good needs
no layer.

#### Rationale

Text scattered through the code cannot be translated, reviewed or kept
consistent without touching the logic. Every new language then means a change
to the program.

## Names

A name tells the next reader what a thing means. We take it from the
[problem domain](items/D0001.md), use it for one thing only and keep it easy to read.

### R0009 (names-say-meaning)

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

### R0006 (one-name-per-term)

We use exactly one name for each term of the [problem domain](items/D0001.md).

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md), [P0004 (once)](items/P0004.md)

#### Explanation

The name is the same in code, data, interfaces and documentation. Two names
for one thing break the rule, and so does one name for two things.

#### Rationale

A second name makes readers look for a difference that does not exist. One
name for two things hides a difference that does.

#### Examples

`customer` in the code and `client` in the API for the same thing break the
rule. We pick one of them, say `customer`, and use it everywhere.

### R0007 (term-before-use)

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

### R0008 (one-language-per-name)

We do not mix languages within a name.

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

Only someone who speaks both languages can read a mixed name. A search in
either language misses it.

#### Examples

`invoiceNummer` mixes English and German. We rename it to `invoiceNumber`.

### R0010 (unit-in-the-name)

We put the unit into the name of a value where no type can carry it.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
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

### R0011 (abbreviations)

We use an abbreviation in a name only when it has one meaning and the repository's documentation explains it.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)

#### Explanation

An abbreviation that everybody in the field reads the same way, and that the
documentation lists, is fine. One that only saves a few letters is not.

#### Rationale

An abbreviation with two meanings, or one that nobody wrote down, makes the
reader guess. A wrong guess goes unnoticed until the code does the wrong
thing.

#### Examples

- `imap_host` follows the rule: IMAP has one meaning, and the documentation
  lists it.
- `usr_mgr` breaks it: it saves a few letters and explains nothing.
- `no` breaks it: it reads as "number" or as "no".
