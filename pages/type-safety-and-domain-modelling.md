<!-- Generated from pages-src/type-safety-and-domain-modelling.md. Do not edit. -->

# Type safety and domain modelling

How types carry what a value means, from the place where it enters a program to
the place where it is stored.

## Types that carry meaning

A value of the [problem domain](items/D0001.md) travels in a type that says what it is. The type
checks the value once, when it is built, and every later use relies on that.

### R0060 (meaning-in-types)

We pass a value of the [problem domain](items/D0001.md) through the program in a type that says what it means, not as a bare string, number, map or boolean.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md), [P0014 (made-for-people)](items/P0014.md)

#### Explanation

A typed surface is not enough when the code behind it passes the raw value on
again.

#### Rationale

A bare string can hold anything, so every function that receives one has to
guess what it is. Sooner or later one of them gets a customer's name where it
expected an email address.

#### Examples

- `fn notify(to: &EmailAddress)` follows the rule.
- `fn notify(to: &str)`, called with an email address that has been a `String`
  for three calls, breaks it.

### R0061 (validated-at-construction)

We validate a value where its type is constructed and leave no way to construct it unvalidated.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md)

#### Explanation

Constructors and parsers are the one way in; after that, the rest of the code
relies on the type. A public field that lets a caller set any value is a
second way in.

#### Rationale

A type that can be built without its check guarantees nothing. Every user of
it either checks again or trusts a value that nobody checked.

#### Examples

This follows the rule:

```rust
struct Percentage(u8);

impl Percentage {
    fn new(value: u8) -> Result<Self, OutOfRange> {
        if value > 100 {
            return Err(OutOfRange(value));
        }
        Ok(Self(value))
    }
}
```

A field that code outside the module can set, as in
`struct Percentage(pub u8)`, breaks it: any caller can write
`Percentage(250)`.

### R0062 (separate-types-for-identifiers)

We give identifiers that mean different things separate types, even where they are stored alike.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md), [P0014 (made-for-people)](items/P0014.md)

#### Explanation

An invoice id, a payment id and an invoice number may all be integers or
strings where they are stored. In the code they are three types.

#### Rationale

Two identifiers of the same bare type can be swapped without any error. Only
separate types make the compiler refuse one in the place of the other.

#### Examples

- `fn settle(invoice: InvoiceId, payment: PaymentId)` follows the rule.
- `fn settle(invoice: i64, payment: i64)` breaks it: `settle(payment, invoice)`
  compiles.

### R0063 (bounded-values-typed)

We give a collection that must not be empty and a number that has bounds a type that guarantees it.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md)

#### Explanation

For instance, a list of recipients that needs at least one entry, or a
percentage between 0 and 100.

#### Rationale

A list that is checked for emptiness at every use is checked once too few
somewhere. A percentage that is a bare integer can be 250.

#### Examples

- `recipients: NonEmpty<EmailAddress>` follows the rule.
- `recipients: Vec<EmailAddress>`, with "must not be empty" in its
  documentation, breaks it.

## Units, money and time

Units, money and time look like plain numbers and strings, so they are easy to
confuse. Each of them gets types that keep it apart from the others.

### R0064 (explicit-unit-conversion)

We calculate with values of different units only after an explicit conversion.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md)

#### Explanation

The unit is part of the type or of the name; [R0014 (unit-in-the-name)](items/R0014.md) and [R0015 (unit-as-suffix)](items/R0015.md) say which and
how. This rule is about the arithmetic.

#### Rationale

Seconds added to milliseconds give a number that is wrong by a factor of a
thousand. Nothing in the line looks wrong.

#### Examples

This follows the rule:

```rust
let wait = timeout + Duration::from_millis(delay_ms);
```

This breaks it:

```rust
let wait_ms = timeout_s + delay_ms;
```

### R0065 (money-exact-with-currency)

We hold an amount of money as an exact decimal number together with its currency.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md)

#### Explanation

Exact means that 0.10 is held as 0.10, which a floating-point number cannot
do. The currency is part of the same value as the amount.

#### Rationale

The rounding errors of floating-point numbers add up over the lines of an
invoice. An amount without its currency is a number, not money, and gets added
to an amount in another currency.

#### Examples

This follows the rule:

```rust
struct Money {
    amount: Decimal,
    currency: Currency,
}
```

`let price: f64 = 19.99;` breaks it.

### R0066 (distinct-time-types)

We use different types for a point in time, a local date, a time zone and a duration.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md)

#### Explanation

A point in time is the same everywhere; a local date is not a point in time; a
duration is neither. A string is none of them.

#### Rationale

Code that keeps all of them in one type mixes them up: it adds a date to a
point in time, or compares times from two time zones. The result is off by
hours, and only on some days.

#### Examples

- `created: DateTime<Utc>`, `due: NaiveDate`, `zone: Tz` and
  `grace: TimeDelta` follow the rule.
- `created: String`, `due: String`, `zone: String` and `grace: i64` break it.

### R0067 (time-zone-named)

We convert between a local time and a point in time only with a time zone that the code names.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md)

#### Explanation

No conversion relies on the time zone of the machine it happens to run on.
Daylight saving time makes some local times exist twice and others not at
all; the named time zone decides which.

#### Rationale

A conversion in the machine's time zone gives one result on a laptop and
another on a server. The fault shows only where the two differ.

#### Examples

This follows the rule:

```rust
let opens = Berlin.from_local_datetime(&local).single();
```

This breaks it:

```rust
let opens = Local.from_local_datetime(&local).single();
```

## States and their absence

A value that can be one of a few things, or missing, says so in its type. The
compiler then knows every case, and no special value stands in for a missing
one.

### R0068 (finite-sets-as-enumerations)

We model a finite set of values as an enumeration, not as a boolean, a number code or a string.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md), [P0014 (made-for-people)](items/P0014.md)

#### Explanation

This includes a set of two values. A boolean says nothing at the place where it
is passed: neither what `true` means nor what `false` means.

#### Rationale

A number code or a string can hold values that are not in the set. An
enumeration names each value, and the compiler knows all of them.

#### Examples

- `sync(SyncScope::AllInvoices)` follows the rule.
- `sync(true)` breaks it.

### R0069 (exhaustive-match)

We match an enumeration without a branch that catches every other value.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `except`: A match on an enumeration that its definition keeps open to further values,
  where the [programming language](items/D0013.md) requires such a branch.
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md)

#### Explanation

A branch that catches every other value is, in Rust, `_` or a bare name in a
`match`. Several variants listed in one branch follow the rule. The exception
is, for instance, an enumeration of another crate marked `#[non_exhaustive]`
in Rust, where the compiler asks for the branch.

#### Rationale

With no such branch, a new variant is an error at every place that has to
decide about it. With one, it silently takes the default.

#### Examples

This follows the rule:

```rust
match status {
    Status::Open | Status::Paid => true,
    Status::Cancelled => false,
}
```

This breaks it:

```rust
match status {
    Status::Open | Status::Paid => true,
    _ => false,
}
```

### R0070 (unknown-values-decided)

We state at each boundary whether a value that an open external contract does not name yet is accepted or refused.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `applies-when`: The code reads values of a contract that others extend.
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md)

#### Explanation

An enumeration for such a contract may carry a variant for values it does not
know. Whether such a value is accepted, and then passed on or ignored, or
refused is stated where the value comes in.

#### Rationale

Without a decision, the first new value from the other side either stops the
program or slips through as something it is not. Both show up in production,
not in a test.

### R0071 (optional-only-where-absence-is-valid)

We use an optional type only where the [problem domain](items/D0001.md) allows the value to be absent.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md)

#### Explanation

Optional means "may be missing", not "not decided yet". A required value has a
required type.

#### Rationale

An optional value that is always there makes every user handle a case that
cannot happen. Some of them unwrap it instead, and the program stops on the
day it is missing after all.

#### Examples

For a customer who always has an email address:

- `email: EmailAddress` follows the rule.
- `email: Option<EmailAddress>` breaks it.

### R0072 (no-sentinel-values)

We express that a value is absent, unknown or invalid in its type, never as an empty string or a special value.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md)

#### Explanation

Absent, empty, unknown and invalid are four different states. `""`, `-1` and
`"N/A"` hide which one is meant.

#### Rationale

A special value looks like a real one, so code that forgets to check for it
calculates with it. A count of -1 ends up in a total.

#### Examples

- `fn position(&self, id: OrderId) -> Option<usize>` follows the rule.
- `fn position(&self, id: OrderId) -> i64`, which returns `-1` when nothing
  is found, breaks it.

## Boundaries

At the edges of a program, values come in from outside and go out to storage.
We turn them into types where they come in, keep [credentials](items/D0009.md) out of
the output, and let the database hold the same rules as the code.

### R0073 (input-validated-at-the-boundary)

We turn every input into validated types where it enters the program.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md), [P0008 (explicit-and-defaults)](items/P0008.md)

#### Explanation

An input is, for instance, a request, an environment variable, a row read from
a database, or an argument of a command line. The logic of the
[problem domain](items/D0001.md) never sees the raw form.

#### Rationale

Input that is checked deep inside the program is checked in some places and
forgotten in others. Raw values then reach logic that takes them as valid.

### R0074 (configuration-validated-at-start)

We read and validate the whole configuration when the program starts.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md), [P0008 (explicit-and-defaults)](items/P0008.md)

#### Explanation

Validating means, for instance, that a web address is parsed and that a path
and a port are checked. A setting that is wrong stops the start, not a request
three days later.

#### Rationale

A setting that is read only when it is first used fails at a random moment,
often long after the change that broke it. At the start, the person who made
the change is still watching.

### R0075 (credential-hidden-by-its-type)

We hold a [credential](items/D0009.md) in a type that does not show its value in debug or log output.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md), [P0012 (open-source-closed-access)](items/P0012.md)

#### Explanation

Such a type prints a placeholder in place of the value, so a
[credential](items/D0009.md) cannot end up in a log through a formatted struct.

#### Rationale

Logs are kept, copied and read by many people. A token that reaches a log has
to be treated as leaked.

#### Examples

This follows the rule:

```rust
#[derive(Debug)]
struct Settings {
    api_token: SecretString,
}
```

The same struct with `api_token: String` breaks it.

### R0076 (error-decided-by-type)

We decide what to do about an error by its type, never by the text of its message.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md)

#### Explanation

In Rust, the type is the variant of an error enumeration, or the
`std::io::ErrorKind` of an input and output error.

#### Rationale

A message is written for people and changes with the next fix of its wording.
A comparison with it then breaks, and no compiler notices.

#### Examples

This follows the rule:

```rust
if let Err(FetchError::Timeout) = result {
```

This breaks it:

```rust
if error.to_string().contains("timed out") {
```

### R0077 (no-dynamic-types)

We use no dynamic type, unstructured map, unchecked cast or general JSON value in our own code.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `except`: An open boundary of the system that is documented as one.
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md)

#### Explanation

A dynamic type is, for instance, `any` in TypeScript or `Any` in Python. A
general JavaScript Object Notation (JSON) value is, for instance,
`serde_json::Value` in Rust. At a documented open boundary it is what the
outside hands us, and it is turned into types there ([R0073 (input-validated-at-the-boundary)](items/R0073.md)).

#### Rationale

A dynamic value turns every mistake the type checker would find into one that
shows only when the program runs. The code that reads it has to know a shape
that nothing states.

#### Examples

In TypeScript:

- `function total(order: Order): Money` follows the rule.
- `function total(order: any): Money` breaks it.

### R0078 (type-suppression-only-at-untyped-boundary)

We [suppress](items/D0007.md) a finding of the type checker only for a value from outside code without types that we validate at run time.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md)

#### Explanation

In our own code we fix what the type checker finds instead of
[suppressing](items/D0007.md) it. A library without types is the one case where the
checker cannot be satisfied, and there the value is checked when the program
runs.

#### Rationale

A [suppression](items/D0007.md) in our own code hides a fault that the checker found.
It stays when the code around it changes, and it hides the next fault too.

### R0079 (database-constraints-mirror-types)

We state the invariants of a stored type as constraints of the database as well: uniqueness, nullability, ranges and relations.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `applies-when`: The type is stored in a database.
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0006 (strict-and-early)](items/P0006.md), [P0004 (once)](items/P0004.md)

#### Explanation

What the type guarantees in the code, the database states too: a unique
field gets a unique constraint, a required one `NOT NULL`, a bounded number a
check, and a reference a foreign key.

#### Rationale

The database is the last place that can refuse a wrong value, and other
programs write to it too. A unique field without a unique constraint is unique
until two writers meet.

#### Examples

This follows the rule:

```sql
percentage INTEGER NOT NULL CHECK (percentage BETWEEN 0 AND 100)
```

`percentage INTEGER` breaks it.
