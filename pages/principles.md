<!-- Generated from pages-src/principles.md. Do not edit. -->

# Principles

The principles are what the rules are built on. They record the directions the
organization has chosen and explain why the rules are the way they are. A
principle is not a rule: on its own it binds nothing, and it cannot be decided
for a single change. Most principles answer a question that has two extremes
and say where between them the organization stands. Each rule names the
principles it rests on, and its rationale says how.

## Deciding what to build

What counts as right, where it is written down, and how far ahead the design
looks.

### P0001 (intent-over-existing)

The stated intent decides what is right: what already exists is no argument in itself, and it is improved whenever it is touched rather than rewritten for its own sake.

- `status`: `active`

#### Explanation

When what the code does and what it should do differ, the intent wins. The
intent is stated in the documentation ([P0015 (documentation-is-the-specification)](items/P0015.md)). Existing code and its tests
show how something behaves today; they are evidence of that behaviour, not a
source of rules. Where the intent is unclear, the answer is to ask, not to
infer it from the code.

Habit is no argument either. Nothing is kept because it has always been done
that way, and a solution is not bent out of shape to preserve what is already
there. Breaking something others rely on is justified when it makes things
substantially simpler, as long as the break is visible ([P0009 (whole-and-visible-change)](items/P0009.md)).

This is not a call to keep rewriting. A change brings what it touches closer
to the rules and leaves alone what it has no reason to touch.

### P0015 (documentation-is-the-specification)

The documentation is the specification: one text, written first and kept with the code.

- `status`: `active`

#### Explanation

There is one text, not a specification and separate documentation that drift
apart. It avoids two failures: documentation written after the fact, and a
specification kept somewhere else.

The text is written first, together with the thing it describes and not after
it. It says what the thing does: behaviour, interfaces, formats, errors and
guarantees, and the reasons for the decisions behind them. The code is held
to it, and the tests are derived from it ([P0007 (proven)](items/P0007.md)). Where code and text
disagree, the code is wrong, unless the text is deliberately changed in the
same change ([P0009 (whole-and-visible-change)](items/P0009.md)).

Wherever the text describes something that is not built yet, a marker at that
place points to the issue that will build it. Text without a marker is
documented behaviour.

The text lives as close to the code as the language allows, in the code
itself where the language supports that, and never in a repository of its
own. It serves both those who use the thing and those who build it.

An issue specifies a change and is finished when the change is. The
documentation specifies the state.

### P0002 (think-far-build-little)

A design is thought through for the future and written down first; what is built is the simplest thing that fulfils it, and only the part needed now.

- `status`: `active`

#### Explanation

The design looks far ahead and the build stays small. This avoids two
failures: building without a design, and building for needs that have not
arrived.

The design comes first. It says what the thing is for, what its parts are and
where one ends and the next begins, what it must never do, and how it fails.
It is tested against every case anyone can think of and written down in the
documentation ([P0015 (documentation-is-the-specification)](items/P0015.md)). Critical infrastructure in particular is not put up
quickly to see whether it holds.

Then the simplest thing that fulfils the design is built, and only the parts
needed now. The rest stays in the documentation, marked as not yet built, and
the design ensures that it will fit when its time comes.

Simple means few parts, few special paths and few ideas a reader has to keep
in mind. It does not mean whatever takes the least effort today.

## Building it

How code is divided into parts, kept strict and efficient, and what it is built
from.

### P0003 (one-responsibility)

Code is built from parts that each have one responsibility and a small interface, with the logic of the [problem domain](items/D0001.md) kept apart from the technology around it.

- `status`: `active`

#### Explanation

The two failures are a single block that does everything and a scatter of
fragments too small to mean anything. A part exists where there is a
responsibility of its own, not for the sake of having parts. Each part can be
understood, tested and replaced on its own, and it exposes no more than
others need.

The logic of the [problem domain](items/D0001.md) knows nothing about the technology
that carries it: transport, user interfaces, storage, hardware. The
technology side knows the domain and serves it. A request handler, a command
line or a hardware adapter only connects the two.

The same holds at every scale, from a function to a repository.

### P0004 (once)

Every fact and every piece of logic exists once, across projects too, and is moved into a shared part when it is needed a second time.

- `status`: `active`

#### Explanation

The two failures are copying and abstracting in advance. The signal to act is
the second use. Not earlier, because an abstraction built on a single case
has to guess at the others. Not later, because two copies drift apart.

A fact, such as a name, a version, a rule or the help text of a command, is
written in one place. Every other place derives from it or refers to it.

Before something generic is written, it is worth checking whether another
project or a library already has it. A shared part is public wherever it
contains nothing internal ([P0012 (open-source-closed-access)](items/P0012.md)), because a public project cannot depend
on a private one. Mechanisms that several repositories need follow the same
principle: they exist once.

### P0005 (solve-the-kind)

A kind of problem gets one general solution rather than a special case for each instance, and an exception stays as narrow as its case and states its reason.

- `status`: `active`

#### Explanation

The two failures are a special case for every problem and a solution more
general than the problem. What gets solved is the kind of problem at hand, no
more and no less.

In code this means one mechanism instead of a branch per case. Special cases
accumulate, and every later change has to know about each of them.

An exception, whether a [suppression](items/D0007.md) or a
[deviation from a rule](items/D0008.md), covers only the place that needs it and gives
its reason right there. A second exception of the same kind is a sign that
the solution itself needs to change.

### P0006 (strict-and-early)

Types guarantee what a value means, a fault shows itself as early and as loudly as possible, and when in doubt the stricter reading applies.

- `status`: `active`

#### Explanation

Between tolerant and strict, the choice is strict.

A value is validated once, where it enters the program or is created. From
then on its type guarantees what it means: an invalid state cannot be
represented, and values that mean different things have different types.

The earlier a fault shows, the cheaper it is to find its cause: at compile
time rather than in a test, when a service or a device starts rather than on
a rare path months later. Nothing fails silently.

Where two rules of equal standing, or two readings of one rule, conflict, the
more demanding one applies. An outside obligation such as the law takes
precedence in every case.

### P0016 (efficient)

Efficiency is part of the design, and tuning beyond that follows measurement.

- `status`: `active`

#### Explanation

The two failures are waste and tuning too early.

Efficiency is part of quality and belongs in the design: the algorithm, the
data structures, how often something runs, and what it costs in time, memory,
network traffic and energy. Beyond that, tuning happens where a measurement
shows the need.

This holds in every language, including those that do not make efficiency the
default.

### P0010 (adopt-before-inventing)

An established standard or a maintained tool is preferred over a home-grown solution, and whatever is adopted is adopted deliberately.

- `status`: `active`

#### Explanation

Between building in-house and taking what exists, the choice is to take what
exists, but deliberately.

What others have agreed on and keep maintaining is understood by more people,
tested by more use and maintained without effort from the organization. A
home-grown solution is the answer only where nothing established fits.

Adopting something is still a decision. Every library, base image, component,
tool and action that is adopted runs with the same access as the code that
uses it. So each one is chosen for a reason and watched for as long as it
stays, and their number is kept small.

### P0011 (rust-first)

What the organization writes itself is written in Rust, unless the target demands another language.

- `status`: `active`

#### Explanation

Rust provides, without extra machinery, much of what the other principles ask
for: types that carry meaning and errors that cannot be silently ignored
([P0006 (strict-and-early)](items/P0006.md)), and efficiency ([P0016 (efficient)](items/P0016.md)).

A reason for another language lies in the target: the platform, an ecosystem
that exists only in that language, or a system the code has to fit into.
Habit and preference are not reasons.

The principle covers what the organization writes itself. A maintained tool
written in another language is simply used ([P0010 (adopt-before-inventing)](items/P0010.md)). The rules, not this
principle, name the languages that keep their established areas.

## Proving and running it

When something counts as working, and how it behaves in operation.

### P0007 (proven)

Nothing counts as working until it is proven: all code is tested, in the form in which it ships, with the same result everywhere, and what a program can check is checked by a program.

- `status`: `active`

#### Explanation

Three choices are made here: proof over trust, all of the code over a sample,
and a program over a person wherever a program can do the job.

Code that no test has run is code nobody has seen work. So all code is
tested, by tests that state the behaviour the intent calls for ([P0001 (intent-over-existing)](items/P0001.md)). A
measure such as coverage shows what has not been exercised; it does not prove
that what was exercised is right.

Evidence holds only for the thing it was taken from: the
[release artifact](items/D0006.md) installed outside the source tree, the firmware on
the hardware it runs on. The same state gives the same result on every
machine, because everything a result depends on is pinned in the repository.

Logic belongs in code that can be tested, not in the templates of a user
interface, the lambdas of a device configuration, SQL kept in strings, the
function nodes of a flow editor, workflows or glue scripts.

Whatever a program can check or enforce is left to a program. Review is
reserved for what no program can judge.

### P0013 (built-to-run)

What runs reports its state, fails safe, can be repeated without harm, takes any irreversible step last, and records data deliberately.

- `status`: `active`

#### Explanation

The assumption is that things fail, not that they will probably run.

A service, a job or a device shows whether it is working, through a check
that means something and by reporting what failed. When a fault occurs, it
moves to a state that does no harm, and there is a tested way back. An
operation that is interrupted, retried or started twice leaves the same state
as a single run. A step that cannot be undone comes after everything that can
be checked beforehand, with a way back wherever one exists.

For every kind of data, four things are decided: what it is for, how detailed
it is, how long it is kept and who may see it. Enough is recorded to make
decisions later and to find out what went wrong; nothing is hoarded without a
purpose. [Personal data](items/D0010.md) is the strictest case.

## Changing it

What a change has to deliver, and what it may do to things others rely on.

### P0009 (whole-and-visible-change)

A change delivers everything its purpose requires and can be traced to its reason; what others rely on changes compatibly or as a visible break, and what is [published](items/D0002.md) is never changed.

- `status`: `active`

#### Explanation

Two choices are made here: complete over small, and stable over free to move,
with every move made visible.

A change states its purpose and brings everything that purpose affects:
tests, documentation, schemas, configuration. The purpose may grow during the
work, for example when the design underneath a bug turns out to be wrong. The
wider purpose then gets its own issue, and the change names everything it
contains. Whether the parts land together, one after another or as a stack
depends on urgency and on what can still be reviewed. The smallest possible
change is not the goal.

Every change can be traced: from a line, a version or a setting to the
change, and from the change to the issue or decision behind it.

What others rely on keeps working: a [public API](items/D0003.md), an
[interface contract](items/D0004.md), a stored format, an identifier, an address, a
default. Otherwise the change is a [breaking change](items/D0005.md) that says so and
says how to move on. What is [published](items/D0002.md) is not changed at all; a
correction is a new version.

### P0008 (explicit-and-defaults)

Whatever is relied on is stated explicitly, and whatever is offered comes with sensible defaults that are kept like any other promise.

- `status`: `active`

#### Explanation

Whether implicit or explicit is right depends on the side of the interface.

Whoever uses a tool, a library, a platform or a configuration format states
every setting that matters, in the place where it applies, even when it
equals today's default, because someone else's default can change. A missing
value, an empty value and an unknown value are three different things.

Whoever offers a command line, an API or a configuration format asks users
only for what they have to decide. Everything else has a default that is
safe, unsurprising and documented, and changing that default is a
[breaking change](items/D0005.md) ([P0009 (whole-and-visible-change)](items/P0009.md)).

## For people and in the open

Who the work is written for, what is made public, and what stays closed.

### P0014 (made-for-people)

Code is written for the next person who reads it, and what a person uses is understandable, accessible and in their language.

- `status`: `active`

#### Explanation

Code is read by people far more often than it is written, and it is written
for them, not for the machine. Names carry meaning and units, one name stands
for one thing in the [problem domain](items/D0001.md), clarity beats cleverness, and a
comment says why.

The same goes for anything a person uses, a command line as much as a screen.
It speaks that person's language, explains what went wrong in words they can
act on, behaves the way they would expect, and is accessible.

### P0012 (open-source-closed-access)

What is written is public unless there is a reason against it, and access is closed unless a task needs it.

- `status`: `active`

#### Explanation

Open or closed is two questions here, with opposite defaults.

The first is about what is written. For each piece, the question is whether
there is a reason not to publish it: internal knowledge, business rules,
[credentials](items/D0009.md), or other parties' data and contracts. If there is none,
it is published under a licence, so that a part useful to others is available
to every project.

The second is about access. An endpoint requires authentication unless it is
meant to be open. A database user or a device holds only the rights it needs.
A part of the code exposes no more than others use. Code that nobody has
reviewed gets no [credential](items/D0009.md) and no write access.

Publishing the source opens no access.
