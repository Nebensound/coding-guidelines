# Architecture and dependencies

How we cut code into parts, and what we ask of a [dependency][D0017] before we
take it.

## Parts and their boundaries

Each part has one responsibility and shows as little as it can. The logic of
the [problem domain][D0001] stays apart from the technology around it. An
abstraction comes only for a need that exists ([R0038]).

<!-- item: R0053 -->

<!-- item: R0054 -->

<!-- item: R0055 -->

<!-- item: R0056 -->

## Dependencies

Before we write something ourselves, we look for an established library. Each
new [dependency][D0017] comes with its reason.

<!-- item: R0057 -->

<!-- item: R0058 -->

## Asynchronous code

An asynchronous runtime shares a few threads among many tasks, so work that
blocks one thread holds up the other tasks.

<!-- item: R0059 -->
