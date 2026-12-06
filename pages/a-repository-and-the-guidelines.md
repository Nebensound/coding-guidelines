<!-- Generated from pages-src/a-repository-and-the-guidelines.md. Do not edit. -->

# A repository and the guidelines

How a repository refers to these guidelines: it links them and restates none of
their rules.

Each repository links the guidelines from its README and from its contribution
rules, and keeps only its own rules there, so that the general rules are one
link away and stand in one place.

## R0080 (readme-links-the-guidelines)

We link the coding guidelines from the README of a repository.

- `level`: `required`
- `status`: `active`
- `addressee`: `repository`
- `repositories`: `own`
- `existing`: `required`
- `enforced-by`: `pipeline/phase-0`, `review`
- `principles`: [P0008 (explicit-and-defaults)](items/P0008.md), [P0014 (made-for-people)](items/P0014.md)

### Explanation

The link points to these guidelines, at
`https://github.com/Nebensound/coding-guidelines` or a page below it. A good
place for it is where the README speaks to whoever wants to contribute. The
pipeline's phase 0 warns when the README holds no such link. In the
repository of the guidelines itself, the README is part of the guidelines, so
it needs no link to itself.

### Rationale

The README is where a person starts. Somebody who never opens the
contribution rules still learns that general rules exist and where they are.

## R0081 (contribution-rules-link-the-guidelines)

We link the coding guidelines from the contribution rules of a repository.

- `level`: `required`
- `status`: `active`
- `addressee`: `repository`
- `repositories`: `own`
- `existing`: `required`
- `enforced-by`: `pipeline/phase-0`, `review`
- `principles`: [P0008 (explicit-and-defaults)](items/P0008.md), [P0014 (made-for-people)](items/P0014.md)

### Explanation

The contribution rules are the file that tells whoever changes the repository
how to work in it (`AGENTS.md`). A good place for the link is near its start,
before the repository's own rules. The pipeline's phase 0 warns when it is
missing. In the repository of the guidelines itself, the contribution rules
are part of the guidelines, so they need no link to themselves.

### Rationale

An agent or a person who reads only this file otherwise takes the repository's
own rules for all the rules there are.

## R0082 (no-rule-restated)

We restate no rule of the coding guidelines in a repository's contribution rules.

- `level`: `required`
- `status`: `active`
- `addressee`: `repository`
- `repositories`: `own`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0004 (once)](items/P0004.md)

### Explanation

The contribution rules hold what is the repository's own: what it adds to the
guidelines and where it departs from them. A sentence that says what a rule of
the guidelines already says is a copy, even when the words differ.

### Rationale

A copy is right on the day it is written. When the rule changes, the copy
stays, and a reader meets two versions without knowing which one holds
([P0004 (once)](items/P0004.md)).
