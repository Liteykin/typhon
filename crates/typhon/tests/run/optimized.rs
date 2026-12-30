//! Tests that the compiler sees what it doesn't have to do. Whether it is right about that is what
//! all other tests are for.

use super::*;

/// The middle form of a function, by its name.
fn compiled(program: &str, function: &str) -> String {
    let file = Temporary::new("optimized.py");
    file.write(program);
    let all = run(typhon().args(["build", "--emit", "ir"]).arg(&file.0));
    assert_eq!(all.code, Some(0), "{}", all.err);
    let start = format!("fn {function} ");
    let mut parts = all.out.split("\n}\n").map(str::trim_start);
    parts.find(|part| part.starts_with(&start)).unwrap_or_else(|| panic!("no `{function}` in\n{}", all.out)).to_string()
}

const PLACES: &str = "\
from typing import NamedTuple

class Place(NamedTuple):
    column: int
    row: int

def reach(places: dict[Place, int], start: Place) -> int:
    seen: set[Place] = set()
    def visit(place: Place) -> None:
        if place in places and place not in seen:
            seen.add(place)
            visit(Place(place.column + 1, place.row))
    visit(start)
    return len(seen)

print(reach({Place(1, 2): 1, Place(2, 2): 2}, Place(1, 2)))
";

#[test]
fn what_a_function_keeps_can_stay_a_value() {
    let visit = compiled(PLACES, "visit");
    assert!(visit.contains("MapFindParts") && !visit.contains("runtime New("), "{visit}");
    // Whoever compares methods asks whether they have the same object.
    let compared = PLACES
        .replace("    row: int\n", "    row: int\n    def sum(self) -> int:\n        return self.row\n")
        + "one = Place(1, 2)\nprint(one.sum == Place(1, 2).sum)\n";
    let visit = compiled(&compared, "visit");
    assert!(visit.contains("MapFindObject"), "{visit}");
}
