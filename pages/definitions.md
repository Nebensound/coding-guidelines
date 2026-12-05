<!-- Generated from pages-src/definitions.md. Do not edit. -->

# Definitions

These are the terms our principles and rules use that could be read in more
than one way, with the meaning they have in these guidelines. Wherever a text
of the guidelines uses one of these terms, it links to the definition here. A
term used only by rules is defined in the change that adds the first of those
rules.

## The problem and its interfaces

What a product is about, and what others rely on when they use it.

### D0001 (problem-domain)

**problem domain**: What a product is about: its things, its rules and the words we use for them.
It is separate from the technology that carries it, such as transport, user
interfaces, storage and hardware.

- `status`: `active`

### D0003 (public-api)

**public API**: The part of a library, a service or a program that code or people outside it
use: the items a library exports, the endpoints of a service, the commands and
options of a command line. Public means usable from outside that piece of
software. It does not mean visible on the internet.

- `status`: `active`

### D0004 (interface-contract)

**interface contract**: What the two sides of an interface agree to rely on: the requests and
responses, fields, values and errors that each side may send and can expect.

- `status`: `active`

### D0005 (breaking-change)

**breaking change**: A change that stops something outside it from working until that thing is
changed too. Examples are code that uses a [public API](items/D0003.md), data that has
been stored, and a configuration that used to be accepted. Code that the same
change adapts is not broken by it.

- `status`: `active`

## What ships

When something counts as [published](items/D0002.md), and what a build produces for
shipping.

### D0002 (published)

**published**: Made available for others to use under a name that says exactly which thing it
is: a release or a package under its version, a container image under its
version or its digest. A branch, an open pull request or a moving tag such as
`latest` does not publish anything.

- `status`: `active`

### D0006 (release-artifact)

**release artifact**: What a build produces from the source so that it can be shipped, such as a
package, a binary, a container image, a firmware image or a rendered document.

- `status`: `active`

## Parts of a product

The parts a product is built from.

### D0016 (component)

**component**: A part of a product that is built and shipped by itself, such as a service, a
library, a command-line tool, a web front end or the firmware of a device.

- `status`: `active`

## What we build on

Software of others that our code is built with or runs on.

### D0017 (dependency)

**dependency**: Software that we did not write and that our code is built with or runs on: a
library, a base image, a tool or an action of a workflow.

- `status`: `active`

## Exceptions

The two things we can set aside on purpose: a tool's finding and a rule.

### D0007 (suppression)

**suppression**: A marker in code or in a tool's configuration that stops a formatter, a
linter, a type checker or a coverage measurement from reporting something it
would otherwise report.

- `status`: `active`

### D0008 (deviation-from-a-rule)

**deviation from a rule**: A deliberate decision that a repository, or a part of it, does not follow a
rule of these guidelines that applies to it.

- `status`: `active`

## Sensitive data

Data that needs special care.

### D0009 (credential)

**credential**: A value that grants access or proves an identity, such as a password, a token
or a private key, wherever it is stored.

- `status`: `active`

### D0010 (personal-data)

**personal data**: Any information relating to an identified or identifiable natural person, as
defined in Article 4(1) of the General Data Protection Regulation (Regulation
(EU) 2016/679). A person can also be identifiable through data that points to
them only in combination with other data, such as the address of a device.

- `status`: `active`

## Natural and programming languages

What people speak and write, and what we write code in. We always say which of
the two we mean.

### D0012 (natural-language)

**natural language**: A language that people speak and write, such as German or English.

- `status`: `active`

### D0013 (programming-language)

**programming language**: A language in which we write code that a machine builds or runs, such as Rust,
Python, SQL or a shell language. Notations for markup, style and data, such as
HTML, CSS, YAML, JSON and Markdown, are formats, not programming languages.

- `status`: `active`

## Text for people

What a product shows or sends to the people who use it.

### D0011 (user-facing-text)

**user-facing text**: Text that a product shows or sends to the people who use it, such as labels,
messages, help texts, e-mails and the documents it produces. Text for the
people who build or operate the product, such as comments, logs and technical
error messages, is not user-facing text.

- `status`: `active`

## How a text speaks

How a text refers to its writer and to its reader.

### D0014 (grammatical-person)

**grammatical person**: Who a text speaks as and whom it addresses: the first person ("we"), the
second person ("you"), or the third person, which names neither the writer
nor the reader.

- `status`: `active`

## Comments in code

The comments that describe code to those who use it.

### D0015 (documentation-comment)

**documentation comment**: A comment in the form a [programming language](items/D0013.md) provides for describing
an item to those who use it, from which the tools of the
[programming language](items/D0013.md) build its reference.

- `status`: `active`
