<!-- Generated from pages-src/definitions.md. Do not edit. -->

# Definitions

The terms the principles use that could be read in more than one way, with the
meaning they have in these guidelines. Wherever a text of the guidelines uses
one of these terms, it links to the definition here. A term used only by rules
is defined in the change that adds the first of those rules.

## The problem and its interfaces

What a product is about, and what others rely on when they use it.

### D0001 (problem-domain)

**problem domain**: The subject matter a product deals with: its things, its rules and the words
used for them. It is distinct from the technology that carries it, such as
transport, user interfaces, storage and hardware.

- `status`: `active`

### D0003 (public-api)

**public API**: The part of a library, a service or a program that code or people outside it
use: the items a library exports, the endpoints of a service, the commands and
options of a command line. Public means usable from outside that piece of
software, not visible on the internet.

- `status`: `active`

### D0004 (interface-contract)

**interface contract**: What the two sides of an interface agree to rely on: the requests and
responses, fields, values and errors that each side may send and can expect.

- `status`: `active`

### D0005 (breaking-change)

**breaking change**: A change after which something outside the change that relied on the old
behaviour no longer works unless it is changed too: for example code that uses
a [public API](items/D0003.md), data that has been stored, or a configuration that used
to be accepted. Code that the same change adapts is not broken by it.

- `status`: `active`

## What ships

When something counts as [published](items/D0002.md), and what a build produces for
shipping.

### D0002 (published)

**published**: Made available for others to use under a name that fixes exactly what it is: a
release or a package under its version, a container image under its version or
its digest. A branch, an open pull request or a moving tag such as `latest`
does not make anything published.

- `status`: `active`

### D0006 (release-artifact)

**release artifact**: What a build produces from the source in order to be shipped, such as a
package, a binary, a container image, a firmware image or a rendered document.

- `status`: `active`

## Exceptions

The two things that can be set aside on purpose: a tool's finding and a rule.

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

Data that the principles keep closely held.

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
