/*
 * When running against `input.txt`, the total size of the matrix is:
 *
 * - 2,506 column headers,
 * - 106,032 row headers,
 * - 691,715 nodes.
 *
 * Using the `get-size2` crate, the total size of the original `Matrix` struct was:
 *
 * | Row/Col index | Node Index | Stack size | Heap Size    | Total Size            | Increase |
 * | :------------ | :--------- | ---------: | -----------: | --------------------: | -------: |
 * | `u32`         | `u32`      |       48 B | 17,933,688 B | 17,933,736 B (~18 MB) |          |
 * | `u32`         | `usize`    |       48 B | 29,445,304 B | 29,445,352 B (~29 MB) |  1.6419× |
 * | `usize`       | `usize`    |       48 B | 35,827,280 B | 35,827,328 B (~36 MB) |  1.9978× |
 *
 * This isn't so bad. I feel fine sending a copy of this to each thread for processing. At 16 threads, that's
 * 573,237,248 B (573 MB) of RAM usage **at most** (with `usize` indices); For eight threads, the total usage is only
 * 286,618,624 B (286 MB). For what we're doing, I don't think that's too bad.
 */
#[rustfmt::skip]
mod inner {
    #[cfg(feature = "node-idx-usize")]       pub type NodeInner = usize;
    #[cfg(feature = "col-idx-usize")]        pub type ColInner = usize;
    #[cfg(feature = "row-idx-usize")]        pub type RowInner = usize;
    #[cfg(not(feature = "node-idx-usize"))]  pub type NodeInner = u32;
    #[cfg(not(feature = "col-idx-usize"))]   pub type ColInner = u32;
    #[cfg(not(feature = "row-idx-usize"))]   pub type RowInner = u32;
}

use inner::*;

/// A new-type wrapper for an index in a DLX [`Matrix`][super::Matrix].
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub(super) struct NodeIndex(NodeInner);

/// An index for a column in a DLX [`Matrix`][super::Matrix].
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub(super) struct ColIndex(ColInner);

/// An index for a row in a DLX [`Matrix`][super::Matrix].
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub(super) struct RowIndex(RowInner);

impl NodeIndex {
    pub const ROOT: NodeIndex = NodeIndex(0);
    pub const MAX: NodeIndex = NodeIndex(NodeInner::MAX);

    pub const fn to_usize(self) -> usize {
        self.0 as usize
    }

    pub fn from_usize(i: usize) -> Self {
        match Self::try_from(i) {
            Ok(x) => x,
            Err(e) => panic!("{e}"),
        }
    }
}

impl ColIndex {
    pub const NONE: ColIndex = ColIndex(ColInner::MAX);
    pub const MAX: ColIndex = ColIndex(ColInner::MAX - 1);

    pub const fn to_usize(self) -> usize {
        self.0 as usize
    }

    pub fn from_usize(i: usize) -> Self {
        match Self::try_from(i) {
            Ok(x) => x,
            Err(e) => panic!("{e}"),
        }
    }
}

impl RowIndex {
    pub const NONE: RowIndex = RowIndex(RowInner::MAX);
    pub const MAX: RowIndex = RowIndex(RowInner::MAX - 1);

    pub const fn to_usize(self) -> usize {
        self.0 as usize
    }

    pub fn from_usize(i: usize) -> Self {
        match Self::try_from(i) {
            Ok(x) => x,
            Err(e) => panic!("{e}"),
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("node index exceeded maximum allowed value")]
pub struct NodeOverflow;

#[derive(Debug, thiserror::Error)]
#[error("column index exceeded maximum allowed value")]
pub struct ColOverflow;

#[derive(Debug, thiserror::Error)]
#[error("row index exceeded maximum allowed value")]
pub struct RowOverflow;

impl TryFrom<usize> for NodeIndex {
    type Error = NodeOverflow;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value <= (Self::MAX.0 as usize) {
            Ok(Self(value as NodeInner))
        } else {
            Err(NodeOverflow)
        }
    }
}

impl TryFrom<usize> for ColIndex {
    type Error = ColOverflow;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value <= (Self::MAX.0 as usize) {
            Ok(Self(value as ColInner))
        } else {
            Err(ColOverflow)
        }
    }
}

impl TryFrom<usize> for RowIndex {
    type Error = RowOverflow;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value <= (Self::MAX.0 as usize) {
            Ok(Self(value as RowInner))
        } else {
            Err(RowOverflow)
        }
    }
}

impl From<NodeIndex> for usize {
    fn from(value: NodeIndex) -> Self {
        value.to_usize()
    }
}

impl From<ColIndex> for usize {
    fn from(value: ColIndex) -> Self {
        value.to_usize()
    }
}

impl From<RowIndex> for usize {
    fn from(value: RowIndex) -> Self {
        value.to_usize()
    }
}

macro_rules! impl_debug {
    ($name:ident) => {
        index_impl!($name; @debug_as());
    };
    ($name:ident; @debug_as($($debug_val:expr => $debug_as:literal),*$(,)?)) => {
        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                $(if *self == $debug_val {
                    return write!(f, $debug_as);
                })*

                write!(f, concat!(stringify!($name), "({})"), self.0)
            }
        }
    };
}

impl_debug!(NodeIndex; @debug_as(Self::ROOT => "NodeIndex::ROOT"));
impl_debug!(ColIndex; @debug_as(Self::NONE => "ColIndex::ROOT"));
impl_debug!(RowIndex; @debug_as(Self::NONE => "RowIndex::ROOT"));
