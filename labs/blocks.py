"""Controlled-English blocks lab; not SHRDLU."""
import sys

COLORS = ["red", "red", "blue"]
LOCATIONS = ["left", "right", "bench"]

def interpret(state, command):
    words = command.split()
    if (len(words) != 7 or words[:2] != ["move", "the"]
            or words[3:5] != ["block", "to"] or words[5] != "the"
            or words[2] not in COLORS or words[6] not in LOCATIONS):
        return "syntax"
    dest = LOCATIONS.index(words[6])
    matches = [i for i, color in enumerate(COLORS)
               if color == words[2] and state[i] != dest]
    if not matches:
        return "no referent"
    if len(matches) > 1:
        return "ambiguous"
    if dest != 2 and dest in state:
        return "occupied"
    state[matches[0]] = dest
    return "moved"

def check():
    from itertools import product
    count = 0
    for state in product(range(3), repeat=3):
        if any(state.count(x) > 1 for x in range(2)):
            continue
        for color, dest in product(("red", "blue"), range(3)):
            candidates = ({0, 1} if color == "red" else {2}) - {
                i for i, x in enumerate(state) if x == dest}
            expected = list(state)
            if not candidates:
                status = "no referent"
            elif len(candidates) != 1:
                status = "ambiguous"
            elif dest in state and dest < 2:
                status = "occupied"
            else:
                status = "moved"
                expected[candidates.pop()] = dest
            actual = list(state)
            assert interpret(actual, f"move the {color} block to the {LOCATIONS[dest]}") == status
            assert actual == expected
            count += 1
        actual = list(state)
        assert interpret(actual, "move a blue block to the bench") == "syntax"
        assert tuple(actual) == state
    print(f"passed {count} valid-world cases and syntax checks")

if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        check()
    else:
        state = [0, 2, 1]
        for command in ("move the red block to the right", "move the blue block to the bench",
                        "move the red block to the left", "move the blue block to the bench"):
            print(interpret(state, command), *state)
