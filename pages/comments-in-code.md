<!-- Generated from pages-src/comments-in-code.md. Do not edit. -->

# Comments in code

What a comment in code is for, what belongs in one and what does not, so that a
reader finds the comments that are needed and none that are not.

## What a comment says

A comment gives the next reader what the code cannot: the reason it is the way
it is and, for an item that other code uses, a description for those who use
it.

### R0040 (reason-commented)

We give the reason in a comment wherever the code alone does not show why it is the way it is.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)

#### Explanation

Code cannot show, for instance, a constraint from outside (a limit of a
protocol, a fault of a device), an invariant that other code relies on, the
unit of a number, a decision between alternatives and why it went this way, or
anything the code does that its reader would not expect. Code that shows its
reason itself needs no comment.

#### Rationale

Without the reason, the next reader has two choices. They spend an hour
finding it again, or they remove what looks unnecessary and break what
depended on it.

#### Examples

This follows the rule:

```rust
// The device drops frames longer than 64 bytes.
for chunk in payload.chunks(64) {
    port.write_all(chunk)?;
}
```

This breaks it, because nothing says why the payload is split:

```rust
for chunk in payload.chunks(64) {
    port.write_all(chunk)?;
}
```

### R0041 (public-item-documented)

We give every item that code outside its module can use a [documentation comment](items/D0015.md).

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md), [P0015 (documentation-is-the-specification)](items/P0015.md)

#### Explanation

What code outside its module can use is what the
[programming language](items/D0013.md) makes visible there: a public item in Rust, an
exported one in TypeScript, a name without a leading underscore in Python. The
[documentation comment](items/D0015.md) describes the item to those who use it. Its
form, and the check that finds a missing one, belong to the page of each
[programming language](items/D0013.md).

#### Rationale

Somebody who uses an item reads its documentation, not its body. Without it,
they guess from the name.

#### Examples

This follows the rule:

```rust
/// Returns the day the order is delivered, or `None` until it is scheduled.
pub fn due_date(&self) -> Option<NaiveDate> {
    self.due_date
}
```

This breaks it:

```rust
pub fn due_date(&self) -> Option<NaiveDate> {
    self.due_date
}
```

## What a comment leaves out

A comment describes the code as it is, in words that stand on their own. When
the code changes, a comment that no longer fits it changes in the same change
([R0039 (change-complete)](items/R0039.md)).

### R0042 (no-comment-repeats-code)

We write no comment that only repeats what the code says.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `except`: A [documentation comment](items/D0015.md).
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md), [P0004 (once)](items/P0004.md)

#### Explanation

A comment that says in other words what the next line does adds nothing, and
it is the first thing to go wrong when the line changes. A
[documentation comment](items/D0015.md) is left out: it describes an item to somebody
who does not read the code, so it may say what the code also says.

#### Rationale

Needless comments bury the ones that are needed. Each of them is a second copy
of what the code says, and it has to be kept true ([P0004 (once)](items/P0004.md)).

#### Examples

This follows the rule:

```rust
retries += 1;
```

This breaks it:

```rust
// Increase the number of retries by one.
retries += 1;
```

### R0043 (no-history-in-comments)

We write no comment about how the code came to be: what it was before, what was changed, or which change, issue or conversation led to it.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `except`: A marker for unfinished work, which points to its issue.
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md), [P0009 (whole-and-visible-change)](items/P0009.md)

#### Explanation

The history of the code is in the commit message and the pull request, where
it stays with the change it belongs to. A comment describes the code as it
is. The rule covers what an assistant writes about the change it just made,
too. A marker for unfinished work is not history: it says what is still to
do.

#### Rationale

A comment about a change is true on the day of the change and noise from then
on. The reader of the code cannot see the code it compares with.

#### Examples

This follows the rule:

```rust
// The slowest supplier API takes up to 45 seconds to answer.
const TIMEOUT: Duration = Duration::from_secs(60);
```

This breaks it:

```rust
// Raised from 30 to 60 seconds: the slowest supplier API takes up to 45
// seconds to answer.
const TIMEOUT: Duration = Duration::from_secs(60);
```

### R0044 (comment-stands-alone)

We write a comment so that a reader understands it from the code beside it, without the change, the issue or the conversation it came from.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0014 (made-for-people)](items/P0014.md)

#### Explanation

A comment that says "as discussed", "the new approach" or "same fix as above"
relies on something the reader does not have. Instead, the comment says the
thing itself.

#### Rationale

A comment that nobody understands is read twice and then ignored. What it was
meant to prevent then happens.

#### Examples

This follows the rule:

```rust
// The tax office rounds half to even, and our totals match its figures.
let total = round_half_even(sum);
```

This breaks it:

```rust
// Same rounding as the tax office, for the reason discussed in the issue.
let total = round_half_even(sum);
```
