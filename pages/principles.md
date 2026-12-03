<!-- Generated from pages-src/principles.md. Do not edit. -->

# Principles

What the rules are built on. A principle binds nothing by itself and cannot be
decided for a single change; a rule names the principles it rests on, and its
rationale says how.

## Correct by construction

What a product should do is decided by its intent, and the code is built so
that a wrong value or state cannot arise in the first place.

### P0001 (intent-decides)

The stated intent decides what is correct, not what the code happens to do today.

- `status`: `active`

#### Explanation

Requirements, specifications and the agreed model of the [domain](items/D0006.md) say
how a product should behave. Existing code and its tests show how it behaves
now; they are evidence of that, not a source of rules. Where the intent is
unclear, it is asked for, not read back from the code or from its tests.

### P0002 (validated-once)

A value is validated once, where it enters or is created, and from then on its type guarantees what it means.

- `status`: `active`

#### Explanation

A value from outside becomes a type of the [domain](items/D0006.md) at the
[system boundary](items/D0007.md); a value made inside is checked by the constructor of
its type. After that an invalid value or state cannot be represented, and no
later code checks again what the type already guarantees. Values that mean
different things have different types, even where they are stored alike.

### P0003 (domain-logic-apart)

[Domain](items/D0006.md) logic stays apart from the transport, interfaces, storage and hardware around it.

- `status`: `active`

#### Explanation

Handlers, command lines, user interfaces, drivers and other adapters carry
data between the outside and the domain logic and decide nothing themselves.
So the logic can be tested on its own, without a network, a browser or a
device, and what surrounds it can change without touching it.

## Evidence

A fault is to be found early, and a result counts only where it was seen on
what ships and can be reproduced.

### P0004 (fail-early-and-loudly)

A fault shows itself at the earliest point that can detect it, and nothing fails in silence.

- `status`: `active`

#### Explanation

The earlier a fault shows, the cheaper it is to find its cause: the compiler
before a test, a test before the merge, the start of a program before a rare
path at runtime. Silence is the worst way to fail, because nobody looks for a
fault that reported nothing: a swallowed error, a check that was skipped and a
warning that nobody has to act on all fail in silence.

### P0005 (seen-working-as-shipped)

Code counts as working only once it has been seen to work, in the form in which it ships and under the conditions in which it runs.

- `status`: `active`

#### Explanation

Code that no test has run is code that nobody has seen work, whatever else is
known about it. A measure such as coverage shows what has not been seen; it
does not prove what has. Evidence holds only for what it was taken from: a
test of the source tree or of another build says little about the
[artifact](items/D0013.md) that ships, started the way it is started in production.

### P0006 (same-result-everywhere)

The result of a check or a build follows from the state of the repository alone.

- `status`: `active`

#### Explanation

What a result depends on, such as the versions of the tools and of the
dependencies and their configuration, is fixed in the repository, so that a
developer's machine and the automation get the same result for the same
state. What depends on the network, the clock or a credential is not part of
such a result; it is run and reported apart from it.

## Where logic and facts live

Logic is tested code, facts have one home, programs enforce what they can, and
exceptions stay small.

### P0007 (logic-in-tested-code)

Logic lives in code that is tested, also where it runs in automation.

- `status`: `active`

#### Explanation

A workflow, a build file or a hook calls; the decisions it would otherwise
hold are in a [repository task](items/D0005.md) or a tool, where tests prove them and
where they run the same way on a developer's machine. Logic written into
shell steps, configuration or the expressions of a workflow is proven only by
runs, and every run that uses it depends on it.

### P0008 (programs-enforce)

What a program can check or enforce is left to a program, not to memory or to review.

- `status`: `active`

#### Explanation

A program applies a rule the same way every time and in every repository;
memory and attention do not. Formatting is a formatter's matter, a protection
that every repository needs comes with the repository instead of with someone
remembering it, and what can be derived from the history is derived. Review
is kept for what no program can judge.

### P0009 (single-source)

Every fact has one authoritative source, and every other place derives from it or refers to it.

- `status`: `active`

#### Explanation

Two copies of a fact drift apart, and then nobody knows which one holds. A
name for a thing of the [domain](items/D0006.md), a version, a rule, the help of a
command: each is written in one place, and the other places generate it from
there or link to it.

### P0010 (one-rule-per-kind)

A kind of problem is solved by one rule instead of special cases, and an exception stays as narrow as its case and names its reason.

- `status`: `active`

#### Explanation

Special cases pile up, and each has to be known to every later change; a rule
that removes the kind of problem has to be known once. Where an exception is
needed, a [suppression](items/D0015.md) or a [deviation](items/D0016.md), it covers only the
place or the case that needs it and says why where it stands. A second
exception of the same kind is a sign that the rule needs changing.

## Access and trust

What can reach code, data and credentials is kept as small as the work allows,
and so is the code that is trusted without being written here.

### P0011 (least-access)

Access is closed by default and opened only as far as a task needs.

- `status`: `active`

#### Explanation

This holds for the visibility of code, for the permissions of people, jobs and
bots, for credentials, and for the places where [secrets](items/D0017.md) and
[personal data](items/D0018.md) may appear, such as logs, examples and public pages.
Code that nobody has reviewed yet, such as a pull request, has no task that
needs a secret or the right to write; those reach only what has been reviewed
and merged.

### P0012 (trusted-dependencies)

A dependency is code that is trusted, so it is added on purpose and kept in sight.

- `status`: `active`

#### Explanation

Every library, tool and action that a repository uses runs with what the
repository can reach. It is added for what it brings, chosen among maintained
and widely used options, and watched for new versions and advisories for as
long as it stays, so that it is always clear what is used and what needs an
update or a replacement.

## Changes

How a change is cut, and what it may do to what others rely on.

### P0013 (self-contained-change)

A [change](items/D0001.md) does one thing, completely, and adds nothing that thing does not need.

- `status`: `active`

#### Explanation

Completely: a change brings along what its purpose affects, such as tests,
documentation, schemas, configuration and [generated files](items/D0004.md). Nothing
more: unrelated refactoring, mechanical reformatting, and abstractions,
dependencies or infrastructure for a need that has not arisen stay out. Such a
change can be reviewed, merged and reverted as a whole.

### P0014 (compatible-or-marked-break)

What others rely on changes only compatibly, or visibly as a [breaking change](items/D0012.md).

- `status`: `active`

#### Explanation

Others rely on a [public API](items/D0011.md), a [contract](items/D0010.md), a stored format, an
identifier or an address, and on every version once it has been published. A
change to such a thing keeps what worked working, or it says that it breaks
and how to move on. What has been published is not changed in place.
