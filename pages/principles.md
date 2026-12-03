<!-- Generated from pages-src/principles.md. Do not edit. -->

# Principles

Our rules are built on these principles. They record the directions we have
chosen and explain why the rules are the way they are. A principle is not a
rule: on its own it binds nothing, and it cannot be decided for a single
change. Most principles answer a question that has two extremes and say where
we stand between them. Each rule names the principles it rests on, and its
rationale says how.

## Deciding what to build

What counts as right, where we write it down, and how far ahead we design.

### P0001 (intent-over-existing)

The intent decides what is right, not what already exists, and we leave whatever we touch better than we found it.

- `status`: `active`

#### Explanation

When what the code does differs from what it should do, the intent wins. We
state the intent in the documentation ([P0015 (documentation-is-the-specification)](items/P0015.md)). Existing code and its tests
show how something behaves today. They are evidence of that behaviour, not a
source of rules. When the intent is unclear, we ask instead of guessing from
the code.

Habit is not a reason either. We do not keep something because we have always
done it that way, and we do not bend a solution to save what is already there.
We are willing to break something others rely on when that makes things much
simpler, as long as the break is visible ([P0009 (whole-and-visible-change)](items/P0009.md)).

This does not mean we keep rewriting. A change improves what it touches and
leaves the rest alone.

### P0015 (documentation-is-the-specification)

Our documentation is the specification: one text that we write first and keep with the code.

- `status`: `active`

#### Explanation

We keep one text, not a specification and separate documentation that drift
apart. This avoids two mistakes: documentation written after the fact, and a
specification kept somewhere else.

We write the text first, together with the thing it describes and not
afterwards. It says what the thing does: behaviour, interfaces, formats,
errors and guarantees, and the reasons for the decisions behind them. We hold
the code to it and derive the tests from it ([P0007 (proven)](items/P0007.md)). Where code and text
disagree, the code is wrong, unless we change the text on purpose in the same
change ([P0009 (whole-and-visible-change)](items/P0009.md)).

Wherever the text describes something we have not built yet, a marker at that
place points to the issue that will build it. Text without a marker describes
how the thing behaves today.

The text lives as close to the code as the language allows. Where the language
supports it, the text is in the code itself. It never lives in a repository of
its own. It serves both the people who use the thing and the people who build
it.

An issue specifies a change and is finished when the change is. The
documentation specifies the state.

### P0002 (think-far-build-little)

We design for the future and write the design down first; then we build the simplest thing that fulfils it, and only what we need now.

- `status`: `active`

#### Explanation

We think far ahead and build little. This keeps us from two mistakes: building
without a design, and building for needs we do not have yet.

The design comes first. It says what the thing is for, what its parts are and
where one ends and the next begins, what it must never do, and how it fails.
We test the design against every case we can think of and write it down in the
documentation ([P0015 (documentation-is-the-specification)](items/P0015.md)). We do not put up critical infrastructure quickly just
to see whether it holds.

Then we build the simplest thing that fulfils the design, and only the parts
we need now. The rest stays in the documentation, marked as not built yet. The
design makes sure it will fit later.

Simple means few parts, few special paths and few ideas a reader has to keep
in mind. It does not mean the least effort today.

## Building it

How we divide code into parts, keep it strict and efficient, and what we build
it from.

### P0003 (one-responsibility)

We build code from parts that each have one responsibility and a small interface, and we keep the logic of the [problem domain](items/D0001.md) apart from the technology around it.

- `status`: `active`

#### Explanation

We want neither one block that does everything nor a pile of fragments too
small to mean anything. A part exists because it has a responsibility of its
own. We can understand, test and replace each part on its own, and it shows
others only what they need.

The logic of the [problem domain](items/D0001.md) knows nothing about the technology
that carries it: transport, user interfaces, storage, hardware. The technology
side knows the domain and serves it. A request handler, a command line or a
hardware adapter only connects the two.

This holds at every scale, from a function to a repository.

### P0004 (once)

We write every fact and every piece of logic once, across projects too, and share it as soon as we need it a second time.

- `status`: `active`

#### Explanation

We neither copy nor abstract in advance. The second use is our signal. Before
that, we would be guessing what the other cases need. After that, two copies
start to drift apart.

We write a fact in one place: a name, a version, a rule, the help text of a
command. Every other place derives from it or points to it.

Before we write something generic, we check whether another project or a
library already has it. We make a shared part public whenever it contains
nothing internal ([P0012 (open-source-closed-access)](items/P0012.md)), because a public project cannot depend on a
private one. The same goes for mechanisms that several repositories need: we
build them once.

### P0005 (solve-the-kind)

We solve the kind of problem, not each case on its own, and we keep every exception narrow and give its reason.

- `status`: `active`

#### Explanation

We avoid two mistakes: a special case for every problem, and a solution more
general than the problem. We solve the kind of problem in front of us, no more
and no less.

In code this means one mechanism instead of a branch for each case. Special
cases pile up, and every later change has to know about each one.

An exception covers only the place that needs it and gives its reason right
there. This applies to a [suppression](items/D0007.md) as much as to a
[deviation from a rule](items/D0008.md). When we need a second exception of the same
kind, the solution itself has to change.

### P0006 (strict-and-early)

We let types guarantee what a value means, we make faults show up as early and as loudly as possible, and when in doubt we take the stricter reading.

- `status`: `active`

#### Explanation

Between tolerant and strict, we choose strict.

We validate a value once, where it enters the program or is created. From then
on, its type guarantees what it means. An invalid state cannot be represented,
and values that mean different things have different types.

The earlier a fault shows up, the cheaper it is to find its cause. We want it
at compile time rather than in a test, and when a service or a device starts
rather than on a rare path months later. Nothing fails silently.

When two rules of equal standing conflict, or one rule can be read in two
ways, the stricter one applies. An outside obligation such as the law always
comes first.

### P0016 (efficient)

We make efficiency part of the design, and beyond that we tune only what we have measured.

- `status`: `active`

#### Explanation

We avoid two mistakes: waste, and tuning too early.

Efficiency is part of quality, and we think about it in the design: the
algorithm, the data structures, how often something runs, and what it costs in
time, memory, network traffic and energy. Beyond that, we tune where a
measurement shows the need.

This holds in every language, including those that do not make efficiency the
default.

### P0010 (adopt-before-inventing)

We prefer an established standard or a maintained tool to building our own, and we adopt each one deliberately.

- `status`: `active`

#### Explanation

Between building something ourselves and taking what exists, we take what
exists, but we do it deliberately.

What others have agreed on and keep maintaining is understood by more people
and tested by more use, and it costs us no maintenance work. We build our own
only where nothing established fits.

Adopting something is still a decision. Every library, base image, component,
tool and action we adopt runs with the same access as our own code. So we
choose each one for a reason, keep an eye on it for as long as we use it, and
keep their number small.

### P0011 (rust-first)

We write our own code in Rust unless the target demands another language.

- `status`: `active`

#### Explanation

Rust gives us much of what the other principles ask for without extra
machinery: types that carry meaning and errors that cannot be silently ignored
([P0006 (strict-and-early)](items/P0006.md)), and efficiency ([P0016 (efficient)](items/P0016.md)).

A reason for another language has to come from the target: the platform, an
ecosystem that exists only in that language, or a system our code has to fit
into. Habit and preference are not reasons.

The principle is about the code we write ourselves. A maintained tool written
in another language is still the right choice ([P0010 (adopt-before-inventing)](items/P0010.md)). The rules, not this
principle, name the languages that keep their established areas.

## Proving and running it

When we count something as working, and how it behaves in operation.

### P0007 (proven)

We count nothing as working until we have proven it: we test all code, in the form in which it ships, with the same result everywhere, and we let a program check whatever a program can check.

- `status`: `active`

#### Explanation

We make three choices here: proof over trust, all of the code over a sample,
and a program over a person wherever a program can do the job.

Code that no test has run is code nobody has seen work. So we test all code,
with tests that state the behaviour the intent calls for ([P0001 (intent-over-existing)](items/P0001.md)). A measure
such as coverage shows us what we have not exercised. It does not prove that
the rest is right.

Evidence only counts for the thing we took it from. So we test the
[release artifact](items/D0006.md) installed outside the source tree, and firmware on
the hardware it runs on. The same state gives the same result on every
machine, because we pin everything a result depends on in the repository.

We put logic where we can test it. That rules out the templates of a user
interface, the lambdas of a device configuration, SQL kept in strings, the
function nodes of a flow editor, workflows and glue scripts.

Whatever a program can check or enforce, we leave to a program. We keep review
for what no program can judge.

### P0013 (built-to-run)

We build what runs so that it reports its state, fails safe, can be repeated without harm and takes any irreversible step last, and we record data deliberately.

- `status`: `active`

#### Explanation

We assume that things fail, instead of hoping that they will run.

A service, a job or a device shows whether it is working. It does this through
a check that means something and by reporting what failed. When a fault
occurs, it moves to a state that does no harm, and we have a tested way back.
An operation that is interrupted, retried or started twice leaves the same
state as a single run. A step that cannot be undone comes after everything we
can check beforehand, and we keep a way back wherever one exists.

For every kind of data we decide four things: what it is for, how detailed it
is, how long we keep it and who may see it. We record enough to make decisions
later and to find out what went wrong, and we hoard nothing without a purpose.
[Personal data](items/D0010.md) is the strictest case.

## Changing it

What a change has to deliver, and what it may do to things others rely on.

### P0009 (whole-and-visible-change)

We make each change complete and traceable to its reason, we change what others rely on compatibly or as a visible break, and we never change what is [published](items/D0002.md).

- `status`: `active`

#### Explanation

We make two choices here: complete over small, and stable over free to move.
When we do move, we make it visible.

A change states its purpose and brings everything that purpose affects: tests,
documentation, schemas, configuration. The purpose may grow while we work, for
example when the design underneath a bug turns out to be wrong. The wider
purpose then gets its own issue, and the change names everything it contains.
Whether the parts land together, one after another or as a stack depends on
how urgent they are and on what we can still review. The smallest possible
change is not the goal.

We can trace every change. A line, a version or a setting leads to the change,
and the change leads to the issue or decision behind it.

What others rely on keeps working: a [public API](items/D0003.md), an
[interface contract](items/D0004.md), a stored format, an identifier, an address, a
default. If it cannot keep working, the change is a [breaking change](items/D0005.md)
that says so and says how to move on. We never change what is
[published](items/D0002.md). A correction is a new version.

### P0008 (explicit-and-defaults)

We state explicitly what we rely on, and we give what we offer sensible defaults and keep them like any other promise.

- `status`: `active`

#### Explanation

Whether to be implicit or explicit depends on which side of an interface we
are on.

When we use a tool, a library, a platform or a configuration format, we state
every setting that matters, in the place where it applies. We do this even
when the setting equals today's default, because someone else's default can
change. A missing value, an empty value and an unknown value are three
different things.

When we offer a command line, an API or a configuration format, we ask users
only for what they have to decide. Everything else gets a default that is
safe, unsurprising and documented. Changing that default is a
[breaking change](items/D0005.md) ([P0009 (whole-and-visible-change)](items/P0009.md)).

## For people and in the open

Who we write for, what we make public, and what stays closed.

### P0014 (made-for-people)

We write code for the next person who reads it, and we make what people use understandable, accessible and in their language.

- `status`: `active`

#### Explanation

People read code far more often than they write it. So we write it for them,
not for the machine. Names carry meaning and units, one name stands for one
thing in the [problem domain](items/D0001.md), clarity beats cleverness, and a comment
says why.

The same goes for everything a person uses, a command line as much as a
screen. It speaks that person's language, explains what went wrong in words
they can act on, behaves the way they expect, and is accessible.

### P0012 (open-source-closed-access)

We make what we write public unless there is a reason not to, and we keep access closed unless a task needs it.

- `status`: `active`

#### Explanation

Open or closed is two questions for us, and they have opposite defaults.

The first is about what we write. For each piece we ask whether there is a
reason not to publish it: internal knowledge, business rules,
[credentials](items/D0009.md), or other people's data and contracts. If there is none,
we publish it under a licence, so that a part that is useful to others is
available to every project.

The second is about access. An endpoint requires authentication unless it is
meant to be open. A database user or a device holds only the rights it needs.
A part of the code exposes only what others use. Code that nobody has reviewed
gets no [credential](items/D0009.md) and no write access.

Publishing the source does not open any access.
