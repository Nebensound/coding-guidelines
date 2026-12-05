# Type safety and domain modelling

How types carry what a value means, from the place where it enters a program to
the place where it is stored.

## Types that carry meaning

A value of the [problem domain][D0001] travels in a type that says what it is. The type
checks the value once, when it is built, and every later use relies on that.

<!-- item: R0060 -->

<!-- item: R0061 -->

<!-- item: R0062 -->

<!-- item: R0063 -->

## Units, money and time

Units, money and time look like plain numbers and strings, so they are easy to
confuse. Each of them gets types that keep it apart from the others.

<!-- item: R0064 -->

<!-- item: R0065 -->

<!-- item: R0066 -->

<!-- item: R0067 -->

## States and their absence

A value that can be one of a few things, or missing, says so in its type. The
compiler then knows every case, and no special value stands in for a missing
one.

<!-- item: R0068 -->

<!-- item: R0069 -->

<!-- item: R0070 -->

<!-- item: R0071 -->

<!-- item: R0072 -->

## Boundaries

At the edges of a program, values come in from outside and go out to storage.
We turn them into types where they come in, keep [credentials][D0009] out of
the output, and let the database hold the same rules as the code.

<!-- item: R0073 -->

<!-- item: R0074 -->

<!-- item: R0075 -->

<!-- item: R0076 -->

<!-- item: R0077 -->

<!-- item: R0078 -->

<!-- item: R0079 -->
