<!-- Generated from pages-src/definitions.md. Do not edit. -->

# Definitions

The terms that the principles use and that could be read in two ways, in the
meaning these guidelines give them. Every text of the guidelines that uses
such a term links it here. A term that only rules use is defined by the change
that brings the first of those rules.

## The problem and its interfaces

The subject of a product, where its data crosses into and out of it, and what
others rely on there.

### D0002 (problem-domain)

**problem domain**: The subject a product deals with: its things, its rules and the words for
them, as opposed to the technology that carries it, such as transport, user
interfaces, storage and hardware.

- `status`: `active`

### D0003 (system-boundary)

**system boundary**: A place where data enters or leaves a program: a request or a response, a
file, the environment, a command line, a database, a device or another
service.

- `status`: `active`

### D0004 (interface-contract)

**interface contract**: What the two sides of an interface agree to rely on: the requests and
responses, the fields, the values and the errors that each side may send and
expect.

- `status`: `active`

### D0005 (public-api)

**public API**: The part of a library, a service or a program that code or people outside it
use: the items a library exports, the endpoints of a service, the commands and
options of a command line. Public means usable from outside that piece of
software, not visible on the internet.

- `status`: `active`

### D0006 (breaking-change)

**breaking change**: A change after which something outside it that relies on what was changed no
longer works without being changed itself, such as code that uses a
[public API](items/D0005.md), data that was stored, or a configuration that was
accepted. Code that the same change adapts along with it is not broken by it.

- `status`: `active`

## What ships

When something counts as [published](items/D0001.md), and what a build makes to be
shipped.

### D0001 (published)

**published**: Made available for others to use under a name that fixes what it is: a
release or a package under its version, a container image under its version
or its digest. A branch, an open pull request and a tag that moves, such as
`latest`, name nothing published.

- `status`: `active`

### D0007 (release-artifact)

**release artifact**: What a build makes from the source to be shipped, such as a package, a
binary, a container image, a firmware image or a rendered document.

- `status`: `active`

## Exceptions

The two ways something is left out on purpose: a finding of a tool, and a rule.

### D0008 (suppression)

**suppression**: A marker in code or in the configuration of a tool that keeps a formatter, a
linter, a type checker or a coverage measurement from reporting what it would
report otherwise.

- `status`: `active`

### D0009 (deviation-from-a-rule)

**deviation from a rule**: A deliberate decision that a repository, or a part of it, does not meet a rule
of these guidelines that applies to it.

- `status`: `active`

## Sensitive data

Data whose reach the rules keep small.

### D0010 (credential)

**credential**: A value that grants access or proves an identity, such as a password, a token
or a private key, wherever it is kept.

- `status`: `active`

### D0011 (personal-data)

**personal data**: Any information relating to an identified or identifiable natural person, as
Article 4(1) of the General Data Protection Regulation (Regulation (EU)
2016/679) defines it. A person can be identifiable through data that points
to them only together with other data, such as the address of a device.

- `status`: `active`
