# Start here

This independent guide follows Terry Winograd’s *Understanding Natural Language* (Academic Press, 1972, ISBN 9780127597508). The [book record](https://openlibrary.org/books/OL4585541M/Understanding_natural_language.) identifies it with the January 1972 journal issue. The eight main sections and body numbering are based on that [contemporaneous publication](https://doi.org/10.1016/0010-0285(72)90002-3), not on the earlier MIT report. The study headings, illustrations and examples are original.

## Grounding before action

A command is not ready to execute just because its tokens form a grammatical phrase. Can the system resolve each description against the current world? Are the action preconditions true? If not, it must distinguish what it couldn't parse, what it couldn't refer to, and what it couldn't do.

![Language is analyzed, grounded and checked before the world is changed](../assets/grounding.svg)

## Blocks world lab

Run this deliberately small controlled-language example to inspect the boundary between ambiguous reference and invalid action. It does not reproduce SHRDLU, its grammar, or its planner.

- [Python implementation](../labs/blocks.py)
- [Rust implementation](../labs/blocks.rs)
- [Lab instructions](../labs/README.md)
