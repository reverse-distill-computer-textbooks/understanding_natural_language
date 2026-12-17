# Ground a command, then act

Run `python3 labs/blocks.py` or compile with `rustc --edition=2021 -D warnings labs/blocks.rs -o /tmp/blocks-demo` and run `/tmp/blocks-demo`. Pass `--test` to either to exhaustively check every valid world and six grammatical requests per world.

This original example accepts only the exact pattern “move the COLOR block to the PLACE.” Two red blocks and one blue block exist. Places are left (0), right (1), and bench (2). Left and right hold at most one block; the bench can hold all three.

The rule for grounding is intentionally narrow: an object already at the destination is excluded by the action's change-of-place requirement. This is not a general rule of English. Zero candidates fail; multiple candidates require clarification rather than an arbitrary decision. Only after a unique candidate is found does the system check capacity. Neither ambiguity nor a failed precondition updates the world. The demo prints status followed by the places of the first red, second red, and blue block, in that order.

The test oracle uses set/bitmask subtraction and checks the entire resulting state, including non-mutation on all failures. Unlike Winograd's system, this lab has no general parser, theorem prover, search planner, discourse state, or linguistic coverage beyond this one grammar.
