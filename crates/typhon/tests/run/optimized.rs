//! Tests that the compiler sees what it doesn't have to do. Whether it is right about that is what
//! all other tests are for.

use super::*;

/// The middle form of a function, by its name. The file has it too, because tests run at the same time.
fn compiled(program: &str, function: &str) -> String {
    let file = Temporary::new(&format!("optimized-{function}.py"));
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

#[test]
fn what_leaves_its_place_is_not_counted() {
    let nodes = "\
class Node:
    def __init__(self, next: Node | None) -> None:
        self.next = next

def replaced(node: Node, other: Node, next: Node) -> Node | None:
    rest = node.next
    node.next = next
    return rest

print(replaced(Node(Node(None)), Node(None), Node(None)) is None)
";
    // Only the new one gets an owner.
    let owners = |program: &str| compiled(program, "replaced").matches("runtime Keep(").count();
    assert_eq!(owners(nodes), 1, "{}", compiled(nodes, "replaced"));
    // `other` can be the same object, and then another one is in its place by now.
    let twice = nodes.replace("    node.next = next\n", "    other.next = next\n    node.next = next\n");
    assert_eq!(owners(&twice), 3, "{}", compiled(&twice, "replaced"));
}

#[cfg(unix)]
#[test]
fn objects_and_letters_need_no_runtime() {
    let program = "\
import sys

class Node:
    def __init__(self, value: int, next: Node | None) -> None:
        self.value = value
        self.next = next

def turned(node: Node | None) -> Node | None:
    done = None
    while node is not None:
        done = Node(node.value, done)
        node = node.next
    return done

def count(text: str) -> int:
    return len([index for index in range(len(text)) if text[index] == \"e\"])

print(turned(Node(1, None)) is None, count(sys.argv[0]))
";
    let file = Temporary::new("optimized-objects.py");
    file.write(program);
    let text = text_for_clang(&file.0);
    // Those of the program have such a name. All others only are the rare ways.
    let own = text.split("\ndefine ").filter(|part| part.lines().next().is_some_and(|line| line.contains(" @f")));
    let own: String = own.collect();
    assert!(own.contains(" @new") && !own.contains("@typhon_New("), "{own}");
    assert!(own.contains(" @drop"), "{own}");
    // The letters next to the last one are read right there.
    let [near, all] = ["load volatile i8", "@typhon_TextCode("].map(|part| own.matches(part).count());
    assert!(near == all && all > 0, "{own}");
}
