<!-- Generated from pages-src/working-method.md. Do not edit. -->

# Working method

How we go about a change: what we read and ask before it, what we agree on
first, what belongs in it, and when it is finished.

## Before a change

Before we change anything, we find out what is meant. We read what the change
touches and ask where the intent is unclear. Before a large step, we agree on a
design, and when we depart from a recorded decision, we say so.

### R0033 (read-before-changing)

We read the specification, the code, the tests and the configuration that a change touches before we make it.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0001 (intent-over-existing)](items/P0001.md), [P0015 (documentation-is-the-specification)](items/P0015.md)

#### Explanation

The code alone does not say what the [problem domain](items/D0001.md) needs. Where the
specification and the code differ, the specification says what was meant;
where it says nothing, [R0034 (ask-when-intent-unclear)](items/R0034.md) applies.

#### Rationale

A change made without reading repeats a mistake that is already there,
contradicts a decision that was made, or breaks a case that only a test or a
setting shows. Each of these is found late, in review or in use.

### R0034 (ask-when-intent-unclear)

We ask when the intent of the [problem domain](items/D0001.md) is unclear instead of guessing it.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0001 (intent-over-existing)](items/P0001.md), [P0015 (documentation-is-the-specification)](items/P0015.md)

#### Explanation

Guessing includes working out the intent from the tests or from the code: a
test shows what the code did when the test was written, not what was meant. We
ask whoever decides for the product, and the answer goes into the
specification ([P0015 (documentation-is-the-specification)](items/P0015.md)), where the next reader finds it.

#### Rationale

A guess that looks plausible is built, tested and shipped before anybody
notices that it was a guess. By then other code relies on it.

#### Examples

A test expects a rounded amount. Whether the rounding is intended, or a fault
that the test wrote down, is a question for the person who knows the
[problem domain](items/D0001.md).

### R0035 (design-agreed-first)

We agree on a written design before we change the architecture, add a module or a database schema, or make a [breaking change](items/D0005.md).

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0002 (think-far-build-little)](items/P0002.md), [P0009 (whole-and-visible-change)](items/P0009.md)

#### Explanation

The design is short. It says what is built, what is left out and how it fits
with what exists. We agree on it with whoever decides for the repository
before the work starts. A change that stays inside the design a module already
has needs no new one.

#### Rationale

A design that first shows up in the diff is discussed in review, when changing
it means doing the work again. Before the work starts, the same discussion
changes a few paragraphs.

### R0036 (decision-revised-openly)

We depart from a recorded architecture decision only in a change that names the decision and gives the reason.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0001 (intent-over-existing)](items/P0001.md), [P0009 (whole-and-visible-change)](items/P0009.md)

#### Explanation

A decision is recorded when the documentation, a decision record or the design
of an earlier change states it. A decision can be wrong or outdated, and then
we change it ([P0001 (intent-over-existing)](items/P0001.md)). What this rule forbids is a change that departs from
it without saying so.

#### Rationale

A decision that is quietly undone leaves documentation that describes
something the code no longer does. The next change then follows whichever of
the two its author happens to read.

## The change itself

A change does what its task asks for, completely, and nothing more. What we
might need later stays in the design until we need it.

### R0037 (only-what-the-task-needs)

We change only what the task asks for and what it needs to be complete.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0002 (think-far-build-little)](items/P0002.md), [P0009 (whole-and-visible-change)](items/P0009.md)

#### Explanation

What a task needs to be complete is what [R0039 (change-complete)](items/R0039.md) lists. Improving what the
change touches anyway belongs to it ([P0001 (intent-over-existing)](items/P0001.md)). What we notice beside it, such
as a fault somewhere else or a clean-up that is due, becomes a change of its
own.

#### Rationale

Review looks for what the task asked for, so a part that nobody asked for gets
little attention there. It also adds to what can break and makes the history
hard to follow.

### R0038 (nothing-for-later)

We add no abstraction, wrapper, fallback or infrastructure for a need that does not exist yet.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0002 (think-far-build-little)](items/P0002.md)

#### Explanation

A design may look ahead ([P0002 (think-far-build-little)](items/P0002.md)); the code does not. A part answers a need
that exists today. A fallback answers an error that can happen; an
abstraction answers a second use that is already there, not one that might
come.

#### Rationale

A part built for a need that never comes is still read, tested and kept
working by everybody after us. When the need does come, it rarely looks the
way we guessed.

#### Examples

Each of these breaks the rule:

- An interface with one implementation, "in case another follows".
- An option that nobody sets.
- A fallback for an error that cannot happen.

### R0039 (change-complete)

We finish a change only when its code, tests, documentation, configuration, schemas and generated files agree with each other.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0009 (whole-and-visible-change)](items/P0009.md), [P0015 (documentation-is-the-specification)](items/P0015.md)

#### Explanation

The parts agree when the change is merged; none of them follows later.
Generated files count as well: each one matches the source it is generated
from.

#### Rationale

A part that lags behind tells the next reader something false. Nobody comes
back to correct it, because nobody knows that it is behind.

#### Examples

A change that renames a field in the code and in the tests, but leaves the old
name in the schema and on the page that describes the field, breaks the rule.
