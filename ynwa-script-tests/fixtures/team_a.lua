-- Shared helper functions for script tests.
-- Reaction handlers live in each player's script.

-- Preamble chunk scope: stdlib internals must stay local to its `do ... end` block.
assert(EPSILON == nil, "EPSILON must be internal")
