//! The arrangement of a tab's panes when there are more than two: a tree of splits, each side by
//! side or one above the other, whose children share the room by weight. With two panes the tab
//! keeps its ratio and direction instead (`Tab::ratio`, `Tab::stacked`); this is only built when
//! a third pane is docked, and is dropped again when it is back to two.

use gpui::EntityId;

/// A pane, or a row or column of them.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Node<K = EntityId> {
    Leaf(K),
    Split {
        /// The children are one above the other, not side by side.
        stacked: bool,
        /// Each child with its weight: the share of the room is its part of the sum.
        kids: Vec<(Node<K>, f32)>,
    },
}

/// The least share of a split a child can be dragged down to.
const LEAST: f32 = 0.08;

impl<K: Copy + PartialEq> Node<K> {
    /// The panes, in drawing order (left to right, top to bottom).
    pub(super) fn leaves(&self) -> Vec<K> {
        let mut out = Vec::new();
        self.collect(&mut out);
        out
    }

    fn collect(&self, out: &mut Vec<K>) {
        match self {
            Self::Leaf(id) => out.push(*id),
            Self::Split { kids, .. } => {
                for (kid, _) in kids {
                    kid.collect(out);
                }
            }
        }
    }

    /// The node at `path` (a child number at each step).
    pub(super) fn at_mut(&mut self, path: &[u8]) -> Option<&mut Self> {
        let Some((&first, rest)) = path.split_first() else {
            return Some(self);
        };
        match self {
            Self::Split { kids, .. } => kids.get_mut(usize::from(first))?.0.at_mut(rest),
            Self::Leaf(_) => None,
        }
    }

    /// Puts pane `new` beside pane `target`: before it (`first`) or after it, in a split in the
    /// direction `stacked`. Next to its own siblings when they run that way, in a split of two
    /// otherwise. `false` when there is no pane `target`.
    pub(super) fn dock(&mut self, target: K, new: K, stacked: bool, first: bool) -> bool {
        match self {
            Self::Leaf(id) if *id == target => {
                let pair = if first {
                    [(Self::Leaf(new), 1.), (Self::Leaf(target), 1.)]
                } else {
                    [(Self::Leaf(target), 1.), (Self::Leaf(new), 1.)]
                };
                *self = Self::Split {
                    stacked,
                    kids: pair.into(),
                };
                true
            }
            Self::Leaf(_) => false,
            Self::Split {
                stacked: along,
                kids,
            } => {
                let at = kids
                    .iter()
                    .position(|(kid, _)| matches!(kid, Self::Leaf(id) if *id == target));
                if let Some(at) = at
                    && *along == stacked
                {
                    // Half of the target's room goes to the new pane.
                    let half = kids[at].1 / 2.;
                    kids[at].1 = half;
                    kids.insert(if first { at } else { at + 1 }, (Self::Leaf(new), half));
                    return true;
                }
                kids.iter_mut()
                    .any(|(kid, _)| kid.dock(target, new, stacked, first))
            }
        }
    }

    /// Takes pane `gone` out; a split left with one child is that child. `false` when there is
    /// no such pane.
    pub(super) fn remove(&mut self, gone: K) -> bool {
        let Self::Split { kids, .. } = self else {
            return false;
        };
        let mut found = false;
        if let Some(at) = kids
            .iter()
            .position(|(kid, _)| matches!(kid, Self::Leaf(id) if *id == gone))
        {
            kids.remove(at);
            found = true;
        } else {
            for (kid, _) in kids.iter_mut() {
                if kid.remove(gone) {
                    found = true;
                    break;
                }
            }
        }
        if found && kids.len() == 1 {
            let (only, _) = kids.remove(0);
            *self = only;
        }
        found
    }

    /// Two panes in one split, as a tab keeps them: their direction and the first one's share.
    pub(super) fn as_pair(&self) -> Option<(bool, f32)> {
        let Self::Split { stacked, kids } = self else {
            return None;
        };
        match kids.as_slice() {
            [(Self::Leaf(_), a), (Self::Leaf(_), b)] if a + b > 0. => Some((*stacked, a / (a + b))),
            _ => None,
        }
    }
}

/// Moves the divider after child `at` to `share` (0 to 1) of the whole split, the two children
/// beside it giving and taking, each keeping some room.
pub(super) fn drag_divider<K>(kids: &mut [(Node<K>, f32)], at: usize, share: f32) {
    let total: f32 = kids.iter().map(|(_, w)| w).sum();
    if at + 1 >= kids.len() || total <= 0. {
        return;
    }
    let before: f32 = kids[..at].iter().map(|(_, w)| w).sum();
    let pair = kids[at].1 + kids[at + 1].1;
    let least = (total * LEAST).min(pair / 2.);
    let first = (share * total - before).clamp(least, pair - least);
    kids[at].1 = first;
    kids[at + 1].1 = pair - first;
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn id(n: u64) -> u64 {
        n
    }

    fn row(ids: &[u64]) -> Node<u64> {
        Node::Split {
            stacked: false,
            kids: ids.iter().map(|n| (Node::Leaf(id(*n)), 1.)).collect(),
        }
    }

    #[test]
    fn docking_beside_a_sibling_in_the_same_direction_makes_a_row() {
        let mut tree = row(&[1, 2]);
        assert!(tree.dock(id(2), id(3), false, false));
        assert_eq!(tree.leaves(), [id(1), id(2), id(3)]);
        let Node::Split { kids, .. } = &tree else {
            panic!("still one split");
        };
        assert_eq!(kids.len(), 3);
        assert!((kids[1].1 - 0.5).abs() < f32::EPSILON && (kids[2].1 - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn docking_the_other_way_nests() {
        let mut tree = row(&[1, 2]);
        assert!(tree.dock(id(2), id(3), true, true));
        assert_eq!(tree.leaves(), [id(1), id(3), id(2)]);
        let Node::Split { kids, .. } = &tree else {
            panic!("a split");
        };
        assert_eq!(kids.len(), 2);
        assert!(matches!(kids[1].0, Node::Split { stacked: true, .. }));
    }

    #[test]
    fn removing_a_pane_collapses_its_split() {
        let mut tree = row(&[1, 2]);
        tree.dock(id(2), id(3), true, false);
        assert!(tree.remove(id(3)));
        assert!(matches!(tree.as_pair(), Some((false, r)) if (r - 0.5).abs() < 1e-6));
        assert!(tree.remove(id(1)));
        assert_eq!(tree, Node::Leaf(id(2)));
        assert!(!tree.remove(id(9)));
    }

    #[test]
    fn a_divider_moves_two_neighbours_and_leaves_the_rest() {
        let mut kids: Vec<(Node<u64>, f32)> = (1..=3).map(|n| (Node::Leaf(id(n)), 1.)).collect();
        drag_divider(&mut kids, 0, 0.5);
        assert!((kids[0].1 - 1.5).abs() < 1e-4 && (kids[1].1 - 0.5).abs() < 1e-4);
        assert!((kids[2].1 - 1.).abs() < f32::EPSILON);
        drag_divider(&mut kids, 0, 0.0);
        assert!(kids[0].1 > 0. && kids[1].1 > kids[0].1);
    }
}
