<!-- Generated from pages-src/principles.md. Do not edit. -->

# Principles

What the rules are built on: the directions the organization has decided on,
which answer why the rules are as they are. They are an abstraction of the
guidelines for code of high quality, not rules: a principle binds nothing by
itself and cannot be decided for a single change. Most of them answer a
question that has two ends and say where between those ends the organization
stands. A rule names the principles it rests on, and its rationale says how.

## Deciding what to build

What is right, how far the design looks ahead, and where it is written down.

### P0001 (intent-over-existing)

The stated intent decides what is right; what exists is no reason in itself, and it is made better when it is touched, not rewritten for its own sake.

- `status`: `active`

#### Explanation

Between what is and what should be, the intent decides. It is stated in the
documentation ([P0015 (documentation-is-the-specification)](items/P0015.md)); existing code and its tests show how a thing behaves
now and are evidence of that, not a source of rules, and where the intent is
unclear it is asked for. The usual way is no reason either: nothing is kept
because it has always been done so, and a solution is not bent to keep what
exists. A break of what others rely on is right when it makes things much
simpler, and it is made visibly ([P0009 (whole-and-visible-change)](items/P0009.md)). What a change touches it brings
closer to the rules, without rewriting what it has no reason to touch; the
principle does not mean overturning things constantly.

### P0015 (documentation-is-the-specification)

The documentation is the specification: one text, written first and kept with the code, for those who use the thing and those who build it, with a marker wherever it describes what is not built yet.

- `status`: `active`

#### Explanation

Between describing afterwards and specifying apart, there is one text, not a
specification and a documentation that drift apart. It is written first, with
the thing and not after it, and says what the thing does: behaviour,
interfaces, formats, errors, guarantees, and the reasons of the decisions
behind them. The code is held to it and the tests are taken from it
([P0007 (proven)](items/P0007.md)); where code and text differ, the code is wrong, or the text is
changed on purpose in the same change ([P0009 (whole-and-visible-change)](items/P0009.md)). Wherever the text describes
what is not built yet, a marker stands at that place and points to its issue;
where no marker stands, the text is documented behaviour. It lives as near to
the code as the language allows, in the code itself where the language offers
it, never in a repository of its own, and serves those who use the thing and
those who build it. An issue specifies a change and is done with it; the
documentation specifies the state.

### P0002 (think-far-build-little)

A design is thought through for the future and written down first, and of it the simplest thing that fulfils it is built, and only the part that is needed now.

- `status`: `active`

#### Explanation

Between building without a design and building in advance, the design goes
far and the building stays small. The design comes first: what the thing is
for, its parts and where one ends and the next begins, what it must never do
and how it fails, tested against every case one can think of and written down
in the documentation ([P0015 (documentation-is-the-specification)](items/P0015.md)). Critical infrastructure is not put up quickly
to see whether it holds. Then the simplest thing that fulfils the design is
built, and only the parts needed now; the rest stays described, with its
marker, and is not in the code, and the design makes sure it will fit later.
Simple means few parts, few special paths and few ideas a reader has to hold,
not the least effort today.

## Building it

How code is cut into parts, held strict and kept lean, and what it is made
from.

### P0003 (one-responsibility)

Code is built from parts that each have one responsibility and a small interface, with the logic of the [problem domain](items/D0001.md) kept apart from the technology around it.

- `status`: `active`

#### Explanation

Between one block and splinters, a part exists where a responsibility of its
own exists, not for its own sake. Each part can be understood, tested and
replaced on its own and offers others no more than they need. Dependencies
point from the technology (transport, user interfaces, storage, hardware)
toward the [problem domain](items/D0001.md), never the other way. The same holds at
every scale, from a function to a repository.

### P0004 (once)

Every fact and every piece of logic exists once, across projects too, and is drawn out into a shared part when it is needed a second time.

- `status`: `active`

#### Explanation

Between copying and abstracting in advance, the second need is the signal.
Two copies drift apart: a fact, such as a name, a version, a rule or the help
of a command, is written in one place, and every other place derives from it
or refers to it. Before something generic is written, one looks whether
another project or a library already has it; logic is drawn out into a shared
part when it is needed a second time, not earlier. The shared part is public
where it carries nothing internal ([P0012 (open-source-closed-access)](items/P0012.md)), since a public project cannot
depend on a private one, and mechanisms that several repositories need exist
once in the same way.

### P0005 (solve-the-kind)

A kind of problem gets one general solution instead of a special case each, and an exception stays as narrow as its case and names its reason.

- `status`: `active`

#### Explanation

Between a special case for every problem and a solution more general than the
problem, the kind of problem at hand is solved. In code first: one mechanism
instead of a branch for every case, because special cases pile up and each
has to be known to every later change. An exception, a [suppression](items/D0007.md)
or a [deviation from a rule](items/D0008.md), covers only the place that needs it and
says why where it stands; a second exception of the same kind is a sign that
the solution needs changing.

### P0006 (strict-and-early)

Types guarantee what a value means, a fault shows itself as early and as loudly as it can, and in doubt the stricter reading holds.

- `status`: `active`

#### Explanation

Between tolerant and strict, the organization is strict. A value is validated
once, where it enters or is created, and from then on its type guarantees
what it means: an invalid state cannot be written down, and values that mean
different things have different types. The earlier a fault shows, the cheaper
its cause is found: when the code is compiled rather than in a test, when a
service or a device starts rather than on a rare path months later; nothing
fails in silence. Where two rules of the same standing or two readings of one
rule conflict, the one that demands more holds; an obligation from outside,
such as the law, comes first in any case.

### P0016 (efficient)

Efficiency is part of the design, and what is tuned beyond that is what has been measured.

- `status`: `active`

#### Explanation

Between waste and tuning too early, efficiency is designed in and tuning
follows measurement. Efficiency is part of quality and is thought of in the
design: the algorithm, the structure of the data, how often something runs,
and what it costs in time, memory, network and energy. What goes beyond that
is tuned where a measurement shows the need. It holds in every language, also
where the language does not give it for free.

### P0010 (adopt-before-inventing)

An established standard or a maintained tool comes before an invention of one's own, and each one taken is taken on purpose.

- `status`: `active`

#### Explanation

Between building it oneself and taking what exists, the organization takes
what exists, on purpose. What others agreed on and keep up is understood by
more people, tried by more uses and maintained without the organization's
work; an invention of one's own is the answer only where nothing
established fits. Each library, base image, component, tool and action taken
runs with what the repository can reach, so it is taken on purpose and
watched for as long as it stays, and their number stays small.

### P0011 (rust-first)

What the organization writes itself is written in Rust, unless the target demands another language.

- `status`: `active`

#### Explanation

In Rust the demands on types, on errors, on evidence from what ships and on
efficiency ([P0016 (efficient)](items/P0016.md)) are met without extra constructs. A reason that lies in
the target is the platform, an ecosystem that exists only in another
language, or the system the code has to fit into; habit and preference are
not. The principle is about what the organization writes itself: a
maintained tool in another language is used as what it is ([P0010 (adopt-before-inventing)](items/P0010.md)). The
languages that keep their established areas are named by the rules, not
here.

## Proving and running it

When something counts as working, and how it behaves once it runs.

### P0007 (proven)

Nothing counts as working until it is proven: all code is tested, in the form in which it ships, with the same result everywhere, and what a program can check is checked by a program.

- `status`: `active`

#### Explanation

Between trusting and proving, a sample and all of it, a person and a program,
the organization proves all of it, by a program where it can. Code that no
test has run is code nobody has seen work, so all code is tested, completely,
by tests that state behaviour taken from the intent ([P0001 (intent-over-existing)](items/P0001.md)); a measure such
as coverage shows what has not been seen and does not prove what has.
Evidence holds for what it was taken from: the [release artifact](items/D0006.md)
installed outside the source tree, firmware on the hardware it runs on. The
same state gives the same result on every machine, because what a result
depends on is fixed in the repository. Logic lives in code that can be
tested, not in the templates of a user interface, lambdas of a device
configuration, SQL kept in strings, function nodes of a flow editor,
workflows or glue scripts. What a program can check or enforce is left to a
program; review is kept for what no program can judge.

### P0013 (built-to-run)

What runs shows its state, fails into a safe one, can be repeated without harm, takes a step that cannot be undone last, and records data on purpose.

- `status`: `active`

#### Explanation

Between hoping it runs and expecting it to fail, the organization expects the
fault. A service, a job or a device shows whether it works, by a check that
means something and by reporting what failed. On a fault it goes into a state
that harms nothing, and there is a tried way back. An operation that is
interrupted, retried or started twice leaves the same state as one run. A
step that cannot be undone comes after everything that can be checked, with a
way back where one exists. For every kind of data it is decided what it is
for, how detailed it is, how long it is kept and who may see it: enough is
recorded to decide later and to find out what went wrong, nothing is hoarded
without a purpose, and [personal data](items/D0010.md) is the narrowest case.

## Changing it

What a change brings, and what it may do to what others use.

### P0009 (whole-and-visible-change)

A change brings all of what it says and can be traced to its reason; what others rely on changes compatibly or as a visible break, and what is [published](items/D0002.md) is never changed.

- `status`: `active`

#### Explanation

Between small and complete, and between stable and free to move, a change is
complete and moves only visibly. It states its purpose and brings everything
that purpose affects: tests, documentation, schemas, configuration. The
purpose may widen while it is worked on, for instance when the construct
beneath a fault proves wrong; then the wider purpose gets its issue, the
change names everything it brings, and whether the parts land together, one
after the other or stacked is decided by urgency and by what can be reviewed.
The smallest possible change is not the aim. From a line, a version or a
setting one finds the change, and from it the issue or decision and its
reason. What others rely on, such as a [public API](items/D0003.md), an
[interface contract](items/D0004.md), a stored format, an identifier, an address or a
default, keeps working, or the change is a [breaking change](items/D0005.md) that says
so and how to move on. What is [published](items/D0002.md) is not changed at all; a
correction is a new version.

### P0008 (explicit-and-defaults)

What one uses is used explicitly, and what one offers comes with sensible defaults that are kept like any other promise.

- `status`: `active`

#### Explanation

Between implicit and explicit, the answer depends on the side one is on.
Whoever uses a tool, a library, a platform or a configuration states a
setting that matters where it applies, also where it equals today's
default, since another's default can change; and a missing value, an empty
one and an unknown one are different things. Whoever offers a command line,
an API or a configuration asks a user only for what the user has to decide;
everything else has a default that is safe, expected and documented, and
changing it is a [breaking change](items/D0005.md) ([P0009 (whole-and-visible-change)](items/P0009.md)).

## For people and in the open

Who the work is written for, what is made public, and what stays closed.

### P0014 (made-for-people)

Code is written for the one who reads it next, and what a person uses is understandable, in their language and accessible.

- `status`: `active`

#### Explanation

Between writing for the machine and writing for people, the organization
writes for people. In code, names carry meaning and unit, one name stands for
one thing of the [problem domain](items/D0001.md), clarity comes before cleverness,
and a comment says why. What a person uses, a command line as much as a
screen, speaks that person's language, says what went wrong in words they
can act on, behaves as they would expect, and is accessible.

### P0012 (open-source-closed-access)

What is written is public unless a reason speaks against it, and access is closed unless a task needs it.

- `status`: `active`

#### Explanation

Between open and closed there are two questions, with opposite answers. For
everything that is written one asks whether a reason speaks against making it
public: internal knowledge, business rules, [credentials](items/D0009.md), data and
contracts of others. Without one it is made public under a licence, and so a
part of use to others is available to every project. Access is the other
question: an endpoint asks for authentication unless it is meant to be open,
a database user or a device holds only the rights it needs, a part of the
code exposes no more than others use, and code nobody has reviewed gets no
[credential](items/D0009.md) and no right to write. Making the source public opens no
access.
