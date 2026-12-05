<!-- Generated from pages-src/architecture-and-dependencies.md. Do not edit. -->

# Architecture and dependencies

How we cut code into parts, and what we ask of a [dependency](items/D0017.md) before we
take it.

## Parts and their boundaries

Each part has one responsibility and shows as little as it can. The logic of
the [problem domain](items/D0001.md) stays apart from the technology around it. An
abstraction comes only for a need that exists ([R0038 (nothing-for-later)](items/R0038.md)).

### R0053 (domain-free-of-technology)

We keep the logic of the [problem domain](items/D0001.md) free of the types and functions of transport, storage, user interfaces, frameworks and hardware.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0003 (one-responsibility)](items/P0003.md)

#### Explanation

The direction is what counts. The code that speaks HTTP, reads a database,
draws a window or drives a pin may use the modules of the
[problem domain](items/D0001.md); those modules use none of its types and functions. A
type of a web framework in the signature of a domain function breaks the rule,
and so does a database handle.

#### Rationale

Logic that knows its technology can only be tested with that technology
running. It has to be rewritten when the technology changes.

#### Examples

- `fn price(order: &Order) -> Money` follows the rule: it takes the order and
  returns the price.
- `fn price(request: axum::extract::Request) -> Money` breaks it: it takes the
  HTTP request.

### R0054 (adapters-hold-no-domain-logic)

We put no decision of the [problem domain](items/D0001.md) into a request handler, a command line, a hardware adapter or a user interface.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0003 (one-responsibility)](items/P0003.md)

#### Explanation

A handler reads its input, calls the logic and writes the answer. Whether an
order may be cancelled is decided in the [problem domain](items/D0001.md), not in the
handler that receives the click.

#### Rationale

A decision in a handler is made again, a little differently, in the next
handler. No test of the logic finds it.

#### Examples

This follows the rule: whether a shipped order may be cancelled is decided in
`Orders::cancel`.

```rust
async fn cancel(Path(id): Path<OrderId>, State(orders): State<Orders>) -> Response {
    to_response(orders.cancel(id).await)
}
```

This breaks it: the handler makes the decision, and the command line has to
make it again.

```rust
async fn cancel(Path(id): Path<OrderId>, State(orders): State<Orders>) -> Response {
    if orders.load(id).await.shipped_at.is_some() {
        return StatusCode::CONFLICT.into_response();
    }
    to_response(orders.cancel(id).await)
}
```

### R0055 (one-responsibility-per-module)

We give every module and every package one responsibility that one sentence can state.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0003 (one-responsibility)](items/P0003.md)

#### Explanation

The sentence is the test. A module whose sentence needs "and" between two
unrelated things is two modules. The client of an external service, the logic
of the [problem domain](items/D0001.md) and the wiring of the program at start are
three responsibilities.

#### Rationale

A part with several responsibilities changes for several reasons. Each of
those changes puts the others at risk.

#### Examples

- A module `invoice` that "turns an order into an invoice" follows the rule.
- A module `helpers` that "formats dates and retries failed requests" breaks
  it.

### R0056 (narrowest-visibility)

We give every item the narrowest visibility that its users allow.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0003 (one-responsibility)](items/P0003.md), [P0008 (explicit-and-defaults)](items/P0008.md)

#### Explanation

What nobody outside needs is private. What one neighbour needs is visible to
that neighbour, where the [programming language](items/D0013.md) can say so. Only what
others are meant to build on is public.

#### Rationale

Everything visible is used sooner or later. From then on it cannot change
without breaking somebody.

#### Examples

- A Rust function is `fn` when only its own module and the modules inside it
  call it, `pub(super) fn` when its sibling modules call it as well, and
  `pub(crate) fn` only when modules elsewhere in its crate call it. Each
  follows the rule.
- `pub fn` for a function that nothing outside its crate calls breaks it.

## Dependencies

Before we write something ourselves, we look for an established library. Each
new [dependency](items/D0017.md) comes with its reason.

### R0057 (established-library-first)

We use an established, maintained library for a problem that many have solved, before we write our own solution.

- `level`: `recommended`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0010 (adopt-before-inventing)](items/P0010.md), [P0004 (once)](items/P0004.md)

#### Explanation

A problem that many have solved is, for instance, parsing a format, speaking a
protocol, or cryptography. Established means widely used; maintained means
that faults get fixed. Where nothing established fits, we write our own.

#### Rationale

A library that many use has met the cases we have not thought of, and its
maintenance costs us nothing. Cryptography is where a solution of our own most
often goes wrong.

#### Examples

- Reading the configuration with the `toml` crate follows the rule.
- A parser of our own for the same file breaks it.

### R0058 (new-dependency-reasoned)

We give the reason for a new [dependency](items/D0017.md) in the pull request that adds it: what it gives us, how it is maintained and what risk it brings.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0010 (adopt-before-inventing)](items/P0010.md)

#### Explanation

Two or three sentences in the description of the pull request are enough. A
new version of a [dependency](items/D0017.md) we already have is not a new
[dependency](items/D0017.md).

#### Rationale

A [dependency](items/D0017.md) runs with the same access as our own code and stays for
years. The moment it is added is the one moment somebody looks at it closely.

#### Examples

This description follows the rule:

> Adds the `csv` crate to read the price lists. It saves us a parser of our
> own for quoted fields. It has regular releases and many users. The risk is
> low: it reads only files that we produce, and it makes no network calls.

"Adds the `csv` crate." alone breaks it.

## Asynchronous code

An asynchronous runtime shares a few threads among many tasks, so work that
blocks one thread holds up the other tasks.

### R0059 (no-blocking-in-async-code)

We run no blocking work on a thread that serves asynchronous tasks.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `applies-when`: The code runs in an asynchronous runtime.
- `existing`: `on-touch`
- `enforced-by`: `review`
- `principles`: [P0013 (built-to-run)](items/P0013.md), [P0016 (efficient)](items/P0016.md)

#### Explanation

Blocking work is a call that holds its thread until something outside answers
or a long computation ends: reading a file with a blocking call, waiting for a
lock, hashing a password. Such work can run where the runtime provides for it,
such as a pool of blocking threads.

#### Rationale

One blocked thread of an asynchronous runtime stops every task that waits for
it. The fault shows only under load.

#### Examples

This follows the rule:

```rust
async fn register(password: String) -> Result<Hash, JoinError> {
    tokio::task::spawn_blocking(move || hash_password(&password)).await
}
```

This breaks it:

```rust
async fn register(password: String) -> Hash {
    hash_password(&password)
}
```
