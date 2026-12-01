use rayon::prelude::*;

use crate::IdentityRule;
use crate::NormalizedRecord;
use crate::Schema;

const MAX_CHECKS: usize = 4096;

pub(crate) struct Clusters<'a> {
    records: &'a [NormalizedRecord],
    schema: &'a Schema,
    rule: &'a IdentityRule,
}

struct Component {
    ids: Vec<u32>,
    parent: Vec<u32>,
    members: Vec<Vec<u32>>,
}

impl<'a> Clusters<'a> {
    pub(crate) fn new(
        records: &'a [NormalizedRecord],
        schema: &'a Schema,
        rule: &'a IdentityRule,
    ) -> Self {
        Self {
            records,
            schema,
            rule,
        }
    }

    pub(crate) fn roots(&self, matches: &[(f64, u32, u32)]) -> Vec<u32> {
        let mut connected: Vec<u32> = (0..self.records.len() as u32).collect();
        for &(_, a, b) in matches {
            let (a, b) = (find(&mut connected, a), find(&mut connected, b));
            connected[a.max(b) as usize] = a.min(b);
        }
        let mut order: Vec<(u32, u32)> = (0..matches.len() as u32)
            .map(|rank| (find(&mut connected, matches[rank as usize].1), rank))
            .collect();
        order.par_sort_unstable();

        let moved: Vec<(u32, u32)> = order
            .par_chunk_by(|x, y| x.0 == y.0)
            .flat_map_iter(|ranks| {
                let pairs = ranks.iter().map(|&(_, rank)| {
                    let (_, a, b) = matches[rank as usize];
                    (a, b)
                });
                self.component(pairs)
            })
            .collect();

        let mut roots: Vec<u32> = (0..self.records.len() as u32).collect();
        for (record, root) in moved {
            roots[record as usize] = root;
        }

        roots
    }

    fn component(&self, pairs: impl Iterator<Item = (u32, u32)> + Clone) -> Vec<(u32, u32)> {
        let mut ids: Vec<u32> = pairs.clone().flat_map(|(a, b)| [a, b]).collect();
        ids.sort_unstable();
        ids.dedup();
        let mut component = Component {
            parent: (0..ids.len() as u32).collect(),
            members: ids.iter().map(|&id| vec![id]).collect(),
            ids,
        };
        for (a, b) in pairs {
            self.merge_unless_conflict(&mut component, a, b);
        }

        (0..component.ids.len() as u32)
            .filter_map(|node| {
                let root = find(&mut component.parent, node);
                (root != node).then(|| (component.ids[node as usize], component.ids[root as usize]))
            })
            .collect()
    }

    fn merge_unless_conflict(&self, component: &mut Component, a: u32, b: u32) {
        let pair = (a, b);
        let node = |id: u32| component.ids.binary_search(&id).unwrap_or_default() as u32;
        let (a, b) = (node(a), node(b));
        let (a, b) = (
            find(&mut component.parent, a),
            find(&mut component.parent, b),
        );
        if a == b {
            return;
        }
        let (left, right) = (
            &component.members[a as usize],
            &component.members[b as usize],
        );
        if left.len() * right.len() > MAX_CHECKS {
            return;
        }
        let conflict = left.iter().any(|x| {
            right.iter().any(|y| {
                (*x, *y) != pair
                    && self.rule.conflicts(
                        self.schema,
                        &self.records[*x as usize],
                        &self.records[*y as usize],
                    )
            })
        });
        if conflict {
            return;
        }

        let (small, large) = if left.len() < right.len() {
            (a, b)
        } else {
            (b, a)
        };
        let moved = std::mem::take(&mut component.members[small as usize]);
        component.members[large as usize].extend(moved);
        component.parent[small as usize] = large;
    }
}

fn find(parent: &mut [u32], mut node: u32) -> u32 {
    while parent[node as usize] != node {
        let grandparent = parent[parent[node as usize] as usize];
        parent[node as usize] = grandparent;
        node = grandparent;
    }

    node
}
