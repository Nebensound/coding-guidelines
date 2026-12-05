# Choosing a programming language

In which [programming language][D0013] we write a new [component][D0016]:
Rust, with the areas named where another choice is established, and the
reasons that count for anything else.

## Rust first

We write a new [component][D0016] in Rust. The choice is made for each
component, so one repository can hold components in several
[programming languages][D0013].

<!-- item: R0045 -->

<!-- item: R0052 -->

## Where another choice is established

In some areas another [programming language][D0013] is the established choice:
a web front end, firmware, the database, the glue of a continuous integration
(CI) job, and fields whose libraries exist only for Python. Any other choice,
in these areas as well, is a [deviation from a rule][D0008], and the last rule
says which reasons count for it.

<!-- item: R0046 -->

<!-- item: R0047 -->

<!-- item: R0048 -->

<!-- item: R0049 -->

<!-- item: R0050 -->

<!-- item: R0051 -->
