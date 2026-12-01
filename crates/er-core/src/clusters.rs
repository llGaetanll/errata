use crate::IdentityRule;
use crate::NormalizedRecord;
use crate::Schema;

const MAX_CHECKS: usize = 4096;

pub(crate) struct Clusters {
    parent: Vec<u32>,
    members: Vec<Vec<u32>>,
}

impl Clusters {
    pub(crate) fn new(len: usize) -> Self {
        Self {
            parent: (0..len as u32).collect(),
            members: (0..len as u32).map(|index| vec![index]).collect(),
        }
    }

    pub(crate) fn find(&mut self, mut node: u32) -> u32 {
        while self.parent[node as usize] != node {
            let grandparent = self.parent[self.parent[node as usize] as usize];
            self.parent[node as usize] = grandparent;
            node = grandparent;
        }

        node
    }

    pub(crate) fn merge_unless_conflict(
        &mut self,
        a: u32,
        b: u32,
        records: &[NormalizedRecord],
        schema: &Schema,
        rule: &IdentityRule,
    ) -> bool {
        let pair = (a, b);
        let (a, b) = (self.find(a), self.find(b));
        if a == b {
            return true;
        }
        let (left, right) = (&self.members[a as usize], &self.members[b as usize]);
        if left.len() * right.len() > MAX_CHECKS {
            return false;
        }
        let conflict = left.iter().any(|x| {
            right.iter().any(|y| {
                (*x, *y) != pair
                    && rule.conflicts(schema, &records[*x as usize], &records[*y as usize])
            })
        });
        if conflict {
            return false;
        }

        let (small, large) = if left.len() < right.len() {
            (a, b)
        } else {
            (b, a)
        };
        let moved = std::mem::take(&mut self.members[small as usize]);
        self.members[large as usize].extend(moved);
        self.parent[small as usize] = large;

        true
    }
}
