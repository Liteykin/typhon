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
fn objects_need_no_runtime() {
    let program = "\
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

print(turned(Node(1, None)) is None)
";
    let file = Temporary::new("optimized-objects.py");
    file.write(program);
    let text = text_for_clang(&file.0);
    // Those of the program have such a name. All others only are the rare ways.
    let own = text.split("\ndefine ").filter(|part| part.lines().next().is_some_and(|line| line.contains(" @f")));
    let own: String = own.collect();
    assert!(own.contains(" @new") && !own.contains("@typhon_New("), "{own}");
    assert!(own.contains(" @drop"), "{own}");
}

#[test]
fn only_owners_of_places_matter_to_loans() {
    let words = "\
def longest(words: list[str]) -> int:
    best = 0
    for word in words:
        shown = \"<\" + word
        best = max(best, len(shown) + len(word))
    return best

def first(words: list[str]) -> str:
    word = words[0]
    gone = words.pop(0)
    print(len(gone))
    return \"<\" + word

print(longest([\"a\", \"bcd\"]), first([\"a\" * len(\"abc\")]))
";
    // A text that was made here goes away in each round, but no word does.
    let longest = compiled(words, "longest");
    assert!(longest.contains("runtime Drop(") && !longest.contains("runtime Keep("), "{longest}");
    // The word leaves the list, and the text goes away while the word is still needed.
    let first = compiled(words, "first");
    assert!(first.contains("runtime Keep("), "{first}");
}

#[test]
fn zero_lists_use_calloc_and_skip_fill_loop() {
    let program = "\
def zeros(n: int) -> list[int]:
    return [0] * n

def neg_zeros(n: int) -> list[float]:
    return [-0.0] * n

print(len(zeros(4)), len(neg_zeros(4)))
";
    let zeros = compiled(program, "zeros");
    assert!(zeros.contains("runtime ListZeros(") && !zeros.contains("runtime ListNew("), "{zeros}");
    let neg_zeros = compiled(program, "neg_zeros");
    assert!(neg_zeros.contains("runtime ListNew(") && !neg_zeros.contains("runtime ListZeros("), "{neg_zeros}");
}

#[test]
fn struct_q_pack_into_avoids_clear_and_wide_on_fast_path() {
    let program = "\
import struct

def write_u64(buf: bytearray, at: int, value: int) -> None:
    struct.pack_into('<Q', buf, at, value)

out = bytearray(16)
write_u64(out, 0, 42)
print(out[:8].hex())
";
    let write = compiled(program, "write_u64");
    assert!(write.contains("runtime StructWrite("), "{write}");
    assert!(!write.contains("runtime ListSplice("), "{write}");
    assert!(!write.contains("18446744073709551615"), "{write}");
}

#[test]
fn heap_sift_down_bounds_and_scale_are_proven() {
    let program = "\
def sift_one(m: int, size: int) -> int:
    heap = [0] * (m + 2)
    if size <= 0:
        return 0
    tail = heap[size]
    size -= 1
    j = 1
    while j * 2 <= size:
        c = j * 2
        if c < size and heap[c + 1] < heap[c]:
            c += 1
        if tail <= heap[c]:
            break
        heap[j] = heap[c]
        j = c
    heap[j] = tail
    return heap[1]

def sift_zero(heap: list[int]) -> int:
    first, item = heap[0], heap.pop()
    size, at = len(heap), 0
    if size == 0:
        return first
    while True:
        down = 2 * at + 1
        if down >= size:
            break
        if down + 1 < size and heap[down + 1] < heap[down]:
            down += 1
        if item <= heap[down]:
            break
        heap[at] = heap[down]
        at = down
    heap[at] = item
    return first

print(sift_one(5, 3), sift_zero([1, 3, 2, 5, 4]))
";
    let one = compiled(program, "sift_one");
    // Only `tail = heap[size]` outside the sift-down loop remains unchecked.
    assert_eq!(one.matches(" within ").count(), 1, "{one}");
    assert!(!one.contains("*!"), "{one}");
    let zero = compiled(program, "sift_zero");
    // Only `heap[0]` before `heap.pop()` remains unchecked.
    assert_eq!(zero.matches(" within ").count(), 1, "{zero}");
    assert!(!zero.contains("*!"), "{zero}");
}

#[cfg(unix)]
#[test]
fn wide_functions_share_word_helpers() {
    let program = "\
import sys

def work(n: int) -> int:
    total = 0
    for i in range(n):
        total = total + i * 3 - 1
    return total

print(work(len(sys.argv) + 10))
";
    let file = Temporary::new("optimized-wide-words.py");
    file.write(program);
    let text = text_for_clang(&file.0);
    assert!(text.contains("define internal fastcc i64 @word_WordAdd("), "{text}");
    let wide: String = text
        .split("\ndefine ")
        .filter(|part| part.lines().next().is_some_and(|line| line.contains(" @w") && !line.contains(" @word_")))
        .collect();
    assert!(wide.contains("@word_WordAdd("), "{wide}");
    assert!(!wide.contains("@typhon_WordAdd("), "{wide}");
}

#[test]
fn equality_chain_does_not_exhaust_bounds_proof() {
    let program = "\
def sum_four(a: list[int], b: list[int], c: list[int], d: list[int]) -> int:
    n = len(a)
    if len(b) != n or len(c) != n or len(d) != n:
        return 0
    if len(b) != len(c) or len(c) != len(d) or len(d) != len(a):
        return 0
    total = 0
    for i in range(n):
        total += a[i] + b[i] + c[i] + d[i]
    return total

print(sum_four([1, 2], [3, 4], [5, 6], [7, 8]))
";
    let ir = compiled(program, "sum_four");
    assert!(!ir.contains(" within "), "{ir}");
}
