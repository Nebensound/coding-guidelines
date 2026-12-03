<!-- Generated from pages-src/principles.md. Do not edit. -->

# Principles

What the rules are built on: the directions the organization has decided on,
which answer why the rules are as they are. A principle binds nothing by itself
and cannot be decided for a single change; a rule names the principles it rests
on, and its rationale says how.

## How to decide

The most general directions, which every other principle and every rule
follow.

### P0001 (intent-decides)

The stated intent decides what is correct, not what the code happens to do today.

- `status`: `active`

#### Explanation

Requirements, specifications and the agreed model of the [problem domain](items/D0002.md) say
how a product should behave. Existing code and its tests show how it behaves
now; they are evidence of that, not a source of rules. Where the intent is
unclear, it is asked for, not read back from the code or from its tests.

### P0026 (thought-through-first)

A design is thought through as a whole and written down before any of it is built.

- `status`: `active`

#### Explanation

The larger and the more critical a thing is, the more is decided before its
first line is written: what it is for, which parts it has and where one ends
and the next begins, what it must never do, and how it fails. The design is
tested against every case one can think of and recorded, as a specification
or as documented decisions. Critical infrastructure is not put up quickly to
see whether it holds. Thinking far and building little belong together: the
design covers the whole, and what is built of it follows [P0015 (simple)](items/P0015.md).

### P0015 (simple)

What is built is the simplest thing that fulfils its design, and of it only the part that is needed now.

- `status`: `active`

#### Explanation

This is about what is built, not about how far one thinks. The whole is
thought through first ([P0026 (thought-through-first)](items/P0026.md)); then the simplest thing that fulfils that
design is built, and only the parts needed now. What is foreseen but not
needed yet stands in the specification or in an issue, not in code: an
abstraction, an option or a piece of infrastructure built in advance has to
be carried by every later change. Simple means few parts, few special paths
and few ideas that a reader has to hold, not the least effort today.

### P0016 (explicit)

What one relies on is stated where it is used, and nothing is left to absence or to a default of something else.

- `status`: `active`

#### Explanation

This is the side of whoever uses something: a tool, a library, a platform, a
configuration. A setting that matters is stated where it applies, also where
it equals today's default, since a default of something else can change and a
reader should not have to know it. The same holds for data: a missing value,
an empty one and an unknown one are different things and do not stand in for
each other, and a step that had nothing to do says so. This does not speak
against defaults in what one offers to others ([P0027 (sensible-defaults)](items/P0027.md)).

### P0027 (sensible-defaults)

What is offered to others works with sensible defaults, and a default is a promise that changes only as a [breaking change](items/D0006.md).

- `status`: `active`

#### Explanation

This is the side of whoever offers something: a command line, an API, a
configuration. It asks its user only for what the user has to decide;
everything else has a default that is safe, that a user would expect, and
that is documented. A default is part of what others rely on, so changing it
is a [breaking change](items/D0006.md) ([P0014 (compatible-or-marked-break)](items/P0014.md)). The two sides belong together
([P0016 (explicit)](items/P0016.md)): the one that offers keeps its defaults, and the one that uses does
not lean on them where it matters.

### P0021 (standards-before-inventions)

An established standard or a maintained tool comes before an invention of one's own.

- `status`: `active`

#### Explanation

What others have agreed on and keep up is understood by more people, has been
tried by more uses and is maintained without the organization's work. An
invention of one's own is the answer only where nothing established fits the
need. The guidelines follow the same direction: where an established standard
says what a rule would say, the rule refers to it. Each library or tool taken
this way is a dependency, added on purpose and kept in sight ([P0012 (trusted-dependencies)](items/P0012.md)).

### P0023 (better-than-found)

Whatever is touched is left better than it was found, and what exists is not kept for its own sake.

- `status`: `active`

#### Explanation

A change that works in an area brings that area closer to the rules, without
rewriting what it has no reason to touch, and names what it improves like
everything else it brings ([P0013 (stated-and-complete)](items/P0013.md)). What exists has no weight of its own:
habit and existing code are no reason to keep a [deviation from a rule](items/D0009.md),
and a solution is not bent to keep what exists. A break of what others rely
on is right when it makes things much simpler, and it is made visibly
([P0014 (compatible-or-marked-break)](items/P0014.md)). The principle does not mean to overturn things constantly.

### P0022 (stricter-in-doubt)

Where two rules or two readings conflict, the stricter one holds.

- `status`: `active`

#### Explanation

The stricter one is the one that demands more: stronger types, narrower
access, more validation, more tests, fewer exceptions. It decides between
rules of the same standing and between two readings of one rule; an
obligation that binds from outside, such as the law, comes first in any case.

### P0010 (one-rule-per-kind)

A kind of problem is solved by one rule instead of special cases, and an exception stays as narrow as its case and names its reason.

- `status`: `active`

#### Explanation

Special cases pile up, and each has to be known to every later change; a rule
that removes the kind of problem has to be known once. An exception, a
[suppression](items/D0008.md) or a [deviation from a rule](items/D0009.md), covers only the
place or the case that needs it and says why where it stands. A second
exception of the same kind is a sign that the rule needs changing.

## How code is built

What the code itself is made of, and in which language.

### P0003 (modular)

Code is built from parts that each have one responsibility and a small, explicit interface.

- `status`: `active`

#### Explanation

Each part can be understood, tested and replaced on its own, and offers
others no more than they need. The most important case is the
[problem domain](items/D0002.md): its logic stays apart from the transport, interfaces,
storage and hardware around it, and dependencies point from that technology
toward the [problem domain](items/D0002.md), never the other way. The same holds at every
scale, from a function to a repository. A part exists where a responsibility
of its own exists, not for its own sake; few parts is what [P0015 (simple)](items/P0015.md) asks.

### P0024 (shared-once)

Logic that more than one project needs exists once, as a part that every project can use.

- `status`: `active`

#### Explanation

This is modularity ([P0003 (modular)](items/P0003.md)) beyond one project, and the counterpart for code
of what [P0009 (single-source)](items/P0009.md) says of facts. Before something generic is written, one looks
whether another project or a library already has it, and a second copy is the
signal to draw the part out. The shared part is public where it carries
nothing internal ([P0025 (open-by-default)](items/P0025.md)), because a public project cannot depend on a
private one. Mechanisms that several repositories need, such as a pipeline,
exist once in the same way.

### P0002 (validated-once)

A value is validated once, where it enters or is created, and from then on its type guarantees what it means.

- `status`: `active`

#### Explanation

A value from outside becomes a type of the [problem domain](items/D0002.md) at the
[system boundary](items/D0003.md); a value made inside is checked where it is made.
After that an invalid value or state cannot be represented, and no later code
checks again what the type already guarantees. Values that mean different
things have different types, even where they are stored alike.

### P0007 (logic-in-testable-code)

Logic lives in code that can be tested.

- `status`: `active`

#### Explanation

The templates of a user interface, lambdas in a device configuration, SQL kept
in strings, the function nodes of a flow editor, workflows and glue scripts
carry no logic of their own; they call code that is tested. A decision written
into such a place is proven only by running it, and everything that depends on
it carries what nobody tested.

### P0009 (single-source)

Every fact has one authoritative source, and every other place derives from it or refers to it.

- `status`: `active`

#### Explanation

Two copies of a fact drift apart, and then nobody knows which one holds. A
name for a thing of the [problem domain](items/D0002.md), a version, a rule, the help of
a command: each is written in one place, and the other places generate it from
there or link to it. This is about facts; code and mechanisms that several
projects need are the matter of [P0024 (shared-once)](items/P0024.md).

### P0017 (rust-first)

Rust is the language of choice, and another language needs a reason that lies in its target.

- `status`: `active`

#### Explanation

In Rust the organization's demands on types, on errors and on evidence from
what ships can be met without extra constructs and without risk left for
runtime. A reason that lies in the target is one of where the code runs and
what it has to work with: the platform, an ecosystem that exists only in
another language, or the system it has to fit into; habit and personal
preference are not such reasons. The choice is about what the organization
writes itself: a maintained tool or library in another language is used as
what it is ([P0021 (standards-before-inventions)](items/P0021.md)). The languages that keep their established areas are
named by the rules on the choice of a language, not here.

## Evidence

A fault is to be found early, and a result counts only where it was seen on
what ships, can be reproduced and is checked by a program where one can.

### P0004 (fail-early-and-loudly)

A fault shows itself at the earliest point that can detect it, and nothing fails in silence.

- `status`: `active`

#### Explanation

The earlier a fault shows, the cheaper it is to find its cause: a wrong type
when the code is compiled, not in a test; a wrong configuration when a service
or a device starts, not on a rare path months later. Silence is the worst way
to fail, because nobody looks for a fault that reported nothing: a swallowed
error, a stale reading passed on as current and a warning nobody has to act
on all fail in silence.

### P0005 (seen-working-as-shipped)

Code counts as working only once it has been seen to work, in the form in which it ships and under the conditions in which it runs.

- `status`: `active`

#### Explanation

Code that no test has run is code that nobody has seen work, whatever else is
known about it. A measure such as coverage shows what has not been seen; it
does not prove what has. Evidence holds only for what it was taken from: a
test of the source tree says little about the [release artifact](items/D0007.md)
installed outside it, and firmware is seen to work on the hardware it runs on.

### P0006 (same-result-everywhere)

The result of a check or a build follows from the state of the repository alone.

- `status`: `active`

#### Explanation

What a result depends on, such as the versions of the tools and of the
dependencies and their configuration, is fixed in the repository, so that a
developer's machine and the automation get the same result for the same
state. What depends on the network, the clock or a [credential](items/D0010.md) is not
part of such a result; it is run and reported apart from it.

### P0008 (programs-enforce)

What a program can check or enforce is left to a program, not to memory or to review.

- `status`: `active`

#### Explanation

A program applies a rule the same way every time and in every repository;
memory and attention do not. A formatter settles the layout, a type checker
what a value may be, a schema what a configuration may hold, and a protection
that every repository needs comes with it instead of with someone remembering
it. Review is kept for what no program can judge.

## Changes and what others rely on

How a change is cut and traced, and what it may do to what others already use.

### P0013 (stated-and-complete)

A change brings what it says, all of it, and nothing it does not say.

- `status`: `active`

#### Explanation

A change states its purpose and brings everything that purpose affects, such
as tests, documentation, schemas and configuration. The purpose may widen
while the change is worked on, for instance when the construct beneath a
fault proves wrong. Then the wider purpose gets its own issue and the change
names everything it brings; whether the parts land together, one after the
other or stacked on each other is decided by urgency and by what can be
reviewed. What a change improves beside its purpose ([P0023 (better-than-found)](items/P0023.md)) it names like
everything else it brings. The principle does not ask for the smallest
possible change.

### P0020 (traceable)

Every change and every decision can be traced to its reason.

- `status`: `active`

#### Explanation

From a line, a version or a setting one finds the change that brought it,
and from the change the issue or the decision that asked for it and the
reason given there. A decision that shapes later work, such as a choice of
architecture or a [deviation from a rule](items/D0009.md), is recorded with its reason
where the next reader will look for it.

### P0014 (compatible-or-marked-break)

What others rely on changes only compatibly, or visibly as a [breaking change](items/D0006.md).

- `status`: `active`

#### Explanation

Others rely on a [public API](items/D0005.md), an [interface contract](items/D0004.md), a stored
format, an identifier or an address. A change to such a thing keeps what
worked working, or it is a [breaking change](items/D0006.md) that says so and how to
move on. What is [published](items/D0001.md) is not changed at all ([P0018 (published-is-immutable)](items/P0018.md)).

### P0018 (published-is-immutable)

What is [published](items/D0001.md) is never changed; a correction is a new version.

- `status`: `active`

#### Explanation

Others may already depend on it, and changing it in place would let one name
mean two things. Where the correction breaks what others rely on, its new
version says so ([P0014 (compatible-or-marked-break)](items/P0014.md)).

### P0019 (repeatable)

An operation can be repeated without harm.

- `status`: `active`

#### Explanation

A write job, a synchronization or a migration that is interrupted, retried or
started twice leaves the same state as a single run; a message delivered twice
takes effect once, and a command sent to a device again does no more than the
first. So an operation can be retried, by a person or by automation, without
first finding out what the last attempt left behind.

## Openness, access and trust

What is written is open where nothing speaks against it; what can reach code,
data and [credentials](items/D0010.md) is kept as small as the work allows, and so is the code
that is trusted without being written here.

### P0025 (open-by-default)

What is written is public unless there is a reason to keep it private.

- `status`: `active`

#### Explanation

Not everything is public, but for everything that is written the question is
asked whether a reason speaks against it: internal knowledge, business rules,
[credentials](items/D0010.md), or data and contracts of others. Without such a reason
it is made public under a licence, and a part that is of use to others
becomes available to every project that way. Making the source public opens
no access: who may change it, and what it may reach, stays closed as [P0011 (least-access)](items/P0011.md)
says.

### P0011 (least-access)

Access is closed by default and opened only as far as a task needs.

- `status`: `active`

#### Explanation

This is about who and what may act and what they may reach: an endpoint asks
for authentication unless it is meant to be open, a database user or a device
holds only the rights it needs, a part of the code exposes no more than others
use, and [credentials](items/D0010.md) and [personal data](items/D0011.md) appear only where they
are needed. Automation is one more case: code that nobody has reviewed yet gets
no [credential](items/D0010.md) and no right to write. Whether work is made public is a
different question, which [P0025 (open-by-default)](items/P0025.md) answers.

### P0012 (trusted-dependencies)

A dependency is code that is trusted, so it is added on purpose and kept in sight.

- `status`: `active`

#### Explanation

Every library, base image, library of a firmware, external component of a
device configuration, tool and action that a repository uses runs with what the
repository can reach. It is added for what it brings and watched for new
versions and advisories for as long as it stays. This does not argue for
writing by hand what a maintained library or tool already does ([P0021 (standards-before-inventions)](items/P0021.md)); it
asks that each one is taken on purpose, so that their number stays small.
