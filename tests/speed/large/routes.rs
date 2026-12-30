//! Finds the best ways across a map with hills, forests, lakes and roads, once with Dijkstra and once with A*.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

#[derive(Clone, Copy, PartialEq)]
enum Terrain {
    Road,
    Meadow,
    Forest,
    Hill,
    Lake,
}

impl Terrain {
    fn sign(self) -> char {
        match self {
            Terrain::Road => '=',
            Terrain::Meadow => '.',
            Terrain::Forest => 'f',
            Terrain::Hill => '^',
            Terrain::Lake => '~',
        }
    }

    fn cost(self) -> i64 {
        match self {
            Terrain::Road => 1,
            Terrain::Meadow => 2,
            Terrain::Forest => 5,
            Terrain::Hill => 9,
            Terrain::Lake => 0,
        }
    }
}

struct Random(i64);

impl Random {
    fn below(&mut self, limit: i64) -> i64 {
        self.0 = (self.0 * 1_103_515_245 + 12_345) % (1 << 31);
        (self.0 >> 8) % limit
    }
}

struct Route {
    cost: i64,
    places: Vec<usize>,
    visited: i64,
}

/// Places are numbered row by row. A lake can't be crossed.
struct Map {
    width: i64,
    height: i64,
    terrain: Vec<Terrain>,
}

impl Map {
    fn new(width: i64, height: i64, random: &mut Random) -> Map {
        let mut map = Map { width, height, terrain: vec![Terrain::Meadow; (width * height) as usize] };
        for (terrain, count, size) in [(Terrain::Forest, 60, 30), (Terrain::Hill, 50, 22), (Terrain::Lake, 45, 25)] {
            for _ in 0..count {
                map.add_patch(terrain, random.below(width), random.below(height), random.below(size) + 4);
            }
        }
        for _ in 0..6 {
            map.add_road(random.below(height), random);
        }
        map
    }

    fn set(&mut self, row: i64, column: i64, terrain: Terrain) {
        self.terrain[(row * self.width + column) as usize] = terrain;
    }

    fn add_patch(&mut self, terrain: Terrain, x: i64, y: i64, radius: i64) {
        for row in (y - radius).max(0)..(y + radius + 1).min(self.height) {
            for column in (x - radius).max(0)..(x + radius + 1).min(self.width) {
                if (column - x).pow(2) + 2 * (row - y).pow(2) <= radius * radius {
                    self.set(row, column, terrain);
                }
            }
        }
    }

    /// A road from the west to the east, which only a bridge or a tunnel takes through lakes and hills.
    fn add_road(&mut self, mut row: i64, random: &mut Random) {
        for column in 0..self.width {
            self.set(row, column, Terrain::Road);
            let turn = random.below(7) - 3;
            if turn.abs() == 3 && (0..self.height).contains(&(row + turn / 3)) {
                row += turn / 3;
                self.set(row, column, Terrain::Road);
            }
        }
    }

    fn neighbours(&self, place: usize) -> impl Iterator<Item = usize> {
        let (width, height) = (self.width as usize, self.height as usize);
        let (row, column) = (place / width, place % width);
        let around = [
            (row > 0).then(|| place - width),
            (column > 0).then(|| place - 1),
            (column + 1 < width).then_some(place + 1),
            (row + 1 < height).then_some(place + width),
        ];
        around.into_iter().flatten().filter(|&other| self.terrain[other] != Terrain::Lake)
    }

    fn distance(&self, place: usize, other: usize) -> i64 {
        let width = self.width as usize;
        ((place / width).abs_diff(other / width) + (place % width).abs_diff(other % width)) as i64
    }

    /// The cheapest way, where `estimate` says how much the rest costs at least.
    fn find(&self, start: usize, goal: usize, estimate: impl Fn(usize) -> i64) -> Option<Route> {
        let mut costs: Vec<Option<i64>> = vec![None; self.terrain.len()];
        let mut origins = vec![start; self.terrain.len()];
        let mut done = vec![false; self.terrain.len()];
        costs[start] = Some(0);
        let mut visited = 0;
        let mut waiting = BinaryHeap::from([Reverse((estimate(start), 0, start))]);
        while let Some(Reverse((_, cost, place))) = waiting.pop() {
            if done[place] {
                continue;
            }
            done[place] = true;
            visited += 1;
            if place == goal {
                return Some(Route { cost, places: trace(&origins, place), visited });
            }
            for other in self.neighbours(place) {
                let total = cost + self.terrain[other].cost();
                if costs[other].is_none_or(|known| total < known) {
                    costs[other] = Some(total);
                    origins[other] = place;
                    waiting.push(Reverse((total + estimate(other), total, other)));
                }
            }
        }
        None
    }

    /// The map with one sign for each block of places, and with the route in it.
    fn draw(&self, route: &Route, block_width: usize, block_height: usize) -> String {
        let (width, height) = (self.width as usize, self.height as usize);
        let block = |place: &usize| (place / width / block_height, place % width / block_width);
        let blocks: HashSet<(usize, usize)> = route.places.iter().map(block).collect();
        let mut lines = vec![];
        for row in 0..height / block_height {
            let start = (row * block_height + block_height / 2) * width + block_width / 2;
            let sign = |i: usize| {
                if blocks.contains(&(row, i)) { '*' } else { self.terrain[start + i * block_width].sign() }
            };
            lines.push((0..width / block_width).map(sign).collect::<String>());
        }
        lines.join("\n")
    }
}

fn trace(origins: &[usize], mut place: usize) -> Vec<usize> {
    let mut places = vec![place];
    while origins[place] != place {
        place = origins[place];
        places.push(place);
    }
    places.reverse();
    places
}

fn main() {
    let mut random = Random(12);
    let land = Map::new(420, 180, &mut random);
    let size = land.terrain.len() as i64;
    let mut longest: Option<Route> = None;
    let (mut routes, mut unreachable, mut cost, mut plain, mut guided) = (0, 0, 0, 0, 0);
    while routes < 80 {
        let (start, goal) = (random.below(size) as usize, random.below(size) as usize);
        if land.terrain[start] == Terrain::Lake || land.terrain[goal] == Terrain::Lake {
            continue;
        }
        let slow = land.find(start, goal, |_| 0);
        let fast = land.find(start, goal, |place| land.distance(place, goal));
        let (Some(slow), Some(fast)) = (slow, fast) else {
            unreachable += 1;
            continue;
        };
        assert_eq!(slow.cost, fast.cost, "from {start} to {goal}");
        routes += 1;
        cost += fast.cost;
        plain += slow.visited;
        guided += fast.visited;
        if longest.as_ref().is_none_or(|longest| fast.cost > longest.cost) {
            longest = Some(fast);
        }
    }
    println!("{routes} routes for {cost}, {unreachable} impossible, {plain} places visited or {guided} with A*");
    if let Some(longest) = longest {
        println!("the longest has {} places and costs {}", longest.places.len(), longest.cost);
        println!("{}", land.draw(&longest, 6, 9));
    }
}
