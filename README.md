# Nebensound Coding Guidelines

The coding and repository guidelines of Nebensound. They are public so that
public repositories can follow and cite them.

<!-- TODO(#7): drop "still being filled" from the notice; #7 moves the last content. -->
<!-- TODO(#12): drop the permanent address from the notice; #12 publishes the site that answers it. -->
<!-- TODO(#8): drop the sentence on 0.1.0; #8 declares the repository's own types to the pipeline. -->

> **Notice:** This repository is still being filled. The permanent address of a
> rule does not exist yet. The guidelines stay below `0.1.0` until the version
> numbers read the types of
> [The title of a pull request](#the-title-of-a-pull-request).

The guidelines are a catalogue of rules, modelled on the rule catalogue of a
linter, with reading pages for people that embed the rules.

## Kinds of content

Each item (a rule, definition, principle or group) is one YAML file that holds
all of it and is checked against a JSON Schema in [`schemas/`](schemas). No
Markdown file stands beside it: text that needs Markdown, code blocks included,
is a block of text in a field. A reading page is not an item: it has no
identifier, and its source is one Markdown file without a header. The kind
decides what binds; no wording does.

| Kind         | What it is                                                                  | Identifier     | Binds               |
| ------------ | --------------------------------------------------------------------------- | -------------- | ------------------- |
| Rule         | exactly one requirement that can be followed or violated                    | `R` and number | yes, by its `level` |
| Definition   | exactly one term and its meaning                                            | `D` and number | no                  |
| Principle    | what rules are built on; not decidable for a single change                  | `P` and number | no                  |
| Group        | a named set of rules, for instance a definition of done                     | `G` and number | through its rules   |
| Reading page | a text for people: headings, order and connecting sentences, items embedded | none           | never               |

- Principles are what rules are built on, rules use the terms that definitions
  fix, and only a rule binds. The text of a reading page orders and connects
  the items; it binds nothing.
- Rule or principle: if two people looking at the same change agree whether it
  is met, it is a rule (checked by review where no program can check it); if
  they would not, it is a principle.
- A description of what a mechanism does (a pipeline, a tool) is not content of
  the guidelines. It lives in the reference of the repository that owns the
  mechanism.

| Kind       | File                         | Schema                                       |
| ---------- | ---------------------------- | -------------------------------------------- |
| Rule       | `rules/R<number>.yaml`       | [`rule.json`](schemas/rule.json)             |
| Definition | `definitions/D<number>.yaml` | [`definition.json`](schemas/definition.json) |
| Principle  | `principles/P<number>.yaml`  | [`principle.json`](schemas/principle.json)   |
| Group      | `groups/G<number>.yaml`      | [`group.json`](schemas/group.json)           |

- The fields every item shares (`name`, `status`, `reason`, `replaced-by`), the
  condition that a retired item names its `reason`, the patterns of the
  identifiers, and the form of the `statement` and the `explanation` that a
  rule and a principle share stand once, in [`item.json`](schemas/item.json).
  The schemas of the kinds reference it and hold only what is theirs; a field
  that neither defines is refused.
- Each schema names itself by an `$id` under
  `https://nebensound.github.io/coding-guidelines/schemas/`. A reference from
  one schema to another is resolved to the file beside it in `schemas/`.
- The declaration for the central pipeline,
  [`.nebensound/repo.toml`](.nebensound/repo.toml), assigns each item folder its
  schema, and the pipeline's checks hold every item file against it on every
  pull request. No item file carries a line that names its schema.
- Beside that, the repository maps each item folder to its schema for the YAML
  language server (the one behind the usual YAML extension of VS Code) in
  [`.vscode/settings.json`](.vscode/settings.json), and recommends that
  extension in [`.vscode/extensions.json`](.vscode/extensions.json). An editor
  with it marks a wrong, missing or unknown field while writing. Nothing holds
  the two mappings to each other: a change of a folder or a schema changes
  both.
- No item has a field that names its kind; the folder and the identifier say it.

## Identifiers

- The identifier is a letter and a running number, for instance `R0042`. It is
  the file name without its ending (`rules/R0042.yaml`) and says nothing about
  position or topic.
- Numbers have four digits and are counted separately per letter (`R0001`,
  `D0001`). A fifth digit follows after `9999`.
- An identifier is taken by the first full version on `main` that contains it:
  a version without a pre-release part, such as `1.4.0`. A tag on a branch in
  front of `main` (see
  [Through a branch in front of `main`](#through-a-branch-in-front-of-main))
  takes nothing. Until an identifier is taken it may still be renumbered or
  dropped without a trace; afterwards it is never reused, renamed or removed.
- Every item also has a speaking `name`: lowercase words joined by hyphens. It
  may change. A citation reads `R0042 (coverage-gate)`; only the number counts.
- From outside, a rule is cited by the permanent address
  `https://nebensound.github.io/coding-guidelines/r/<identifier>`, for instance
  `https://nebensound.github.io/coding-guidelines/r/R0042`. Neither a citation
  nor the address carries the ending of the file.

## Fields of a rule

The file of a rule has these fields:

- `name`.
- `statement`: the rule as one plain sentence on one line, ending with a full
  stop. Reasons and examples never stand in it. It may refer to items in the
  short form (see [References](#references)) and carries no other Markdown
  than code spans.
- `level`: `required` (a deviation needs the deviation process: scope, reason,
  risk and migration target), `recommended` (a deviation needs a reason) or
  `permitted` (states that something is allowed).
- `status`: `planned` (a new rule, published and citable, that binds nobody
  until a pull request makes it `active`; see
  [Announcing a step](#announcing-a-step)), `active` or `retired` (the file
  stays, with `reason`, and `replaced-by` where a rule took its place). No
  separate register of retired identifiers exists.
- `addressee`: `change`, `repository` or `organization`.
- `languages` and `repositories`: optional lists of fixed values that the schema
  names. Within a field one value must fit, between fields all must. An absent
  field means every value. A value is added to the schema by the pull request
  that brings the first item needing it. The values of `repositories` are places
  in a tree, described in [Where a rule holds](#where-a-rule-holds).
- `applies-when` and `except`: optional text for a condition and an exception.
- `overrides`: optional list of the more general rules this rule takes the
  place of where it applies, at least one, none twice. See
  [Overriding a more general rule](#overriding-a-more-general-rule).
- `existing`: what holds for what was there before the rule: `exempt`,
  `on-touch` (brought in line when it is touched anyway) or `required`.
- `enforced-by`: a list whose values are `review` or the name of an automated
  check as its owner calls it (lowercase words, hyphens, slashes). The schema
  fixes the form, not the names.
- `principles`: optional list of the principles the rule is built on.
- `standards`: optional list of the external standards the rule adopts, at
  least one. Each entry names a document by `title` and `url`, optionally a
  `part`, and either its `version` or the day it was `accessed`. See
  [Adopting an external standard](#adopting-an-external-standard).
- `next`: optional announcement of a stricter step on a rule that binds
  already: a table with `from`, the version of the step, and at least one of
  `level` and `existing`, what is to hold from that version on. See
  [Announcing a step](#announcing-a-step).
- `explanation`: optional longer text on how to read and apply the statement,
  as Markdown text. What binds stays the `statement` with `applies-when` and
  `except`; the explanation cannot widen it, and a change of it is editorial.
- `rationale`: the failure the rule prevents or the property it secures, as
  Markdown text.
- `examples`: optional examples, as Markdown text, code blocks included.

The schema requires `statement` and `rationale`, so a rule without a rationale
fails it. Markdown text stands in a YAML block (`|`), has no headings of its own
and needs no inline HTML; the generator writes the headings where it sets an
item into a page.

## Fields of a definition, a principle and a group

Definitions, principles and groups have `name` and `status`, the same `reason`
and `replaced-by` when retired, and no scope fields. Besides:

- A definition has `term`, the word or phrase as it is written, on one line,
  and `meaning`, what it means, as Markdown text. Both are required.
- A principle has `statement`, the principle as one plain sentence in the same
  form as the statement of a rule, and optionally `explanation`, as for a rule.
- A group has `rules`, a list of rule identifiers, `groups`, a list of
  identifiers of other groups, or both: at least one of the two is set, and
  neither lists an identifier twice. It optionally has `purpose`, what the set
  of rules is for, as Markdown text.

What a group means is its resolved set of rules: its own `rules` and the rules
of every group it includes, through `groups` and the groups those include, each
rule once. A group still holds rules only: an included group is a short way to
name its rules, so a set that builds on another, such as a definition of done
for one language on top of the general one, names the general rules once
instead of repeating them. Which principles and definitions belong to a group
follows from its rules, so they are not listed a second time. A group that
includes itself, directly or through others, fails the check of this
repository, and so does a group that includes one that does not exist.

## References

Text refers to an item in the short form: a Markdown reference link whose label
is the identifier of the item. It has two shapes, and only these:

- `[some words][D0003]`: the words, linked to the item.
- `[R0042]`: the identifier alone, shown as identifier and name,
  `R0042 (coverage-gate)`, and linked to the item.

The label is written exactly as the identifier is. Nobody writes a definition
for the label: the generator resolves every reference and links it to the
item's own page (see [Reading pages](#reading-pages)). A reference to an item
that does not exist fails the check of this repository. Inside a code span or a
code block the same characters are text, not a reference.

- The short form may stand in every field of an item that holds text, except
  `name` and `term`, and in page sources.
- An item stands on pages in different folders, its own page and the reading
  pages, so any other link in the text of an item is an absolute URL. A relative
  link there fails the check.
- A reference stands outside the text of other links and images: Markdown
  cannot show a link inside a link, so such a reference fails the check.
- A `statement`, of a rule or of a principle, stays one plain sentence. The
  short form is the only Markdown it may carry besides code spans, so that a
  rule can link the terms it uses to the definitions that fix them. The schema
  holds that a square bracket outside a code span stands in a statement only as
  part of a reference of one of the two shapes; whether the item exists, only
  the check can tell.
- No field lists the definitions an item uses. Which items refer to a
  definition is read from these references.
- The short form of a group, `[G0002]`, links to the group's own page, like
  that of any other item.
- A page source also has the long form, which sets a whole item in, a group
  with all its rules. It is described in [Reading pages](#reading-pages).

## Where a rule holds

Rules hold in layers, and the lowest layer binds in the organization's own
repositories and in someone else's project alike. The field `repositories`
therefore names a place in a tree:

```text
everywhere (the field is absent)   own and foreign together
├── foreign                        someone else's project: a fork, a pull request upstream
└── own                            the organization's own repositories
    ├── public                     its open source
    └── internal                   private
        └── customer               a customer can see it
```

- A rule names the node from which it holds and holds for everything below it.
  With several nodes, one must fit. A rule without the field holds everywhere, a
  fork included.
- `public`, `internal` and `customer` are what an own repository declares as its
  audience. `foreign` is declared nowhere: it follows from the project being
  someone else's. A fork of someone else's project stays foreign wherever it
  lives; it becomes an own repository when it carries the organization's
  repository declaration.
- The `addressee` decides what can hold in someone else's project at all. A rule
  addressed to the `change` can. A rule addressed to the `repository` or the
  `organization` cannot, so it names `own` or a node below it, and the schema
  refuses it without one.
- A sandbox repository has no place of its own in the tree. It is an own
  repository and every rule holds for it as for any other, with one difference:
  a rule that names a node (`own` or below) counts there as `recommended`
  whatever its `level`. A rule without the field keeps its level everywhere, a
  sandbox included. Whether a repository is a sandbox is given by the
  organization's repository property `lifecycle`.
- What a repository produces (a library, a service, firmware, a document) is
  stated as text in `applies-when`.

### Overriding a more general rule

A general rule says how something is done; a special rule says how it is done
in one place. A special rule names the general one in `overrides`. Where the
special rule applies, it takes the place of every rule it names, and there the
named rule does not hold. Everywhere else the named rule holds unchanged, and
its file is not touched.

This field does not decide between two rules that both hold where neither names
the other. Where they ask for different things, the stricter one applies.

For each rule that a rule names in `overrides`, the check of this repository
makes sure that:

- The named rule exists and is another rule. An `active` rule names no
  `retired` one.
- No rule overrides itself through others. A chain, where a special rule names
  one that names a more general one, is allowed.
- Both rules have the same `addressee`.
- The rule is not wider than the one it names, and narrower in at least one
  way. Reach is compared in three parts:
  - `languages`: the set of languages; an absent field means every language.
  - `repositories`: the set of places the rule holds in, out of `foreign`,
    `public`, `internal` and `customer`. A node stands for itself and every
    node below it, `own` for `public`, `internal` and `customer`, and an absent
    field for all four. So `[public, internal]` reaches as far as `[own]`.
  - `applies-when`: a rule without a condition is wider than one with a
    condition, so a rule that names a rule with an `applies-when` carries one
    too. No program can compare two conditions, so the check asks only that
    the condition is there and that its text is not the same as the named
    rule's.

  Not wider means that its languages and its places are among those of the
  named rule. Narrower means fewer languages, fewer places, or an
  `applies-when` where the named rule has none or another one. A rule with the
  same reach as the one it names takes its place everywhere; that is a retired
  rule with `replaced-by`, not an override.

### Adopting an external standard

A rule adopts a part of an external document by naming it in `standards`. An
entry has these keys and no other:

- `title`: the name of the document, on one line.
- `url`: its address, an absolute `https` URL with a host.
- `part`: optional; the part that is meant, on one line, such as a chapter or a
  section. Without it, the entry means the whole document.
- `version`: the version or edition of the document, on one line. It is used
  whenever the document has one.
- `accessed`: for a document without versions, the day it was read, as
  `YYYY-MM-DD`.

An entry has exactly one of `version` and `accessed`; the schema refuses an
entry with both or with neither. No two entries of a rule have the same `url`
and `part`. "On one line" means no line break of any kind, a carriage return
included.

The rule adopts the named part of the document. What binds is the document in
the named `version` or, for a document without versions, the document as it
stood on the day in `accessed`. The `statement` still says in one sentence what
we do; `standards` says where to look it up.

The `statement`, with `applies-when` and `except`, says what is demanded. The
adopted part binds as far as it says how to do that, and whatever else it holds
is further reading. Where the part and the statement differ, the statement
applies. A rule on the length of sentences that adopts a chapter on clear
writing, for instance, does not take over what the chapter says about the length
of a whole document.

A rule adopts only a document that we trust. Such a document saves us work: we
refer to it instead of writing everything ourselves.

Two conditions must hold:

1. **Everybody who has to follow the rule can read it.** The document is
   public: anyone the rule binds can open it at its address.
2. **Its state is fixed.** It has a version or an edition that the rule names.
   Where it has none, the rule names the day it was read.

Whether we trust a document that meets both is a judgement. It weighs four
things:

- **Where it comes from.** Who stands behind it: an authority in the field, an
  institution of general standing, or somebody with weight in practice, who
  uses the thing at scale and helps to develop it.
- **Why it was written.** For the author's own work, or to sell something or
  to win people for a position.
- **How widely it is used and watched.** How many people work by it, and how
  many read it closely enough that a mistake gets noticed.
- **Whether it is kept up and fits us.** We expect it to be maintained and to
  change in ways we can foresee, and it says what we would otherwise write
  ourselves.

No single point decides, for a document or against it. A guide by one person
can earn trust through how widely it is used and watched; a document from a
government can lose it because nobody keeps it up or because it goes another
way than we do.

The `explanation` of a rule that adopts a document says in a sentence or two
what our trust in it rests on. Review judges that; no program can. A document
that we do not trust enough to adopt can still be named in an `explanation` as
further reading; then our own rule says what applies.

The check of this repository makes sure that `accessed` is a real date. It does
not compare the date with today, so the same files give the same result on
every day.

In `url`, whitespace, parentheses, angle brackets, backslashes and an `&` that
would read as a character reference, such as `&amp;`, are percent-encoded, so
that the address stands in a link as written.

## Reading pages

- A page source (`pages-src/<name>.md`) is one Markdown file, written by hand,
  without a header. Its title is its first heading, a top-level one, and its
  summary is the paragraph that follows it; a source that does not start so
  fails the check. Nothing else describes a page: it has no scope and no level.
  After the summary come headings, connecting sentences, references in the
  short form and, at each place where an item stands in full, the long form.
- The long form is an HTML comment on a line of its own, `<!-- item: R0042 -->`,
  at the top level of the page source, outside any list, quote or other HTML
  block. It sets the whole item in. What follows a long form is another long
  form or a heading: text right after it would read as part of the item's last
  section, so it fails the check.
- The finished page (`pages/<name>.md`) is written by a generator only: a first
  line that names its source, then the text of the source, title and summary
  included, with each short form resolved to a link and each long form
  replaced by its item.
- An item set in stands under a heading of its identifier and name, one level
  below the heading it stands under. It shows, in this order: its first text,
  which is the `statement` of a rule or a principle, the `term` of a definition
  in bold with a colon followed by its `meaning`, or the `purpose` of a group;
  then every other field it sets, as a list in the order the fields sections of
  this README name them, a value as code, a text as text, an identifier as its
  short form, and a standard as its title linked to its address, followed by
  its part and its version or the day it was read. Whatever an entry of
  `standards` holds is shown as text: no character in it can end the link
  early or start Markdown of its own. When rules that are not `retired` name a
  rule in `overrides`, its fields include the line `Overridden by`, which lists
  them in the short form. The line is derived and never written in the file.
  Then come its `explanation`, `rationale` and `examples` under the headings
  `Explanation`, `Rationale` and `Examples`, one level lower.
- The long form of a group, `<!-- item: G0002 -->`, sets the whole group in at
  that place: its heading and `purpose`, then every rule of its resolved set in
  full, each as the long form of that rule would set it, so a page can place a
  set of rules without naming each one. The order is the order written: first
  the included groups in the order of `groups`, each under a heading of its own
  with its rules, then the group's own `rules`. A rule that already stands on
  the same page, by itself or through another group, is not set in a second
  time: its place shows a heading of its identifier and name followed by
  `, set in above`, and a link to where it stands.
- Markdown has six levels of headings, and a long form set in below the sixth
  fails the check. A group that includes a group puts the sections of their
  rules three levels below its own heading, so a group with included groups is
  set in close to the title of a page.
- A page source may hold the line `<!-- standards -->` at its top level, in the
  places where a long form may stand. The generator replaces it with the list
  of every standard that an `active` or a `planned` rule names in `standards`,
  sorted by title: each standard as its title linked to its address and, below
  it, the rules that adopt it in the short form, each with its part and its
  version or day. While no rule names a standard, the list is one sentence that
  says so. Anywhere else (in a paragraph, a list, a quote, another HTML block
  or the text of an item) the line fails the check, as a misplaced long form
  does. Right after an item set in, the list would read as part of that item,
  so the line needs a heading of its own before it, as text does. The page
  `pages-src/standards.md` holds the line, and the start page links it.
- Every item has a page of its own, `pages/items/<identifier>.md`, written by
  the generator: a first line that names the file of the item, then the item
  with its identifier and name as the top-level heading. The page of a rule, a
  definition or a principle shows the item as its long form sets it in. The
  page of a group shows its `purpose` and its fields, the groups it includes as
  references under the heading `Groups` and, below them, its resolved set of
  rules under the heading `Rules`, each rule in the short form. The
  short form links to this page. Once the site exists, the permanent address of
  a rule shows the rule's own page.
- The start page is `pages-src/index.md`, generated as `pages/index.md`. Every
  reading page can be reached from it by links; a page that cannot fails the
  check. The page of an item is reached through the references to it.
- The pages are committed, so that they read as continuous text on GitHub, and
  marked as generated in `.gitattributes`, so that a pull request shows them
  collapsed.
- The checks for Markdown (format, lint rules, links) run on the generated
  pages, where every reference is resolved, so a broken link in a rationale is
  found there, and the finding names the page. markdownlint also reads the page
  sources, with one rule switched off for `pages-src/` only: the one on
  undefined reference labels (MD052), because there a short form is a link
  label without a definition until the generator resolves it. Its rule on
  duplicate headings (MD024) holds among siblings only, since every rule set in
  brings its own `Rationale`.
- Every active rule stands in full, by the long form of the rule or of a group
  that holds it, on at least one reading page, so a person who reads the pages
  has read every rule in the wording the files hold.

The folder [`pages/`](pages) holds every page; reading starts at the start page.
The `README.md` in each folder describes the folder; it is neither an item nor a
page, and the generator leaves it alone. The one in `pages/` names the start
page.

## Versions

The guidelines follow Semantic Versioning, read for a rulebook. A rulebook
demands; it does not offer. A change is incompatible when a repository that met
every rule before may no longer meet them after. Taking a demand away is never
incompatible.

| Change                                                                                 | Kind        | A repository that met everything | From `1.0.0` |
| -------------------------------------------------------------------------------------- | ----------- | -------------------------------- | ------------ |
| A rule becomes stricter; a new rule, or a planned one made `active`, binds what exists | `stricter`  | may no longer meet it            | major        |
| A new rule, or a planned one made `active`, does not bind what exists                  | `added`     | still meets it                   | minor        |
| A rule is relaxed                                                                      | `relaxed`   | still meets it                   | minor        |
| A rule is retired                                                                      | `retired`   | still meets it                   | minor        |
| A step is announced: a new rule with `status: planned`, or `next` on a rule            | `announced` | still meets it                   | patch        |
| Editorial                                                                              | `editorial` | unaffected                       | patch        |

- A rule binds what exists when its `level` is `required` or `recommended` and
  its `existing` is `required`. With `exempt` or `on-touch` it does not, and a
  `permitted` rule, which cannot be violated, never does.
- Below `1.0.0`: below `0.1.0` every change raises the patch version; from
  `0.1.0` an incompatible change raises the minor version and every other change
  the patch version. `1.0.0` is a deliberate step.
- From `1.0.0` on, an incompatible step is announced before it binds, as
  described in [Announcing a step](#announcing-a-step).
- A retired rule keeps its file and its identifier is never given again, so a
  citation never points at nothing.

### Announcing a step

Three words announce a step, and each means one thing:

- `status: planned` stands on a whole new rule. The rule is published and
  citable but binds nobody yet; the pull request that makes it `active` is the
  step.
- `next` stands on a rule that binds already and announces a stricter step for
  it: a raised `level`, a raised `existing`, or both.
- `from` is the field of `next` that names the version of that step. It is a
  version that can carry an incompatible change: `X.0.0`, or `0.Y.0` below
  `1.0.0`.

A planned rule, the other fields left out. The pull request that makes it
`active` is `added`, because with `existing: exempt` it does not bind what
exists:

```yaml
name: signed-commits
statement: A commit on `main` is signed.
status: planned
level: required
existing: exempt
```

A rule that binds already, with a stricter step announced for `2.0.0`, the
other fields left out. Until then it is `recommended`; the pull request that
brings `2.0.0` rewrites `level` to `required` and removes `next`:

```yaml
name: public-api-documented
status: active
level: recommended
existing: on-touch
next:
  from: 2.0.0
  level: required
```

- From `1.0.0` on, an incompatible step is announced in an earlier version and
  binds from the major version that switches it on: a planned rule that binds
  what exists from the major version whose pull request makes it `active`, the
  step of `next` from the version its `from` names.
- `next` changes nothing by itself. The pull request that brings the version
  named in `from` takes the step: it rewrites `level` and `existing` to what
  `next` announced and removes `next`, and the fields show it as `stricter`.
  The check of this repository fails while a rule carries a `next` whose `from`
  is not above the current version of the guidelines (the newest tag on
  `main`, `0.0.0` before the first), so an announced step is either taken or
  its `from` is moved, never silently passed.
- An announcement asks nothing of anyone yet, so every announcement raises only
  the patch version, whatever it announces. The pull request that fulfils it
  carries the weight: `added` (minor) or `stricter` (major).
- Below `1.0.0` nothing has to be announced: an incompatible step binds from the
  version that carries it. `status: planned` and `next` stay available for
  whoever wants to announce a step, but nothing requires them.
- Relaxing and retiring need no announcement.

### What a change does to an item

What a pull request does to an item follows from two things: the fields of the
item, compared before and after the pull request, and the title of the pull
request for the free text that carries meaning.

For a rule:

| What changes in the file of a rule                                                                           | Kind                                             |
| ------------------------------------------------------------------------------------------------------------ | ------------------------------------------------ |
| A new rule, `active`, that binds what exists                                                                 | `stricter`                                       |
| A new rule, `active`, that does not bind what exists                                                         | `added`                                          |
| A new rule with `status: planned`                                                                            | `announced`                                      |
| `status` to `active`, from `planned` or from `retired`                                                       | `stricter` if it binds what exists, else `added` |
| `status` to `retired`                                                                                        | `retired`                                        |
| `status` from `active` back to `planned`                                                                     | `relaxed`                                        |
| `status` from `retired` back to `planned`                                                                    | `announced`                                      |
| `level` or `existing` raised                                                                                 | `stricter`                                       |
| `level` or `existing` lowered                                                                                | `relaxed`                                        |
| `addressee` changed                                                                                          | `stricter`                                       |
| `languages` or `repositories` widened: a value added, a node replaced by one above it, or the field removed  | `stricter`                                       |
| `languages` or `repositories` narrowed: a value removed, a node replaced by one below it, or the field added | `relaxed`                                        |
| `next` removed and `level` or `existing` rewritten to what it announced: the step is taken                   | `stricter`                                       |
| `next` added, or changed to announce more or from an earlier version                                         | `announced`                                      |
| `next` changed to announce less or from a later version, or removed without its step being taken             | `relaxed`                                        |
| `statement`, `applies-when`, `except`, `overrides` or `standards`                                            | the kind the title claims                        |
| `explanation`, `rationale`, `examples`, `name`, `enforced-by`, `principles`, `reason` or `replaced-by`       | `editorial`                                      |

For a definition, a principle and a group, which bind nothing by themselves:

| What changes in the file of a definition, principle or group                            | Kind                      |
| --------------------------------------------------------------------------------------- | ------------------------- |
| A new item                                                                              | `added`                   |
| `status` to `retired`                                                                   | `retired`                 |
| Any other change of `status`; `name`, `reason` or `replaced-by`                         | `editorial`               |
| The `rules`, the `groups` or the `purpose` of a group; the `explanation` of a principle | `editorial`               |
| The `term` or the `meaning` of a definition; the `statement` of a principle             | the kind the title claims |

- `level` rises from `permitted` to `recommended` to `required`; `existing`
  rises from `exempt` to `on-touch` to `required`.
- A change of `languages` or `repositories` that widens in one place and narrows
  in another, such as `public` replaced by `internal`, counts as widened.
- A rule with `status: planned` binds nobody, so a change of its fields other
  than `status` that the table reads as `stricter` or `added` is `announced`. A
  rule with `status: retired` binds nobody, so a change of its fields other than
  `status` is `editorial`.
- No program can tell whether a special rule asks for more or for less than the
  general rule it overrides, so a change of `overrides` has the kind the title
  claims. The same holds for `standards`, which says what binds as much as the
  `statement` does.
- `next` is removed without its step being taken when the same pull request
  does not rewrite `level` and `existing` to what `next` announced. When it
  does, the step is taken: the raise counts, and the item is `stricter`.
- When several rows apply to one file and one of them is `stricter`, the item
  is `stricter`. Otherwise it counts with each kind its rows show, and with
  `editorial` only when no other kind applies.
- A file is never moved or removed once its identifier is taken. Before that, a
  renumbered item counts as a new item, and a dropped item has no kind, because
  no full version on `main` contained it.
- A page source binds nothing; a change of it is `editorial`.

### The title of a pull request

The version number is given out from the titles of the merged pull requests,
which follow Conventional Commits. The type of the title names the kind of the
change:

| Type of the title | Kind        |
| ----------------- | ----------- |
| `rule!`           | `stricter`  |
| `rule`            | `added`     |
| `relax`           | `relaxed`   |
| `retire`          | `retired`   |
| `announce`        | `announced` |
| any other type    | `editorial` |

- The breaking marker `!` stands only in `rule!`. The type `feat` is not used:
  a rulebook has no features.
- `rule`, `relax`, `retire` and `announce` are the repository's own types.
  `rule`, `relax` and `retire` raise the minor version from `1.0.0` on.
  `announce` raises the patch version, the same step as an editorial type; it
  is a type of its own so that the list of the version names the announcement.
- The own types are written from the first pull request on. Below `0.1.0` every
  change raises the patch version whatever its type.
- For free text that carries meaning (the `statement` of a rule or a
  principle, `applies-when`, `except`, the `term` and the `meaning` of a
  definition), no program can read whether new wording demands more or only
  reads better. The type of the title is the author's claim about it, and
  review judges the claim.
- The check of this repository holds the title at least as strict as what the
  fields of the changed items show. `rule!` is the strictest, then `rule`,
  `relax` and `retire`, then `announce`, then any other type. A raised `level`
  under a title without `!` fails, and so does an added, relaxed or retired rule
  under `announce`.
- A change of free text that carries meaning, of `overrides` or of `standards`
  under an editorial title passes, and the check names the item for the
  reviewer. A corrected typo in a statement stays possible, and a hidden
  stricter step is seen.

### One kind per pull request

A pull request changes items in one way. A pull request that rewords the
statements of two rules, one to demand more and one only to read better, can
carry only one title, so both would stand in the list of the version as
`stricter`. Two pull requests keep the list true. Changes that the fields show
are not affected; they are read per item.

### Derived data

Since which version an item exists, in which version it last changed in
substance, the list of changes per version by kind, and per definition the
items that refer to it are read from the history of `main`, the tags and the
files, never written by hand. Each touched item counts with the kind its fields
show. Where only its free text that carries meaning changed, it counts with the
kind the title claims. Where both changed, the kind with the
larger version step counts, and the kind the fields show when the steps are
equal. A rule has no version number of its own.

The line `Overridden by` on the page of a rule is derived as well: from the
`overrides` of the rules that name it, never written in its own file.

### Through a branch in front of `main`

Once the central pipeline offers branches named `pre` in front of `main`, this
way is recommended:

1. One pull request per change against `pre`. Automatic merging is acceptable
   there; `pre` binds nobody.
2. One pull request from `pre` into `main` that lands the changes together as
   one deliberate version of the rulebook. The landing keeps the single commits
   and their titles, so the list of the version still names the kind per item.
   The review of the landing is where the claims about free text are judged.

Until then every pull request goes to `main`. Nothing in this repository
depends on such a branch.

## A worked example

A rule file, `rules/R0042.yaml`:

```yaml
name: coverage-gate
statement: A change covers every line of code it adds or changes with a [test][D0007].
status: active
level: required
addressee: change
existing: on-touch
enforced-by:
  - pipeline
explanation: |
  A line counts as covered when at least one test runs it. How coverage is
  measured is left to the tools of each language.
rationale: |
  Uncovered code is code nobody has seen run; the gate finds it before a reader
  has to.
```

A definition file, `definitions/D0007.yaml`:

```yaml
name: test
term: test
status: active
meaning: |
  Code that runs other code and fails when that code does not behave as
  expected.
```

A page source, `pages-src/testing.md`, that embeds the rule:

```markdown
# Testing

How a change is tested and what the tests must cover.

Tests show that a change does what it claims. [R0042] says how much of the
code they must reach.

<!-- item: R0042 -->
```

The resulting page, `pages/testing.md`, written by the generator:

```markdown
<!-- Generated from pages-src/testing.md. Do not edit. -->

# Testing

How a change is tested and what the tests must cover.

Tests show that a change does what it claims. [R0042 (coverage-gate)](items/R0042.md) says how much of the
code they must reach.

## R0042 (coverage-gate)

A change covers every line of code it adds or changes with a [test](items/D0007.md).

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `pipeline`

### Explanation

A line counts as covered when at least one test runs it. How coverage is
measured is left to the tools of each language.

### Rationale

Uncovered code is code nobody has seen run; the gate finds it before a reader
has to.
```

The page of the definition, `pages/items/D0007.md`, written by the generator:

```markdown
<!-- Generated from definitions/D0007.yaml. Do not edit. -->

# D0007 (test)

**test**: Code that runs other code and fails when that code does not behave as
expected.

- `status`: `active`
```

## Contributing

How the guidelines are changed is described in [`AGENTS.md`](AGENTS.md).

## License

The guidelines, including all documents, are licensed under the
[EUPL-1.2](LICENSE).
