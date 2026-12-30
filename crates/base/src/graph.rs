//! Which function calls which.

/// The calls of each function, one after the other in a single list.
pub struct Graph {
    starts: Vec<u32>,
    edges: Vec<u32>,
}

impl Default for Graph {
    fn default() -> Self {
        Graph { starts: vec![0], edges: vec![] }
    }
}

impl Graph {
    /// Adds a call from the function that is being recorded.
    pub fn call(&mut self, callee: u32) {
        self.edges.push(callee);
    }

    /// Finishes one function. The next calls belong to the one after it.
    pub fn finish(&mut self) {
        self.starts.push(self.edges.len() as u32);
    }

    /// The calls of the function that isn't finished yet, which it forgets.
    pub fn take_open(&mut self) -> Vec<u32> {
        self.edges.split_off(self.starts[self.starts.len() - 1] as usize)
    }

    /// Adds more calls to each function.
    pub fn extend(&mut self, more: &[Vec<u32>]) {
        let old = std::mem::take(self);
        for function in 0..old.starts.len() as u32 - 1 {
            self.edges.extend(old.calls(function));
            self.edges.extend(more.get(function as usize).into_iter().flatten());
            self.finish();
        }
    }

    /// Puts several calls in the place of each one that stands for them.
    pub fn expand<'a>(&mut self, of: impl Fn(u32) -> Option<&'a [u32]>) {
        let old = std::mem::take(self);
        for function in 0..old.starts.len() as u32 - 1 {
            for &callee in old.calls(function) {
                match of(callee) {
                    Some(all) => self.edges.extend(all),
                    None => self.edges.push(callee),
                }
            }
            self.finish();
        }
    }

    pub fn calls(&self, function: u32) -> &[u32] {
        let function = function as usize;
        &self.edges[self.starts[function] as usize..self.starts[function + 1] as usize]
    }

    /// Every function that `root` can reach, in groups. A group comes after the groups it
    /// calls, and functions share one when each can reach the other. So facts about a
    /// function are known before its callers need them, in one pass. (Tarjan's algorithm.)
    pub fn groups(&self, root: u32) -> Vec<Vec<u32>> {
        self.groups_of([root])
    }

    /// The same for every function. What `root` can't reach comes after its own group.
    pub fn all_groups(&self, root: u32) -> Vec<Vec<u32>> {
        self.groups_of(std::iter::once(root).chain(0..self.starts.len() as u32 - 1))
    }

    fn groups_of(&self, roots: impl IntoIterator<Item = u32>) -> Vec<Vec<u32>> {
        const NEW: u32 = u32::MAX;
        let count = self.starts.len() - 1;
        let (mut index, mut low, mut grouped) = (vec![NEW; count], vec![0; count], vec![false; count]);
        let (mut path, mut open, mut groups, mut next) = (vec![], vec![], vec![], 0);
        let mut roots = roots.into_iter();
        loop {
            let Some((function, edge)) = path.last_mut() else {
                match roots.find(|&root| index[root as usize] == NEW) {
                    Some(root) => path.push((root, 0)),
                    None => return groups,
                }
                continue;
            };
            let f = *function as usize;
            if *edge == 0 {
                (index[f], low[f]) = (next, next);
                next += 1;
                open.push(*function);
            }
            if let Some(&callee) = self.calls(*function).get(*edge) {
                *edge += 1;
                let c = callee as usize;
                if index[c] == NEW {
                    path.push((callee, 0));
                } else if !grouped[c] {
                    low[f] = low[f].min(index[c]);
                }
                // A function without calls would look new again with an edge of 0.
                continue;
            }
            path.pop();
            if low[f] == index[f] {
                let start = open.iter().rposition(|&o| o as usize == f).expect("it was opened");
                let group = open.split_off(start);
                group.iter().for_each(|&g| grouped[g as usize] = true);
                groups.push(group);
            }
            if let Some((caller, _)) = path.last() {
                let caller = *caller as usize;
                low[caller] = low[caller].min(low[f]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Graph;

    #[test]
    fn callees_come_first_and_cycles_stay_together() {
        // 0 -> 1 -> 2 -> 1, 0 -> 3, 4 -> 0 is never reached, 3 -> 3
        let mut graph = Graph::default();
        for calls in [&[1, 3][..], &[2], &[1], &[3], &[0]] {
            calls.iter().for_each(|&c| graph.call(c));
            graph.finish();
        }
        let mut groups = graph.groups(0);
        groups.iter_mut().for_each(|g| g.sort());
        assert_eq!(groups, [vec![1, 2], vec![3], vec![0]]);
        assert_eq!(graph.all_groups(0)[3..], [[4]]);
    }
}
