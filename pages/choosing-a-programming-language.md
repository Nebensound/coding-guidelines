<!-- Generated from pages-src/choosing-a-programming-language.md. Do not edit. -->

# Choosing a programming language

In which [programming language](items/D0013.md) we write a new [component](items/D0016.md):
Rust, with the areas named where another choice is established, and the
reasons that count for anything else.

## Rust first

We write a new [component](items/D0016.md) in Rust. The choice is made for each
component, so one repository can hold components in several
[programming languages](items/D0013.md).

### R0045 (rust-for-new-components)

We write a new [component](items/D0016.md) in Rust.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `repositories`: `own`
- `applies-when`: A change starts a new [component](items/D0016.md).
- Overridden by: [R0046 (typescript-for-web-front-ends)](items/R0046.md), [R0047 (c-for-target-hardware)](items/R0047.md), [R0050 (python-for-its-libraries)](items/R0050.md)
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0011 (rust-first)](items/P0011.md), [P0006 (strict-and-early)](items/P0006.md)

#### Explanation

The [programming language](items/D0013.md) is chosen for each [component](items/D0016.md), not
for the repository it lives in. The rule is about code we write ourselves; a
maintained tool in another [programming language](items/D0013.md) is still the right
choice ([P0010 (adopt-before-inventing)](items/P0010.md)). The rules after this one name the areas where another
choice is established.

#### Rationale

Rust gives us what the principles ask for without extra machinery: types that
carry meaning, errors that cannot be ignored silently, and a program that
behaves in production as it did in the test. Every further
[programming language](items/D0013.md) is one more toolchain, one more set of checks
and one more thing every reader has to know.

### R0052 (several-programming-languages-in-a-repository)

We may keep [components](items/D0016.md) in different [programming languages](items/D0013.md) in one repository.

- `level`: `permitted`
- `status`: `active`
- `addressee`: `repository`
- `repositories`: `own`
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0011 (rust-first)](items/P0011.md)

#### Explanation

A product with a server in Rust and a front end in TypeScript can live in one
repository. Each [component](items/D0016.md) follows the rules of its own
[programming language](items/D0013.md).

#### Rationale

What belongs together stays together. [R0045 (rust-for-new-components)](items/R0045.md) is about components, not
repositories.

## Where another choice is established

In some areas another [programming language](items/D0013.md) is the established choice:
a web front end, firmware, the database, the glue of a continuous integration
(CI) job, and fields whose libraries exist only for Python. Any other choice,
in these areas as well, is a [deviation from a rule](items/D0008.md), and the last rule
says which reasons count for it.

### R0046 (typescript-for-web-front-ends)

We may write a web front end in TypeScript or JavaScript, with HTML and CSS.

- `level`: `permitted`
- `status`: `active`
- `addressee`: `change`
- `repositories`: `own`
- `applies-when`: A change starts a new [component](items/D0016.md) that runs in a browser and is written
  in TypeScript or JavaScript.
- `overrides`: [R0045 (rust-for-new-components)](items/R0045.md)
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0011 (rust-first)](items/P0011.md)

#### Explanation

What runs in a browser is written in what browsers run. Code of the same
product that runs on a server is a [component](items/D0016.md) of its own, and [R0045 (rust-for-new-components)](items/R0045.md)
applies to it.

#### Rationale

Browsers run JavaScript. No other choice has the tools, the libraries and the
people who know them.

### R0047 (c-for-target-hardware)

We may write code for target hardware in C or C++ with PlatformIO, or as a configuration of ESPHome.

- `level`: `permitted`
- `status`: `active`
- `addressee`: `change`
- `repositories`: `own`
- `applies-when`: A change starts a new [component](items/D0016.md) that runs on a microcontroller and is
  written in C or C++ with PlatformIO or as a configuration of ESPHome.
- `overrides`: [R0045 (rust-for-new-components)](items/R0045.md)
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0011 (rust-first)](items/P0011.md)

#### Explanation

The microcontrollers we build for, their software development kits and their
libraries are written in C and C++. PlatformIO builds such code and loads it
onto the device. ESPHome describes a device as a configuration and generates
the code from it.

#### Rationale

The platform decides here, which is the reason [P0011 (rust-first)](items/P0011.md) names first. Another
choice would mean working without the tools and libraries of the vendor.

### R0048 (sql-for-databases)

We may write database schemas, queries and migrations in SQL.

- `level`: `permitted`
- `status`: `active`
- `addressee`: `change`
- `repositories`: `own`
- `applies-when`: The code is a database schema, a query or a migration.
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0011 (rust-first)](items/P0011.md), [P0010 (adopt-before-inventing)](items/P0010.md)

#### Explanation

SQL is what the database runs. The [component](items/D0016.md) that uses the database
is written in its own [programming language](items/D0013.md).

#### Rationale

A schema or a migration in the database's own form can be read, checked and
run by the tools of the database. Everybody who works with the database can
read it.

### R0049 (shell-for-ci-glue)

We may write the glue between the steps of a CI job in shell.

- `level`: `permitted`
- `status`: `active`
- `addressee`: `change`
- `repositories`: `own`
- `applies-when`: The code only joins the steps of a CI job and holds no logic of its own.
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0011 (rust-first)](items/P0011.md)

#### Explanation

In a continuous integration (CI) job, glue calls one program after another and
passes on what they return. As soon as a script decides something, the
condition no longer holds, and this rule does not permit it. Logic that
becomes a new [component](items/D0016.md) falls under [R0045 (rust-for-new-components)](items/R0045.md).

#### Rationale

A CI job is a list of commands, and a line of shell is its natural form. Logic
in shell is neither typed nor tested.

### R0050 (python-for-its-libraries)

We may write a [component](items/D0016.md) in Python.

- `level`: `permitted`
- `status`: `active`
- `addressee`: `change`
- `repositories`: `own`
- `applies-when`: A change starts a new [component](items/D0016.md) in Python, the libraries that its
  [problem domain](items/D0001.md) needs exist only for Python, and using them from Rust
  would cost more than it gains.
- `overrides`: [R0045 (rust-for-new-components)](items/R0045.md)
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0011 (rust-first)](items/P0011.md), [P0010 (adopt-before-inventing)](items/P0010.md)

#### Explanation

The condition names two things about the libraries, and both have to hold.
Familiarity with Python, or code that exists already, does not meet it;
[R0051 (reasons-for-another-programming-language)](items/R0051.md) says so for every other choice too.

#### Rationale

Some fields have their libraries in Python alone. Writing them again would
cost more than the [component](items/D0016.md) is worth.

### R0051 (reasons-for-another-programming-language)

We give as the reason for any other [programming language](items/D0013.md) only the target platform, the libraries that exist, what operation needs, or a constraint of integration.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `repositories`: `own`
- `applies-when`: A change starts a new [component](items/D0016.md) in a [programming language](items/D0013.md)
  that none of these rules names for it.
- `existing`: `exempt`
- `enforced-by`: `review`
- `principles`: [P0011 (rust-first)](items/P0011.md)

#### Explanation

A choice that no rule here names is a [deviation from a rule](items/D0008.md), and
this rule says which reasons it may give. Habit, code from somebody else that
exists already, and personal preference are not reasons.

#### Rationale

A reason that comes from the target can be checked by somebody else; a
preference cannot. It also brings a toolchain that everybody after us has to
keep.
