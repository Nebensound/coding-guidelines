<!-- Generated from pages-src/definitions.md. Do not edit. -->

# Definitions

The terms that rules of several topics use, in the meaning these guidelines
give them. A rule links each such term to its definition; a term that only one
topic uses is defined with that topic.

## Changes and code

What a change is, when something counts as published, and which code the rules
about code mean.

### D0001 (change)

**change**: One proposed step of a repository: the edits that one pull request brings into
its base branch, taken as a whole. Where no pull request is used, the commits
that one push brings.

- `status`: `active`

### D0004 (published)

**published**: Made available for others to use under a version that names it, such as a
release, a package in a registry or a container image under a tag. A branch
or an open pull request is not published.

- `status`: `active`

### D0002 (own-code)

**own code**: Code written and maintained by hand by those who work on a repository, as
opposed to code that a program generates and to third-party code taken over
unchanged, even when those are committed.

- `status`: `active`

### D0003 (production-code)

**production code**: [Own code](items/D0002.md) other than tests and the data they use: the code of what a
repository ships, and the code that does the repository's own work, such as
its [repository tasks](items/D0005.md) and the scripts of its automation.

- `status`: `active`

### D0005 (repository-task)

**repository task**: A program that does work for one repository itself, such as generating files,
checking that they are current or preparing a release, and that is not part
of what the repository ships.

- `status`: `active`

## Domain and interfaces

The subject of a product, where its data crosses into and out of it, and what
others rely on there.

### D0006 (domain)

**domain**: The subject a product deals with: its things, its rules and the words for
them, as opposed to the technology that carries it, such as transport, user
interfaces, storage and hardware. It is not a domain name of the network.

- `status`: `active`

### D0007 (system-boundary)

**system boundary**: A place where data enters or leaves a program: a request or a response, a
file, the environment, a command line, a database, a device or another
service.

- `status`: `active`

### D0008 (open-boundary)

**open boundary**: A [system boundary](items/D0007.md) whose [contract](items/D0010.md) deliberately admits values
that the program cannot know in advance, such as fields or values of an
enumeration that another party may add later.

- `status`: `active`

### D0009 (escape-hatch)

**escape hatch**: A type or an operation that lets a value through without the type checker
knowing what it is: a dynamic type such as `any` or `Any`, a general
`object`, an unstructured map or JSON value, or an unchecked cast.

- `status`: `active`

### D0010 (contract)

**contract**: What the two sides of an interface agree to rely on: the requests and
responses, the fields, the values and the errors that each side may send and
expect. An agreement in law is called a legal contract.

- `status`: `active`

### D0011 (public-api)

**public API**: The part of a library, a service or a program that code or people outside it
use: the items a library exports, the endpoints of a service, the commands and
options of a command line. Public means usable from outside that piece of
software, not visible on the internet.

- `status`: `active`

### D0012 (breaking-change)

**breaking change**: A [change](items/D0001.md) after which something that worked before it no longer works
without being changed itself: code that uses a [public API](items/D0011.md), data that
was stored, or a configuration that was accepted.

- `status`: `active`

## What ships

What a build makes, and the first test of it.

### D0013 (artifact)

**artifact**: What a build makes from the source to be shipped, such as a package, a
binary, a container image, a firmware image or a rendered document. Files
that a run keeps only for itself, such as logs or coverage reports, are not
artifacts.

- `status`: `active`

### D0014 (smoke-test)

**smoke test**: A short test of a finished [artifact](items/D0013.md), started the way it runs in
production, that shows that it starts and does at least one thing that
matters, not only that a process is running.

- `status`: `active`

## Exceptions

The two ways something is left out on purpose: a finding of a tool, and a rule.

### D0015 (suppression)

**suppression**: A marker in code or in the configuration of a tool that keeps a formatter, a
linter, a type checker or a coverage measurement from reporting what it would
report otherwise.

- `status`: `active`

### D0016 (deviation)

**deviation**: A deliberate decision that a repository, or a part of it, does not meet a rule
of these guidelines that applies to it. A deviation concerns a rule; a
[suppression](items/D0015.md) concerns a finding of a tool.

- `status`: `active`

## Sensitive data

Data whose reach the rules keep small.

### D0017 (secret)

**secret**: A value that grants access or proves an identity, such as a password, a token
or a private key. The word means the value, wherever it is kept, not only an
entry in the store of secrets of a platform.

- `status`: `active`

### D0018 (personal-data)

**personal data**: Any information relating to an identified or identifiable natural person, as
Article 4(1) of the General Data Protection Regulation (Regulation (EU)
2016/679) defines it. A person can be identifiable through data that points
to them only together with other data, such as the address of a device.

- `status`: `active`
